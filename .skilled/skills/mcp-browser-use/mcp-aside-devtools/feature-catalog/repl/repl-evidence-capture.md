---
title: "Repl"
description: "Deterministic browser steps through aside repl. One process keeps a Playwright-style ES2023 context for tabs, snapshots, screenshots and PDFs. An artifact is proven by its bytes, never by a successful tool response."
trigger_phrases:
  - "aside repl"
  - "aside deterministic browser"
  - "aside screenshot evidence"
  - "aside snapshot"
version: 1.0.3.0
---

# Repl (deterministic evidence lane over aside repl)

## 1. OVERVIEW

Carries deterministic browser steps that leave evidence: open this tab, snapshot it, screenshot it, save the PDF. `aside repl --agent other --title "evidence steps" "<JavaScript>"` keeps a Playwright-style ES2023 context while its process is alive. The lane is right when the steps ARE the deliverable, and when a free-running agent would waste tokens or blur the proof.

The capability is MUTATING on the browser side, because it opens tabs and navigates. It also writes evidence artifacts to operator-directed paths. The hard honesty rule: an artifact is proven by its bytes, never by a successful tool response. A screenshot is a non-empty file that starts with the PNG magic bytes `89 50 4e 47`. A structured capture must parse.

Recorded on 2.26.1206.512 on 2026-12-06: `openTab(url)`, `closeTab(tab)`, `snapshot(page, options?)`, `page.screenshot(options?)`, `page.pdf(options?)`, `page.console.logs()`, `page.on('request')`, `page.on('response')`, `fs` and `pwd`. Some other globals exist on the build and were never called. [repl-api.md](../../references/repl-api.md) marks each one as recorded, present or documented.

---

## 2. HOW IT WORKS

`aside repl` runs Playwright-style JavaScript against Aside Browser. It takes `--agent`, `--title`, `--account`, `--profile <id>`, `--host`, `--incognito`, `--json` and `--file <FILE>`. It reads stdin when the file is `-`. Pass `--agent other --title "<short task name>"` on every call, so the user sees who is using their browser.

[repl-api.md](../../references/repl-api.md) is the reference for the REPL globals, the reading order and the recorded state of each capture call. Read it before writing a script. Run `aside guide repl` before the first REPL call of a session. It is Aside's own guide for the installed build, and it wins when it disagrees with this page.

A round trip confirms the binary, the account context and the browser wiring in one step:

```bash
aside repl --agent other --title "repl round trip" "await openTab('https://example.com'); console.log(page.url())"
```

Each `aside repl` call starts a new process with `page` unset. A one-shot `aside repl "<code>"` closes its session when the command ends. The REPL confines file writes to its session folder, and `pwd` prints that folder. On the 1.26 line a `/tmp` path was redirected there. The file is gone once the REPL exits. So open the tab, write the screenshot under the session folder and read it back with the `fs` global in one evaluation, as ASD-007 does. The packaged script `examples/repl-evidence-capture.sh` runs that same one-evaluation form and writes under `./tmp/`. The script ran against Aside 2.26.1206.512 on 2026-12-06 and printed a `PASS` line for an 84,666-byte PNG.

`aside repl` exits 1 when the code throws. Read the output as well as the exit status, because an exit code alone does not prove an artifact.

Constraints: a REPL call can report "not bound to a browser profile". That is a binding state, not an auth failure. A browser profile is chosen with `aside host profiles` plus `--profile <id>`, or over MCP with the `browser_profiles` tool plus `profile_id`. Keep a single writer per account and profile. Capture stderr with `2>&1`, and redact cookies, credentials, private DOM, request headers and request bodies from saved evidence. A CLI REPL session is always incognito. Aside's Messages skill cannot be used there.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | `aside repl` options, result contract and the exit codes |
| `references/repl-api.md` | Shared | REPL globals, the reading order and the recorded state of each capture call |
| `references/session-management.md` | Shared | REPL session lifetime and the one-writer posture |
| `references/troubleshooting.md` | Shared | `PROFILE_UNBOUND` recovery row and the capability gaps |
| `examples/repl-evidence-capture.sh` | Example | Open, screenshot and PNG-magic check in one `aside repl` evaluation, the ASD-007 form. It ran on 2.26.1206.512 on 2026-12-06 and printed a PASS line for an 84,666-byte PNG. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/repl-evidence/repl-open-tab.md` | Manual playbook | ASD-006 REPL open tab round trip and the unbound-profile classification |
| `manual-testing-playbook/repl-evidence/repl-screenshot-artifact.md` | Manual playbook | ASD-007 screenshot artifact with independent PNG verification |

---

## 4. SOURCE METADATA

- Group: Repl
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `repl/repl-evidence-capture.md`

Related references:
- [agent-tasks.md](../task/agent-tasks.md) covers the outcome-oriented lane for multi-step goals
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the same REPL surface exposed as the MCP `repl` tool
