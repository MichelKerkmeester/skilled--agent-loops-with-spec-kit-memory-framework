---
title: "Acceptance Criteria: Phase 16.4: claude-code-ui-parity"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "claude code ui parity acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity"
    last_updated_at: "2026-11-29T20:47:36Z"
    last_updated_by: "016-am2"
    recent_action: "Marked every acceptance row Met with its evidence"
    next_safe_action: "Operator confirms or revises the auto-approved key map"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-claude-code-ui-parity"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16.4: claude-code-ui-parity

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the four variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/004-claude-code-ui-parity; R=$C/research; D=$C/design
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the finished run, When its root config is read, Then it records five iterations, the max-iterations stop policy, the expansive depth mode and the one cli-claude-code executor at Fable 5.2 medium in danger-full-access | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.maxIterations,c.stopPolicy,c.antiConvergence.depthMode,c.executor.kind,c.executor.model,c.executor.reasoningEffort,c.executor.sandboxMode)"` prints `5 max-iterations expansive cli-claude-code claude-fable-5-2 medium danger-full-access`. The config is the run's own record of what it was told to do, so a matching line proves the command ran as planned rather than a similar one Observed 2026-11-30: it printed `5 max-iterations expansive cli-claude-code claude-fable-5-2 medium danger-full-access`. | Met | - |
| AC-002 | REQ-002 | Given the finished run, When its registry and its iteration files are counted, Then both read five | `node -e "const fs=require('fs'),d='$R/';console.log(require('./'+d+'findings-registry.json').metrics.iterationsCompleted,fs.readdirSync(d+'iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length)"` prints `5 5`. The registry counts distinct iteration records in the state log and the directory holds one file per iteration, so two independent counts agreeing at five proves the budget was spent Observed 2026-11-30: it printed `5 5`. | Met | - |
| AC-003 | REQ-003 | Given the finished run, When the dispatch record is read, Then it holds one research row naming cli-claude-code, claude-fable-5-2, medium and five iterations | `rg -c '^\\| research \\| cli-claude-code \\| claude-fable-5-2 \\| medium \\| 5 iterations' $C/implementation-summary.md` prints `1`. The dispatch row is written from the run's own invocation metadata, so its presence proves the research step ran on the named model and effort Observed 2026-11-30: it printed `1`. | Met | - |
| AC-004 | REQ-004 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every UI row has seven filled cells | `rg -c '^\\| ID \\| Opportunity \\| Area \\| Value \\| Cost \\| Evidence \\| Plan seed \\|$' $R/research.md` prints `1`, and `rg -c '^\\| UI-[0-9]{2} \\|([^\\|]*[^\\| ][^\\|]*\\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\\| UI-[0-9]{2} \\|' $R/research.md`. A header match plus a seven-cell match on every UI row proves the table exists in the required shape and that no cell was left empty Observed 2026-11-30: the header count printed `1`, and both row counts printed `32`. | Met | - |
| AC-005 | REQ-005 | Given the ranked table, When each row is read, Then it has a value and a cost, the three labelled parts, a crate citation, a URL for the Claude Code pattern and the 018 child with the key-map flag | `rg -c '^\\| UI-[0-9]{2} \\|([^\\|]+\\|){2} [HML][a-z]+ \\| [SML] \\|' $R/research.md`, `rg -c '^\\| UI-[0-9]{2} \\| Claude Code: [^\\|]*Ours: [^\\|]*Target: [^\\|]*\\|' $R/research.md`, `rg -c '^\\| UI-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*SOURCE: \\.skilled/crates/bots-tui/[^\\|]+:[0-9]' $R/research.md`, `rg -c '^\\| UI-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*https://' $R/research.md` and `rg -c '^\\| UI-[0-9]{2} \\|([^\\|]+\\|){5} 018 child: (001\\|003\\|009\\|013\\|new crate task)\\. Key map: (changes\\|unchanged)\\.' $R/research.md` each print the row count AC-004 printed. Each pattern targets one required field, so five counts equal to the row count prove every row carries all of them Observed 2026-11-30: each of the five printed `32`. | Met | - |
| AC-006 | REQ-006 | Given `research/research.md`, When its citations are counted, Then the crate, the approved key map, the 018 plan and a URL each appear at least once | `rg -c 'bots-tui/' $R/research.md`, `rg -c '003-terminal-screen/' $R/research.md`, `rg -c 'plan-018-fable.md' $R/research.md` and `rg -c 'https://' $R/research.md` each print at least `1`. Each source is a separate pattern, so a non-zero count on all four proves the research read the crate, the approved key map, the 018 plan and the public record Observed 2026-11-30: they printed `74`, `3`, `5` and `67`. | Met | - |
| AC-007 | REQ-007 | Given the ranked table, When its rows are searched for the excluded items, Then no row proposes a desktop app, a research skip list, a browser computer per bot or one bot driving another | `rg -c --include-zero -i '^\\| UI-[0-9]{2} \\|.*(desktop app\\|skip list\\|browser computer\\|starts? another bot\\|queues? another bot\\|schedules? another bot\\|answers? another bot\\|bot-to-bot)' $R/research.md` prints `0`. The pattern matches any row that names an excluded item, so a zero count proves no row proposes one, and the branding and bot-driving questions are read by hand because a regex cannot prove the absence of a design Observed 2026-11-30: it printed `0`, and a read by hand found no copied product wording and no row where one bot drives another. | Met | - |
| AC-008 | REQ-008 | Given `design/interaction-spec.md`, When its headings, frames and row ids are counted, Then it holds the six sections, at least six frames at each size and the same UI ids as the research | `rg -c '^## [1-6]\\. (Approval prompt\\|Prompt box\\|Slash menu\\|Shortcuts help\\|Esc and Ctrl\\+C\\|Status line)$' $D/interaction-spec.md` prints `6`, `rg -c '^Frame: .+ at 80x24$' $D/interaction-spec.md` and `rg -c '^Frame: .+ at 24x8$' $D/interaction-spec.md` each print at least `6`, and `diff <(rg -o '^\\| UI-[0-9]{2} ' $R/research.md \\| sort -u) <(rg -o '^\\| UI-[0-9]{2} ' $D/interaction-spec.md \\| sort -u)` prints nothing and exits 0. The heading count proves the six sections, the frame counts prove both sizes are drawn, and the diff proves the spec covers exactly the rows the research found Observed 2026-11-30: the counts printed `6`, `15` and `11`, and the diff printed nothing and exited 0. | Met | - |
| AC-009 | REQ-009 | Given `design/key-map.md`, When its table, its last line and its coverage are read, Then it holds the one key table, ends with the approved row and names every row that changes the key map | `rg -c '^\\| Key \\| Context \\| Action \\| Source \\|$' $D/key-map.md` prints `1`, `tail -n 1 $D/key-map.md` prints `\\| **Approved** \\| Met \\|`, and `node -e "const fs=require('fs');const r=fs.readFileSync('$R/research.md','utf8'),k=fs.readFileSync('$D/key-map.md','utf8');console.log([...r.matchAll(/^\\| (UI-[0-9]{2}) \\|.*Key map: changes/gm)].map(m=>m[1]).filter(i=>!k.includes(i)).length)"` prints `0`. The header count proves the one key table, the last line proves the approval state, and the node count proves no row that changes the key map was left out Observed 2026-11-30: the header count printed `1`, the last line is the Approved row reading Met, and the coverage check printed `0`. | Met | - |
| AC-010 | REQ-010 | Given `design/review.md` and the dispatch record, When the verdict lines and the two rows are counted, Then the record ends with exactly one `Final verdict: PASS` and both the spec and the review rows are present | `rg -c '^Final verdict: PASS$' $D/review.md` prints `1` and `rg -c '^Final verdict: ' $D/review.md` prints `1`, and `rg -c '^\\| spec \\| agent \\| fable \\| high \\|' $C/implementation-summary.md` and `rg -c '^\\| review \\| opus-high \\| opus \\| high \\|' $C/implementation-summary.md` each print `1`. One match on the verdict line and one on the verdict prefix prove the record ends with a single PASS, and the two dispatch rows prove the spec and the review ran on the named models Observed 2026-11-30: both verdict counts printed `1`, and the spec and review rows each printed `1`. | Met | - |
| AC-011 | REQ-011 | Given `design/key-map.md` and the dispatch record, When the approval rows are counted, Then the key map dates its approval and the record holds the approval row | `rg -c '^\\| \\*\\*Approved on\\*\\* \\| 2026-' $D/key-map.md` prints `1`, and `rg -c '^\\| approval \\| cli-mistral-vibe \\| deepseek-flash \\| max \\|' $C/implementation-summary.md` prints `1`. A dated approval row plus the approval dispatch row proves the operator's answer was recorded and that the step which recorded it ran Observed 2026-11-30: both counts printed `1`. The approval is an auto-decision of the top orchestrator, open for the operator to confirm. | Met | - |
| AC-012 | REQ-012 | Given the working tree after the close, When its changes are listed, Then none sits outside `016-improvement-research/` | `rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' <(git status --porcelain)` prints `0`. The count excludes every path under the phase parent, so a zero proves the child wrote nothing outside it Observed 2026-11-30: it printed `0`. | Met | - |
| AC-013 | REQ-013 | Given this folder at the close, When strict validation runs, Then it passes and no row still reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\\| Unmet \\|' $C/acceptance-criteria.md` prints nothing. Strict validation is the packet's own gate and the Unmet count is the closure gate, so both passing proves the folder is well formed and every row is closed Observed 2026-11-30: strict validation printed `RESULT: PASSED`, and the count of unmet rows printed nothing. | Met | - |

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

**Closeable:** Yes

Every row is Met. The key map approval is an auto-decision of the top orchestrator under the operator's overnight standing order, open for the operator to confirm or revise.
<!-- /ANCHOR:closure -->
