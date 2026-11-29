---
title: "Acceptance Criteria: Phase 16: improvement-research"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "improvement research acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research"
    last_updated_at: "2026-11-29T10:05:32Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-016-improvement-research"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16: improvement-research

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research`
**Level:** 2
**Status:** Draft
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the two variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; R=$P/016-improvement-research/research
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given phase 015 on `system-skilled-bots`, When the run is about to start, Then 015's findings registry reads 0 P0 and 0 P1 and 015's folder validates | `node -e "const s=require('./$P/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/015-deep-review --strict` prints `RESULT: PASSED`. This is the gate on every other row: the research reads the final reviewed code or it does not start | Unmet | - |
| AC-002 | REQ-002 | Given the run's config and the dispatch record, When both are read, Then the config records the native executor, the iteration cap and the stop policy, and the record holds five dispatches as `@deep-research` on `fable` at `medium` | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.executor.kind,c.maxIterations,c.stopPolicy)"` prints `native 5 max-iterations`, and `rg -c '^\| [1-5] \| fable \| medium \|' $P/016-improvement-research/implementation-summary.md` prints `5`. The native config carries no model, so the Dispatches table in `implementation-summary.md` is the one record of the model and the effort, each row written from the Agent tool's own `model` and `effort` parameters as passed | Unmet | - |
| AC-003 | REQ-003 | Given the finished run, When its state is read, Then it holds five distinct iteration records, five iteration files and a complete config | `node -e "const f=require('fs');console.log(new Set(f.readFileSync('$R/deep-research-state.jsonl','utf8').split('\n').filter(Boolean).map(JSON.parse).filter(r=>r.type==='iteration').map(r=>r.run??r.iteration)).size)"` prints `5`, `ls $R/iterations/iteration-001.md $R/iterations/iteration-002.md $R/iterations/iteration-003.md $R/iterations/iteration-004.md $R/iterations/iteration-005.md` exits 0, and `node -e "console.log(require('./$R/deep-research-config.json').status)"` prints `complete`. The count is of distinct run values, because a redispatched iteration can write a second record for one run | Unmet | - |
| AC-004 | REQ-004 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every row has seven filled cells | `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| IO-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| IO-[0-9]{2} \|([^\|]*[^\| ][^\|]*\|){6}$' $R/research.md` prints the same number. How many rows the table holds is a finding of the research, so the row is a relation and not a number | Unmet | - |
| AC-005 | REQ-005 | Given the ranked table, When each row is read, Then it has a value, a cost, at least one citation and a plan seed | `rg -c '^\| IO-[0-9]{2} \|([^\|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c -e '^\| IO-[0-9]{2} \|([^\|]+\|){4}[^\|]*SOURCE: [^\|]+:[0-9]' -e '^\| IO-[0-9]{2} \|([^\|]+\|){4}[^\|]*https?://' $R/research.md` each print the row count AC-004 printed. AC-004's seven-cell count proves only that every cell, the Plan seed cell included, holds at least one character other than a space. Whether each plan seed names its scope, its files and its first acceptance check is read by hand at the close | Unmet | - |
| AC-006 | REQ-006 | Given the working tree after the run, When its changes are listed, Then none sits outside `016-improvement-research/` apart from the parent's generated `graph-metadata.json` and `description.json` | `ls $R/research.md` exits 0, so the run has happened, and `rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/graph-metadata\.json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/description\.json$' <(git status --porcelain)` prints `0`. The input is a process substitution rather than a shell pipe, so the cell holds no pipe and the command runs as written | Unmet | - |
| AC-007 | REQ-007 | Given this folder after the run and the close, When strict validation runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/016-improvement-research --strict` prints `RESULT: PASSED`. The `SOURCE_TAGS` rule in that run also checks that every `[SOURCE: path:line]` tag under `research/` resolves | Unmet | - |
| AC-008 | REQ-008 | Given `research/research.md`, When its citations are counted, Then each of the three sources appears | `rg -c 'context/OpenBot-main/' $R/research.md`, `rg -c 'https?://' $R/research.md`, `rg -c '013-manual-testing-scenarios/' $R/research.md` and `rg -c '015-deep-review/' $R/research.md` each print at least `1` | Unmet | - |
| AC-009 | REQ-009 | Given the ranked table, When its rows are searched for the excluded items, Then no row proposes a desktop app, a research skip list or a browser computer per bot | `rg -c --include-zero -i -e '^\| IO-[0-9]{2} \|.*desktop app' -e '^\| IO-[0-9]{2} \|.*skip list' -e '^\| IO-[0-9]{2} \|.*browser computer' $R/research.md` prints `0` | Unmet | - |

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

**Closeable:** No

AC-001 is unmet until phase 015 merges into `system-skilled-bots`, and every other row waits on the research run that AC-001 gates.
<!-- /ANCHOR:closure -->
