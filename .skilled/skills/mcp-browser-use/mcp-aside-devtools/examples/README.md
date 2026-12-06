---
title: "Aside Devtools - Example Scripts"
description: "Runnable bash scripts for the three Aside lanes: agent tasks with session continuation, deterministic REPL evidence capture, and the MCP stdio handshake probe."
trigger_phrases:
  - "aside examples"
  - "aside example scripts"
  - "aside workflow scripts"
version: 1.0.5.0
---

# Aside Devtools - Example Scripts

> Runnable bash scripts covering the three lanes of `mcp-aside-devtools`: the natural-language agent task, the deterministic REPL evidence workflow, and the MCP stdio handshake probe.

---

## 1. OVERVIEW

Each script is a working workflow and an honest capability boundary: it exercises only research-verified commands, verifies artifacts independently of tool responses, and reports UNKNOWN or version-drift states instead of papering over them.

**Prerequisites for all scripts**: macOS or Linux, on arm64 or x64. The `aside` CLI must be installed (`command -v aside`). Anything that touches the browser also needs a signed-in Aside account. Windows installs from the Aside app. See [INSTALL-GUIDE.md](../INSTALL-GUIDE.md).

---

## 2. AVAILABLE SCRIPTS

### 2.1 agent-task-session.sh

**Purpose:** Run a natural-language browser-agent task, optionally continuing a prior session or selecting an account.

```bash
./agent-task-session.sh "Open https://example.com and summarize the page"
./agent-task-session.sh "Continue: download the report" --session "$SESSION_ID"
./agent-task-session.sh "Check my dashboard" --account u0 --agent claude-code
```

**What it enforces:**
- Preflight version fixture plus read-only account state. Built-in models fail closed when signed out.
- `--session` is the script's own option. It continues a prior task through `aside session resume <id>`. Aside 2.x has no global `--session` flag.
- A new task runs `aside exec --agent <id> --title "<task>"`, so the user sees who is calling. `--agent` defaults to `other`.
- `--account` picks the account for a new task: `u0`, or `u0:<PROFILE_ID>` for one profile.
- Pause states (approval, MFA, CAPTCHA, vault unlock) are reported as human-only boundaries. They are never retried blindly.

**Exit codes:** `0` task run returned; non-zero passthrough from `aside` with triage guidance.

---

### 2.2 repl-evidence-capture.sh

**Purpose:** Deterministic evidence workflow: open a tab, capture a screenshot, verify the artifact by PNG magic bytes.

```bash
./repl-evidence-capture.sh                          # https://example.com, writes ./tmp/ in the REPL session folder
./repl-evidence-capture.sh https://example.org ./tmp/<evidence-dir>
```

**What it verifies:**
- `openTab(url)`, `page.screenshot({ path })` and the file check all run in one `aside repl` evaluation
- The REPL's `fs` global reads the file back. The logged JSON must show a size above 0 and PNG magic `89504e47`
- The call passes `--agent` and `--title`, so the user sees who is using their browser
- The output must carry no error or `[WARN]` line. On 2.x `aside repl` exits 1 when the code throws. The script still checks the output for older builds

**Honest boundaries:** the script does not choose a browser profile, so it runs on the account's first profile. To pick another, list profiles with `aside host profiles` and pass one as `--profile <id>`. A "not bound to a browser profile" error is a binding state, not an auth failure. The script gates on the artifact, not the response.

**Status.** The script ran against Aside 2.26.1206.512 on 2026-12-06 and printed a `PASS` line for an 84,666-byte PNG. Every step runs in one evaluation, because each separate `aside repl` call starts with `page` unset. A one-shot session closes when the command ends, so the file is read back with the REPL's `fs` in the same evaluation. `ASIDE_AGENT_ID` overrides the agent id. The script rejects a `..` segment and any target folder outside `./tmp`. An absolute path fails that check.

**Exit codes:** `0` artifact verified, `1` any step or verification failed.

---

### 2.3 mcp-handshake-probe.sh

**Purpose:** Prove the `aside mcp` stdio transport and refresh the version-pinned tool-inventory fixture. The recorded fixture is [`discovery-fixture-2026-12-06.json`](../references/discovery-fixture-2026-12-06.json).

```bash
./mcp-handshake-probe.sh                 # fixtures → /tmp/aside-mcp-probe
./mcp-handshake-probe.sh ./<fixtures-dir>
```

**What it does:**
- Spawns `aside mcp`, sends JSON-RPC `initialize` → `notifications/initialized` → `tools/list`
- Prints serverInfo, protocol version, and discovered tools (parsed with `jq` when available)
- Flags drift when the inventory differs from the four default tools: `exec`, `repl`, `browser_profiles` and `memory_search`
- Watchdog-kills the child so no server process leaks

**Exit codes:** `0` handshake succeeded; `1` no initialize response (stderr distinguishes a dead stdio child from an unavailable Aside daemon/browser).

---

## 3. COMMON PATTERNS

### Preflight before anything

```bash
command -v aside && aside --version 2>&1 && aside --help 2>&1 > /tmp/aside-help-fixture.txt
```

### Fixture-first flag usage

The command surface is version-pinned. Capture `aside --help` for the installed version before scripting flags. This skill's copy of the help output came from `2.26.1206.512`.

### Artifact-evidence standard

Every artifact needs independent proof: a screenshot is a non-empty PNG-magic file; structured capture must parse and contain a known marker. Transport success is never sufficient.

---

## 4. TROUBLESHOOTING

| Symptom | Fix |
|---|---|
| `aside not found` | Install the CLI with the official installer on macOS or Linux (operator-invoked). Keep `~/.local/bin` on PATH. Windows installs from the Aside app |
| `not bound to a browser profile` | Binding state, not auth: see [`references/troubleshooting.md`](../references/troubleshooting.md) |
| Probe reports inventory drift | Save the new fixture, rediscover, re-evaluate the workflow before invoking |
| Task pauses mid-run | Human-only boundary (approval/MFA/CAPTCHA/vault), act in the Aside app, then resume |

---

## 5. SEE ALSO

- `../SKILL.md`: full rule set and the lane-routing prose
- `../ROUTER.md#3-machine-router`: machine router, intent map, resource map and loading levels
- `../references/aside-cli-reference.md`: verified command surface
- `../references/mcp-wiring.md`: handshake, discovery, registration posture
- `../scripts/doctor.sh`: read-only diagnostics combining these checks
