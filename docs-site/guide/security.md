---
title: How the sandbox works
description: What Deepsand enforces, what you decide, and what the sandbox cannot reach.
---

# How the sandbox works

In plain terms: the assistant can work in the project you chose and in folders you approve, and nowhere else on your computer.

Deepsand's promise is narrow and testable: the sandbox can reach the project directory and the directories you explicitly grant, and nothing else.

## The boundary

The container has no view of the host filesystem other than the bind mounts Deepsand chose. Other host paths do not exist inside the container's mount namespace, so there is no host file to escape to.

Everything else described here is defence in depth on top of that boundary.

## What is enforced

- Only the workspace and explicit grants are mounted from the host.
- The response spool and state directory are mounted read-only.
- Container-runtime sockets are rejected by name.
- The container root filesystem is read-only, with sized temporary filesystems for `/tmp` and `/run`.
- Symbolic links are resolved before a path is checked, so a link cannot disguise a forbidden target.
- Privileges are dropped before DeepCode runs, and `no-new-privileges` prevents them from being regained.

## Network modes

| Mode | What it allows |
| --- | --- |
| None | Only the model endpoint through the Deepsand proxy. |
| Allowlisted | The model endpoint, the proxy, and the hosts or addresses on the allowlist. |
| Internet | Internet access, with local and private ranges blocked inside the container. |
| Full | Internet access without the local-network block. Use it only when the sandbox genuinely needs your local network. |

An allowlisted hostname goes through the proxy, which resolves the name itself and refuses a result in private address space. An allowlisted address is allowed directly by the container's rules, because a database client or other non-HTTP program cannot use the proxy. A port named in an entry is also published on the host's loopback, never on every interface.

## Previews are data, not code

When the assistant shows an HTML preview or an image, the content is validated on the host before the window sees it. The HTML is sanitised, scripts and links are removed, and it is rendered in an iframe with an empty `sandbox` attribute and its own `default-src 'none'` policy. JavaScript does not run, and the preview cannot load network resources or read host files.

An image must resolve inside `/workspace` or a grant, be a recognised PNG, JPEG, GIF or WebP file, and be passed to the window as data rather than a host path. A carousel applies the same validation to every slide and has a total size limit.

The buttons, text fields, image fields, file fields and question forms that answer a preview are native host controls outside the iframe. The assistant cannot supply a callback or a URL. A preview answer is data for the model, never a permission grant: it cannot add a mount, allow a host or expose a secret. Closing and blocking are interface decisions; blocking turns the display capability off for the project. **Terminate agent run** is a local operator action, not an answer or a grant: it closes the request and sends the same Esc interrupt as the terminal.

Task-review controls are host-owned in the same way. For an image task review, the assistant supplies only a task id; Deepsand validates it, renders its own fixed **Mark task complete** and **Mark task not complete** buttons with fixed labels and colours, and rejects any labels, colours, outcome fields or extra button actions from the assistant. The click updates the project's task list on the host: complete marks the task done, and not complete keeps it open and refuses the sandbox's completion tool for that task until a later approval. The task-completion policy (per task or global default) is an operator workflow rule enforced by the host, not a sandbox capability; a task-review click never grants a folder, a network destination, a tool or a secret.

Image and file field uploads go through the same attachment path as terminal drops: a file already inside `/workspace` or a grant is named in place, an outside file needs confirmation before it is copied, and only sandbox paths reach the model. While a preview holds the sandbox paused, the host thaws the container just for that copy and pauses it again; the agent turn remains blocked on the unanswered popup. Pasted or picked bytes are capped at 25 MB, and large files follow the same confirmation and persistent-storage rules described below.

A restored popup is the same request file and goes through the same validation and answer path. The `deferred` marker is written by the host in the state directory, which the sandbox sees read-only; a request file cannot claim it. Replaying an answer tells the resumed model to collect it with `deepsand_check_request`; it grants nothing by itself. The replay is submitted once the CLI is idle, and input typed meanwhile waits until it finishes.

## Folders you attach

Dropping a folder is an explicit operator decision, not something the model can trigger on its own. The dialog offers a read grant, a read/write grant, a copy into the sandbox's temporary incoming folder, or cancel.

A grant goes through the same canonicalisation, blocked-path checks and mount policy as any other shared directory, and may restart the sandbox so the new mount can be added. A copy goes to `/tmp/deepsand-incoming`, which is outside every mount and disappears when the container is recreated. Symlinks and special files are skipped, the copy is bounded, and the model receives sandbox paths rather than host paths. Cancelling attaches nothing and leaves the prompt or popup as it was.

A single dropped file above 64 MiB is copied to `/home/deepcode/.deepcode/attachments` in the sandbox's disk-backed state volume instead of the RAM-backed `/tmp`, so a very large upload cannot exhaust the container's memory. Files at or above 128 MiB also require a size confirmation before any bytes are copied, and a file that is both large and from outside the project is confirmed once in the same dialog. Neither destination is inside the project's mount or a grant, and neither exposes a host path to the model.

## Secret redaction

Before a model request leaves the sandbox, Deepsand replaces known project secret values and the model API key in the request body with `[SECRET REDACTED]`. It also redacts those values from text files the host copies into the sandbox, so a dropped `.env`, JSON or log does not carry a credential into the conversation by accident. Files already in the project are never rewritten.

This is accident reduction, not a confidentiality boundary. It matches exact values and their common JSON or URL encodings; it can miss a value that was split, transformed or encoded in another way, a value shorter than eight characters, binary or compressed files, and traffic the agent sends through a different client. It does not change the Authorization header that authenticates the model call.

## What you decide

Deepsand never grants access automatically. A request reaches you with the path, host, tool or resource it is asking for, and the sandbox stays paused until you decide.

A request for something the sandbox already has is refused with an explanation, because an automatic allow would be consent you never gave. Anything ambiguous reaches you.

## What it does not protect against

- The model provider can see the content you send to it.
- Files you place in the workspace are visible to the sandbox and may be changed or deleted.
- A malformed tool or model instruction can still ask for access. The decision remains yours.
- Docker itself is outside the boundary. Keep Docker Desktop and the host operating system updated.

## Read more

The full security model, including the tests that assert each property, is in [docs/SECURITY.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

The architecture is described in [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
