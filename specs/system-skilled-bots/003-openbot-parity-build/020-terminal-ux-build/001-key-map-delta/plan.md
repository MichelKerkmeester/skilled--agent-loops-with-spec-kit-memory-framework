---
title: "Implementation Plan: Phase 1: key-map-delta"
description: "Plans the key-map delta for the 16 key-changing rows of the terminal UX research: DeepSeek workers write its seven sections, one Fable 5.2 medium review passes it, and the operator's approval through AskUserQuestion is the last gate before any key-changing child of phase 20 opens."
trigger_phrases:
  - "key map delta plan"
  - "phase 20 key map delta plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: key-map-delta

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | None. Markdown documents in this folder, written against the approved key map of `016.004` |
| **Framework** | None. The checks are `rg`, `tail` and `validate.sh` |
| **Storage** | None. No product file, no state file and no new dependency |
| **Testing** | The C1 to C8 checks of `spec.md`, one Fable 5.2 medium review and `validate.sh --strict` |

### Overview
This child writes no product file. It writes `design/key-map.md`, a delta against the approved 84-row key map of `016.004`, holding the key table for the 16 key-changing rows and the five phone items PH-01 to PH-05, the section 6 rulings it reverses, the clash check, the phone table, the label priority, the first-reply decision and the approval record. The proof is C1 printing the 16 row ids, one Fable 5.2 medium review reading `pass` and the last line of the delta reading `| **Approved** | Met |` after the operator answers.

The 16 rows are TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28. No Rust crate, no `cargo test`, no ratatui or crossterm change and no new dependency enters this child, because it changes no product file.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] D2 of the phase holds: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged. The check is `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` printing nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` printing nothing, and `git merge-base --is-ancestor <sha> HEAD` exiting 0 for each unit's merge sha Met at `f5bc7034bd4`: the five acceptance files hold no `Unmet` row, and the merge shas 811950ffaf9, ce58a78e8d9, 92b85c501d1, 64bb8395946 and 31e19203852 are ancestors of HEAD
- [x] The approved map of `016.004` reads `| **Approved** | Met |`, checked by C7 printing `1`. Met: C7 printed `1`
- [x] `Base: <sha>` is written in `implementation-summary.md`. Met: `Base: f5bc7034bd4b50d44f5f00ce89d75939236cb0b6`
- [x] The Measured Behavior checks in `spec.md` have been re-run and still show no delta. Met: `ls` exited 1 and C7 printed `1`

### Definition of Done
- [ ] C1 prints the 16 row ids in order
- [ ] C2, C3 and C4 are confirmed by hand at the review and by the Fable review of REQ-005
- [ ] C5 prints at least `1` and no row reads `fail`
- [ ] C6 prints `| **Approved** | Met |` and the operator's answer is a new Q row in `decision-record.md`
- [ ] C7 prints `1`, so the approved map of `016.004` is unchanged
- [ ] C8 prints `RESULT: PASSED` and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Delta against an approved contract

### Key Components
- **`design/key-map.md`**: the delta in seven sections: 1 the key table `| Today | Key | Context | Action and label | Row |`, 2 the rulings of the approved map it reverses with the one-meaning cases, 3 the clash check against the 84 rows with K1 decided by the operator (search `Esc` first, Q087) and K2 decided in the design, 4 the phone table, 5 the label priority at 46, 100 and 140 columns, 6 the first-reply decision and 7 the approval record, which holds an empty `Struck rows:` line and ends with `| **Approved** | Pending |` until the operator answers (PD-17). The operator approved every row on 2026-12-03 (Q086 to Q089), so the line is empty and the last line reads `| **Approved** | Met |`
- **`design/approval-question.md`**: the per-row approval question, the rows grouped into at most four AskUserQuestion questions with two to four options each, `Approve` and `Strike` among them, and K1 and the first-reply reopening carried as options
- **This folder's `decision-record.md`**: ADR-001 to ADR-006, the decisions taken when the design was written and revised
- **`evidence/review.md`**: the Fable 5.2 medium review rows of the delta, one row per finding, with no row reading `fail` at the close
- **The approved map of `016.004`**: read-only. It stays as it is and stays approved, and its 84 rows are the input to the clash check
- **`decision-record.md`**: holds the operator's answer as a new Q row, written where REQ-006 says
- **The Vibe `deepseek-flash` worker**: writes the seven sections of the delta and the fix commits, one change per brief. The fallback is cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. This run used cli-pi, because `vibe-worker.sh` reads the keychain, which the host rules forbid (ADR-005)
- **The Fable 5.2 medium reviewer**: one pass over the delta before the approval handoff and a narrow re-review per fix commit. No Opus stand-in
- **This folder's docs**: `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md`

### Data Flow
T001 writes sections 1 and 2 from the Targets of the 16 rows and the section 6 rulings of the approved map. T002 writes section 3 by comparing each new key against the 84 rows of that map in the same context, and a clash is listed for the operator and never resolved by the writer. T003 writes sections 4 to 7, whose last line reads `| **Approved** | Pending |`, and T005 writes `design/approval-question.md`. Z2 reviews the delta once and writes `evidence/review.md`, Z3 fixes each finding with a narrow Fable re-review, and T004 puts the delta to the operator through AskUserQuestion. On approve, a Vibe worker sets the approval record and the last line to `| **Approved** | Met |` and adds the Q row. On change requests, the delta is revised, re-reviewed and asked again. Z4 runs the gates and closes.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

This child writes two documents and changes no product file, so the surfaces here are the delta, its review and the two records it reads or writes.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `design/key-map.md` | Owns the key table, the reversed rulings, the clash check and the approval record | create | REQ-001 C1, REQ-002 to REQ-004 C2 to C4, REQ-006 C6 |
| `design/approval-question.md` | Owns the per-row approval question the coordinator asks | create | REQ-009 C9 |
| This folder's `decision-record.md` | Owns ADR-001 to ADR-006 | create | Read at the review |
| `evidence/review.md` | Owns the Fable 5.2 medium review rows of the delta | create | REQ-005 C5 |
| `016.004`'s `design/key-map.md` | Owns the approved 84-row key map the delta is written against | unchanged | REQ-007 C7 prints `1` |
| `decision-record.md` | Holds the operator's answer as a new Q row | update | REQ-006, the Q row names the approval |
| This folder's docs | Hold the plan, the tasks, the acceptance rows, the goal and the summary | update | REQ-008 C8 |
| Every product file | Not a consumer. This child writes none | not a consumer | `git status` shows no product file in the child's commits |

Required inventories:
- Same-class producers: `rg -n '^\| ' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` names the 84 approved rows the clash check reads, and `rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u` names the 16 rows the delta covers.
- Consumers of changed symbols: the six key-changing children of phase 20 read the delta, and each one binds only the keys it lists for its rows, after its last line reads `| **Approved** | Met |`.
- Matrix axes: 16 rows, each with its contexts, against the 84 approved rows in the same context. The required rows are C1 for the row set and C2 to C4 for the key lines, the reversals and the clash check.
- Algorithm invariant: a clash is listed for the operator and never resolved by the writer, and a key line names the row behind it. The adversarial cases are a key that already exists in the same context, a row whose Target names a key the table omits and a review that records a fail before the handoff.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Build, Review, Approval and Close phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001, T002 and T003 in one cli-pi worker slot and T005 in a second: the key table and the reversed rulings, the clash check, sections 4 to 7 ending `\| **Approved** \| Pending \|`, and the approval question | REQ-001 to REQ-004 and REQ-009 |
| W2 | 1 | Z2, one Fable 5.2 medium review of the delta, which writes `evidence/review.md` | REQ-005 |
| W3 | 1 | Z3, one Vibe worker per finding, with a narrow Fable re-review per fix commit | REQ-002 to REQ-005 |
| W4 | 1 | T004, the approval handoff: the coordinator asks the operator through AskUserQuestion with the delta as the question body, and a Vibe worker records the answer | REQ-006 |
| W5 | 1 | Z4, the gates and the close | REQ-007 and REQ-008 |

Z5, the architecture map, does not run, because this child changes no connection between parts. No wave runs a crate worker, because this child writes no product file.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `design/key-map.md` | C1 | The sorted unique row ids print the 16 ids in order |
| REQ-002 | `design/key-map.md` | C2 | Every key a row's Target names has a key-table line with its context, its action and label and its row |
| REQ-003 | `design/key-map.md` | C3 | The eight reversed rulings and rows and the five one-meaning cases are listed. The printable-key rule of line 171 of the approved map, that every printable key is text in a typed line, is among the rulings, and the delta reverses it for `@` at a word start (TX-28) and a backslash before `Enter` (TX-11) |
| REQ-004 | `design/key-map.md` | C4 | Each new key is checked against the 84 approved rows in the same context, and every clash is left for the operator |
| REQ-005 | `evidence/review.md` | C5 | One `fable` and `medium` row reads `pass` and no row reads `fail` |
| REQ-006 | `design/key-map.md` | C6 | The last line reads `\| **Approved** \| Met \|` and the Q row is in `decision-record.md`. The operator approves the delta row by row. A row the operator strikes is removed from the delta and listed as struck in the approval record, and it does not build: its child skips it, closes its REQ and AC rows `Waived` against the same Q row, records the skip and amends the goals that name the row to drop it (PD-17) |
| REQ-007 | `016.004`'s `design/key-map.md` | C7 | The approval line prints `1` |
| REQ-008 | `acceptance-criteria.md` | C8 | `validate.sh --strict` prints `RESULT: PASSED` and no row reads `Unmet` |
| REQ-009 | `design/key-map.md`, `design/approval-question.md` | C9 | The phone items, the phone table, the label priority, the first-reply decision and the approval question are written |

C2, C3 and C4 are hand checks at the review, so they have no command. The rest run from the repository root with `P=specs/system-skilled-bots/003-openbot-parity-build` and `F=$P/020-terminal-ux-build/001-key-map-delta`.

C1, REQ-001. The sorted unique row ids of the delta.

```bash
rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u | tr '\n' ' '
```

Prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 `.

C5, REQ-005. The review rows of the delta.

```bash
rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md
rg -c '\| fail \|$' $F/evidence/review.md
```

The first prints at least `1` and the second prints nothing.

C6, REQ-006. The approval record of the delta.

```bash
tail -n 1 $F/design/key-map.md
```

Prints `| **Approved** | Met |`.

C7, REQ-007. The approval line of the approved map of `016.004`.

```bash
rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md
```

Prints `1`.

C8, REQ-008. Strict validation and the acceptance rows.

```bash
bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict
rg -c '\| Unmet \|' $F/acceptance-criteria.md
```

The first prints `RESULT: PASSED` and the second prints nothing.

C9, REQ-009. The phone items and the approval question.

```bash
for t in PH-01 PH-02 PH-03 PH-04 PH-05 '46 columns' '100 and 140 columns' 'FIRST REPLY' 'PHONE TABLE'; do rg -q -F "$t" $F/design/key-map.md || echo "missing $t"; done
ls $F/design/approval-question.md
```

The first prints nothing and the second exits 0.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 016 with its child 006 merged | Internal | Green | The 16 rows and their Targets are the input to the delta. Met: merged in `31e19203852` |
| 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | Internal | Yellow | D2 of the phase. Without them a shared file could still be in flight, so T000 does not pass |
| The approved map of `016.004` | Internal | Green | The delta is written against its 84 rows and its section 6 rulings. Without it there is no contract to write a delta against |
| The operator's approval | External | Red until T004 asks | No key-changing child of phase 20 opens, so 003 to 007 wait |
| Fable 5.2 medium | External | Green | No review row, so REQ-005 cannot pass. A usage limit stops the review and is reported, with no Opus stand-in |
| Vibe `deepseek-flash` and its fallbacks | External | Green | No worker writes the delta or a fix |
| `validate.sh` | Internal | Green | REQ-008 cannot pass |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a delta that names a row outside the 16, a key line without its row, a clash the writer resolved, or a review that records a fail before the handoff.
- **Procedure**: revert this child's commits in reverse order, newest first. The revert is clean because the child adds no dependency, writes no state file and changes no product file, so the approved map of `016.004` is the only key contract left standing.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Build ──► Review ──► Approval ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | D2 of the phase and the approved map of `016.004` | Build |
| Build | Setup | Review |
| Review | Build | Approval |
| Approval | Review, and the operator's answer through AskUserQuestion | Close, and every key-changing child of phase 20 |
| Close | Approval | The merge into `system-skilled-bots` |
<!-- /ANCHOR:phase-deps -->

---
