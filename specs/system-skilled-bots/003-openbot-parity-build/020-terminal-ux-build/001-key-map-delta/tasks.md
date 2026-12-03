---
title: "Tasks: Phase 1: key-map-delta"
description: "Nine tasks that write the key-map delta for the 16 key-changing rows, review it on Fable 5.2 medium and stop at the operator's approval handoff."
trigger_phrases:
  - "key map delta tasks"
  - "phase 20 key map delta tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: key-map-delta

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

A finished task is ticked by replacing the space inside its box with an `x`.

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output (REQ-00N)`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/001-key-map-delta
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes, and it fails today for every `tx_` prefix, because `rg -c 'fn tx_' $CR` finds nothing at `31e19203852` (exit 1). This child writes no product file, so it runs no `ct` check and it leaves the crate gate it found as it is.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm the D2 gates are open and the Measured Behavior gap still shows, then write `Base: <sha>` (the output of `git rev-parse HEAD`) and each unit's merge sha under `### Gates` in `$F/implementation-summary.md`, with the `git merge-base --is-ancestor <sha> HEAD` result beside it. It re-runs the two Measured Behavior checks of `spec.md`: the delta does not exist yet and the approved map of 016.004 still reads `| **Approved** | Met |`. If a check no longer shows the gap, stop and report. Verify: `for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing, `rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md` prints nothing, `ls $F/design/key-map.md` prints `No such file or directory` (exit 1), `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1` and `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha (REQ-007). Done 2026-12-03: `Base: f5bc7034bd4b50d44f5f00ce89d75939236cb0b6`, every `Unmet` count printed nothing, `ls` exited 1, C7 printed `1` and the five merge shas are ancestors of HEAD.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Write sections 1 and 2 of the delta from the design sheet: the frontmatter, the intro naming the approved map of 016.004, which stays as it is and stays approved, the PH-01 to PH-05 table and the approve-guard note, the key table `| Today | Key | Context | Action and label | Row |` with one line per changed or new key, and the rulings it reverses with the one-meaning cases and the printable-key rule of line 171 of the approved map (`$F/design/key-map.md`). Verify: `rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u | tr '\n' ' '` prints the 16 ids (REQ-001), and REQ-002 is the hand check the Z2 review records.
- [x] T002 [W1] Write section 3, the clash check, in the same slot: each new key against the 84 rows of the approved map in the same context, with K1 left open for the operator and K2 decided in the design, with its reason (`$F/design/key-map.md`). Verify: `rg -c '^## [1-7][.] ' $F/design/key-map.md` prints `7` (REQ-004), and REQ-004's substance is the hand check the Z2 review records.
- [x] T003 [W1] Write sections 4 to 7 in the same slot: the phone table, the label priority at 46, 100 and 140 columns, the first-reply decision and the approval record, which holds an empty `Struck rows:` line and ends with `| **Approved** | Pending |` until the operator answers (`$F/design/key-map.md`, PD-17). Verify: `tail -n 1 $F/design/key-map.md` prints `| **Approved** | Pending |` and the C9 loop of `spec.md` prints nothing (REQ-006, REQ-009).
- [x] T005 [W1] Write the per-row approval question the coordinator asks: the rows grouped into at most four questions, each with the options `Approve` and `Strike` (`$F/design/approval-question.md`, PD-17). Verify: `rg -c '^### Question [1-4]$' $F/design/approval-question.md` prints `4` (REQ-009).
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z2 (Fable 5.2 medium, one pass) Read the delta against the nine REQ rows of `spec.md`, the build goal's D1 to D6, every D-row of this child and the section 6 rulings of the approved map. Write `$F/evidence/review.md`, creating the folder, with rows `| Finding | Where | Model | Effort | Verdict |`, one row per finding, each ending `| fable | medium | pass |` or `| fail |`. No Opus stand-in: a Fable usage limit stops the review and is reported. Verify: `ls $F/evidence/review.md` exits 0 (REQ-005). Done 2026-12-03: Fable medium r1 at `79a86ad0408` returned revise 0/3/10, recorded with the later rounds in `evidence/review.md`.
- [x] Z3 (Vibe, one worker per file group) One commit per finding, revising the delta. Fable 5.2 medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing and `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` (REQ-005). Done 2026-12-03: two fix commits, `bfb386da517` and `8df940e8af0`, each re-read by a narrow Fable medium re-check, the last of them a pass. The pass count prints 25 and the fail count prints nothing.
- [x] T004 HANDOFF (coordinator, then Vibe) The coordinator asks the operator through AskUserQuestion with `$F/design/approval-question.md`, and the operator approves it row by row. On approve, a Vibe worker sets the approval record and the last line to `| **Approved** | Met |` and adds the answer as the next free Q row in `$P/decision-record.md` and names it on the approval record's `**Q row**` line. On a partial approval a Vibe worker removes each struck row's key lines from the delta, lists the struck rows on the `Struck rows:` line, records the answer in the Q row and sets the last line to `| **Approved** | Met |`. The children skip the struck rows and close them `Waived`, and the goals that name them are amended (PD-17). On change requests, the delta is revised, re-reviewed by Z3 and asked again (`$F/design/key-map.md`, `$P/decision-record.md`). Verify: `tail -n 1 $F/design/key-map.md` prints `| **Approved** | Met |` and the `**Q row**` line of `$F/design/key-map.md` names a Q id (REQ-006). Done 2026-12-03: the operator approved all four questions with no strike (Q086 to Q089). The last line prints `| **Approved** | Met |` and the `**Q row**` line reads `Q086 to Q089`.
- [x] Z4 (Orchestrator) Run the gates, mark each acceptance row `Met` with its evidence, write `$F/implementation-summary.md` and set the 020 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-008). Done 2026-12-03: every acceptance row is Met and validate strict prints `RESULT: PASSED`. The 020 phase map row 1 status is left for the coordinator, because the close named only three other parent lines.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 2 | T001, T002 and T003 in one cli-pi worker slot, because all three write `design/key-map.md`, and T005 in a second | REQ-001 to REQ-004 and REQ-009 |
| W2 | 1 | Z2, one Fable 5.2 medium review of the delta, which writes `evidence/review.md` | REQ-005 |
| W3 | 1 | Z3, one Vibe worker per finding, with a narrow Fable re-review per fix commit | REQ-002 to REQ-005 |
| W4 | 1 | T004, the approval handoff: the coordinator asks the operator through AskUserQuestion and a Vibe worker records the answer | REQ-006 |
| W5 | 1 | Z4, the gates and the close | REQ-007 and REQ-008 |

The executor is Vibe `deepseek-flash` at max, a failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot. Z5 does not run, because this child changes no connection between parts. This run used cli-pi, because `vibe-worker.sh` reads the keychain (ADR-005).

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] `rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u | tr '\n' ' '` prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 `.
- [x] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] `tail -n 1 $F/design/key-map.md` prints `| **Approved** | Met |` and the `**Q row**` line of `$F/design/key-map.md` names a Q id.
- [x] `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
- [x] No product file changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- .skilled/crates/bots-tui .skilled/bin .skilled/skills` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the 16 key-changing rows, the seven decisions, the nine REQ rows and the files.
- **Plan**: `plan.md` holds the delta's seven sections, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the nine acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map for the ten children and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
- **Approved map**: `$P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` holds the 84 approved rows the delta is written against, and it stays as it is.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows, of which the 16 key-changing ones are this child's input.
- **Decision record**: `$P/decision-record.md` holds the operator's answer as its next free Q row.
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks the close. A P1 item needs a recorded reason to stay open. A P2 item may defer with its reason written in `implementation-summary.md`.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000's checks passed and `Base: <sha>` is written: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-002 [P0] The D2 gates are open: the four 018 acceptance files and the 016.006 acceptance file hold no `Unmet` row, and each unit's merge sha is an ancestor of `HEAD`.
- [x] CHK-003 [P0] The Measured Behavior gap still shows before T001: `ls $F/design/key-map.md` prints `No such file or directory` (exit 1) and `rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
- [x] CHK-004 [P1] The seven decisions are read before the first write: `rg -c '^\| D[1-7] \|' $F/spec.md` prints `7`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-005 [P0] No product file changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- .skilled/crates/bots-tui .skilled/bin .skilled/skills` prints nothing. Met 2026-12-03 at the close: it printed nothing.
- [ ] CHK-006 [P0] The crate gate this child found is still green: `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0 and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0. Not run at the close: the coordinator barred cargo for this design-only unit, and CHK-005 shows no crate file changed since `Base:`, so the gate stands as this child found it.
- [x] CHK-007 [P1] The delta names no row outside the 16: `rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u | wc -l` prints `16`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-008 [P0] REQ-001 passes: the sorted unique row ids print the 16 ids in order.
- [x] CHK-009 [P0] REQ-005 passes: a `fable` and `medium` row reads `pass` and no row reads `fail`.
- [x] CHK-010 [P0] REQ-006 passes: `tail -n 1 $F/design/key-map.md` prints `| **Approved** | Met |` and the `**Q row**` line of `$F/design/key-map.md` names a Q id.
- [x] CHK-011 [P0] REQ-007 passes: the approval line of the approved map prints `1`.
- [x] CHK-012 [P0] REQ-008 passes: validate strict prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
- [x] CHK-013 [P1] REQ-002, REQ-003 and REQ-004 are hand checks, and each has a row in `$F/evidence/review.md`. REQ-003's row also names the printable-key rule of line 171 of the approved map, that every printable key is text in a typed line, which the delta reverses for `@` at a word start (TX-28) and a backslash before `Enter` (TX-11). Met: rows REQ-002, REQ-003 and REQ-004 of `evidence/review.md`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z3.

- [x] CHK-014 [P0] Every finding of Z2 has a row in `$F/evidence/review.md`, and no row reads `fail`: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Met: every r1 and r2 finding has a row, and the fail count prints nothing.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-015 [P0] No key or token sits in `$F`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY[=]' $F` prints nothing. The bracket keeps the pattern from matching its own line. Met 2026-12-03 at the r2 fix: it printed nothing and exited 1.
- [x] CHK-016 [P1] No network call, no credential and no product file, so NFR-S01 holds: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD -- .skilled` prints nothing. Met 2026-12-03 at the close: it printed nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-017 [P0] `spec.md`, `plan.md` and `tasks.md` name the same nine REQ ids: `rg -c '^\| REQ-00[1-9] \|' $F/spec.md` prints `9`. Met: it prints 9.
- [x] CHK-018 [P1] The operator's answer is a new Q row in `$P/decision-record.md`, and the approval record names it. Met: Q086 to Q089, named on the `**Q row**` line.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-019 [P1] Only the files the Files list names changed: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE"..HEAD` lists only `$F/design/key-map.md`, `$F/evidence/review.md`, this folder's docs and `$P/decision-record.md`. Met 2026-12-03 with one authorized addition: the diff also lists the 020 parent `spec.md` (the PD-12 and PD-17 lines and the three `ph_NN_` lines the coordinator named) and its `graph-metadata.json`, which strict validation keeps in step.
- [x] CHK-020 [P2] `$F/scratch/` holds only `.gitkeep`, because this child writes no working note. Met: `ls -A` prints `.gitkeep` only.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 13 | 12/13 |
| P1 Items | 6 | 6/6 |
| P2 Items | 1 | 1/1 |
| Tasks | 9 | 9 of 9 done |
| REQ rows | 9 | 9 of 9 done |
| Acceptance rows | 9 | 9 of 9 done |

**Verification Date**: 2026-12-03, at the close. CHK-006 stays open because cargo was not run (see its line).
<!-- /ANCHOR:summary -->

---
