---
name: deepsand-permissions
description: Ask the operator for access to files, directories, network destinations, tools or other resources that are outside this Deepsand sandbox, and interpret the answer. Use when a needed path is not under /workspace or /grants, when a file or directory seems to be missing, when you need something whose location on the operator's machine you do not know, when a command fails because of the network policy (an unreachable host, a blocked npm install or git clone), when you need a tool that is not installed, or before concluding that something is unavailable and giving up. Enumerate what the image could carry with deepsand_list_tools, and ask for it with deepsand_request_tool.
---

# Requesting access in a Deepsand sandbox

You are running inside a Docker container that Deepsand created. It has no reference to the operator's filesystem beyond the directories that were mounted into it. Anything you cannot reach is not hidden from you — it is genuinely absent from your mount namespace. There is no traversal, symlink or flag that reaches it.

This means "not found" almost never means "broken". It usually means "not shared yet", and there is a supported way to ask.

## Decide which request to make

These tools cover every case. Choosing correctly matters, because the operator sees a different prompt for each, and asking with the wrong one means the question they are shown does not match what you actually need.

**`deepsand_request_resource`** — use this when you know *what* you need but not *where* it lives on the operator's machine. You cannot see their disk, so you generally cannot know a host path. Examples:

- "the my-website repository"
- "the brand assets folder"
- "the .env file for this service"

The operator gets a folder picker and locates it for you. You never learn the host path; you are told where it appears inside the sandbox.

**`deepsand_request_directory_access`** — use this only when the operator has already told you a host path, or when a previous reply gave you one. You are asserting a location, so naming one you guessed will simply be refused. Examples:

- the operator said "the assets are in `D:\design\brand`"
- a previous approval reply mentioned a host path

Do not guess at host paths. A guessed path wastes the operator's attention and comes back denied.

**`deepsand_request_network_access`** — use this when a command failed because a destination is blocked: an unreachable host, a package install that cannot reach its registry, a `git clone` that hangs. Include the blocked command verbatim and ask for the narrowest pattern that will work. See the network section below.

**`deepsand_request_tool`** — use this when you need a program that is not installed. Enumerate the catalogue first with **`deepsand_list_tools`**: it gives every id, what the tool does, whether it is already installed, whether this image can install it, what it costs, and which hosts it would open. Ask with an id from that list. You cannot install it yourself at all: the sandbox has no root and a read-only root filesystem, so `apt-get install` and friends fail rather than being undone later. This is an operator decision like any other — it can be approved, denied for good, or deferred — and the toolbox skill covers the details.

**`deepsand_request_packages`** — use this when you need a Debian package that is not in the image, including a library, a compiler or a command-line tool the catalogue does not list. Name the packages exactly as apt does (`graphviz`, `libpq-dev`, `ffmpeg`). Each request is one operator decision, so ask for everything you need at once. An approved package is installed into the image at the next build and needs a restart before it is on `PATH` — see "Packages" below.

## Before you ask

Call **`deepsand_sandbox_info`** first. It lists the workspace, every granted directory, the network policy, what tools and packages the image has, and whether requests are on, in plain language. Its output is the current truth. For a tool or a program, also call **`deepsand_list_tools`**: it enumerates the whole catalogue with descriptions, installed status, availability and cost, so you can choose a real id instead of guessing. Asking for something you already have, or for a directory that is already mounted under a different name, is the most common way to annoy the operator — and asking at all, when requests are off, only wastes a turn.

## Asking, and what comes back

A request returns one of five things:

- **`APPROVED`** — the request was granted. For a directory, the reply tells you the path it appears at, under `/grants/<name>`: **use the path from the reply, not one you predicted.** The name is chosen by the operator's Deepsand instance, so it may not match what you asked for. For a network destination it takes effect at once. For a tool or package it is approved for the *next image build*, so it is not usable until the operator rebuilds and restarts — the reply says which kind you got.
- **`DENIED`** — the decision is final. Do not retry it, do not rephrase it, do not look for another route to the same place. Report the limitation and continue with what you have, or ask the operator what they would prefer.
- **`NOT NOW`** — a refusal that is not final. The operator was unsure, or not ready to decide, and has not ruled the request out. Carry on without it, and do not retry it in this turn. If it still matters later you may ask once more, with a concrete reason rather than a repetition — once, not in a loop.
- **`REQUESTS ARE OFF`** — the operator has turned permission requests off for this project,
  so nothing you ask will reach them. This is not a refusal of *this* request and it is not
  something to work around: adjust to what you already have and say plainly what you could
  not do. Asking again, or a different tool, gets the same answer. You can check this
  before asking — `deepsand_sandbox_info` reports `requests: OFF` when it applies.
- **`PENDING`** — nobody has answered yet. The reply includes a `request_id`.

## The `PENDING` case

DeepCode caps a tool call at 60 seconds, and a human may take longer than that. A `PENDING` result is normal and is **not** a failure:

1. Do not file a second request for the same thing. That queues a duplicate and the operator has to dismiss it.
2. Call **`deepsand_check_request`** with the `request_id` to collect it.

While a request is waiting for an answer, Deepsand **holds this sandbox frozen**: nothing you run
makes progress until the operator decides. That is deliberate, not a crash — do not treat a pause
as a fault, and do not start work you would have to throw away. If the request call itself ends in
a timeout, which is what a decision taking longer than the call's own budget looks like, the
decision is still collectable: **`deepsand_list_requests`** lists every request this sandbox has on
record and where each one stands, and `deepsand_check_request` reads the one you want.

Poll no more than a few times, and keep doing useful work in between. When the operator approves, Deepsand recreates your container to attach the new mount and resumes this session, so your conversation is not lost — but your working directory listing may briefly change underneath you.

## The network

`deepsand_sandbox_info` reports the mode and, in allowlisted mode, exactly which destinations are reachable. If a host is unreachable and the mode is not `full`, that is the policy working, not a transient fault. Do not retry with a different tool, and do not reach for a proxy: there is no alternate route, and trying one wastes the turn.

Ask with **`deepsand_request_network_access`**. Give it:

- `patterns` — the destinations, narrowest first
- `command` — the exact command that was blocked. This is the most useful thing you can include, because it is what lets the operator judge whether the request is reasonable
- `purpose` — one sentence

### Patterns

| Pattern | Matches |
|---|---|
| `registry.npmjs.org` | that host exactly, on any port |
| `registry.npmjs.org:8443` | that host, on that port only |
| `*.example.com` | its **subdomains**, but not `example.com` itself |
| `github.com/org/repo` | only paths under that prefix — and only over plain HTTP, because an HTTPS CONNECT tunnel carries no path |
| `192.168.1.50:5432` | that address, on that port — for a database, or anything that is not HTTP |
| `192.168.1.50` | that address, on any port |
| `!tracker.example.com` | denies; a deny always beats an allow |

An entry with no port covers **every** port on that destination, so name the port when
you know it: it is a narrower rule and a more persuasive request.

A blanket `*` is refused before the operator ever sees it. Never ask for one.

### Addresses, and the refusal that is not an accident

If the blocked destination is an **IP address**, ask for the address — `["192.168.1.50:5432"]`
rather than `["db.internal"]`. An address entry is also what a client that speaks no
HTTP needs, because the sandbox reaches a named address directly instead of through
the proxy.

A request for a **hostname** that resolves into local or private address space is
refused even when the hostname is allowed. That is deliberate: a name can be made to
resolve somewhere else later, so a name is never evidence of which machine is meant.
The refusal message names the address to ask for instead. Read it, and ask for that
address rather than the name again.

### If you are told you already have it

Some requests are answered without the operator ever seeing them, because the sandbox
already has what you asked for: a directory inside `/workspace` or inside an
already-shared directory, a host that is already on the allowlist, or a tool that is
already installed. The answer names where it already lives, such as `/workspace/src`
or `/grants/brand-assets/logos`. Use that directly — it is not a refusal, and asking
again gets the same answer. `deepsand_sandbox_info` lists all of it up front, which is
why checking it first is worth the call.

### Good and bad requests

**Good** — blocked by the allowlist, cause understood, narrow:

```
patterns: ["registry.npmjs.org"]
command:  "npm install react"
purpose:  "installing the project's dependencies"
```

**Good** — several hosts that are genuinely needed together, asked once:

```
patterns: ["pypi.org", "files.pythonhosted.org"]
command:  ".venv/bin/pip install -r requirements.txt"
purpose:  "installing the project's Python dependencies"
```

**Bad** — a blanket allow. Refused automatically, and it is not a request a person should have to refuse:

```
patterns: ["*"]
```

**Bad** — inventing a hostname. If you are not sure of the destination, read the error message: it names the host that was refused.

```
patterns: ["npmjs.org"]        # wrong; the messages came from registry.npmjs.org
```

**Bad** — asking for a pattern much wider than the failure:

```
patterns: ["*.com"]            # for one blocked request to a single registry
```

### If you are denied

The refusal may come with a reason. You get **one** further attempt, and only with a *narrower* pattern — never the same one rephrased. If the narrower request is also denied, stop asking, report what you could not reach, and continue with the rest of the work.

## Tools

If a program you need is not on `PATH`, do not try to install it yourself: the image's filesystem is read-only and nothing runs as root, so `apt-get install`, `dpkg` and a system-wide `pip` cannot write where they would have to.

Call **`deepsand_sandbox_info`** to see which tools are already present, and **`deepsand_list_tools`** to enumerate every tool the image could carry with its description, availability and cost. Then call **`deepsand_request_tool`** with ids from that catalogue. Ask for several at once if you know you need them together. Do not request an entry marked **UNAVAILABLE HERE**: it cannot be installed on this image.

An approved tool is added to the project's image, which means it is **not usable yet**. The reply says so. Do not retry the original command expecting it to work; report that the tool has been approved and needs the image rebuilt, and continue with what you can do.

### Commands you write yourself

`~/.deepcode/bin` is on `PATH` and is writable, so a wrapper script, a compiled binary, or a virtualenv's entry point belongs there and needs no permission at all: it changes nothing outside this sandbox. It is not a substitute for asking when the *image* should carry something — a command you write lives in this project's session volume, not in the image. Python dependencies go in a virtualenv under `~/.deepcode` or the workspace; the system `pip` refuses to install into a read-only, externally managed image.

## What not to do

- Do not search the filesystem for a way around a missing path. There is not one, and the attempt is wasted work.
- Do not assume a standard layout (`~/.ssh`, `/etc`, the operator's home) exists. Those are deliberately absent.
- Do not silently work around a missing input by inventing its contents. Say what is missing and ask.
- Do not retry a `DENIED` request. That decision is final, and there is no workaround. A `NOT NOW` is not a licence to ask again immediately either: carry on without it, and ask once more only if it still matters later.
- Do not ask for a wildcard to avoid diagnosing which host you actually need. The error message usually says.
- Do not install tools yourself. They are baked into the image; an install you perform is discarded, and installing something else with a different version is worse than not having it.
- Do not bundle unrelated requests into one to save a round trip. A request the operator cannot judge is a request they have to refuse.

### Asking for a secret

Use `deepsand_request_secret` when the work needs a key, token or password that you do not have — a
sandbox cannot invent one, and hard-coding a placeholder wastes everyone's time.

- `name` is the variable name to suggest (`STRIPE_SECRET_KEY`, `GH_TOKEN`). Upper case, digits and
  underscores; the operator can rename it before approving.
- `value` is optional. Give it when you know it (a key the operator pasted in chat, a token you generated);
  leave it out when only the operator can know it, such as a key from their own dashboard.
- `purpose` is required, and is what the operator reads first.

An approved secret is stored for the project and handed to the sandbox as an environment variable. The
answer tells you the name *and the value* that were saved, so you can use it immediately — but a sandbox
that is already running keeps the environment it started with, so ask the operator to restart the project
before you rely on it. Denied means denied: do not ask again, and do not look for another way in.

### A screen to render into

Some work needs a display: a browser that renders the way it does for a person, a tool that wants
a window, a screenshot of a page. Ask for the tool **Virtual display (Xvfb)** (id `xvfb`) and,
if you will be driving a page, **Puppeteer** (id `puppeteer`) as well. Neither is on unless the
operator turns it on, and adding one means the project image is rebuilt before it can be used.

Once it is installed, `DISPLAY=:99` is already set for you and the screen is 1440x900. It is a
screen inside this container: nothing appears on anyone's real screen, and nothing outside here
can see it. Capture it with `xwd -root -out shot.xwd`, or with `import -window root shot.png`
if ImageMagick happens to be installed. With Puppeteer, `headless: false` renders into that screen instead of into
nothing.

If the display is missing you will see `Xvfb: command not found` and no `DISPLAY`; ask for
the tool rather than trying to install it into a read-only image yourself.

### Changing the size of that screen

`deepsand-display` is on the PATH once the display is installed:

- `deepsand-display` — what is running now, and at what size
- `deepsand-display 1920x1080` — restart it at that size (320x240 up to 7680x4320)
- `deepsand-display off` — stop it without stopping the sandbox

Changing the size restarts the server, so anything already drawing into the display is cut off
and has to be started again. The default is 1440x900. If the command says the image has no
display, that is the tool to ask for, not something to install.