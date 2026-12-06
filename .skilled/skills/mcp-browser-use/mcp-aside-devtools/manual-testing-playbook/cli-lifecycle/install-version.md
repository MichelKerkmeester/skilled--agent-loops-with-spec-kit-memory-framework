---
title: "ASD-001 -- Install + version check"
description: "This scenario validates aside CLI presence for `ASD-001`. It focuses on confirming `command -v aside` resolves and `aside --version` returns a 2.x version string."
version: 1.0.2.0
---

# ASD-001 -- Install + version check

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-001`.

---

## 1. OVERVIEW

This scenario validates that the `aside` binary is installed and reports a version. It is the entry gate for every other scenario in the playbook.

The expected answer is a 2.x build. `aside --version` printed `2.26.1206.512` on 2026-12-06. Aside installs on macOS and Linux, on arm64 or x64. Windows installs from the Aside app.

### Why This Matters

The whole packet is version-pinned: the command surface, flag spellings, and MCP tool inventory all key off the installed version. Without a confirmed binary and a captured version string, no other scenario's evidence is interpretable.

A 1.x build no longer matches this packet. A 1.x version fails the check instead of starting the run.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-001` and confirm the expected signals without contradictory evidence.

- Objective: Verify `command -v aside` returns a path and `aside --version 2>&1` returns a 2.x version string.
- Real user request: `"Is Aside set up on this machine? What version?"`
- Prompt: `Confirm the aside CLI is installed and report its version.`
- Expected execution process: presence check, version capture, no installs.
- Platform: macOS or Linux on arm64 or x64. Windows installs from the Aside app.
- Expected signals: non-empty binary path. A version string that names a 2.x build.
- Desired user-visible outcome: A short report quoting the binary path and version with a PASS verdict.
- Pass/fail: PASS if both signals hold. FAIL if the binary is absent, if `--version` errors, or if the version names the 1.26 line.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Confirm the aside CLI is installed and report its version.`

### Commands

1. `bash: command -v aside`
2. `bash: aside --version 2>&1`

### Expected

- Step 1: prints a path. The installer places the shim at `~/.local/bin/aside`.
- Step 2: prints a version string for a 2.x build. `aside --version` printed `2.26.1206.512` on 2026-12-06.

### Evidence

Capture both command outputs verbatim. Save the version string as the fixture key for every other scenario in this run. The two outputs hold a path and a version, so both can go in the report. A run records the version its own machine prints.

### Pass / Fail

- **Pass**: path returned AND a 2.x version string.
- **Fail**: binary absent, `--version` errors, or the version names the 1.26 line. Report CLI_MISSING with the install wrapper `bash scripts/install.sh` as guidance. Do not install.

### Failure Triage

1. If absent but `~/.local/bin/aside` exists, treat it as a PATH issue. Report it and do not modify shell profiles inside the scenario.
2. If truly absent, cross-reference ASD-014 (missing binary) for the diagnosis contract. Installation is operator-invoked only.
3. If the version names the 1.26 line, report CLI_OUTDATED. `aside update` installs the newest release and `aside --update` is its shortcut. Both stay operator-invoked.
4. If the installer rejects the platform, report UNSUPPORTED_PLATFORM. The CLI installer supports macOS and Linux on arm64 or x64. Windows installs from the Aside app under `Settings > Developers`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | Command surface, options and the build the surface was captured from |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | CLI_MISSING, CLI_OUTDATED and UNSUPPORTED_PLATFORM recovery |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` | Automated equivalent of this check |

---

## 5. SOURCE METADATA

- Group: CLI LIFECYCLE
- Playbook ID: ASD-001
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `cli-lifecycle/install-version.md`
