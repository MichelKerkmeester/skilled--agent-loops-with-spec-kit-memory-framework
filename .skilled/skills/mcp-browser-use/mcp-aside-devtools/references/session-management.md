---
title: Aside Session Management
description: Sessions, persistence, profiles, sub-profiles, hosts, permission modes and concurrency posture for Aside 2.x.
trigger_phrases:
  - "aside session model"
  - "aside session resume"
  - "aside session steer"
  - "aside profile binding"
  - "aside permission modes"
  - "aside concurrency"
  - "aside remote host"
importance_tier: normal
contextType: reference
version: 2.0.0.0
---

# Aside Session Management

State, permissions, lifecycle and concurrency reference for Aside operations on 2.x.

## 1. OVERVIEW

### Purpose

The state model behind every Aside operation: which layer holds the state, how long it lives, which permissions gate it and what is safe to run in parallel.

### When to Use

Use this reference before continuing, steering or stopping a task, before selecting a profile or a host, and before running two Aside operations at once.

---

## 2. STATE LAYERS

| Layer | Carrier | Lifetime | Notes |
|---|---|---|---|
| Agent session | The session id that `aside exec` prints on stderr | Kept by Aside. With save-sessions off, a CLI or MCP session is deleted after 15 minutes idle | Continue with `aside session resume <id>` |
| REPL session | One `aside repl` process, or the MCP `repl` tool | While the process lives. A one-shot `aside repl "<code>"` closes its session when the command ends | `const` and `let` bindings persist across calls |
| Browser profile | `--profile <id>`, `--account u0:<PROFILE_ID>` or the MCP `profile_id` argument | Per session. An existing session keeps the profile it started with | The account's first profile is the default |
| Sub-profile | `subProfiles.create(name)` inside the REPL | About an hour unused, or until the browser restarts | A separate cookie jar for a second account of one site |
| Host | `--host <device>` or `aside host use <device>` | Until changed | The machine whose Aside app runs the session |

The 15-minute deletion and the Sub-profile lifetime come from Aside's docs and guide. They were not timed here.

---

## 3. CONTROLLING A SESSION

```bash
aside session list
aside session inspect <id>
aside session resume <id> "Continue the search"
aside session steer <id> "Switch to Google Flights"
aside session queue <id> "Export the final list to CSV"
aside session stop <id>
aside session archive <id>
```

`steer` interrupts the current step. `queue` waits and runs next. Both print a receipt and exit. `aside session list` includes sessions that were never saved to the chat list.

`aside session delete <id> --yes` cannot be undone. Run it only after the user approves that deletion.

`--timeout` stops the CLI from waiting and leaves the session running. Inspect or stop the session before a retry.

### Persistence

Sessions stay off Aside's chat list by default. `aside settings save-sessions enable` puts CLI runs on the list, and it is the user's setting to change. `aside mcp --computer-use` always keeps one task on the list for each server. Session `tmp/` files are purged after seven idle days or when the task is deleted, per Aside's docs.

---

## 4. TASK MODES AND PERMISSIONS

- **Incognito.** `--incognito` runs the task in an incognito window and keeps it private. CLI REPL sessions are always incognito.
- **Permission mode.** `--permission ask` and `--permission guard` are the same mode, Guard, which is the default: the agent reads and writes inside the task folder and approved roots and asks before other folders. `--permission full-access` reads and writes anywhere with no folder prompt. The app also has a Read only mode. Pass `full-access` only when the user asked for it.
- **Tool rules.** The app layers `Allow`, `Ask` and `Deny` rules on top, and `Deny` wins.
- **Final actions.** A per-task switch in the app decides whether Aside asks before sending, paying, deleting or submitting. Aside's docs call this model-level guidance, not an enforced control, and its default for new tasks is to skip the confirmation. A caller that needs a confirmation must ask for it in the prompt and check the result.
- **Passwords.** Aside signs in through Aside Vault autofill. Saved password values stay hidden from the agent. Payment cards always ask. MFA, passkeys, CAPTCHA and vault approvals are human steps.
- **User-only controls.** The permission mode in the app, the sandbox switch, Computer Use and its allowed apps, Context Awareness and the vault policies. A task cannot change them, and this skill never tries.

Data leaves the device: prompts, tool results, snapshots, screenshots and files can reach the model provider that answers the task. Redact sensitive material from every log, transcript, saved capture, report and reply.

---

## 5. HOSTS AND REMOTE CONTROL

A session runs on a host, the machine whose Aside app does the work. `local` is this machine.

```bash
aside host list
aside host profiles --host <id-or-name>
aside host use <host>
aside exec --host <id-or-name> "..."
```

Remote Control lets a CLI on one machine, for example a Linux host, drive the Aside app on the user's Mac. Per Aside's docs it needs a Pro or Max plan, the setting "Allow remote sessions on this machine" turned on in the app, the app open and `aside login` run on the calling machine. `aside session steer`, `queue` and `delete` reject a non-local host. Saved local profile ids do not apply to a remote host, so pick one from `aside host profiles`. None of this was run here.

---

## 6. CONCURRENCY POSTURE

Aside 2.0 added Sub-profiles and an Agent Activity view that shows every tab an agent controls. Neither is an isolation guarantee for two writers on one profile.

Default posture:

- **One writer per account and profile.** Two agents that change the same site in the same profile can undo each other.
- Read-only work may run beside a writer.
- Use a Sub-profile for a second account of one site. Do not use one to run two writers on the same account.
- Keep one Code Mode manual for the default server. A second parallel manual needs a controlled multi-client test first.

### Working Beside the User

The REPL can drive pages while the user keeps working in the same browser. Measured on the 1.26 line on 2026-11-06 and not repeated on 2.x:

- **`openTab(url)` opens a background tab.** The active tab in each of the user's windows was the same before and after.
- **The page still acts as focused.** Inside that tab `document.visibilityState` is `visible` and `document.hasFocus()` is `true`, so `page.evaluate` and `page.keyboard.press` work there.
- **Tabs come only from `openTab`.** `chrome.tabs.create` is refused in the REPL.

So open a tab of your own with `openTab`, work only in it and close it with `closeTab`. Never attach to the user's active tab for a step that changes something.

---

## 7. UNATTENDED USE

Unattended work is best effort. Aside 2.0 announced cloud agents that run without the user's machine, in early access. This skill does not cover them. For local work, MFA, CAPTCHA, identity checks, vault approvals and permission prompts pause a task until the user acts. Design for resumable waiting: detect the pause with `aside session inspect <id>`, report what the task waits on and hand control to the operator.

---

## 8. PROCESS LIFECYCLE

The MCP child talks to a local Aside service. Tell two failures apart:

- a **dead stdio child**, where a respawn is reasonable
- an **unavailable Aside app or service**, where a respawn does not help and the operator must look

`aside mcp` logs a `startup` and a `shutdown` event as JSON on stderr. Recorded on `2.26.1206.512`: `replIdleTimeoutMs` was 1800000. These are diagnostic observations, not settings.

To clean up, close the stdio process. To stop an agent task, use `aside session stop <id>`.

---

## 9. REFERENCES AND RELATED RESOURCES

- [aside-cli-reference.md](./aside-cli-reference.md): the command surface.
- [repl-api.md](./repl-api.md): the REPL globals, including `subProfiles`.
- [mcp-wiring.md](./mcp-wiring.md): server modes and `profile_id`.
- [troubleshooting.md](./troubleshooting.md): recovery flows.
- Primary sources: `aside guide`, <https://docs.aside.com/help/security>, <https://docs.aside.com/help/developers>.
