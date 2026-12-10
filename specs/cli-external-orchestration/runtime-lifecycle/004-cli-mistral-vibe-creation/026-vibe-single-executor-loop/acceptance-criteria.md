---
title: "Acceptance Criteria: Phase 26: vibe-single-executor-loop"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "vibe single executor loop acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/026-vibe-single-executor-loop"
    last_updated_at: "2026-12-10T17:12:11Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-026-vibe-single-executor-loop"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 26: vibe-single-executor-loop

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/026-vibe-single-executor-loop
**Level:** 2
**Status:** Complete
**Date:** 2026-12-10
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. When a row repeats a review until no P0 or P1 is left, name a round cap and the exit for a round that makes no progress in the same row. GOOD: review again after each fix, at most 3 rounds, and a round whose P1 count does not fall stops with its findings kept as follow-ups. WEAK: review again until a round reports 0 active P1. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a `vibe` stub that answers 3.2.1, When `dispatch-iteration.cjs --executor cli-mistral-vibe --model deepseek-flash --spec-folder packet` runs, Then the child gets the builder's `--prompt-file`, `--output-dir` and `--model deepseek-flash` and a home holding `hooks.toml` | `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration.vitest.ts:1110` cell 'runs a finished iteration from the artifact folder with a rendered home, then removes it' passes: the stub sees `--model deepseek-flash` and `homeHadHooks` true | Met | - |
| AC-002 | REQ-002 | Given the same run, When the child starts, Then its cwd is the artifact folder, `VIBE_SPEC_FOLDER` is absolute, `AI_SESSION_CHILD=1`, `SYSTEM_SPEC_GATE_DISABLED=1`, `SPECKIT_DIST_AUTO_REBUILD=0`, and after exit no `vibe-home`, `vibe-output` or `vibe-prompt.txt` remains | `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration.vitest.ts:1110` passes: cwd is the realpath of the artifact folder, the env matches all four keys, `VIBE_SPEC_FOLDER` is absolute and `leftoverRunEntries` is empty, with a read-only plugin folder in the home | Met | - |
| AC-003 | REQ-003 | Given a clean exit whose `export.json` says exit code 1 and `interrupted`, When the dispatch settles, Then the state log holds a `dispatch_failure` row naming `outcome interrupted` | `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration.vitest.ts:1132` cell 'records a clean exit whose export is not finished as a dispatch failure' passes: the state log holds `dispatch_failure` and `outcome interrupted` | Met | - |
| AC-004 | REQ-004 | Given both workflow YAMLs, When the branch contract test reads `if_cli_mistral_vibe`, Then it calls the dispatcher with `--spec-folder` and no live file names `refuse-single-vibe` | `.skilled/skills/system-deep-loop/runtime/tests/unit/executor-branch-contract.vitest.ts:184` cell 'routes the cli-mistral-vibe branch through dispatch-iteration.cjs in both workflows' passes. `rg -n 'refuse-single-vibe' --glob '!specs/**' .` prints only that cell's negative assertion | Met | - |
| AC-005 | REQ-005 | Given the runtime package, When the whole suite and the typecheck run, Then every file passes and `tsc` exits 0 | `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs:717` is covered by the full run: `npx vitest run --no-coverage` printed 240 files passed, 4164 passed and 11 skipped (baseline 4162 and 11), exit 0. `npm run typecheck` exit 0 | Met | - |
| AC-006 | REQ-006 | Given the docs outside `specs/` and changelogs, When searched for the fan-out-only wording, Then no Vibe line remains | `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:192` now names the single-executor path. `rg -n 'fan-out only\|only as a fan-out' --glob '!specs/**' --glob '!**/changelog/**' . \| rg -i vibe` printed nothing, exit 1 | Met | - |
| AC-007 | REQ-002 | Given the live `vibe 3.2.1` and the sign-in key, When one review iteration runs on `deepseek-flash`, Then it writes its iteration record with no `dispatch_failure` row | `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs:717` (`runMistralVibe`) dispatched Barter 010 generation 6 iteration 4 on `vibe --model deepseek-flash` from this checkout's dispatcher. `review/deep-review-state.jsonl` line 13 is its iteration record and `rg -c dispatch_failure` finds 0 rows. The cleanup then crashed with `ENOTEMPTY`, so no containment report ran. That crash is fixed and covered by the AC-002 cell | Met | - |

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

Every criterion is met with observed evidence.
<!-- /ANCHOR:closure -->
