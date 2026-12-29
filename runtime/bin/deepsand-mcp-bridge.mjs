#!/usr/bin/env node
/**
 * Deepsand MCP bridge — runs *inside* the sandbox container.
 * ---------------------------------------------------------------------------
 * This process is how the contained DeepCode instance asks the human operator
 * for something it cannot reach. It is deliberately powerless:
 *
 *   * It speaks MCP (newline-delimited JSON-RPC 2.0) on stdin/stdout, which is
 *     the only channel DeepCode can spawn it through.
 *   * It can WRITE request files into  <requests>/  (rw bind mount).
 *   * It can READ response files from    <responses>/ (ro bind mount).
 *   * It can READ sandbox state from     <state>/     (ro bind mount).
 *
 * The single security-relevant invariant is the mount mode of <responses> and
 * <state>: they are mounted READ-ONLY, so nothing inside the sandbox can forge
 * an approval, rewrite its own grant list, or fabricate state. The sandbox can
 * only ever *ask*. Every decision is made by the Deepsand desktop app running
 * on the host, outside the sandbox.
 *
 * DeepCode caps MCP tools/call at 60 s (MCP_CALL_TOOL_TIMEOUT_MS in
 * packages/core/src/mcp/mcp-manager.ts). The runtime patch
 * `patch-deepcode-mcp-timeout.mjs` exempts the prompt tools from that budget, and this
 * bridge waits for the operator's answer in the same call. `DEEPSAND_WAIT_MS=0` means
 * "no deadline"; a positive value is a fallback budget that returns "pending" plus a
 * request id, which the model collects with deepsand_check_request. The fallback also
 * serves an older CLI that has not been patched.
 *
 * An interrupted turn sends `notifications/cancelled`; that stops the wait and removes
 * the bridge's request file, so a popup cannot outlive the turn that asked for it.
 */

import { createInterface } from "node:readline";
import fs from "node:fs";
import fsp from "node:fs/promises";
import path from "node:path";
import crypto from "node:crypto";
import os from "node:os";

const PROTOCOL_VERSION = "2025-03-26";
const SUPPORTED_PROTOCOL_VERSIONS = new Set(["2025-03-26", "2024-11-05"]);
const SERVER_INFO = { name: "deepsand", version: "0.1.0" };

const REQUESTS_DIR = process.env.DEEPSAND_IPC_REQUESTS || "/deepsand/ipc/requests";
const RESPONSES_DIR = process.env.DEEPSAND_IPC_RESPONSES || "/deepsand/ipc/responses";
const STATE_DIR = process.env.DEEPSAND_STATE_DIR || "/deepsand/state";
const WORKSPACE = process.env.DEEPSAND_WORKSPACE || "/workspace";
// No session token. There used to be one, echoed into every request file, and nothing ever
// checked it: this bridge is spawned by the agent's own DeepCode process as uid 1000, so
// any value it can read the agent can read. Carrying it made the spool look authenticated
// when it is not. See docs/SECURITY.md, "The request spool is not authenticated".
const PROJECT_ID = process.env.DEEPSAND_PROJECT || "";
/**
 * How long to wait for the operator before returning PENDING.
 *
 * Zero is the normal value: the image's DeepCode patch exempts prompt tools from the
 * 60 s MCP call budget, so the tool call can wait for the answer. A positive value is a
 * fallback budget for a caller that wants one (and for an unpatched CLI); it is also what
 * the bridge tests set so a slow operator is exercised in under two seconds.
 */
const WAIT_MS = clampInt(process.env.DEEPSAND_WAIT_MS, 0, 86_400_000, 0);
const POLL_MS = clampInt(process.env.DEEPSAND_POLL_MS, 50, 5_000, 200);

/**
 * The MCP request currently waiting for a human answer, keyed by JSON-RPC id.
 *
 * The readline loop dispatches notifications immediately, outside the serial tool-call
 * chain, so a `notifications/cancelled` can mark this while `submitAndWait` is sleeping.
 */
const activeRequests = new Map();

function clampInt(raw, min, max, fallback) {
  const n = Number.parseInt(String(raw ?? ""), 10);
  if (!Number.isFinite(n)) return fallback;
  return Math.min(max, Math.max(min, n));
}

function log(...args) {
  // stdout is the RPC channel; diagnostics must never touch it.
  process.stderr.write(`[deepsand-mcp] ${args.join(" ")}\n`);
}

/* ------------------------------------------------------------------------- */
/* Tools                                                                      */
/* ------------------------------------------------------------------------- */

const TOOLS = [
  {
    name: "deepsand_sandbox_info",
    description:
      "Describe this sandbox: the workspace path, the network policy, every host resource that has currently been " +
      "shared into it, and the tools and Debian packages its image actually carries. Call this before assuming a " +
      "path does not exist, and call it again after the sandbox restarts to discover newly shared mount points. " +
      "The sandbox cannot see anything that is not listed here, and there is no way to reach outside it by any " +
      "other means. For what the image could carry, rather than what it has, call deepsand_list_tools.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
  },
  {
    name: "deepsand_list_tools",
    description:
      "List the tool catalogue: every tool this project's image can be built with, its id, what it is and does, " +
      "whether it is already installed, whether it can be installed on this image at all, what it costs to add, " +
      "and which network hosts it would open. Call this before asking for a tool, so you use a real id and know " +
      "what you are asking the operator to pay for. This is a read-only description of what Deepsand offers, not " +
      "a list of what is currently installed -- deepsand_sandbox_info answers that. An entry marked UNAVAILABLE " +
      "cannot be installed here and must not be requested.",
    inputSchema: {
      type: "object",
      properties: {
        category: {
          type: "string",
          description:
            "Optional. Show only one category, for example 'capability', 'language', 'package_manager', " +
            "'utility', 'reverse_engineering' or 'cyber_security'. The label and id both work, case-insensitively.",
        },
        installed_only: {
          type: "boolean",
          description: "Optional. Show only tools this sandbox's image already carries.",
        },
        include_unavailable: {
          type: "boolean",
          description:
            "Optional, default true. Set false to omit entries this image cannot install, such as apk on the " +
            "Debian runtime image.",
        },
      },
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_present_html",
    description:
      "Show a static HTML preview in the operator's Deepsand window, with optional buttons, text fields, image or " +
      "file fields, or a series of questions for the operator to answer. JavaScript is not allowed and never runs: " +
      "the host sanitises the markup, strips scripts, links, forms and remote URLs, and renders it in an isolated " +
      "frame outside your process. Use this for a website mockup, a layout choice, a visual comparison, or a feedback " +
      "form. Actions and questions are optional: with neither the preview is read-only. Add `questions` when you " +
      "want the operator to type feedback or send images or files (one entry per question; `kind: 'image'` makes an " +
      "image-only drop/choose field, `kind: 'file'` accepts any file); a field-only form gets a Send button. A button " +
      "submits its id; a text field submits its value; an image or file field submits one or more sandbox paths, " +
      "separated by newlines, for files the operator dragged in or chose. Labels are your own text. A SUBMITTED " +
      "result is the operator's answer, CLOSED means they dismissed it without choosing, and BLOCKED means they " +
      "also turned this capability off for the project (do not retry). " +
      "The sandbox is held while the panel is open, exactly as during a permission dialog, so the agent cannot act " +
      "before the operator answers. The operator can also use the fullscreen control; that does not change your " +
      "request. This tool is only offered when the operator has enabled HTML previews for the project.",
    inputSchema: {
      type: "object",
      properties: {
        title: {
          type: "string",
          description: "A short title for the panel. Shown above the preview.",
        },
        html: {
          type: "string",
          description:
            "The static markup to render. Use normal HTML and CSS. Scripts, event handlers, links, forms, iframes, " +
            "objects, external stylesheets and remote images are removed; images must be data: URLs of type PNG, " +
            "JPEG, GIF or WebP. A form or input inside the markup is stripped, so put anything the operator should " +
            "fill in under `questions` or as a text action. Keep it under 48 KB.",
        },
        actions: {
          type: "array",
          description:
            "Optional controls rendered outside the preview. Add a button for each choice; a text action collects a " +
            "string; an image action lets the operator drag/drop or choose PNG, JPEG, GIF or WebP files and returns " +
            "their sandbox paths, one per line. Ask for everything you need in one presentation.",
          items: {
            type: "object",
            properties: {
              id: {
                type: "string",
                description: "Lowercase letters, digits, '-' or '_'; returned as action_id.",
              },
              kind: {
                type: "string",
                enum: ["button", "text", "image", "file"],
                description: "'button' (default) submits the current values; 'text' is a text field; 'image' is a drop/choose image field; 'file' is a drop/choose field for any file.",
              },
              label: { type: "string", description: "The button or field label." },
              placeholder: { type: "string", description: "Optional placeholder for a text, image or file field." },
              multiline: { type: "boolean", description: "Render a text field as a textarea." },
            },
            required: ["id", "label"],
            additionalProperties: false,
          },
        },
        questions: {
          type: "array",
          description:
            "Optional shorthand for a feedback form: each entry becomes a field the operator can answer, all " +
            "submitted together. Use this for one optional comment, a series of questions, or images/files to " +
            "upload. Ids share one namespace with `actions`, and the two lists share the total limit.",
          items: {
            type: "object",
            properties: {
              id: {
                type: "string",
                description: "Lowercase letters, digits, '-' or '_'; returned as a key in `values`.",
              },
              kind: {
                type: "string",
                enum: ["text", "image", "file"],
                description: "'text' (default) is a text field; 'image' is a drop/choose image field; 'file' accepts any file.",
              },
              label: { type: "string", description: "The question shown above the field." },
              placeholder: { type: "string", description: "Optional placeholder, for example 'Optional'." },
              multiline: { type: "boolean", description: "Render the answer as a textarea." },
            },
            required: ["id", "label"],
            additionalProperties: false,
          },
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you are showing and why.",
        },
      },
      required: ["html", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_show_image",
    description:
      "Show one image or a carousel of images from inside this sandbox in the operator's Deepsand window, with " +
      "optional captions, buttons, text fields, image or file fields, or a series of questions. This is the simple " +
      "path for screenshots, charts or generated pictures: you do not need to build an HTML scene. Use `path` for " +
      "one image or `images` for a carousel of up to 12; each path must be inside /workspace or a shared /grants " +
      "directory, and remote URLs are refused. The host validates every image as PNG, JPEG, GIF or WebP, re-encodes " +
      "it as a data URL and never gives the window a filesystem path. Actions and questions are optional and " +
      "entirely your choice: no buttons or fields are added for you, and the labels are your text. Add `questions` " +
      "when you want optional feedback or screenshots (one entry per question; `kind: 'image'` is an image-only " +
      "drop/choose field, `kind: 'file'` accepts any file); a field-only form gets a Send button. When the image " +
      "finishes an operator task, pass `task_review: { task_id }`: Deepsand adds its own fixed 'Mark task complete' " +
      "and 'Mark task not complete' buttons, chooses their labels and colours itself, and updates the task list " +
      "from the operator's click. You supply only the active task id; you cannot set the labels, colours, outcome " +
      "or any other field, and you must not add button actions when task_review is present (use `questions` for " +
      "feedback). A SUBMITTED result carries the action id, any typed values, attachment paths for image/file " +
      "fields (one per line), and (for a carousel) the image index and count the operator was looking at; with " +
      "task_review it carries `task_review: { task_id, outcome }` instead of an action id. Tasks whose completion " +
      "policy is image-approval (per task or by the global default) refuse deepsand_task_complete; finish those " +
      "with task_review. CLOSED means they " +
      "dismissed it; BLOCKED means they also turned image display off for the project (do not retry). The sandbox " +
      "is held while the panel is open, exactly as during a permission dialog, so the agent cannot act before the " +
      "operator answers. The operator can browse the carousel with the arrows or dots, and can use the fullscreen " +
      "control without changing your request.",
    inputSchema: {
      type: "object",
      properties: {
        path: {
          type: "string",
          description:
            "Container path to one image, for example '/workspace/shot.png' or '/grants/brand/logo.png'. Use " +
            "`images` instead for a carousel. Host paths and remote URLs are not accepted.",
        },
        images: {
          type: "array",
          maxItems: 12,
          description:
            "A carousel of images. Each entry is a path string or an object with path, alt and caption. Use this " +
            "when the operator should compare several pictures; the window shows arrows and dots to browse them.",
          items: {
            type: "object",
            properties: {
              path: { type: "string" },
              alt: { type: "string" },
              caption: { type: "string" },
            },
            required: ["path"],
            additionalProperties: false,
          },
        },
        title: { type: "string", description: "Optional panel title. Defaults to the alt text." },
        alt: { type: "string", description: "Alternative text and a short description of a single image." },
        caption: { type: "string", description: "Optional caption shown under a single image." },
        actions: {
          type: "array",
          description:
            "Optional buttons, text fields, and image or file fields, the same shape as deepsand_present_html. " +
            "Labels are your own text. A button submits its id; a text field contributes a string; an image field " +
            "lets the operator drag/drop or choose PNG, JPEG, GIF or WebP files, and a file field accepts any file; " +
            "both contribute their sandbox paths, one per line.",
          items: {
            type: "object",
            properties: {
              id: { type: "string" },
              kind: { type: "string", enum: ["button", "text", "image", "file"] },
              label: { type: "string" },
              placeholder: { type: "string" },
              multiline: { type: "boolean" },
            },
            required: ["id", "label"],
            additionalProperties: false,
          },
        },
        questions: {
          type: "array",
          description:
            "Optional shorthand for a feedback form: each entry becomes a field under the image, and all answers " +
            "are submitted together. Use one entry for an optional comment, several for a series of questions, " +
            "`kind: 'image'` to ask for screenshots, or `kind: 'file'` to ask for any file. Ids share one namespace " +
            "with `actions`.",
          items: {
            type: "object",
            properties: {
              id: { type: "string", description: "Returned as a key in `values`." },
              kind: { type: "string", enum: ["text", "image", "file"], description: "'text' (default), 'image', or 'file'." },
              label: { type: "string", description: "The question shown above the field." },
              placeholder: { type: "string", description: "Optional placeholder, for example 'Optional'." },
              multiline: { type: "boolean", description: "Render the answer as a textarea." },
            },
            required: ["id", "label"],
            additionalProperties: false,
          },
        },
        task_review: {
          type: "object",
          description:
            "Optional host-controlled task completion controls under the image. Supply only task_id for an active " +
            "task (task_...). Deepsand renders its own fixed localized 'Mark task complete' and 'Mark task not " +
            "complete' buttons with fixed green/red colours and applies the operator's click to the task list " +
            "itself. The agent cannot set their labels, colours, outcome or approval; extra fields are rejected. " +
            "When task_review is set, do not add button actions; use `questions` for optional feedback.",
          properties: {
            task_id: {
              type: "string",
              description: "The id of the active task this image is being shown to finish.",
            },
          },
          required: ["task_id"],
          additionalProperties: false,
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you are showing and why.",
        },
      },
      required: ["purpose"],
      anyOf: [{ required: ["path"] }, { required: ["images"] }],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_directory_access",
    description:
      "Ask the human operator to share a host directory with this sandbox, when you already know or can reasonably guess " +
      "its path on the host machine. Use this when the user refers to a specific folder such as their documents, another " +
      "repository, a config directory, or an asset library. The operator sees a dialog naming the exact path and chooses " +
      "whether to grant read-only or read-write access. If granted, the directory appears under /grants and the sandbox " +
      "is restarted with it mounted; the new path is returned to you.",
    inputSchema: {
      type: "object",
      properties: {
        host_path: {
          type: "string",
          description:
            "The path on the host machine, as the user would write it (for example 'C:\\\\Users\\\\me\\\\Documents' or " +
            "'/home/me/notes'). Absolute host paths only; do not pass container paths such as /workspace.",
        },
        access: {
          type: "string",
          enum: ["read", "write"],
          description:
            "'read' for inspection only (safest, prefer this), 'write' only if you must create or modify files there.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you need it for, shown to the operator verbatim.",
        },
      },
      required: ["host_path", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_resource",
    description:
      "Ask the human operator to locate and share something you need but cannot see, when you know WHAT you need but " +
      "not WHERE it lives on the host machine. Use this when the user mentions a resource that is not inside the " +
      "workspace - for example a sibling project, a dataset, a credentials file, an SDK install, or 'my other repo'. " +
      "The operator is shown your description and a folder picker so they can find it for you. You will be told the " +
      "resulting mount path once the sandbox restarts.",
    inputSchema: {
      type: "object",
      properties: {
        description: {
          type: "string",
          description:
            "What you are looking for, in the user's terms (for example 'the my-website repo with the shared theme'). " +
            "This is the text the operator sees in the title of the prompt.",
        },
        kind: {
          type: "string",
          enum: ["directory", "file"],
          description: "What the operator should point at. Defaults to 'directory'.",
        },
        access: {
          type: "string",
          enum: ["read", "write"],
          description: "'read' to inspect only, 'write' to modify. Defaults to 'read'.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining why you need it.",
        },
      },
      required: ["description", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_network_access",
    description:
      "Ask the operator to let this sandbox reach a destination the network policy is blocking. Use this when a " +
      "command failed because of the allowlist: a package install, a git clone, a fetch from an API. Prefer the " +
      "narrowest pattern that will work, and a hostname over a wildcard. If the operator denies it you may make ONE " +
      "further request with a narrower pattern; do not repeat the same one.",
    inputSchema: {
      type: "object",
      properties: {
        patterns: {
          type: "array",
          items: { type: "string" },
          description:
            "One or more destinations. 'registry.npmjs.org' matches that host exactly on any port, and " +
            "'registry.npmjs.org:8443' matches only that port. '*.example.com' matches its subdomains but " +
            "not the apex. 'host/path' limits a host to paths under that prefix (plain HTTP only - a " +
            "CONNECT tunnel carries no path). An IP literal such as '192.168.1.50:5432' is reached " +
            "directly, which is what a database or any non-HTTP client needs. '!host' denies. Never '*'. " +
            "A hostname that resolves into local or private address space is refused even when allowed, " +
            "and the refusal names the address to ask for instead - ask for the address, not the name.",
        },
        command: {
          type: "string",
          description:
            "The command that was blocked, copied verbatim. The operator needs it to judge whether the request is " +
            "reasonable, and it is the single most useful thing you can include.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you need it for, shown to the operator verbatim.",
        },
      },
      required: ["patterns", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_secret",
    description:
      "Ask the operator to add a secret to this project. The value is stored for the project and handed to " +
      "this sandbox as an environment variable, which is how an API key, token or password is meant to reach " +
      "you. Suggest a name, and a value if you have one; the operator can change either before approving. " +
      "When it is approved you are told the name and the value, so you can use it at once -- but a sandbox " +
      "that is already running keeps the environment it started with, so the project has to be restarted " +
      "before the variable appears in your environment.",
    inputSchema: {
      type: "object",
      properties: {
        name: {
          type: "string",
          description:
            "The variable name to suggest, for example 'STRIPE_SECRET_KEY'. Letters, digits and underscores.",
        },
        value: {
          type: "string",
          description:
            "The value, if you have it. Leave it out when only the operator can know it, such as a key from " +
            "their own account.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what it is for.",
        },
      },
      required: ["purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_tool",
    description:
      "Ask the operator to install a tool into this sandbox's container image. Call deepsand_list_tools first: it " +
      "gives the ids, what each tool is, whether it is already installed, whether this image can install it, and " +
      "what adding it costs. Only ids from that catalogue exist, and an entry marked UNAVAILABLE cannot be granted. " +
      "A tool is baked into the image, so it is NOT usable until the operator approves it, the image is rebuilt and " +
      "the sandbox is restarted. Do not try to install it yourself in the meantime - it would not persist, and for " +
      "a package manager it would not even be the same thing.",
    inputSchema: {
      type: "object",
      properties: {
        tools: {
          type: "array",
          items: { type: "string" },
          description:
            "Tool ids from the catalogue, for example ['go'], or ['python', 'jq']. Request several at once if you " +
            "know you need them together, rather than one at a time.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you need them for.",
        },
      },
      required: ["tools", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_request_packages",
    description:
      "Ask the operator to add Debian packages to this project's image. Name them exactly as apt does: " +
      "['graphviz'], ['libpq-dev', 'ffmpeg']. Call deepsand_sandbox_info first - it lists the packages the image " +
      "already has. They are installed when the image is rebuilt, as root, so they are NOT usable until then. " +
      "You cannot install them yourself: this sandbox has no root and a read-only filesystem, so every " +
      "`apt-get install` you run here fails with a permission error.",
    inputSchema: {
      type: "object",
      properties: {
        packages: {
          type: "array",
          items: { type: "string" },
          description:
            "Debian binary package names, lower case (for example ['graphviz'], or ['ffmpeg', 'imagemagick']). " +
            "Ask for everything you need in one request rather than one at a time.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining what you need them for.",
        },
      },
      required: ["packages", "purpose"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_tasks_list",
    description:
      "Read the operator's task queue for this project. Without task_id this returns a COMPACT manifest " +
      "(id, short title, status, owner and flags) so the queue does not flood your context; pass task_id " +
      "to read one task's complete text, question, answer and result. Status is pending, submitted " +
      "(claimed/in progress), waiting (question for the operator) or done; a task can also be skipped " +
      "with a reason. Each task has a completion policy: silent allows deepsand_task_complete, while " +
      "image-approval refuses it and requires deepsand_show_image with task_review. Use " +
      "deepsand_task_claim before working on a task. Leave tasks with auto-send off alone unless the " +
      "operator asked for them.",
    inputSchema: {
      type: "object",
      properties: {
        task_id: {
          type: "string",
          description: "Optional. Show one task in full, including its complete text and question/answer.",
        },
        include_done: {
          type: "boolean",
          description: "Optional, default false. Include completed/skipped tasks in the compact listing.",
        },
      },
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_task_claim",
    description:
      "Claim one task before working on it and return its full text. Claiming reserves the task for " +
      "an agent name so parallel subagents do not duplicate work; the same owner may claim again, " +
      "a different owner gets a conflict naming the current owner. A waiting task cannot be claimed. " +
      "A subagent should call this itself with its own agent name (or the parent can claim with the " +
      "child's name before spawning), so the full task text stays in the worker's context rather than " +
      "the parent's.",
    inputSchema: {
      type: "object",
      properties: {
        task_id: {
          type: "string",
          description: "The id of the task to claim, for example task_...",
        },
        agent: {
          type: "string",
          description: "Optional owner label. Use 'lead' for the main agent or the subagent's name, e.g. agent-1.",
        },
      },
      required: ["task_id"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_task_add",
    description:
      "Add a task to the operator's task list for this project. Use this when you discover follow-up work " +
      "that is outside the current task; it becomes a pending task the operator can see, edit, or queue. " +
      "Tasks you add do not submit themselves automatically: the operator decides whether to turn on " +
      "auto-send or send one manually. Keep the text self-contained because it may be submitted later.",
    inputSchema: {
      type: "object",
      properties: {
        text: {
          type: "string",
          description: "The task to add, written as an instruction the operator would recognise later.",
        },
      },
      required: ["text"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_task_complete",
    description:
      "Mark one of the operator's tasks as done and optionally store a short completion summary. Use " +
      "this when the task is finished so the task list reflects reality; the operator can still reopen " +
      "it later. Refused while the task's completion policy requires image approval (per task or by " +
      "the operator's global default): finish it with deepsand_show_image and task_review: { task_id }. " +
      "Also refused after the operator marks a task not complete in an image review: show the work " +
      "again instead of retrying this tool. Keep the summary concise (a few lines: what changed, tests " +
      "run, blockers), because it is shown in the Tasks tab and may be returned to the parent agent.",
    inputSchema: {
      type: "object",
      properties: {
        task_id: {
          type: "string",
          description: "The id of the task to mark done, for example task_...",
        },
        summary: {
          type: "string",
          description: "Optional short completion summary (bounded by the host; keep it concise).",
        },
      },
      required: ["task_id"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_task_skip",
    description:
      "Skip one task as unnecessary or already handled, with a short reason. Use this instead of " +
      "silently ignoring a task: it is marked done with the skipped flag and the reason is shown to " +
      "the operator, who can reopen it. Do not use this for work you simply have not done yet.",
    inputSchema: {
      type: "object",
      properties: {
        task_id: {
          type: "string",
          description: "The id of the task to skip, for example task_...",
        },
        reason: {
          type: "string",
          description: "Why this task is unnecessary or already handled.",
        },
      },
      required: ["task_id", "reason"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_task_ask",
    description:
      "Attach a question to one of the operator's tasks and park it as waiting for input, WITHOUT holding " +
      "the sandbox and WITHOUT starting a modal popup. The call returns immediately, so you can move on to " +
      "another task while the operator answers in the Tasks tab; call deepsand_tasks_list later to read the " +
      "answer (question and answer are both kept on the task). Use this when a task is missing information " +
      "that does not need a permission decision. Permission requests and HTML/image presentations are still " +
      "blocking questions and still hold the sandbox until the operator answers them.",
    inputSchema: {
      type: "object",
      properties: {
        task_id: {
          type: "string",
          description: "The id of the task the question belongs to.",
        },
        question: {
          type: "string",
          description: "One clear question for the operator; the task's status becomes waiting until answered.",
        },
      },
      required: ["task_id", "question"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_suggest_tasks",
    description:
      "Suggest a set of tasks to the operator in a non-blocking popup. Use this when you see a few " +
      "follow-up tasks worth proposing as a plan; the operator can edit, check or uncheck every entry " +
      "and add the chosen ones to the Tasks tab. Accepted tasks are pending with auto-send off. This " +
      "call returns immediately and does NOT hold the sandbox, unlike a permission or presentation " +
      "request; keep working and the operator can accept or dismiss the popup whenever they like. " +
      "Use deepsand_task_add for a single quick follow-up instead.",
    inputSchema: {
      type: "object",
      properties: {
        title: {
          type: "string",
          description: "Optional short title for the popup; defaults to 'Suggested tasks'.",
        },
        purpose: {
          type: "string",
          description: "One short sentence explaining why these tasks are being proposed.",
        },
        tasks: {
          type: "array",
          minItems: 1,
          maxItems: 20,
          description:
            "The proposed tasks. Each entry needs a self-contained text instruction and may include a " +
            "short note shown under it, for example why it matters or a suggested order.",
          items: {
            type: "object",
            properties: {
              text: { type: "string", description: "The task text the operator would see in the Tasks tab." },
              note: { type: "string", description: "Optional short rationale or hint." },
            },
            required: ["text"],
            additionalProperties: false,
          },
        },
      },
      required: ["purpose", "tasks"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_check_request",
    description:
      "Collect a request or presentation that previously returned 'pending'. For a permission request it returns the " +
      "operator's decision and, if granted, the container path where the resource can now be found. For a " +
      "presentation it returns the chosen action id and any values the operator typed, or says that it was closed " +
      "or blocked. Use the same request_id either call returned.",
    inputSchema: {
      type: "object",
      properties: {
        request_id: { type: "string", description: "The request_id returned by the original call." },
      },
      required: ["request_id"],
      additionalProperties: false,
    },
  },
  {
    name: "deepsand_list_requests",
    description:
      "List the permission requests this sandbox has a record of, with where each one stands. Use this after a request " +
      "call that failed or timed out: while the operator was deciding, the sandbox was held still, and a decision that " +
      "took longer than the call's own budget is collected with deepsand_check_request rather than by asking again.",
    inputSchema: {
      type: "object",
      properties: {},
      additionalProperties: false,
    },
  },
];

/* ------------------------------------------------------------------------- */
/* IPC with the host broker                                                   */
/* ------------------------------------------------------------------------- */

/**
 * Fail loudly and immediately if the broker spool is not usable.
 *
 * Checking the *reply* channel up front matters: without it a broken mount
 * would make every request sit in the queue for the full wait budget and then
 * report "pending", which looks to the model like a slow human rather than a
 * broken sandbox. Better to say so on the first call.
 */
async function ensureSpool() {
  try {
    await fsp.mkdir(REQUESTS_DIR, { recursive: true });
  } catch (err) {
    throw new Error(
      `the sandbox cannot reach the Deepsand permission broker (${REQUESTS_DIR} is not writable: ${err.message}). ` +
        `Report this to the operator; do not try to work around it.`,
    );
  }
  try {
    const stat = await fsp.stat(RESPONSES_DIR);
    if (!stat.isDirectory()) throw new Error("not a directory");
  } catch (err) {
    throw new Error(
      `the sandbox cannot see the Deepsand permission broker's reply channel (${RESPONSES_DIR}: ${err.message}), so ` +
        `no request could ever be answered. Report this to the operator; do not retry.`,
    );
  }
}

/** True while the request file is still sitting in the spool unanswered. */
async function requestStillOpen(id) {
  try {
    await fsp.access(path.join(REQUESTS_DIR, `${id}.json`));
    return true;
  } catch {
    return false;
  }
}

/**
 * Withdraw a request this bridge filed when the turn that asked for it was interrupted.
 *
 * The request mount is writable, and the bridge created this file, so deleting it is the
 * one way to tell the host there is nothing left to decide. The host's scan then drops it
 * from the pending set and thaws the sandbox. A removal that races the operator's answer is
 * harmless: `submitAndWait` reads the response before it acts on cancellation.
 */
async function removeRequestFile(id) {
  try {
    await fsp.rm(path.join(REQUESTS_DIR, `${id}.json`), { force: true });
  } catch (err) {
    log(`could not withdraw request ${id}: ${err.message}`);
  }
}

/**
 * Every request this sandbox has a record of, and where each one stands.
 *
 * The ids come from two places because neither is complete on its own. The answer files in the
 * spool outlive the container -- which is what granting a new directory does, replacing the
 * process that made the request -- while this bridge's own memory is all there is for a request
 * whose answer has not been written yet. A listing built from only one of them would come back
 * empty in exactly one of the two cases it exists for.
 */
async function listKnownRequests() {
  const known = new Map();
  try {
    for (const name of await fsp.readdir(RESPONSES_DIR)) {
      if (!name.endsWith(".json")) continue;
      known.set(name.slice(0, -".json".length), "answered");
    }
  } catch {
    /* no answer has been written yet */
  }
  for (const id of issuedRequestIds) {
    if (known.has(id)) continue;
    known.set(id, (await requestStillOpen(id)) ? "pending" : "unanswered");
  }
  return known;
}

async function writeRequestFile(request) {
  await ensureSpool();
  const finalPath = path.join(REQUESTS_DIR, `${request.id}.json`);
  const tmpPath = path.join(REQUESTS_DIR, `.${request.id}.json.part`);
  await fsp.writeFile(tmpPath, JSON.stringify(request), { encoding: "utf8", mode: 0o600 });
  await fsp.rename(tmpPath, finalPath); // atomic publish; the host watcher sees a complete file
}

async function readResponseFile(id) {
  const p = path.join(RESPONSES_DIR, `${id}.json`);
  try {
    const raw = await fsp.readFile(p, "utf8");
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return null;
    if (parsed.id !== id) return null;
    return parsed;
  } catch {
    return null;
  }
}

async function readState() {
  const out = {};
  for (const [key, file] of [
    ["sandbox", "sandbox.json"],
    ["grants", "grants.json"],
    ["tasks", "tasks.json"],
  ]) {
    try {
      out[key] = JSON.parse(await fsp.readFile(path.join(STATE_DIR, file), "utf8"));
    } catch {
      out[key] = null;
    }
  }
  return out;
}

/* ------------------------------------------------------------------------- */
/* Task queue                                                                 */
/* ------------------------------------------------------------------------- */

const TASK_ACTIONS_DIR = path.join(REQUESTS_DIR, "tasks");
const TASK_RESULTS_DIR = path.join(RESPONSES_DIR, "tasks");

function newTaskActionId() {
  return `taskact_${Date.now().toString(36)}_${crypto.randomBytes(6).toString("hex")}`;
}

/**
 * Publish one task action and wait briefly for the host's result.
 *
 * Actions live in a subdirectory of the writable request mount, and results in a subdirectory
 * of the read-only reply channel. Neither is a permission request: the host validates the
 * shape, applies it to its own task store, and writes the result. A timeout is not an error --
 * the host may be busy (or the app not running), and the task snapshot is the durable truth the
 * model can re-read with deepsand_tasks_list.
 */
async function submitTaskAction(action) {
  const id = newTaskActionId();
  const payload = { v: 1, id, ...action };
  await ensureSpool();
  await fsp.mkdir(TASK_ACTIONS_DIR, { recursive: true });
  const finalPath = path.join(TASK_ACTIONS_DIR, `${id}.json`);
  const tmpPath = path.join(TASK_ACTIONS_DIR, `.${id}.json.part`);
  await fsp.writeFile(tmpPath, JSON.stringify(payload), { encoding: "utf8", mode: 0o600 });
  await fsp.rename(tmpPath, finalPath);
  const deadline = Date.now() + 2500;
  while (Date.now() < deadline) {
    try {
      const raw = await fsp.readFile(path.join(TASK_RESULTS_DIR, `${id}.json`), "utf8");
      const result = JSON.parse(raw);
      if (result && result.id === id) return result;
    } catch {
      /* the host has not written the result yet */
    }
    await new Promise((r) => setTimeout(r, POLL_MS));
  }
  return { id, ok: true, pending: true };
}

const TASK_SUGGESTIONS_DIR = path.join(REQUESTS_DIR, "suggestions");

function newTaskSuggestionId() {
  return `sug_${Date.now().toString(36)}_${crypto.randomBytes(6).toString("hex")}`;
}

/**
 * Publish a proposed task set for the operator's non-blocking popup.
 *
 * It lives in its own subdirectory of the writable request mount, like task actions and the
 * activity report, so the permission scanner never treats it as a decision. The host validates
 * the whole file again as hostile input and only adds tasks the operator explicitly accepts.
 */
async function publishTaskSuggestion({ title, purpose, tasks }) {
  const id = newTaskSuggestionId();
  const payload = {
    v: 1,
    id,
    title,
    purpose,
    tasks,
    created_at_ms: Date.now(),
  };
  await ensureSpool();
  await fsp.mkdir(TASK_SUGGESTIONS_DIR, { recursive: true });
  const finalPath = path.join(TASK_SUGGESTIONS_DIR, `${id}.json`);
  const tmpPath = path.join(TASK_SUGGESTIONS_DIR, `.${id}.json.part`);
  await fsp.writeFile(tmpPath, JSON.stringify(payload), { encoding: "utf8", mode: 0o600 });
  await fsp.rename(tmpPath, finalPath);
  return id;
}

const TASK_MANIFEST_LIMIT = 60;
const TASK_MANIFEST_SUMMARY_CHARS = 120;

function flattenTaskText(value, limit) {
  const text = String(value ?? "").replace(/\s+/g, " ").trim();
  return text.length > limit ? `${text.slice(0, limit - 1)}…` : text;
}

function taskDetailText(task, defaultPolicy = "silent") {
  const policy = task.completion_policy || defaultPolicy;
  const policyText =
    policy === "image-approval"
      ? "image-approval (silent completion refused; finish with deepsand_show_image and task_review)"
      : "silent (deepsand_task_complete allowed)";
  const lines = [
    `Task ${task.id}`,
    `status    : ${task.status ?? "pending"}`,
    `auto-send : ${task.auto_submit ? "on" : "off"}`,
    `completion: ${policyText}`,
  ];
  if (task.claimed_by) lines.push(`claimed by: ${task.claimed_by}`);
  if (task.skipped) lines.push("skipped   : yes");
  lines.push("", String(task.text ?? ""));
  const attachments = Array.isArray(task.attachments)
    ? task.attachments.filter((item) => item && typeof item.sandbox_path === "string" && item.sandbox_path.trim())
    : [];
  if (attachments.length > 0) {
    lines.push("", "attachments:");
    for (const item of attachments) {
      lines.push(`  - ${item.sandbox_path}${item.is_dir ? " (folder)" : ""}`);
    }
  }
  if (task.question) lines.push("", `question  : ${task.question}`);
  if (task.answer) lines.push("", `operator answer: ${task.answer}`);
  if (task.result) lines.push("", `result    : ${task.result}`);
  return lines.join("\n");
}

async function taskListText(args) {
  const state = await readState();
  const tasks = Array.isArray(state.tasks?.tasks) ? state.tasks.tasks : [];
  const defaultPolicy = state.tasks?.default_completion_policy || "silent";
  if (tasks.length === 0) return "The operator's task list is empty.";
  const wanted = String(args?.task_id ?? "").trim();
  if (wanted) {
    const task = tasks.find((entry) => entry.id === wanted);
    if (!task) {
      return `No task with id ${wanted}. Call deepsand_tasks_list for the task ids.`;
    }
    return taskDetailText(task, defaultPolicy);
  }
  const includeDone = args?.include_done === true;
  const visible = tasks.filter((task) => includeDone || task.status !== "done");
  if (visible.length === 0) {
    return "No active tasks. Pass include_done: true to include completed tasks.";
  }
  const shown = visible.slice(0, TASK_MANIFEST_LIMIT);
  const lines = [`Task queue (${visible.length}${includeDone ? "" : " active"}):`];
  for (const task of shown) {
    const flags = [task.status || "pending"];
    if (task.auto_submit) flags.push("auto-send");
    const policy = task.completion_policy || defaultPolicy;
    if (policy === "image-approval") flags.push("image-approval");
    if (task.claimed_by) flags.push(`claimed:${task.claimed_by}`);
    if (task.skipped) flags.push("skipped");
    if (task.question) flags.push("has-question");
    if (task.answer) flags.push("answered");
    if (Array.isArray(task.attachments) && task.attachments.length > 0) {
      flags.push(`attachments:${task.attachments.length}`);
    }
    const summary = flattenTaskText(task.text, TASK_MANIFEST_SUMMARY_CHARS);
    lines.push(`- [${flags.join(", ")}] ${task.id}: ${summary}`);
    if (task.status === "waiting" && task.question) {
      lines.push(`    question: ${flattenTaskText(task.question, 160)}`);
    }
    if ((task.skipped || task.status === "done") && task.result) {
      lines.push(`    result: ${flattenTaskText(task.result, 160)}`);
    }
  }
  if (visible.length > shown.length) {
    lines.push(
      `... ${visible.length - shown.length} more not shown; call deepsand_tasks_list with task_id for one task.`,
    );
  }
  lines.push(
    "",
    "This is a compact manifest. Call deepsand_tasks_list(task_id) or deepsand_task_claim(task_id, agent) for one task in full.",
    "Work only on tasks marked auto-send or explicitly queued by the operator; auto-send off tasks are notes.",
    "deepsand_task_complete(task_id, summary) marks one done where its completion policy allows silent completion; deepsand_task_skip(task_id, reason) skips an unnecessary/already-handled task.",
    "A task flagged image-approval (per task or by the global default) refuses deepsand_task_complete; finish it with deepsand_show_image and task_review: { task_id }.",
    "When showing an image that finishes a task, pass task_review: { task_id } to deepsand_show_image; Deepsand renders the fixed completion buttons and updates the task list itself.",
    "After the operator marks a task not complete in an image review, the host refuses deepsand_task_complete for it until the operator approves a later review.",
    "deepsand_task_ask(task_id, question) parks a question without holding the sandbox, so you can continue another task.",
    "Tasks may list attached files as sandbox paths in their full detail; read those files directly.",
    "deepsand_suggest_tasks proposes a set of tasks in a non-blocking popup; accepted tasks are pending with auto-send off.",
  );
  return lines.join("\n");
}

/**
 * The operator's standing instructions for this project, or an empty string.
 *
 * Two copies of this text reach the model on purpose. The other is in the instructions file
 * Deepsand generates and installs, and DeepCode reads that file *only* when the project has neither
 * `AGENTS.md` nor `.deepcode/AGENTS.md` of its own -- most real repositories ship one, so the file
 * is silently ignored in exactly the projects where instructions matter most. This copy has no such
 * dependency: a tool description is in the model's context for every request, unconditionally.
 */
async function operatorInstructions() {
  const state = await readState();
  return String(state.sandbox?.user_prompt ?? "").trim();
}

/**
 * The tool list as the model receives it.
 *
 * Built rather than returned as the constant so the operator's instructions can ride the one
 * channel no file in the project can shadow (see `operatorInstructions`).
 */
/** The two tools whose presence is a per-project operator decision, not a constant. */
const PERMISSION_SCOPED_TOOLS = new Set(["deepsand_present_html", "deepsand_show_image"]);

async function toolList() {
  const state = await readState();
  const enabled = new Set();
  if (state.sandbox?.present_html_enabled === true) enabled.add("deepsand_present_html");
  if (state.sandbox?.show_image_enabled === true) enabled.add("deepsand_show_image");
  const visible = TOOLS.filter(
    (tool) => !PERMISSION_SCOPED_TOOLS.has(tool.name) || enabled.has(tool.name),
  );

  const instructions = await operatorInstructions();
  if (!instructions) return visible;
  return visible.map((tool) =>
    tool.name === "deepsand_sandbox_info"
      ? {
          ...tool,
          description:
            `${tool.description}\n\n` +
            "The operator has set standing instructions for this project. They apply to " +
            `everything you do here:\n\n${instructions}`,
        }
      : tool,
  );
}

function newRequestId() {
  return `req_${Date.now().toString(36)}_${crypto.randomBytes(6).toString("hex")}`;
}

/**
 * Ids this bridge process has issued. Used by deepsand_check_request so a
 * genuinely outstanding request is never mistaken for a bogus id, even if the
 * host has not refreshed its state snapshot yet.
 */
const issuedRequestIds = new Set();

/**
 * What each of those ids asked for, so a listing can name it. An id on its own is
 * useless to a model that never saw the call it belongs to -- which is exactly the case
 * this exists for: a request whose tool call timed out while the operator was deciding,
 * because the sandbox was held frozen past the call's own budget.
 */
const issuedRequests = new Map();

/** One line naming what a request asked for, for a listing a model can act on. */
function summariseRequest(kind, args) {
  const a = args ?? {};
  switch (kind) {
    case "directory_access":
      return `${a.host_path ?? "a directory"}${a.access === "write" ? " (read-write)" : " (read-only)"}`;
    case "locate_resource":
      return a.description || a.kind || "a resource";
    case "network_access":
      return Array.isArray(a.patterns) ? a.patterns.join(", ") : "a host";
    case "secret":
      return a.name || "a secret";
    case "tool_install":
      return Array.isArray(a.tools) ? a.tools.join(", ") : "a tool";
    case "package_install":
      return Array.isArray(a.packages) ? a.packages.join(", ") : "a package";
    case "present_html":
      return a.title || "an HTML preview";
    case "show_image": {
      if (Array.isArray(a.images) && a.images.length > 0) {
        const first = a.images[0] ?? {};
        const label =
          typeof first === "string" ? first.trim() : String(first.caption || first.alt || first.path || "").trim();
        return `${a.images.length} images${label ? `: ${label}` : ""}`;
      }
      return a.alt || a.caption || a.path || "an image";
    }
    default:
      return kind;
  }
}

/**
 * Submit a request and wait for a human answer.
 *
 * With `WAIT_MS=0` (the image default) the wait has no deadline: the DeepCode patch keeps
 * the prompt tool's MCP call alive, so the answer arrives in the same tool call. A positive
 * `WAIT_MS` is a fallback budget that returns PENDING instead. In both cases a cancelled
 * turn stops the wait, withdraws the request and returns `cancelled`.
 *
 * Returns { status: "answered", response }, { status: "pending", id },
 * { status: "cancelled" }, or { status: "refused", message } when asking is off.
 *
 * The file is not authenticated and cannot be: `pid` is a hint for the operator's benefit,
 * not a credential, and the host treats the whole file as hostile input. The control is
 * that a human reads the request before anything is granted.
 */
async function submitAndWait(kind, args, requestState) {
  // The operator can turn asking off entirely. The snapshot is re-read for every request
  // rather than cached, because the setting can change while this process is alive and
  // the point of checking here is that the model learns immediately: without this, every
  // request would sit out its whole budget waiting for a decision that is not coming.
  //
  // The host refuses the same requests on the way in, which is the control. This is the
  // courtesy -- and note that it is only a courtesy, because anything in this sandbox can
  // write a request file directly.
  const state = await readState();
  if (state.sandbox && state.sandbox.requests_enabled === false) {
    return {
      status: "refused",
      message:
        state.sandbox.requests_disabled_message ||
        "The operator has turned off permission requests for this project.",
    };
  }

  const id = newRequestId();
  issuedRequestIds.add(id);
  issuedRequests.set(id, summariseRequest(kind, args));
  const request = {
    v: 1,
    id,
    kind,
    project: PROJECT_ID,
    workspace: WORKSPACE,
    args,
    created_at: new Date().toISOString(),
    pid: process.pid,
  };
  await writeRequestFile(request);

  const deadline = WAIT_MS > 0 ? Date.now() + WAIT_MS : null;
  while (!requestState?.cancelled) {
    const response = await readResponseFile(id);
    if (response) return { status: "answered", response };
    if (deadline !== null && Date.now() >= deadline) break;
    await new Promise((r) => setTimeout(r, POLL_MS));
  }
  // One last read: the sandbox is frozen while the operator looks at the panel, and
  // `Date.now()` still moves while the process does not. A decision that takes longer than
  // a fallback budget may already be on disk when the wait ends, and an answer that races a
  // cancel is still an answer. Read before acting on either.
  const late = await readResponseFile(id);
  if (late) return { status: "answered", response: late };
  if (requestState?.cancelled) {
    await removeRequestFile(id);
    return { status: "cancelled" };
  }
  return { status: "pending", id };
}

/* ------------------------------------------------------------------------- */
/* Rendering                                                                  */
/* ------------------------------------------------------------------------- */

function textResult(text, isError = false) {
  return { content: [{ type: "text", text }], isError };
}

function describeGrant(g) {
  const mode = g.access === "write" ? "read-write" : "read-only";
  return `  - ${g.host_path ?? "(unknown host path)"}\n      mounted at ${g.container_path} (${mode})`;
}

async function sandboxInfoText() {
  const state = await readState();
  const lines = [
    "# Deepsand sandbox",
    "",
    `workspace   : ${WORKSPACE}   <- the only pre-existing mount`,
    `container   : ${os.hostname()} (Linux, uid ${typeof process.getuid === "function" ? process.getuid() : "n/a"})`,
  ];

  if (state.sandbox) {
    const s = state.sandbox;
    const tools = s.tools ?? [];
    lines.push(
      `tools       : ${tools.length > 0 ? tools.join(", ") : "none (the image was built without any)"}`,
    );
    // A count rather than the catalogue itself: this answer is about what the sandbox *is*,
    // and enumerating every description here would bury the network and grant lines below.
    // The list tool is the place the model goes to choose something it does not have.
    const catalogue = Array.isArray(s.tool_catalogue) ? s.tool_catalogue : [];
    if (catalogue.length > 0) {
      lines.push(
        `catalogue   : ${catalogue.length} tools; call deepsand_list_tools for descriptions, installed status and cost`,
      );
    }
    // Always shown, even when empty: this is the answer to "did the package I asked for
    // arrive", and an absent line would be indistinguishable from a list nobody filled in.
    const packages = s.packages ?? [];
    lines.push(
      `packages    : ${packages.length > 0 ? packages.join(", ") : "none (no extra Debian packages)"}   <- installed at the project's request, by the image build`,
    );
    lines.push(
      `display     : HTML previews ${s.present_html_enabled === true ? "ON" : "off"}, ` +
        `images ${s.show_image_enabled === true ? "ON" : "off"}   <- per-project operator capabilities`,
    );
    // Said here as well as at submit time, because this is what the model reads first:
    // learning it before composing a request is better than learning it afterwards.
    if (s.requests_enabled === false) {
      lines.push(`requests    : OFF. The operator has turned off permission requests for this`);
      lines.push(`              project, so none will reach them. Do not ask; continue with what`);
      lines.push(`              you have, and say what you could not do.`);
    }
    lines.push(`network     : ${s.network_mode ?? "unknown"}`);
    // `restricted` is the old name for the same mode; the host writes `allowlisted` now
    // but an older snapshot may still say the former, and getting this branch wrong
    // tells the model it has unrestricted egress when it does not.
    if (s.network_mode === "allowlisted" || s.network_mode === "restricted") {
      lines.push(`              the model API and the hosts below are reachable over IP; everything else is`);
      lines.push(`              refused, including the local network. The filter is an address filter:`);
      lines.push(`              it governs IPv4 and IPv6 destinations, and nothing more.`);
      const hosts = s.egress_allowlist ?? [];
      lines.push(`              allowlisted hosts: ${hosts.length ? hosts.join(", ") : "(none yet)"}`);
    } else if (s.network_mode === "internet") {
      lines.push(`              the public internet is reachable over IP; the host machine, the local`);
      lines.push(`              network and cloud metadata addresses are refused by an address filter.`);
    } else if (s.network_mode === "none") {
      lines.push(`              only the model API is reachable. Package installs, git clones and web`);
      lines.push(`              requests will fail, as will anything an enabled tool would reach.`);
    } else {
      lines.push(`              unrestricted egress, including the host machine.`);
    }
    if (Array.isArray(s.notes) && s.notes.length) {
      for (const n of s.notes) lines.push(`note        : ${n}`);
    }
  }

  lines.push("", "Shared host resources:");
  const grants = Array.isArray(state.grants?.grants) ? state.grants.grants : [];
  if (grants.length === 0) {
    lines.push("  (none - the operator has not shared anything beyond the workspace)");
  } else {
    for (const g of grants) lines.push(describeGrant(g));
  }

  // After the facts, before the closing advice: the model asked what this sandbox is, and the
  // operator's own words are the part of that answer a person wrote. The same text rides the tool
  // description (see `operatorInstructions`), so a model that never calls this still has it.
  const instructions = String(state.sandbox?.user_prompt ?? "").trim();
  if (instructions) {
    lines.push(
      "",
      "## Standing instructions from the operator",
      "",
      instructions,
      "",
      "These come from Deepsand's settings rather than from a file in the project, and they say what",
      "the operator wants. They do not widen what this sandbox can reach: if one of them assumes",
      "access you do not have, ask for it rather than working around it.",
    );
  }

  lines.push(
    "",
    "Anything not listed above does not exist as far as this sandbox is concerned. Filesystem isolation is",
    "enforced by the container runtime, not by policy, so there is no alternative path to those paths - do not",
    "go looking for one.",
    "",
    "Need something more? These tools each cover one kind of need:",
    "",
    "  deepsand_list_tools               - the catalogue: ids, descriptions, installed status and cost",
    "  deepsand_request_directory_access  - you can name the host path",
    "  deepsand_request_resource          - you know what you need but not where it lives",
    "  deepsand_request_network_access    - a destination the network policy is blocking",
    "  deepsand_request_tool              - a tool from the catalogue that is not installed",
    "  deepsand_request_packages          - a Debian package this image does not have",
    "  deepsand_request_secret            - a key, token or password this project needs",
    "",
    "The operator's task queue is yours to read and use:",
    "",
    "  deepsand_tasks_list                - compact task manifest; pass task_id for one task in full",
    "  deepsand_task_claim                - claim a task and read its full text before working on it",
    "  deepsand_task_add                  - add a follow-up task for the operator",
    "  deepsand_task_complete             - mark a task done with a short summary",
    "  deepsand_task_skip                 - skip an unnecessary or already-handled task with a reason",
    "  deepsand_task_ask                  - park a question on a task without holding the sandbox",
    "  deepsand_suggest_tasks             - propose a set of tasks in a non-blocking popup",
    "",
    "Approved directory access is applied by recreating this container, which restarts your session.",
    "Approved network access takes effect at once. An approved tool or package is installed into the",
    "image, which has to be rebuilt first, so it will not be usable until then. `apt-get install`",
    "cannot run here at all: no root, and a read-only root filesystem.",
  );
  return lines.join("\n");
}

/** Category ids and labels both work, with spaces or hyphens or underscores. */
function normaliseCategory(value) {
  return String(value ?? "")
    .trim()
    .toLowerCase()
    .replace(/[\s-]+/g, "_");
}

function toolStatus(tool, installed) {
  if (tool.unavailable) return `UNAVAILABLE HERE - ${tool.unavailable}`;
  if (installed.has(tool.id)) return "INSTALLED";
  return "AVAILABLE (not installed)";
}

/**
 * The catalogue and the installed set, read from the same snapshot.
 *
 * `catalogue.length === 0` means the host sent none (an older build, or a sandbox started
 * before the field existed). Callers must treat that as "cannot check", not as "no tools".
 */
async function readToolState() {
  const state = await readState();
  const catalogue = Array.isArray(state.sandbox?.tool_catalogue) ? state.sandbox.tool_catalogue : [];
  const installed = new Set(
    (Array.isArray(state.sandbox?.tools) ? state.sandbox.tools : []).map((id) => String(id)),
  );
  return { catalogue, installed };
}

/**
 * The catalogue, as the model needs it to choose.
 *
 * The host writes `tool_catalogue` from its compiled-in table, which is the same list the
 * operator's Tools panel shows. Nothing here trusts the sandbox to describe itself: this
 * function only formats what the read-only snapshot already said. `installed` is taken
 * from `sandbox.tools`, which the host refreshes from the image's own label, so the status
 * is what the running image has rather than what the project asked for.
 *
 * A catalogue-less snapshot is a real possibility (an older host, or a sandbox started
 * before this field existed). Saying so is better than printing an empty list that looks
 * like "Deepsand has no tools": the request tool still works by id.
 */
async function toolCatalogueText(args) {
  const { catalogue, installed } = await readToolState();
  if (catalogue.length === 0) {
    return [
      "# Tool catalogue",
      "",
      "This sandbox's host did not provide a tool catalogue in its snapshot, so the descriptions and",
      "availability of individual tools are unavailable here. `deepsand_sandbox_info` still lists the",
      "tools this image carries, and `deepsand_request_tool` still asks the operator for an id you",
      "already know -- but do not guess at ids, and do not assume one is installable.",
    ].join("\n");
  }

  const category = normaliseCategory(args?.category);
  const installedOnly = args?.installed_only === true;
  const includeUnavailable = args?.include_unavailable !== false;

  const entries = catalogue.filter((tool) => {
    if (category) {
      const id = normaliseCategory(tool.category);
      const label = normaliseCategory(tool.categoryLabel);
      if (category !== id && category !== label) return false;
    }
    if (installedOnly && !installed.has(tool.id)) return false;
    if (!includeUnavailable && tool.unavailable) return false;
    return true;
  });

  const lines = [
    "# Tool catalogue",
    "",
    `These are the tools this project's image could be built with -- ${entries.length} of ${catalogue.length} shown.`,
    "They are not necessarily installed: `deepsand_sandbox_info` says what the running image has.",
  ];
  if (category) lines.push(`Category filter: ${args.category}`);
  if (installedOnly) lines.push("Showing only tools this image already carries.");

  if (entries.length === 0) {
    const categories = [...new Set(catalogue.map((tool) => tool.categoryLabel || tool.category))];
    lines.push(
      "",
      "Nothing matches that filter. Categories in the catalogue: " + categories.join(", ") + ".",
      "Call deepsand_list_tools with no arguments for the whole list.",
    );
    return lines.join("\n");
  }

  // Group in catalogue order, which the host derived from the Tools panel's own display
  // order. A Map keeps the first-seen order, so no second ordering rule is needed here.
  const groups = new Map();
  for (const tool of entries) {
    const key = tool.categoryLabel || tool.category || "Other";
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(tool);
  }

  for (const [label, tools] of groups) {
    lines.push("", `## ${label}`);
    for (const tool of tools) {
      const name = tool.label && tool.label !== tool.id ? `\`${tool.id}\` (${tool.label})` : `\`${tool.id}\``;
      lines.push("", `- ${name} -- ${toolStatus(tool, installed)}`);
      if (tool.description) lines.push(`  ${tool.description}`);
      if (tool.cost) lines.push(`  Cost: ${tool.cost}`);
      if (Array.isArray(tool.hosts) && tool.hosts.length > 0) {
        lines.push(`  Opens these hosts in the network filter while enabled: ${tool.hosts.join(", ")}`);
      }
    }
  }

  lines.push(
    "",
    "## Asking for one",
    "",
    "Use `deepsand_request_tool` with `tools: [\"<id>\"]` and a one-sentence `purpose`. Ask for every",
    "tool you know you need in one request rather than one at a time. Only entries whose status is",
    "AVAILABLE (not installed) can be granted. An entry marked UNAVAILABLE HERE cannot be installed",
    "on this image at all -- do not request it, and do not try to install it yourself.",
    "",
    "An approved tool is added to the project's image. It is NOT usable until the image has been",
    "rebuilt and the sandbox restarted, which the operator does from the Tools tab. The reply says",
    "so; report that it is approved and pending a rebuild rather than retrying the command.",
  );
  return lines.join("\n");
}

function renderDecision(kind, response) {
  const decision = response.decision;
  const message = response.message ? `\n\nOperator note: ${response.message}` : "";

  // "Not now" before "deny", because it is the softer of the two answers and must never
  // inherit the finality of the other. The operator declined this time; they did not say
  // never, and a model that reads "do not ask again" here stops asking about something the
  // operator was only unsure about.
  if (decision === "defer") {
    return textResult(
      `NOT NOW. The operator declined this request, but not for good: they did not rule it out. ` +
        `Do not retry it now and do not look for another way to reach the resource - continue with ` +
        `what you have. If it still matters later, you may ask again then, once, with a concrete ` +
        `reason rather than a repetition of this request.${message}`,
    );
  }

  if (decision === "deny") {
    // An instruction, not a claim about the environment. The old wording said the resource
    // "is not reachable from inside this sandbox and no workaround exists", which round 3 of
    // the escape assessment falsified on Docker Desktop: a `grpcfuse` share resolves
    // backslash path components, so a guessed host path can still be stat()ed for its size
    // and mtime even though it cannot be opened. Telling the model something untrue about
    // its own sandbox is how it learns to distrust the true statements too, so this now
    // says what the operator decided rather than asserting a property of the sandbox.
    return textResult(
      `DENIED. The operator refused this request. Do not retry it and do not look for another way to reach the ` +
        `resource: asking is the supported way to reach it, and the answer is no. Continue with what you ` +
        `have, or ask the operator how they would like to proceed.${message}`,
    );
  }

  if (decision === "allow") {
    const grant = response.grant ?? {};
    const parts = [`APPROVED.`, ""];

    // Tools and packages live in the *image*, not in this container. The directory-grant text
    // below says the sandbox is recreated automatically, which is true for a new mount and not
    // true here -- so a model told that would wait for a restart that only happens when the
    // operator rebuilds. Say what actually has to happen, and how to check.
    if (kind === "tool" || kind === "package") {
      parts.push(
        "It is now part of this project. It is installed when the image is rebuilt, and the sandbox has to be",
        "restarted afterwards -- neither of which is instant, and neither of which happens because of this",
        "answer alone. Until then it is genuinely not there.",
        "",
        "Do not retry the command that needed it, and do not try to install it yourself: `apt-get install`",
        "cannot write here, and anything installed by hand would be gone when the container is recreated.",
        "`deepsand_sandbox_info` reports the tools and packages the running image actually has -- check it",
        "before concluding anything.",
      );
      return textResult(parts.join("\n") + message);
    }

    if (grant.container_path) {
      parts.push(`The resource is now available at: ${grant.container_path}`);
      if (grant.access === "write") parts.push(`Access level: read-write`);
      else parts.push(`Access level: read-only (you cannot modify it)`);
      if (grant.host_path) parts.push(`Host path (for display in replies only): ${grant.host_path}`);
    } else {
      parts.push(`The operator marked this request as resolved.`);
    }
    if (response.restart_required) {
      parts.push(
        "",
        "IMPORTANT: applying this change requires the sandbox container to be recreated, which restarts your",
        "session. Deepsand does this automatically and resumes this conversation. If the path above is not yet",
        "visible, call deepsand_sandbox_info again after the restart.",
      );
    } else {
      parts.push("", "This resource was already available; no restart was needed.");
    }
    return textResult(parts.join("\n") + message);
  }

  return textResult(`Unrecognised decision '${decision}' for a ${kind} request.`, true);
}

/**
 * Render the operator's answer to a presentation.
 *
 * A plain `deny` is what the host writes when the capability was already off, or when the
 * request was refused before it reached the window; `renderDecision` carries that reason.
 * The structured answer is the normal path and is what the model acts on.
 */
function renderPresentation(response) {
  const answer = response?.presentation;
  if (!answer) {
    if (response?.decision === "deny" || response?.decision === "defer") {
      return renderDecision("presentation", response);
    }
    return textResult(
      "The presentation ended without an answer. Continue without it and say what you could not show.",
      true,
    );
  }

  if (answer.status === "submitted") {
    const lines = ["SUBMITTED. The operator answered the presentation."];
    const review = answer.taskReview ?? null;
    if (!review) lines.push(`action_id: ${answer.actionId ?? "submit"}`);
    if (review) {
      lines.push(
        `task_id: ${review.taskId}`,
        `Task decision: ${review.outcome === "complete" ? "COMPLETE" : "NOT COMPLETE"}`,
        review.outcome === "complete"
          ? "Deepsand marked the task complete from the operator's click; the task list is updated."
          : "The operator marked the task not complete; Deepsand kept it open and will refuse an agent completion until the operator approves a later review.",
      );
    }
    if (Number.isInteger(answer.imageIndex)) {
      lines.push(
        `image: ${answer.imageIndex + 1}${Number.isInteger(answer.imageCount) ? ` of ${answer.imageCount}` : ""}`,
      );
    }
    const values = Object.entries(answer.values ?? {});
    if (values.length > 0) {
      lines.push("", "Values:");
      for (const [key, value] of values) lines.push(`  ${key}: ${String(value).trim()}`);
    }
    return textResult(lines.join("\n"));
  }

  if (answer.status === "blocked") {
    return textResult(
      "BLOCKED. The operator closed this and turned this display capability off for this project. " +
        "Do not try to show anything this way again in this project, and do not look for another " +
        "route to it. Continue in the terminal, and say plainly what you could not show.",
    );
  }

  if (answer.status === "closed") {
    return textResult(
      "CLOSED. The operator dismissed the presentation without choosing. Do not reopen the same " +
        "one; continue with what you have, and ask another way only if it still matters.",
    );
  }

  return textResult(
    `The presentation was not shown (${answer.status}). Continue without it and do not retry the same one.`,
    true,
  );
}

/**
 * Accept either a single string or an array of them, trimmed and without blanks.
 *
 * A model that sends one value instead of a list should still produce a usable
 * request rather than an empty one that looks like the operator's fault.
 */
function normaliseStrings(value) {
  const list = Array.isArray(value) ? value : [value];
  return list.map((item) => String(item ?? "").trim()).filter(Boolean);
}

/**
 * The two outcomes that are not an answer, rendered: a refusal because the operator has
 * turned asking off, and a request that is still waiting on one.
 *
 * Returns a tool result for either, or `null` when there is a real decision to render, so
 * each handler reads as "check this, then render the answer".
 *
 * A refusal is *not* marked as an error, for the same reason a denial is not: the tool
 * worked, the answer is just no. Marking it as an error would invite a retry, and the
 * whole point is that the operator has asked for no more questions.
 */
function earlyOutcome(outcome, kind, verb) {
  if (outcome.status === "refused") {
    return textResult(outcome.message);
  }
  if (outcome.status === "cancelled") {
    return textResult(
      "CANCELLED. The turn ended before the operator answered, so this request was withdrawn. " +
        "No decision was taken. Ask again only if it is still needed.",
    );
  }
  if (outcome.status === "pending") {
    return renderPending(kind, outcome.id, verb);
  }
  return null;
}

function renderPending(kind, id, verb) {
  return textResult(
    [
      `PENDING. The operator has not answered this ${kind} request yet (it has been surfaced in the Deepsand window).`,
      "",
      `request_id: ${id}`,
      "",
      `Call deepsand_check_request with that request_id to collect ${verb}. Do not submit a duplicate request for the`,
      `same resource - ask the operator to look at the Deepsand window instead.`,
    ].join("\n"),
  );
}

/**
 * The controls both display tools accept, in one place.
 *
 * HTML previews and images render the same native controls outside their content. Keeping the
 * extraction shared is what stops one tool growing `questions` while the other quietly ignores
 * it: an HTML preview with a question form is the same feature as an image with one, not a
 * second implementation.
 */
function presentationControls(args) {
  const actions = Array.isArray(args?.actions) ? args.actions : [];
  const questions = Array.isArray(args?.questions) ? args.questions : [];
  return questions.length > 0 ? { actions, questions } : { actions };
}

/* ------------------------------------------------------------------------- */
/* Tool dispatch                                                              */
/* ------------------------------------------------------------------------- */

async function callTool(name, args, requestState) {
  switch (name) {
    case "deepsand_sandbox_info":
      return textResult(await sandboxInfoText());

    case "deepsand_list_tools":
      return textResult(await toolCatalogueText(args));

    case "deepsand_present_html": {
      const state = await readState();
      if (state.sandbox?.present_html_enabled !== true) {
        return textResult(
          "HTML previews are off for this project. Do not retry, and do not build a preview in the terminal; " +
            "continue with text and say what you could not show.",
          true,
        );
      }
      const html = String(args?.html ?? "").trim();
      const purpose = String(args?.purpose ?? "").trim();
      if (!html) return textResult("html is required.", true);
      if (!purpose) return textResult("purpose is required.", true);
      const controls = presentationControls(args);
      const title = String(args?.title ?? "").trim();
      const payload = { title, html, ...controls, purpose };
      const outcome = await submitAndWait("present_html", payload, requestState);
      const early = earlyOutcome(outcome, "presentation", "the answer");
      if (early) return early;
      return renderPresentation(outcome.response);
    }

    case "deepsand_show_image": {
      const state = await readState();
      if (state.sandbox?.show_image_enabled !== true) {
        return textResult(
          "Image display is off for this project. Do not retry; continue with text and say what you could not show.",
          true,
        );
      }
      const imagePath = String(args?.path ?? "").trim();
      const images = Array.isArray(args?.images) ? args.images : [];
      const purpose = String(args?.purpose ?? "").trim();
      if (imagePath && images.length > 0) {
        return textResult("use either path or images, not both.", true);
      }
      if (!imagePath && images.length === 0) {
        return textResult("path or images is required.", true);
      }
      if (!purpose) return textResult("purpose is required.", true);
      const reviewInput = args?.task_review;
      let taskReview = null;
      if (reviewInput !== undefined && reviewInput !== null) {
        if (typeof reviewInput !== "object" || Array.isArray(reviewInput)) {
          return textResult("task_review must be an object with task_id.", true);
        }
        const extra = Object.keys(reviewInput).filter((key) => key !== "task_id");
        if (extra.length > 0) {
          return textResult(
            "task_review only accepts task_id; Deepsand controls its labels, colours and outcome.",
            true,
          );
        }
        const taskId = String(reviewInput.task_id ?? "").trim();
        if (!taskId) return textResult("task_review.task_id is required.", true);
        taskReview = { task_id: taskId };
      }
      const actionsInput = Array.isArray(args?.actions) ? args.actions : [];
      if (
        taskReview &&
        actionsInput.some((action) => (action?.kind ?? "button") === "button")
      ) {
        return textResult(
          "task_review owns the decision buttons; use `questions` for feedback instead of button actions.",
          true,
        );
      }
      const controls = presentationControls(args);
      const title = String(args?.title ?? "").trim();
      const alt = String(args?.alt ?? "").trim();
      const caption = String(args?.caption ?? "").trim();
      const payload = {
        title,
        alt,
        caption,
        ...controls,
        ...(taskReview ? { task_review: taskReview } : {}),
        purpose,
      };
      if (images.length > 0) payload.images = images;
      else payload.path = imagePath;
      const outcome = await submitAndWait("show_image", payload, requestState);
      const early = earlyOutcome(outcome, "image", "the answer");
      if (early) return early;
      return renderPresentation(outcome.response);
    }

    case "deepsand_request_directory_access": {
      const hostPath = String(args?.host_path ?? "").trim();
      const purpose = String(args?.purpose ?? "").trim();
      if (!hostPath) return textResult("host_path is required.", true);
      if (!purpose) return textResult("purpose is required.", true);
      if (hostPath.startsWith("/workspace") || hostPath.startsWith("/grants") || hostPath.startsWith("/deepsand")) {
        return textResult(
          `'${hostPath}' is a container path, not a host path. Use deepsand_sandbox_info to see what is already ` +
            `mounted, and pass the path as the user would write it on their own machine.`,
          true,
        );
      }
      const access = args?.access === "write" ? "write" : "read";
      const outcome = await submitAndWait(
        "directory_access",
        { host_path: hostPath, access, purpose },
        requestState,
      );
      const early = earlyOutcome(outcome, "directory access", "the decision");
      if (early) return early;
      return renderDecision("directory", outcome.response);
    }

    case "deepsand_request_resource": {
      const description = String(args?.description ?? "").trim();
      const purpose = String(args?.purpose ?? "").trim();
      if (!description) return textResult("description is required.", true);
      if (!purpose) return textResult("purpose is required.", true);
      const kindArg = args?.kind === "file" ? "file" : "directory";
      const access = args?.access === "write" ? "write" : "read";
      const outcome = await submitAndWait(
        "locate_resource",
        { description, kind: kindArg, access, purpose },
        requestState,
      );
      const early = earlyOutcome(outcome, "resource", "the result");
      if (early) return early;
      return renderDecision("resource", outcome.response);
    }

    case "deepsand_request_network_access": {
      const purpose = String(args?.purpose ?? "").trim();
      if (!purpose) return textResult("purpose is required.", true);
      const patterns = normaliseStrings(args?.patterns);
      if (patterns.length === 0) {
        return textResult("patterns must name at least one destination.", true);
      }
      // Refused here as well as on the host: the request never reaches a human, so
      // nobody is put in the position of having to refuse it.
      if (patterns.some((pattern) => pattern === "*")) {
        return textResult(
          "Refusing to ask for '*'. Name the specific hosts you need - a blanket allow is not something to put in " +
            "front of a person to approve.",
          true,
        );
      }
      const command = String(args?.command ?? "").trim();
      const outcome = await submitAndWait(
        "network_access",
        { patterns, command, purpose },
        requestState,
      );
      const early = earlyOutcome(outcome, "network access", "the decision");
      if (early) return early;
      return renderDecision("network", outcome.response);
    }

    case "deepsand_request_secret": {
      const secretName = String(args?.name ?? "").trim();
      const secretValue = args?.value === undefined || args?.value === null ? "" : String(args.value);
      const secretPurpose = String(args?.purpose ?? "").trim();
      if (!secretPurpose) return textResult("purpose is required.", true);
      if (!secretName && !secretValue) {
        return textResult("suggest a name, or a value to store, so the operator has something to approve.", true);
      }
      const outcome = await submitAndWait(
        "secret",
        {
          name: secretName,
          value: secretValue,
          purpose: secretPurpose,
        },
        requestState,
      );
      const early = earlyOutcome(outcome, "secret", "the decision");
      if (early) return early;
      const secretResponse = outcome.response ?? {};
      // A secret is chosen by comparison, so "not now" is the most likely answer of all: the
      // operator wants to find the right key rather than add the one named. Saying that in
      // the same words as a final refusal would stop the model from ever asking for the
      // secret it actually needs.
      if (secretResponse.decision === "defer") {
        return textResult(
          `NOT NOW. The operator did not add that secret, and has not ruled it out${
            secretResponse.message ? `: ${secretResponse.message}` : "."
          } Carry on without it. If it still matters later you may ask again then, once, naming the same or a ` +
            `better secret.`,
        );
      }
      if (secretResponse.decision !== "allow") {
        return textResult(
          `DENIED. The operator did not add that secret${secretResponse.message ? `: ${secretResponse.message}` : "."}`,
        );
      }
      // The answer carries the name and the value the operator settled on, which may not be
      // what was asked for: they can rename it or fill a value in themselves.
      const settled = secretResponse.secret ?? {};
      const finalName = settled.name || secretName;
      const finalValue = settled.value ?? secretValue;
      return textResult(
        `ALLOWED. The project secret ${finalName} is saved, and its value is handed to this sandbox as an ` +
          `environment variable.\n` +
          `Name: ${finalName}\n` +
          `Value: ${finalValue}\n` +
          `A sandbox that is already running keeps the environment it started with, so ask the operator to ` +
          `restart the project before you rely on it, then read it from your environment (for example ` +
          `process.env.${finalName}).`
      );
    }

    case "deepsand_request_tool": {
      const purpose = String(args?.purpose ?? "").trim();
      if (!purpose) return textResult("purpose is required.", true);
      const tools = normaliseStrings(args?.tools);
      if (tools.length === 0) return textResult("tools must name at least one tool id.", true);

      // The same courtesy the network request makes for '*': a dialog the operator cannot
      // grant is not put in front of them. The host checks both again when the answer is
      // approved; this only saves a turn and tells the model which ids are real. It is also
      // skipped when the host sent no catalogue, because "cannot check" is not "none exist".
      const { catalogue } = await readToolState();
      if (catalogue.length > 0) {
        const byId = new Map(catalogue.map((tool) => [tool.id, tool]));
        const unknown = tools.filter((id) => !byId.has(id));
        if (unknown.length > 0) {
          return textResult(
            `Unknown tool id(s): ${unknown.join(", ")}. Call deepsand_list_tools for the ids this ` +
              `catalogue actually has; do not guess.`,
            true,
          );
        }
        const blocked = tools.map((id) => byId.get(id)).filter((tool) => tool.unavailable);
        if (blocked.length > 0) {
          return textResult(
            blocked
              .map((tool) => `'${tool.id}' cannot be installed on this image: ${tool.unavailable}`)
              .join("\n") +
              "\n\nDo not ask the operator for an entry this image can never install. " +
              "Use deepsand_list_tools with include_unavailable: false to see what can be added.",
            true,
          );
        }
      }

      const outcome = await submitAndWait(
        "tool_install",
        { tools, purpose },
        requestState,
      );
      const early = earlyOutcome(outcome, "tool", "the decision");
      if (early) return early;
      return renderDecision("tool", outcome.response);
    }

    case "deepsand_request_packages": {
      const purpose = String(args?.purpose ?? "").trim();
      if (!purpose) return textResult("purpose is required.", true);
      // Lower-cased here as a courtesy to the model, because Debian names are lower case by
      // policy and `apt-get install JQ` is a different request from `jq`. The host decides
      // what is a package name at all; this only makes the common typo work.
      const packages = normaliseStrings(args?.packages).map((name) => name.toLowerCase());
      if (packages.length === 0) {
        return textResult("packages must name at least one Debian package.", true);
      }
      const outcome = await submitAndWait(
        "package_install",
        { packages, purpose },
        requestState,
      );
      const early = earlyOutcome(outcome, "package", "the decision");
      if (early) return early;
      return renderDecision("package", outcome.response);
    }

    case "deepsand_tasks_list":
      return textResult(await taskListText(args));

    case "deepsand_task_claim": {
      const taskId = String(args?.task_id ?? "").trim();
      if (!taskId) return textResult("task_id is required.", true);
      const agent = String(args?.agent ?? "").trim() || "agent";
      const outcome = await submitTaskAction({ action: "claim", task_id: taskId, agent });
      if (outcome.pending) {
        return textResult(
          `The claim action was filed with id ${outcome.id} for ${agent}; call deepsand_tasks_list(task_id: "${taskId}") to confirm it is claimed before working.`,
        );
      }
      if (!outcome.ok) {
        return textResult(`The task could not be claimed: ${outcome.error || "the host refused it"}.`, true);
      }
      const detail = await taskListText({ task_id: taskId });
      return textResult(
        `Task ${outcome.task_id || taskId} is claimed by ${agent}.\n${detail}\n\n` +
          "Work on this task only. When finished, call deepsand_task_complete with a short summary; " +
          "if it is unnecessary, call deepsand_task_skip with a reason; if you need the operator, call deepsand_task_ask.",
      );
    }

    case "deepsand_task_add": {
      const text = String(args?.text ?? "").trim();
      if (!text) return textResult("text is required.", true);
      const outcome = await submitTaskAction({ action: "add", text });
      if (outcome.pending) {
        return textResult(
          `The task action was filed with id ${outcome.id}; call deepsand_tasks_list to confirm it appeared.`,
        );
      }
      if (!outcome.ok) {
        return textResult(`The task could not be added: ${outcome.error || "the host refused it"}.`, true);
      }
      return textResult(
        `Added task ${outcome.task_id}. It is pending for the operator; tasks you add do not auto-send until the operator queues them.`,
      );
    }

    case "deepsand_task_complete": {
      const taskId = String(args?.task_id ?? "").trim();
      const summary = String(args?.summary ?? "").trim();
      if (!taskId) return textResult("task_id is required.", true);
      const outcome = await submitTaskAction({ action: "complete", task_id: taskId, summary });
      if (outcome.pending) {
        return textResult(
          `The completion action was filed with id ${outcome.id}; call deepsand_tasks_list to confirm the task's status.`,
        );
      }
      if (!outcome.ok) {
        return textResult(`The task could not be marked done: ${outcome.error || "the host refused it"}.`, true);
      }
      return textResult(
        `Marked task ${outcome.task_id || taskId} as done.` +
          (summary ? " The summary was stored on the task for the operator." : ""),
      );
    }

    case "deepsand_task_skip": {
      const taskId = String(args?.task_id ?? "").trim();
      const reason = String(args?.reason ?? "").trim();
      if (!taskId) return textResult("task_id is required.", true);
      if (!reason) return textResult("reason is required to skip a task.", true);
      const outcome = await submitTaskAction({ action: "skip", task_id: taskId, reason });
      if (outcome.pending) {
        return textResult(
          `The skip action was filed with id ${outcome.id}; call deepsand_tasks_list to confirm the task's status.`,
        );
      }
      if (!outcome.ok) {
        return textResult(`The task could not be skipped: ${outcome.error || "the host refused it"}.`, true);
      }
      return textResult(
        `Skipped task ${outcome.task_id || taskId} with the reason stored for the operator. Work on another task if one remains.`,
      );
    }

    case "deepsand_task_ask": {
      const taskId = String(args?.task_id ?? "").trim();
      const question = String(args?.question ?? "").trim();
      if (!taskId) return textResult("task_id is required.", true);
      if (!question) return textResult("question is required.", true);
      const outcome = await submitTaskAction({ action: "ask", task_id: taskId, question });
      if (outcome.pending) {
        return textResult(
          `The question was filed with id ${outcome.id}; call deepsand_tasks_list to check the task's status.`,
        );
      }
      if (!outcome.ok) {
        return textResult(`The question could not be attached: ${outcome.error || "the host refused it"}.`, true);
      }
      return textResult(
        `Task ${taskId} is now waiting for the operator's answer. This call returned immediately and did not hold the sandbox: ` +
          "you can continue with another task while waiting. Read the answer later with deepsand_tasks_list; do not repeat the question.",
      );
    }

    case "deepsand_suggest_tasks": {
      const title = String(args?.title ?? "").trim();
      const purpose = String(args?.purpose ?? "").trim();
      if (!purpose) return textResult("purpose is required.", true);
      const rawTasks = Array.isArray(args?.tasks) ? args.tasks : [];
      const tasks = [];
      for (const item of rawTasks) {
        const text = typeof item === "string" ? item.trim() : String(item?.text ?? "").trim();
        if (!text) continue;
        const note = item && typeof item === "object" ? String(item.note ?? "").trim() : "";
        tasks.push(note ? { text, note } : { text });
      }
      if (tasks.length === 0) return textResult("tasks must contain at least one task.", true);
      if (tasks.length > 20) return textResult("at most 20 tasks can be suggested at once.", true);
      const id = await publishTaskSuggestion({ title, purpose, tasks });
      return textResult(
        `SUGGESTED. The operator will see ${tasks.length} proposed task(s) in a non-blocking popup (${id}). ` +
          "This call returned immediately and did not hold the sandbox. Continue with your current work; " +
          "the operator can edit, select and add any of them to the Tasks tab whenever they like.",
      );
    }

    case "deepsand_check_request": {
      const id = String(args?.request_id ?? "").trim();
      if (!id) return textResult("request_id is required.", true);
      const response = await readResponseFile(id);
      if (!response) {
        // A request is outstanding if we issued it and either its request file
        // is still in the spool or the operator simply has not answered yet.
        // Never tell the model its own live request does not exist.
        if (issuedRequestIds.has(id) || (await requestStillOpen(id))) {
          return textResult(
            `Still PENDING. The operator has not answered yet. Ask them to check the Deepsand window, then call ` +
              `deepsand_check_request again with ${id}.`,
            false,
          );
        }
        return textResult(
          `No request with id ${id} exists. It may have been withdrawn, or the id is wrong. ` +
            `Call deepsand_sandbox_info to review the current state, then submit a fresh request if it is still needed.`,
          true,
        );
      }
      // A presentation answer has `presentation` instead of a permission decision: a click,
      // some typed values, or a dismissal. The same collection call serves both so a model
      // that timed out does not have to remember which tool it called.
      if (response.presentation) return renderPresentation(response);
      return renderDecision("request", response);
    }

    case "deepsand_list_requests": {
      const known = await listKnownRequests();
      if (known.size === 0) {
        return textResult("No permission requests are on record for this sandbox.");
      }
      const lines = [...known].map(([id, status]) => {
        const what = issuedRequests.get(id);
        const named = what ? `${id} (${what})` : id;
        if (status === "answered") return `${named}: answered - read it with deepsand_check_request`;
        if (status === "pending") return `${named}: still waiting for the operator to decide`;
        return `${named}: no answer recorded`;
      });
      return textResult(
        [
          "Permission requests on record for this sandbox:",
          "",
          ...lines,
          "",
          "If one of your request calls failed or timed out, the operator may have decided while the",
          "sandbox was held still: read that request with deepsand_check_request before asking again.",
        ].join("\n"),
      );
    }

    default:
      return textResult(`Unknown tool '${name}'.`, true);
  }
}

/* ------------------------------------------------------------------------- */
/* JSON-RPC / MCP server                                                      */
/* ------------------------------------------------------------------------- */

function writeMessage(message) {
  process.stdout.write(`${JSON.stringify(message)}\n`);
}

function sendResult(id, result) {
  writeMessage({ jsonrpc: "2.0", id, result });
}

function sendError(id, code, message, data) {
  writeMessage({ jsonrpc: "2.0", id, error: { code, message, ...(data === undefined ? {} : { data }) } });
}

async function handleRequest(msg) {
  const { id, method } = msg;
  const params = msg.params ?? {};

  switch (method) {
    case "initialize": {
      const requested = params.protocolVersion;
      const negotiated = SUPPORTED_PROTOCOL_VERSIONS.has(requested) ? requested : PROTOCOL_VERSION;
      sendResult(id, {
        protocolVersion: negotiated,
        capabilities: { tools: { listChanged: false } },
        serverInfo: SERVER_INFO,
      });
      return;
    }

    case "ping":
      sendResult(id, {});
      return;

    case "tools/list":
      sendResult(id, { tools: await toolList() });
      return;

    case "tools/call": {
      const name = typeof params.name === "string" ? params.name : "";
      const args = params.arguments && typeof params.arguments === "object" ? params.arguments : {};
      const requestState = { cancelled: false };
      activeRequests.set(id, requestState);
      try {
        sendResult(id, await callTool(name, args, requestState));
      } catch (err) {
        log(`tools/call ${name} failed: ${err.stack || err.message}`);
        sendResult(
          id,
          textResult(
            `Deepsand bridge error while handling '${name}': ${err.message}. Tell the operator about this; do not ` +
              `retry in a loop.`,
            true,
          ),
        );
      } finally {
        activeRequests.delete(id);
      }
      return;
    }

    // We advertise no prompts/resources, but answer politely so a client that
    // probes for them does not see a hard error in its logs.
    case "prompts/list":
      sendResult(id, { prompts: [] });
      return;
    case "resources/list":
      sendResult(id, { resources: [] });
      return;
    case "resources/templates/list":
      sendResult(id, { resourceTemplates: [] });
      return;
    case "logging/setLevel":
      sendResult(id, {});
      return;

    default:
      sendError(id, -32601, `Method not found: ${method}`);
  }
}

function handleNotification(msg) {
  switch (msg.method) {
    case "notifications/initialized":
      return;
    case "notifications/cancelled": {
      // DeepCode sends this when the operator interrupts the turn (Esc or Ctrl+T). Mark
      // the waiting tool call; `submitAndWait` withdraws the request and returns, so the
      // popup cannot outlive the turn that asked for it.
      const state = activeRequests.get(msg.params?.requestId);
      if (state) state.cancelled = true;
      return;
    }
    default:
      log(`ignoring notification ${msg.method}`);
  }
}

function main() {
  log(
    `starting: project=${PROJECT_ID || "?"} workspace=${WORKSPACE} requests=${REQUESTS_DIR} ` +
      `responses=${RESPONSES_DIR} wait=${WAIT_MS === 0 ? "operator" : `${WAIT_MS}ms`}`,
  );
  if (!fs.existsSync(RESPONSES_DIR)) {
    log(`WARNING: ${RESPONSES_DIR} does not exist; permission requests will always time out as pending`);
  }

  const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
  let chain = Promise.resolve();

  rl.on("line", (line) => {
    const trimmed = line.trim();
    if (!trimmed) return;
    let msg;
    try {
      msg = JSON.parse(trimmed);
    } catch {
      log(`dropping unparseable line (${trimmed.length} bytes)`);
      return;
    }
    if (!msg || typeof msg !== "object" || msg.jsonrpc !== "2.0") return;
    if (msg.id === undefined || msg.id === null) {
      handleNotification(msg);
      return;
    }
    // Serialise handling so two concurrent tool calls cannot interleave their
    // writes into the request spool.
    chain = chain.then(() => handleRequest(msg)).catch((err) => {
      log(`request handling failed: ${err.stack || err.message}`);
      sendError(msg.id, -32603, `Internal error: ${err.message}`);
    });
  });

  rl.on("close", () => {
    log("stdin closed; exiting");
    process.exit(0);
  });
}

main();
