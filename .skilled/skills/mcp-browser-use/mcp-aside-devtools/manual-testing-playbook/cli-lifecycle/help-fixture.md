---
title: "ASD-002 -- Help fixture capture"
description: "This scenario validates version-pinned command-surface capture for `ASD-002`. It focuses on saving `aside --help` output as a fixture and confirming the documented command groups and run flags."
version: 1.0.3.0
---

# ASD-002 -- Help fixture capture

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-002`.

---

## 1. OVERVIEW

This scenario captures the installed `aside` command surface as a fixture. It asserts that every documented command group is present. It records the run flags that the installed build prints.

Not yet run on 2.26.1206.512. The expected help below is transcribed from `aside-cli-reference.md`, which holds the command surface of that build.

### Why This Matters

The Aside command surface is version-pinned evidence. The 1.26 line had four subcommands (`account`, `exec`, `repl`, `mcp`) and a global `--session` flag. Build `2.26.1206.512` adds ten command groups (`session`, `host`, `login`, `logout`, `memory`, `history`, `skills`, `guide`, `settings`, `update`) and drops `--session`. The model flags did not change. `-m, --model` and `-p, --provider` both still exist. Another build may differ again. The fixture is the packet's authority for flag spellings. Scripting flags from memory is a hard rule violation.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-002` and confirm the expected signals without contradictory evidence.

- Objective: Save `aside --version`, `aside --help` and subcommand help as fixtures. Confirm every documented command group is present. Record the option spellings actually present.
- Real user request: `"What can the aside CLI on this machine actually do?"`
- Prompt: `Capture the installed aside command surface as a fixture and list its subcommands and top-level options.`
- Expected execution process: capture the build string, capture help to a file, grep the command group names, transcribe the options.
- Expected signals: a non-empty version fixture, a non-empty help fixture, every documented command group named and the run flags recorded verbatim.
- Desired user-visible outcome: The fixture paths plus a verbatim group and option list with a PASS verdict.
- Pass/fail: PASS if both fixtures save and every documented command group is present. FAIL if help errors or a documented command group is missing (record it as version drift).

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture the installed aside command surface as a fixture and list its subcommands and top-level options.`

### Commands

1. `bash: aside --version 2>&1 | tee /tmp/aside-version-fixture.txt`
2. `bash: aside --help 2>&1 | tee /tmp/aside-help-fixture.txt`
3. `bash: grep -E "session|host|login|logout|memory|history|skills|guide|settings|update" /tmp/aside-help-fixture.txt`
4. `bash: aside mcp --help 2>&1 | tee /tmp/aside-mcp-help-fixture.txt`

### Expected

- Step 1: a non-empty build string, saved beside the help fixture so the surface stays pinned to a build.
- Step 2: non-empty help text saved. It names the command groups `exec`, `repl`, `mcp`, `session`, `host`, `account`, `login`, `logout`, `memory`, `history`, `skills`, `guide`, `settings` and `update`. It also lists the run flags `--account`, `--agent`, `--effort`, `--host`, `--incognito`, `--json`, `-m, --model`, `-p, --provider`, `--permission`, `--profile`, `-s, --speed`, `--timeout`, `--title`, `--update` and `-V, --version`.
- Step 3: every command group name in the grep pattern is present in the output.
- Step 4: `aside mcp --help` lists its mode flags `--memory` and `--computer-use` plus `--app`. It also lists `--account`, `--host`, `--incognito` and `--profile`, which every run lane accepts. No `--session` flag appears anywhere in the fixture.

### Evidence

- The fixture file paths and their contents. The build string from `aside --version` sits beside them.
- A note that the installed help shows both `-m, --model` and `-p, --provider`. Record any other spelling the build prints.
- Help text holds no user data, so it can go into the report whole. Keep memory, history and credential output out of it.

### Pass / Fail

- **Pass**: both fixtures saved, `aside --version` reported a build and every documented command group is present.
- **Fail**: help errors or a documented command group is missing. Record it as version drift and update the packet docs before relying on the surface.

### Failure Triage

1. A documented command group is missing: compare `aside --version` against `2.26.1206.512`. A different build needs the reference docs re-baselined.
2. Help prints only `account`, `exec`, `repl` and `mcp`. It may also print a `--session` flag. Either signal means the install is on the 1.26 line. That is `CLI_OUTDATED` in `troubleshooting.md`. Report the version and ask. `aside update` is operator-invoked and is never run from a test.
3. `aside mcp --help` gains or loses a mode flag: record it. The server-mode table in `aside-cli-reference.md` and `mcp-wiring.md` is then stale for this build.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | Command surface this fixture validates |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | Error taxonomy behind the version-drift triage |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Probe record behind the 2.x claims, with what was run and what was not |

---

## 5. SOURCE METADATA

- Group: CLI LIFECYCLE
- Playbook ID: ASD-002
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `cli-lifecycle/help-fixture.md`
