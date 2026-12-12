---
title: "Acceptance Criteria: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "native mcp migration advisory acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-code-mode/004-native-mcp-migration-advisory"
    last_updated_at: "2026-12-11T17:29:33Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-native-mcp-migration-advisory"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `004-native-mcp-migration-advisory`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-11
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. When a row repeats a review until no P0 or P1 is left, name a round cap and the exit for a round that makes no progress in the same row. GOOD: review again after each fix, at most 3 rounds, and a round whose P1 count does not fall stops with its findings kept as follow-ups. WEAK: review again until a round reports 0 active P1. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a temp repo whose seven project configs each hold `code_mode` plus one extra server, When the scanner unit suite runs, Then each runtime's case reports its extra server and never `code_mode` | `node --test` on the scanner suite, run unsandboxed 2026-12-12 after the last fix: 24 pass, 0 fail, including the per-runtime project-shape case | Met | - |
| AC-002 | REQ-002 | Given this machine's user configs, When `node .skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs --runtime claude` and `--runtime codex` run from the repo root, Then the first names `figma-remote` and the second names `computer-use` and `node_repl` | Live runs 2026-12-11: `--runtime claude` names figma-remote (~/.claude.json); `--runtime codex` JSON names node_repl and computer-use (~/.codex/config.toml) | Met | - |
| AC-003 | REQ-003 | Given a native server whose family matches a `.utcp_config.json` manual and one that matches none, When the scanner runs, Then the first is labeled `duplicate` and the second `candidate` | Labeling unit case passes, including `figma-remote` labeled duplicate of a `figma` manual and `figmatic` kept candidate; live Claude run labels `figma-remote` duplicate of `figma` | Met | - |
| AC-004 | REQ-004 | Given only `code_mode` in every config, When the runner runs for each runtime, Then Claude, Codex, Devin, Pi and OpenCode print nothing and Cursor prints only `{"permission":"allow"}` with no `agent_message`, the envelope its existing session-start hook returns; given one extra server, Then stdout holds one block that names it and says to ask the user before moving anything | Empty-HOME Claude run printed 0 bytes; Cursor with nothing to report printed `{"permission":"allow"}`; one-server runs print one block ending with the ask-first line | Met | - |
| AC-005 | REQ-005 | Given one extra server, When each adapter runs, Then Claude prints the text on stdout, Codex and Devin print JSON with `hookSpecificOutput.additionalContext`, Cursor prints JSON with `agent_message`, Pi calls `pi.sendMessage` with `display: false` and OpenCode pushes onto `output.system` | Claude stdout text; Codex and Devin `hookSpecificOutput.additionalContext`; Cursor `agent_message` (fixture run); Pi fake-pi run sent one message with `display: false`; OpenCode v2-bridge run pushed one system entry on the first event of a session | Met | - |
| AC-006 | REQ-006 | Given a malformed config and a scanner that throws, When each adapter runs, Then it exits 0 with no advisory, and no native config or `.utcp_config.json` changes | Malformed JSON and malformed TOML unit cases pass, including a bad assignment before any server table; `git diff --quiet` over all native MCP configs and `.utcp_config.json` exits 0 | Met | - |
| AC-007 | REQ-007 | Given `--decline figma-remote` ran once, When the Claude runner runs again, Then `figma-remote` is no longer named and the declined list under `.skilled/skills/.state/` holds only the name | After `--decline figma-remote` the Claude run printed 0 bytes and declined.json held only the name; state file gitignored and removed | Met | - |
| AC-008 | REQ-008 | Given `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1`, and separately `SYSTEM_HOOKS_DISABLED=1`, When the runner runs with an extra server present, Then stdout is empty | Env `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1` and `SYSTEM_HOOKS_DISABLED=1` each 0 bytes; the same switch in hook-flags.env gave 0 bytes after the runner fix, 795 without it | Met | - |
| AC-009 | REQ-009 | Given the new `hook-registry.json` entry, When `sync-hook-registrations.cjs` writes and then runs with `--check`, Then the check exits 0 and the four hook files carry the binding | `sync-hook-registrations.cjs --check`: PASS, 4 files match the 37-hook registry, 23 Pi extensions resolve | Met | - |
| AC-010 | REQ-010 | Given a native server configured by URL, When the scanner labels it, Then the advisory adds the `mcp-remote` note | figma-remote advisory carries the mcp-remote note; URL-server unit case passes | Met | - |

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

Every row is Met with observed evidence.
<!-- /ANCHOR:closure -->
