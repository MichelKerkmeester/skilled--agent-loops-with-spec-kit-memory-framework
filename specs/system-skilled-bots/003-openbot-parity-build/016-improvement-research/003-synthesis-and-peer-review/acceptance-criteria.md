---
title: "Acceptance Criteria: Phase 16.3: synthesis-and-peer-review"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "synthesis and peer review acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review"
    last_updated_at: "2026-11-29T14:31:28Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-synthesis-and-peer-review"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16.3: synthesis-and-peer-review

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review`
**Level:** 2
**Status:** Draft
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the three variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/003-synthesis-and-peer-review; R=$C/research
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the two research children this synthesis reads, When the close is checked, Then both merged registries read their full iteration counts and neither child's acceptance criteria holds an unmet row | `node -e "const d='specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/',g=p=>require('./'+d+p+'/findings-registry.json').metrics.iterationsCompleted;console.log(g('001-app-and-logic-improvements/research'),g('001-app-and-logic-improvements/research/lineages/fable'),g('002-workflow-triggers-and-authoring/research'),g('002-workflow-triggers-and-authoring/research/lineages/fable'))"` prints `15 5 20 5`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/acceptance-criteria.md` prints nothing. This is the gate on every other row: the synthesis reads two closed runs or it does not start | Unmet | - |
| AC-002 | REQ-002 | Given the synthesis and the peer review, When the dispatch record is read, Then it holds one row for the synthesis and one for the review, each with the model and effort exactly as passed | `rg -c -e '^\| synthesis \| [^\|]+ \| fable \| high \|' -e '^\| review \| opus-high \| opus \| high \|' $C/implementation-summary.md` prints `2`. The synthesis agent's model is `fable` at `high`. The reviewer is the `opus-high` agent, model `opus` at `high`. A revision pass and a re-check add their own rows when they ran | Unmet | - |
| AC-003 | REQ-003 | Given `research/research.md`, When its Recommendations table is counted, Then it has the one header row, every row has seven filled cells and both id prefixes appear | `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| (IO\|WF)-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| (IO\|WF)-[0-9]{2} \|([^\|]*[^\| ][^\| ]*\|){6}$' $R/research.md` prints the same number. `rg -c '^\| IO-[0-9]{2} \|' $R/research.md` and `rg -c '^\| WF-[0-9]{2} \|' $R/research.md` each print at least `1`, so both runs reach the one ranking. How many rows the table holds is a finding of the synthesis, so the row is a relation and not a number | Unmet | - |
| AC-004 | REQ-004 | Given the ranked table, When each row is read, Then it has a value of High, Medium or Low, a cost of S, M or L and at least one citation in its Evidence cell | `rg -c '^\| (IO\|WF)-[0-9]{2} \|([^\|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md` prints the row count AC-003 printed, and `rg -c -e '^\| (IO\|WF)-[0-9]{2} \|([^\|]+\|){4}[^\|]*SOURCE: [^\|]+:[0-9]' -e '^\| (IO\|WF)-[0-9]{2} \|([^\|]+\|){4}[^\|]*https?://' $R/research.md` prints the same count. AC-003's seven-cell count proves only that every cell, the Plan seed cell included, holds at least one character other than a space. Whether each plan seed names its scope, its files and its first acceptance check is read by hand at the close | Unmet | - |
| AC-005 | REQ-005 | Given `research/peer-review.md`, When its verdict lines are counted, Then it ends with exactly one `Final verdict: PASS` after at most one revision pass and one re-check | `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1`, and `rg -c '^Final verdict: ' $R/peer-review.md` prints `1`. The record holds a findings table with `PR-` ids, then one `Verdict:` line, then after a revision pass one `Re-check verdict:` line. A `Final verdict: FAIL` holds this child for the operator | Unmet | - |
| AC-006 | REQ-006 | Given the working tree after the synthesis and the review, When its changes are listed, Then none sits outside this folder apart from the generated metadata of `016-improvement-research/` and of the build parent | `ls $R/research.md` exits 0, so the synthesis has happened, and `rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata\|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata\|description)[.]json$' <(git status --porcelain)` prints `0`. The input is a process substitution rather than a shell pipe, so the cell holds no pipe and the command runs as written. The reviewer has write tools, so its brief limits it to `R/peer-review.md` and this row checks the tree | Unmet | - |
| AC-007 | REQ-007 | Given this folder after the synthesis, the review and the close, When strict validation runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. The `SOURCE_TAGS` rule in that run also checks that every `[SOURCE: path:line]` tag under `research/` resolves | Unmet | - |
| AC-008 | REQ-008 | Given the ranked table, When its rows are searched for a reopened decision or one bot driving another, Then no row reopens D1 to D6 and no row lets a bot start, queue, schedule or answer another bot | `rg -c --include-zero -i '^\| (IO\|WF)-[0-9]{2} \|.*(desktop app\|skip list\|browser computer\|starts? another bot\|queues? another bot\|schedules? another bot\|answers? another bot\|bot-to-bot)' $R/research.md` prints `0`, and each row is also read by hand at the close, because a regex cannot prove the absence of a design. D1 to D6 stay frozen: no desktop app, no research skip list and no browser computer per bot. The child-write bar stays: no recommendation may let a bot start, queue, schedule or answer another bot | Unmet | - |
| AC-009 | REQ-009 | Given `research/research.md`, When its citations are counted, Then both research runs appear | `rg -c '001-app-and-logic-improvements/research/' $R/research.md` and `rg -c '002-workflow-triggers-and-authoring/research/' $R/research.md` each print at least `1`. One ranking across both runs is the point of this child, so a synthesis that cites one run has not read the other | Unmet | - |
| AC-010 | REQ-010 | Given the ranked table and both children's tables, When a change proposed by two child rows is traced, Then it appears once, under the higher-ranked id, and the other id is named in its Evidence cell | Read by hand at the close against `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research/research.md` and `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/research.md`. No command proves a merge, so the operator's read closes this row. A row that drops a child row without a stated reason fails it | Unmet | - |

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

AC-001 is unmet until children 001 and 002 close, and every other row waits on the synthesis and review that AC-001 gates.
<!-- /ANCHOR:closure -->
