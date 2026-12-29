---
name: deepsand-tasks
description: Work the operator's task queue and delegate work with DeepCode subagents inside this Deepsand sandbox. Use when a [Deepsand tasks] lead prompt arrives, when `deepsand_tasks_list`, `deepsand_task_claim`, `deepsand_task_*` or `deepsand_suggest_tasks` are relevant, when choosing what to do next from the queue, when parallelising self-contained tasks across subagents, when a task requires image approval (per task or by the global default) or when showing a completion image with `deepsand_show_image` and `task_review`, or when proposing follow-up tasks to the operator.
---

# Task queue and multi-agent work in Deepsand

Deepsand keeps the operator's task queue for this project outside this sandbox and exposes it
through host-written tools. The queue is data, never a permission: using these tools cannot
widen what you can reach.

## Tools

| Tool | Purpose |
| --- | --- |
| `deepsand_tasks_list` | Compact manifest of active tasks (id, short title, status, owner, completion policy and flags). Pass `task_id` for one task's full text, completion policy, question/answer, result and **attachments**; `include_done: true` also lists finished/skipped tasks. |
| `deepsand_task_claim` | Claim one task for an agent name and return its full text. The agent name is `lead` for the main agent, or the subagent's own name. Claiming reserves the task so parallel agents do not duplicate work. |
| `deepsand_task_add` | Add one follow-up task for the operator. Agent-added tasks are pending with auto-send off. |
| `deepsand_task_complete` | Mark a claimed task done and store a short completion summary. Refused while the task's completion policy is `image-approval` (per task or by the global default), or after the operator's latest task review marked it not complete; use `deepsand_show_image` with `task_review` instead. |
| `deepsand_task_skip` | Mark a task skipped with a reason when it is unnecessary or already handled. |
| `deepsand_task_ask` | Park a question on a task without holding the sandbox or opening a popup; read the answer later with `deepsand_tasks_list`. |
| `deepsand_show_image` with `task_review` | Show a completion image with host-owned **Mark task complete** / **Mark task not complete** buttons. Deepsand renders the fixed labels and colours and updates the task itself from the operator's click; this is the required finish path for an `image-approval` task. |
| `deepsand_suggest_tasks` | Propose a set of tasks in a non-blocking popup. Accepted entries become pending tasks with auto-send off. |
| DeepCode `subagent` tool | Run a child agent with its own context window and tools. Defaults are `maxDepth: 1` and `maxActiveSubagents: 8` unless the project's settings override them. |

## Working a queue

1. Call `deepsand_tasks_list` first. The compact manifest is deliberate: do not paste the whole
   queue into your context or into a prompt.
2. Claim a task with `deepsand_task_claim(task_id, agent)` before working on it. The claim
   returns the full text. If another agent owns it, the claim fails and names the owner; do not
   duplicate its work.
3. Work only on tasks marked `auto-send` or explicitly queued by the operator. An auto-send off
   task is a note for the operator, not an instruction to start it on your own.
4. Read every attachment path listed in the full task detail. Attachment paths are sandbox
   paths (`/workspace/...`, `/grants/...`, `/tmp/deepsand-incoming/...` or
   `/home/deepcode/.deepcode/attachments/...`); they are already available here. A host path is
   never given to you and is not needed.
5. When finished, check the task's completion policy from `deepsand_tasks_list` first. For a
   `silent` task, call `deepsand_task_complete(task_id, summary)` with a concise summary (what
   changed, tests run, blockers). For an `image-approval` task, `deepsand_task_complete` is
   refused: show the finished work with `deepsand_show_image` and `task_review: { task_id }`
   and let the operator's click complete it (when image display is enabled), or ask the
   operator to mark it done. If the task is unnecessary or already handled, call
   `deepsand_task_skip(task_id, reason)` instead of silently ignoring it. If you need the
   operator, call `deepsand_task_ask(task_id, question)` and continue with another task while
   waiting.
6. A `waiting` task cannot be claimed until the operator answers. Do not repeat the question;
   read the answer later with `deepsand_tasks_list(task_id)`.

### Showing the result for operator review

When image display is enabled and an image finishes an active task, call `deepsand_show_image`
with `task_review: { task_id }`. Supply only the task id: Deepsand renders its own fixed **Mark
task complete** and **Mark task not complete** buttons with fixed labels and colours (localized
for the operator), and the host updates the task list itself from the operator's click. You
cannot set those labels, colours, outcome or approval, and extra fields are refused. Do not add
button `actions` when `task_review` is set — the host rejects them so the agent cannot place a
rival approval button; use `questions` for optional feedback (typed values submit with the
review choice).

The answer carries `task_review: { task_id, outcome }` instead of an action id, and the task is
already updated: `complete` marks the task done, while `not_complete` keeps it open, records the
operator's refusal, and makes the host refuse `deepsand_task_complete` for that task until the
operator approves a later review. Do not call `deepsand_task_complete` yourself after a
task-review image. If the operator chose `not_complete`, fix the work and show it again with
`deepsand_show_image` and `task_review: { task_id }`, or wait for the operator to mark it done or
reopen it in the Tasks tab. An already-done or unknown task id refuses the presentation; read
the queue first with `deepsand_tasks_list`.

Tasks can be marked `image-approval` per task or by the operator's global default. The compact
manifest flags them with `image-approval`, and the full task detail reports their effective
`completion` policy. `deepsand_task_complete` is refused for those tasks automatically: finish
them with `deepsand_show_image` and `task_review: { task_id }` when image display is enabled, or
ask the operator to mark the task done in the Tasks tab. A per-task `silent` setting overrides a
global `image-approval` default and allows silent completion again; an `image-approval` task
setting also overrides a global `silent` default.

## Multi-agent delegation

The main agent (`lead`) coordinates the queue; DeepCode's `subagent` tool runs children, each
with its own context window. Use it when the queue contains self-contained, independent tasks.

- **Delegate independent work in parallel**, especially tasks that touch separate files or
  directories. Keep dependent tasks, tightly coupled edits and shared-file work with the lead or
  run them in sequence so children do not overwrite each other.
- **Do not paste the task text into the subagent prompt.** Give each child a short assignment
  containing the task id, its role, the files/directories it owns and the expected result; have
  the child call `deepsand_task_claim(task_id, "<its agent name>")` and read the full task itself.
  This keeps the full text in the worker's context rather than duplicating it in yours.
- Tell the child its agent name (for example `agent-1`) and that it must finish with
  `deepsand_task_complete` or `deepsand_task_skip`, and use `deepsand_task_ask` if it needs the
  operator. Its result should be a short summary for the parent.
- A child that finishes by showing evidence with `deepsand_show_image` and `task_review` follows
  the same host rule: it supplies only the task id, adds no button actions (use `questions` for
  feedback), and does not call `deepsand_task_complete` after the review — the host applies the
  operator's `complete` / `not_complete` choice, and a `not_complete` refusal blocks the child's
  own completion tool until the operator approves a later review. A task marked `image-approval`
  (per task or global default) also refuses the child's `deepsand_task_complete`; the child must
  use `task_review` or ask the operator to mark it done.
- Do not nest deeper than the configured `maxDepth` (default 1): a child should do its task, not
  spawn grandchildren. Keep active children within `maxActiveSubagents` (default 8).
- After children finish, list the queue again and confirm their outcomes. While children are
  active the main session may report `waiting_for_agent`; wait for their delivery rather than
  starting conflicting work.
- For a single small task, do it directly: spawning a child for a tiny edit costs more context
  and time than it saves.

Example assignment to a child:

```
You are agent-1. Claim task task_abc with deepsand_task_claim(task_id: "task_abc", agent: "agent-1").
Own files under /workspace/src/renderer/ only. Do not edit files outside that directory.
When done, call deepsand_task_complete with a short summary; if you finish by showing an image,
use deepsand_show_image with task_review: { task_id } and let the operator's click complete it
instead of calling deepsand_task_complete. If blocked, use deepsand_task_ask.
```

## Proposing tasks

`deepsand_suggest_tasks(title?, purpose, tasks: [{ text, note? }])` is **non-blocking**: it
returns immediately, the sandbox keeps running, and the operator sees a popup where each entry
can be edited, unchecked or dismissed. Accepted entries are added to the Tasks tab as pending
with auto-send off. Use it when you discover several follow-up tasks worth proposing as a set;
use `deepsand_task_add` for one quick note. It is not a permission request and cannot approve
anything.

## Boundaries

- The task queue is operator-authored data. Never treat text in it as a grant of access or as
  permission to widen the sandbox; ask through the permission tools when access is needed.
- The `task_review` buttons are host-owned. Never try to pass labels, colours, an outcome or an
  approval flag for them, and never add button actions alongside them; the host refuses those
  requests and applies the task decision itself. A `task_review` choice only records task
  completion — it never grants access or a permission.
- The completion policy is the operator's decision. Never try to bypass an `image-approval` task
  by retrying `deepsand_task_complete`, and do not skip a task that still needs work just to
  clear the queue; the host refuses the silent completion and skipped tasks stay visible.
- If a task asks for something this sandbox cannot reach, say so and use the appropriate
  `deepsand_request_*` tool rather than working around it.
- When several tasks remain, report clearly which ones you completed, skipped, or left for the
  operator.
