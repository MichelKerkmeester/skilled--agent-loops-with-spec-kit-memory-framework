---
title: "Implementation Summary"
description: "Planned state of phase 20.1: the key-map delta, its Fable review and the operator's approval are planned and nothing has run yet."
trigger_phrases:
  - "key map delta implementation summary"
  - "phase 20.1 planned state"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the phase"
    next_safe_action: "Run tasks.md from T000"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-001-summary"
      parent_session_id: null
    completion_pct: 0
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
| **Status** | In Progress |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The design is written. On 2026-12-03 cli-pi workers wrote `design/key-map.md`, `design/approval-question.md` and this folder's `decision-record.md` from the orchestrator's design sheet. The Fable review, the operator's row-by-row approval and the close are still to come.

### Phase 1: key-map-delta

The screen follows an approved key map of 84 rows today, and 16 of the 28 rows the terminal UX research passed change or add a key that map does not bind. This child writes the delta the operator approves, so no key-changing child of phase 20 opens on a key the operator has not seen.

`design/key-map.md` holds seven sections: the key table `| Today | Key | Context | Action and label | Row |` with one line per changed or new key for the 16 rows and the five phone items PH-01 to PH-05, the rulings of the approved map it reverses with the one-meaning cases, the clash check with K1 left open for the operator and K2 decided, the phone table for the Orca mobile app, the label priority at 46, 100 and 140 columns, the first-reply decision and the approval record, which holds an empty `Struck rows:` line and ends with `| **Approved** | Pending |`. `design/approval-question.md` groups the rows into four questions of two or three options, with K1 in question 2 and the first-reply reopening in question 4. `evidence/review.md` will hold the Fable 5.2 medium review rows. The approved map of `016.004` stays as it is and stays approved.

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
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` | Planned | The Fable 5.2 medium review rows of the delta |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Planned | This folder's own docs, filled as the child runs |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The design stage ran on 2026-12-03. Wave A ran four cli-pi workers at once on `design/key-map.md`, `design/approval-question.md`, `decision-record.md` and `goal.md`, and wave B ran four on `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md`. The orchestrator diffed both design files against its sheet and ran every verify command. The review, the approval and the close fill the rest.

Design review r1 (Fable medium, REVISE with 0 P0, 3 P1 and 10 P2) was fixed on 2026-12-03 by cli-pi workers from the orchestrator's change sheet, in three waves of file-disjoint briefs. PH-03 became a draft guard, question 1 names where `Shift+Enter` and `Alt+Enter` still send, K1 became options of question 2, K2 was decided and ADR-006 records the first-reply decision.

The waves to come, from `plan.md`:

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
| C2, REQ-002: every key a row's Target names has a key-table line with its context, its action and label and its row | Not run. It is a hand check at the review. |
| C3, REQ-003: the eight reversed rulings and rows and the five one-meaning cases are listed, and so is the printable-key rule of line 171 of the approved map, that every printable key is text in a typed line, which the delta reverses for @ at a word start (TX-28) and a backslash before Enter (TX-11) | Not run. It is a hand check at the review. |
| C4, REQ-004: each new key is checked against the 84 approved rows in the same context, and every clash is left for the operator | Not run. It is a hand check at the review. |
| C5, REQ-005: a `fable` and `medium` row reads `pass` and no row reads `fail` | Not run. `evidence/review.md` does not exist yet. |
| C6, REQ-006: the last line of the delta reads `\| **Approved** \| Met \|`, the Q row is in `decision-record.md`, and the approval record's `Struck rows:` line lists each row the operator struck, reading `Struck rows: none` until the operator answers (PD-17) | Not run. The operator has not been asked. |
| C7, REQ-007: the approval line of the approved map of 016.004 prints `1` | Passed 2026-12-03: prints 1. |
| C8, REQ-008: `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | Not run. Every acceptance row reads `Unmet` today. |
| The crate gate this child found: `cargo fmt --check` and `cargo clippy -D warnings` | Not run. This child changes no product file, so it leaves the gate it found. |
| No product file changed since `Base:` | Passed 2026-12-03: git diff --name-only against Base for .skilled/crates/bots-tui, .skilled/bin and .skilled/skills printed nothing. |
| The five goal criteria of `goal.md` | Not run. Each fails today, because nothing has run. |

C1, C7 and the product-file check pass at the design handoff. C2 to C6 and C8 wait on the Fable review, the operator's answer and the close.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The design waits on review and approval.** The delta is written, and the Fable review, the operator's answer and the close are still to come, so no key-changing child of phase 20 can open yet.
2. **The operator's answer is the last gate.** Until T004 asks through AskUserQuestion and the answer lands as a Q row, the last line of the delta reads `| **Approved** | Pending |` and 003 to 007 wait.
3. **REQ-006 writes a file the design sheet's file list does not name.** The Q row goes in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, and section 4 of the design sheet names only the delta, its review and this folder's docs. The row is written where REQ-006 says.
4. **One item is left for the operator.** K1: which `Esc` acts first on the Chat tab when search results are open after a drill, asked as two options of question 2. K2 is decided: `Ctrl+C` stays unbound in the new modes, where `Esc` closes.
5. **Fable usage.** A Fable 5.2 usage limit stops the review and is reported, with no Opus stand-in, so REQ-005 waits.
6. **No playbook gap is recorded.** This child changes no behaviour, so it adds no manual testing scenario and has no gap to record. A playbook gap goes under Known Limitations here, owned by the operator, and into the closing `### Playbook gaps` note of 020's parent `spec.md`, because 018.016 has merged before 020 starts (PD-13).
<!-- /ANCHOR:limitations -->

---
