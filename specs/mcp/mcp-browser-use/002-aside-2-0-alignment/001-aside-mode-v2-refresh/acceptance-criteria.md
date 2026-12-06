---
title: "Acceptance Criteria: Phase 1: aside-mode-v2-refresh"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "aside mode v2 refresh acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/001-aside-mode-v2-refresh"
    last_updated_at: "2026-12-06T09:29:49Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-aside-mode-v2-refresh"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: aside-mode-v2-refresh

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `002-aside-2-0-alignment/001-aside-mode-v2-refresh`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the installed CLI 2.26.1206.512, When `scratch/probes/command-check.sh` compares every `aside` subcommand named in `SKILL.md` and the CLI reference with the help output, Then it prints `missing=0` | `bash scratch/probes/command-check.sh` printed `checked=39 missing=0` and exited 0. `specs/mcp/mcp-browser-use/002-aside-2-0-alignment/001-aside-mode-v2-refresh/scratch/probes/command-check.sh:116` | Met | - |
| AC-002 | REQ-002 | Given the rewritten `SKILL.md`, When ripgrep searches it for `--session <id>` and for `tools/list` returned exactly, Then both searches print nothing and `aside session resume` is present | `rg -c` for `--session <id>` and for `returned exactly` on `SKILL.md` each printed nothing. The `aside session resume` count printed 2. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:94` | Met | - |
| AC-003 | REQ-003 | Given a signed-in Aside app, When `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` runs, Then it exits 0 and its output names `browser_profiles`, `repl`, `memory_search` and `exec` | The doctor exited 0 and printed a `Discovered tool:` line for each of the four names. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh:105` | Met | - |
| AC-004 | REQ-004 | Given the mode folder, When its version is read, Then `SKILL.md` says `version: 2.0.0.0` and `changelog/v2.0.0.0.md` exists | `rg -c "^version: 2.0.0.0"` printed 1 and `ls` printed `changelog/v2.0.0.0.md`. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:5` | Met | - |
| AC-005 | REQ-005 | Given the parity table in `SKILL.md`, When its console and network rows are read, Then they name `page.console.logs()` and the request and response events as working on 2.26.1206.512 and keep `page.context` as undefined | `SKILL.md` lines 233 to 236 name `page.console.logs()` and the request and response events as recorded and `page.context` as undefined. `scratch/probes/repl-probe.out` holds the run. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:233` | Met | - |
| AC-006 | REQ-006 | Given the mode's `SKILL.md` and references, When ripgrep searches them, Then each of `session steer`, `memory search`, `history search`, `skills show`, `subProfiles`, `host use`, `--permission`, `--incognito`, `--agent` and `--computer-use` is found | `rg -l` per term found each of the ten terms in two or more of `SKILL.md` and the references. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:95` | Met | - |
| AC-007 | REQ-007 | Given the mode's core files, When ripgrep lists files that name 1.26.626.1517, Then every hit describes it as the earlier build | The T016 search printed four lines in two reference files, each naming it as the earlier build. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md:122` | Met | - |
| AC-008 | REQ-008 | Given `scripts/install.sh`, When `bash -n` runs and the file is searched, Then the syntax check exits 0, the platform gate accepts Linux and the pinned digest equals `scratch/probes/installer.sha256` | `bash -n` exited 0. Line 69 accepts `Darwin` and `Linux`. `INSTALLER_SHA256` on line 14 equals the digest in `scratch/probes/installer.sha256`. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh:69` | Met | - |
| AC-009 | REQ-009 | Given the new fixture, When `python3 -m json.tool` reads it, Then it exits 0 and the file names the four default tools | `python3 -m json.tool` exited 0 and the file names `exec`, `repl`, `browser_profiles` and `memory_search`. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json:8` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every row is Met with evidence observed on 2026-12-06.
<!-- /ANCHOR:closure -->
