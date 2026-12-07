---
title: "Implementation Summary"
description: "Closed state of phase 20.1: the key-map delta is written, passed its Fable review in three rounds and carries the operator's row-by-row approval, Q086 to Q089, with no row struck."
trigger_phrases:
  - "key map delta implementation summary"
  - "phase 20.1 planned state"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-03T09:00:00Z"
    last_updated_by: "020-001-close"
    recent_action: "Recorded the operator approval and closed the unit"
    next_safe_action: "Coordinator merges the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-001-summary"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-key-map-delta |
| **Status** | Complete |
| **Completed** | 2026-12-03 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The delta is written, reviewed and approved. On 2026-12-03 cli-pi workers wrote `design/key-map.md`, `design/approval-question.md` and this folder's `decision-record.md` from the orchestrator's design sheet. Three Fable 5.2 medium rounds read it, the last a pass, and the operator approved every row through AskUserQuestion with no strike (Q086 to Q089 of the 003 `decision-record.md`).

### Phase 1: key-map-delta

The screen follows an approved key map of 84 rows today, and 16 of the 28 rows the terminal UX research passed change or add a key that map does not bind. This child writes the delta the operator approves, so no key-changing child of phase 20 opens on a key the operator has not seen.

`design/key-map.md` holds seven sections: the key table `| Today | Key | Context | Action and label | Row |` with one line per changed or new key for the 16 rows and the five phone items PH-01 to PH-05, the rulings of the approved map it reverses with the one-meaning cases, the clash check with K1 decided by the operator (the search `Esc` acts first, Q087) and K2 decided in the design, the phone table for the Orca mobile app, the label priority at 46, 100 and 140 columns, the first-reply decision and the approval record, which holds an empty `Struck rows:` line with a note that nothing was struck, names Q086 to Q089 and ends with `| **Approved** | Met |`. `design/approval-question.md` groups the rows into four questions of two or three options, with K1 in question 2 and the first-reply reopening in question 4. `evidence/review.md` holds the Fable 5.2 medium review rows of the three rounds. The approved map of `016.004` stays as it is and stays approved.

The 16 rows are TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28. This child writes no product file, so no crate source file, no crate test, no CLI file and no skill doc moves.

### Gates

The gate checks T000 ran on 2026-12-03 at `f5bc7034bd4`, from section 5 of the design sheet.

| Gate | Check | Result |
|------|-------|--------|
| D2, the four 018 units | The acceptance file of 018.013, 018.014, 018.019 and 018.016 holds no `Unmet` row | Met: each count printed nothing (exit 1) |
| D2, the research unit | The acceptance file of 016.006 holds no `Unmet` row | Met: printed nothing (exit 1) |
| D2, the merge shas | `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Met: 811950ffaf9 (018.013), ce58a78e8d9 (018.014), 92b85c501d1 (018.016), 64bb8395946 (018.019) and 31e19203852 (016.006) each exit 0 |
| Measured Behavior | The delta does not exist yet and the approved map of 016.004 still reads `\| **Approved** \| Met \|` | Met: ls exited 1 and the approval line count printed 1 |

The commands, run from the repository root with `P=specs/system-skilled-bots/003-openbot-parity-build`:

```bash
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
git merge-base --is-ancestor <sha> HEAD
```

No crate order applies, because this child writes no product file. The approval gate is this child's own output, so it is not a gate this child waits on.

Base: f5bc7034bd4b50d44f5f00ce89d75939236cb0b6

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` | Created | The delta: the key table, the reversed rulings, the clash check and the approval record |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/approval-question.md` | Created | The per-row approval question the coordinator asks |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/decision-record.md` | Created | ADR-001 to ADR-006, the design-stage decisions |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` | Created | The Fable 5.2 medium review rows of the delta |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Modified | This folder's own docs, filled as the child ran |
| `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` | Modified | Q086 to Q089, the operator's answer, with the verbatim appendix |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md` | Modified | Lines the coordinator authorized: PD-12 and PD-17 at the r2 fix, and lines 85, 141 and 202 at the close, so each line that cites PD-12 also names `ph_NN_` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The design stage ran on 2026-12-03. Wave A ran four cli-pi workers at once on `design/key-map.md`, `design/approval-question.md`, `decision-record.md` and `goal.md`, and wave B ran four on `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md`. The orchestrator diffed both design files against its sheet and ran every verify command. The review, the approval and the close fill the rest.

Design review r1 (Fable medium, REVISE with 0 P0, 3 P1 and 10 P2) was fixed on 2026-12-03 by cli-pi workers from the orchestrator's change sheet, in three waves of file-disjoint briefs. PH-03 became a draft guard, question 1 names where `Shift+Enter` and `Alt+Enter` still send, K1 became options of question 2, K2 was decided and ADR-006 records the first-reply decision.

Re-check r2 (Fable medium, REVISE with 0 P0, 2 P1 and 6 P2) was fixed at `8df940e8af0`, and re-check r3 (Fable medium, PASS with 0 P0, 0 P1 and 2 P2) read that commit. The coordinator then asked the four questions of `design/approval-question.md` as written, and the operator answered `Approve`, `Approve, search Esc first`, `Approve` and `Approve`. The close recorded the answer as Q086 to Q089, decided K1 in the design files, fixed r3's R1 in three lines of the 020 parent `spec.md` and ran the gates. R2 is settled by the K1 answer.

The waves, from `plan.md`:

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001, T002 and T003, one Vibe worker in sequence in one slot: the key table and the reversed rulings, then the clash check, then the approval record ending `\| **Approved** \| Unmet \|` | REQ-001 to REQ-004 |
| W2 | 1 | Z2, one Fable 5.2 medium review of the delta, which writes `evidence/review.md` | REQ-005 |
| W3 | 1 | Z3, one Vibe worker per finding, with a narrow Fable re-review per fix commit | REQ-002 to REQ-005 |
| W4 | 1 | T004, the approval handoff: the coordinator asks the operator through AskUserQuestion with the delta as the question body, and a Vibe worker records the answer | REQ-006 |
| W5 | 1 | Z4, the gates and the close | REQ-007 and REQ-008 |

Z5, the architecture map, does not run, because this child changes no connection between parts. No wave runs a crate worker, because this child writes no product file.

### Deviations

The plan unit wrote these docs from the 020 plan and recorded this deviation from it, with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | REQ-006 writes the operator's answer as a new Q row in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, and section 4 of the design sheet names only the delta, its review and this folder's docs for this child | The row is written where REQ-006 says, and `spec.md` records the gap in its open questions |
| 2 | The workers ran on cli-pi, not Vibe, because `vibe-worker.sh` reads the keychain, which the host rules forbid (ADR-005) | Line 12 of `vibe-worker.sh` calls `security find-generic-password` |
| 3 | The orchestrator made two one-line edits by hand: `line 171` added to section 2 of `design/key-map.md` so AC-003's term check finds it, and CHK-015 left unticked because its pattern matches its own line in `tasks.md` | The AC-003 loop printed `missing line 171` before the edit and nothing after it |
| 4 | The close was written by the orchestrator's own hand, not by cli-pi workers: the Q rows and their appendix, which the coordinator assigned to the orchestrator, and the bookkeeping edits, each of which a brief would have taken longer to write than the edit | `git diff` of the close commit |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: the delta covers the 16 key-changing rows of research.md section 7 and nothing else, and the child opens only on the waits of section 5 of the design sheet | The 16 rows are the ones that change or add a key, so a delta over any other row would bind a key no row changes |
| D2: it adds no key to the product, and a key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | The approved map of 016.004 stays the one record of what the screen binds, and the operator's approval is the gate every key-changing child waits on |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order | This child writes no crate file, so the order binds it only as a wait, and no file is shared with a unit in flight |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file, with cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max` then cli-devin as fallback | The unit brief's executor and cap, so two live workers never write one file |
| D5: one Fable 5.2 medium review of the delta before the approval handoff and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order "Only review with fable from here on out", and a usage limit stops the review and is reported rather than falling back to Opus |
| D6: each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios | This child changes no behaviour, so it adds no test and leaves the gate it found |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The build goal's D1 to D6 stay closed, and the product carries no Anthropic branding, logo or wording |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| C1, REQ-001: the sorted unique row ids of the delta print the 16 ids in order | Passed 2026-12-03: prints the 16 ids in order. |
| C2, REQ-002: every key a row's Target names has a key-table line with its context, its action and label and its row | Passed: Fable r1 confirmed it (What holds item 1), row REQ-002 of `evidence/review.md`. |
| C3, REQ-003: the eight reversed rulings and rows and the five one-meaning cases are listed, and so is the printable-key rule of line 171 of the approved map, that every printable key is text in a typed line, which the delta reverses for @ at a word start (TX-28) and a backslash before Enter (TX-11) | Passed: Fable r1 items 1 and 2 and r2 F11, row REQ-003 of `evidence/review.md`. |
| C4, REQ-004: each new key is checked against the 84 approved rows in the same context, and every clash is left for the operator | Passed: Fable r1 What holds item 3, row REQ-004 of `evidence/review.md`. K1 was the one clash and the operator decided it (Q087). |
| C5, REQ-005: a `fable` and `medium` row reads `pass` and no row reads `fail` | Passed 2026-12-03: the pass count prints 25 and the fail count prints nothing (exit 1). |
| C6, REQ-006: the last line of the delta reads `\| **Approved** \| Met \|`, the Q row is in `decision-record.md`, and the approval record's `Struck rows:` line lists each row the operator struck, and the line stays empty until the operator answers (PD-17) | Passed 2026-12-03: the last line prints `\| **Approved** \| Met \|`, the `**Q row**` line reads `Q086 to Q089` and `Struck rows:` is empty, with a note that nothing was struck. |
| C7, REQ-007: the approval line of the approved map of 016.004 prints `1` | Passed 2026-12-03: prints 1. |
| C8, REQ-008: `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | Passed 2026-12-03: `RESULT: PASSED`, and the Unmet count prints nothing. |
| The crate gate this child found: `cargo fmt --check` and `cargo clippy -D warnings` | Not run. The coordinator barred cargo for this unit, and no crate file changed since `Base:`, so the gate stands as this child found it. |
| No product file changed since `Base:` | Passed 2026-12-03 at the close: git diff --name-only against Base for .skilled/crates/bots-tui, .skilled/bin and .skilled/skills printed nothing. |
| The five goal criteria of `goal.md` | Passed 2026-12-03: each holds and is ticked. |

Every check passes at the close except the crate gate, which was not run.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The delta binds keys, it builds none.** The key-changing children of phase 20 build the approved rows in the crate order of D3, and each writes its own tests, among them the `ph_03_` tests section 1 names.
2. **Two phone facts wait on a real phone.** Whether `More` closes after each key, and so whether the leave-the-app row costs 3 or 4 taps, is 020.009's task T021. ADR-006 also reopens if T021 shows the rail's `Enter` cannot land twice before the ask is drawn.
3. **REQ-006 writes a file the design sheet's file list does not name.** The Q row goes in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, and section 4 of the design sheet names only the delta, its review and this folder's docs. The row is written where REQ-006 says.
4. **No item is left for the operator.** K1 is decided by the operator: the search `Esc` acts first (Q087). K2 is decided: `Ctrl+C` stays unbound in the new modes, where `Esc` closes.
5. **The 020 phase map row is not updated.** Row 1 of the 020 parent's phase map still reads `Pending`, because the close named only three other lines of that file. The coordinator sets it at the merge.
6. **No playbook gap is recorded.** This child changes no behaviour, so it adds no manual testing scenario and has no gap to record. A playbook gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13).
<!-- /ANCHOR:limitations -->

---
