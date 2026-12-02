---
title: "Acceptance Criteria: Phase 19.2: synthesis"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "synthesis acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis"
    last_updated_at: "2026-12-02T22:15:00Z"
    last_updated_by: "019-002-close"
    recent_action: "Closed the child, every row is Met"
    next_safe_action: "Merge the child, then open 003-improvements-build"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-002-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 19.2: synthesis

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-01
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the three variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/019-performance-audit; C1=$N/001-measure-and-audit; C=$N/002-synthesis; R=$C/research
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given child 001, When its registries and acceptance file are read, Then it has closed with thirteen iterations, one of them Fable's | `node -e "const d='./$C1/research/';console.log(require(d+'findings-registry.json').metrics.iterationsCompleted,require(d+'lineages/fable/findings-registry.json').metrics.iterationsCompleted)"` prints `13 1`, and `rg -c '\| Unmet \|' $C1/acceptance-criteria.md` prints nothing Observed 2026-12-02 at the close: The `node` printed `13 1` and the `rg` printed nothing with exit 1. | Met | - |
| AC-002 | REQ-002 | Given the head the re-measure runs on, When the 018 code units are checked, Then every one of them has merged | `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, and `git merge-base --is-ancestor "$(rg -o -r '$1' '^\| 018.009 follow-up \| ([0-9a-f]{11}) \|' $C/implementation-summary.md)" HEAD` exits 0 Observed 2026-12-02 at the close: The loop printed nothing and `git merge-base` exited 0 for `aada42b8ac7`. | Met | - |
| AC-003 | REQ-003 | Given `scratch/remeasure.md`, When its case ids and runs are read, Then it holds every case of 001's baseline at three runs or more | `node -e "const f=p=>[...new Set(require('fs').readFileSync(p,'utf8').split('\n').map(l=>l.split(' ')).filter(c=>c[0]===String.fromCharCode(124)&&/^[a-z0-9-]+$/.test(c[1])).map(c=>c[1]))].sort().join();console.log(f('$C1/scratch/baseline.md')===f('$C/scratch/remeasure.md'))"` prints `true`, `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|' $C/scratch/remeasure.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [1-9][0-9]* \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $C/scratch/remeasure.md`, and `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [12] \|' $C/scratch/remeasure.md` prints nothing Observed 2026-12-02 at the close: The `node` printed `true`, the two counts printed `62` and `62`, and the last `rg` printed nothing with exit 1. | Met | - |
| AC-004 | REQ-004 | Given the dispatch record, When it is read, Then it names the Opus medium synthesis and the fresh Fable medium review exactly as passed | `rg -c -e '^\| synthesis \| [^\|]+ \| opus \| medium \|' -e '^\| review \| opus-high \| opus \| high \|' -e '^\| review \| fable-medium \| fable \| medium \|' $C/implementation-summary.md` prints `2` Observed 2026-12-02 at the close: Printed `2`. | Met | - |
| AC-005 | REQ-005 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every `PF-` row has seven filled cells | `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| PF-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| PF-[0-9]{2} \|([^\|]*[^\| ][^\|]*\|){6}$' $R/research.md` prints the same number Observed 2026-12-02 at the close: Printed `1`, `13` and `13`. | Met | - |
| AC-006 | REQ-006 | Given the ranked table, When each row is read, Then its area, value and cost are in range and its evidence names the re-measure | `rg -c -e '^\| PF-[0-9]{2} \|[^\|]+\| runtime \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| jobs \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| screen \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| suites \| [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c '^\| PF-[0-9]{2} \|([^\|]+\|){4}[^\|]*remeasure' $R/research.md` each print the row count AC-005 printed Observed 2026-12-02 at the close: Printed `13` and `13`, the row count of AC-005. | Met | - |
| AC-007 | REQ-011 | Given the ranked table, When its rows are searched for the excluded items and for one bot driving another, Then no row matches | `rg -c --include-zero -i -e '^\| PF-[0-9]{2} \|.*desktop app' -e '^\| PF-[0-9]{2} \|.*skip list' -e '^\| PF-[0-9]{2} \|.*browser computer' -e '^\| PF-[0-9]{2} \|.*another bot' -e '^\| PF-[0-9]{2} \|.*bot-to-bot' $R/research.md` prints `0`, and each row is read by hand at the close Observed 2026-12-02 at the close: Printed `0`. All thirteen rows were read by hand at the close. Each one changes how the runtime, a listener, the screen or a suite loads, waits or reads. PF-04, PF-08 and PF-09 touch listeners and the drain and add no caller to either. None lets a bot start, queue, schedule or answer another bot, and none reopens D1 to D6 of the build goal. | Met | - |
| AC-008 | REQ-007 | Given `research/peer-review.md`, When its verdict lines are counted, Then it ends with one final verdict and that verdict is PASS | `rg -c '^Final verdict: PASS$' $R/peer-review.md` prints `1`, and `rg -c '^Final verdict: ' $R/peer-review.md` prints `1` Observed 2026-12-02 at the close: Printed `1` and `1`. | Met | - |
| AC-009 | REQ-008 | Given `research/research.md` and the parent decision record, When the approval lines are read, Then the approved rows and their decision are recorded | `rg -c -e '^Approved rows: none$' -e '^Approved rows: PF-[0-9]{2}(, PF-[0-9]{2})*$' -e '^Decision: Q[0-9]{3}$' $R/research.md` prints `2`, and `rg -c "^\| $(rg -o -r '$1' '^Decision: (Q[0-9]{3})$' $R/research.md) \|" $P/decision-record.md` prints `1` Observed 2026-12-02 at the close: Printed `2` and `1`, for Q081. | Met | - |
| AC-010 | REQ-009 | Given the working tree after the close, When its changes are listed, Then none sits outside this folder apart from the one decision-record entry and generated metadata | `rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/decision-record[.]md$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/[a-z-]+[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/[a-z-]+[.]json$' <(git status --porcelain)` prints `0` Observed 2026-12-02 at the close: Printed `0`. | Met | - |
| AC-011 | REQ-010 | Given this folder after the close, When strict validation runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. The `SOURCE_TAGS` rule in that run also checks every `[SOURCE: path:line]` tag under `research/` Observed 2026-12-02 at the close: Printed `RESULT: PASSED`, with every `[SOURCE: path:line]` tag resolving. | Met | - |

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

Every row is Met. Each Verification cell names the evidence observed on 2026-12-02.
<!-- /ANCHOR:closure -->
