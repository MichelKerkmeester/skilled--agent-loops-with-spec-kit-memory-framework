---
title: "Tasks: Phase 9: visual-redesign"
description: "The tasks of the visual redesign: the design and its mockups, the parent amendments after 020.008 merges, the approval handoff, eighteen build rows and the phone check."
trigger_phrases:
  - "visual redesign tasks"
  - "phase 20 visual redesign tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 9: visual-redesign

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
F=$N/009-visual-redesign
```

`ct <prefix>` prints at least `1` when at least one test whose name holds the prefix passes. No `vr_` test exists at `5642c84f779`, so every `vr_` check fails until Phase 3.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Write `Base: ce58a78e8d9` under `### Gates` in `$F/implementation-summary.md` and confirm the before set has 87 emulated PNGs. Verify: `ls $N/008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 (Orchestrator) Write the design sheet with DV-01 to DV-26, the palette, the glyphs, the frame grammar, the four areas, the 53 tagged frames and the VR rows. Verify: `rg -c '^\| DV-[0-9]{2} \|' $F/design/visual-spec.md` prints `26` once T002 lands.
- [x] T002 [W1] Vibe writes `$F/design/visual-spec.md` from the sheet. Verify: REQ-001 and REQ-002 print `4`, `12` and `7`, and `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Pending |`.
- [x] T003 [W1] Vibe writes `$F/design/mockups/frames.md` and `$F/design/mockups/build.py` and runs it, so the 53 frames become `.ans`, `.txt` and `.png` and `compare.html` pairs each with its before shot. Verify: REQ-003 and REQ-004.
- [x] T004 [W1] Vibe writes `$F/spec.md` and `$F/plan.md`. Verify: REQ-005 prints `18` (version 2, before VR-19 made it `19`).
- [x] T005 [W1] Vibe writes `$F/tasks.md`, `$F/acceptance-criteria.md`, `$F/goal.md` and `$F/implementation-summary.md`. Verify: `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $F` prints `RESULT: PASSED`.
- [x] T006 (Orchestrator) Open every rendered PNG and compare it with the sheet. Verify: the result is a row under `### Gates` in `$F/implementation-summary.md`.
- [x] T011 (Orchestrator) Rewrite the design as version 2 toward Orca and for the Orca mobile terminal. Verify: REQ-001 and REQ-002 print `4`, `12` and `7`.
- [x] T012 Frames M01 to M53 rendered. Verify: REQ-003 and REQ-004.
- [x] T013 Resolve every Orca path the design cites at the pin, and read the cited lines of each part visual-spec.md section 16 lifts. Verify: every path resolves under `specs/system-skilled-bots/context/orca-main`. The line content is spot-read, not exhaustive.
- [x] T014 Docs rewritten to match. Verify: REQ-005 prints `18` (version 2, before VR-19 made it `19`).
- [x] T015 Answer the review of version 2: redraw the frames it named, reword the sidebar and status lines, fix the citations and improve the empty space of M05, M07 and M09. Verify: REQ-003 and REQ-004, and every changed PNG is looked at.
- [x] T016 Round of 2026-12-02 evening: fix the four P2 of the re-check, carry the operator's mascot answer, retake 020.008's before set at the merge `5fef2225ede` (87 emulated and 7 window shots), render all 53 frames again and look at every after PNG and every before PNG `compare.html` uses. Verify: REQ-003, REQ-004 and REQ-005.
- [x] T017 (Orchestrator) Read Claude Code's screen shapes into research/claude-code-shapes.md and the version 2 PNGs for what reads as vibecoded (visual-spec.md section 18). Verify: `rg -c '^[|] CC-[0-9]{2} [|]' $F/research/claude-code-shapes.md` prints `18`.
- [x] T018 (Orchestrator) Draw version 3: 55 frames in SF Mono Medium 15 at line height 1 with the unit's own renderer, and retake the before set (87 emulated and 7 window shots) in the same face. Verify: REQ-003, REQ-004 and `ls $F/captures/before/emulated/*.png | wc -l` prints `87`.
- [x] T019 Vibe writes spec.md, plan.md, goal.md, tasks.md, acceptance-criteria.md and implementation-summary.md to match version 3. Verify: REQ-005 prints `19`.
- [x] T020 [VR-19] The current app's screenshots in the skill folder with the README link, in their own commit. Verify: REQ-021.
- [x] T022 (Orchestrator) Answer the Fable review of version 3: fix the three P1, the thirteen P2 and what still read as vibecoded, draw all 58 frames again and look at each changed PNG. Verify: REQ-003 and REQ-004 print `58`.
- [x] T023 (Orchestrator) Synthesize the 10-iteration deep review of version 3 into `$F/review/review-report.md`, answer its findings and the eight P2 of the Fable re-read in one round, draw the changed frames again and write `$F/design/operator-pairs.md`. Verify: REQ-003 and REQ-004 print `58`.
- [x] T007 [W3] Merge the integration head the coordinator names (`b4ee6a8b259`), then amend the 020 parent: phase map rows 9 and 10, ten children wherever stated, PD-1's order (019.003, then 020.010 cut 1, then 020.009, then 020.002 to 020.007, then 020.010 cut 2, Q084 and Q085), the shared-files rows for the files 009 and 010 write, 020.010's golden line as PD-23, the objective in `goal.md` at `packet_budget=ok`, and the waits of 020.010 cut 1, 020.009, 020.002 and 020.010 cut 2. Amend 020.001's spec scope with the four open items of visual-spec.md section 11.3, OX-13 (fewer footer labels) and a note that the approve guard is already made (Q082). Amend PD-5, so `light` keeps `needs_you` on the attention role, puts no blue on a quiet state and gives the band of the operator's turn its light pair, and PD-6 with TX-03 of 020.004, so `d` opens the chat fields as a docked panel at every width, because Chat has no side column. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED`.
- [x] T008 [W3] Amend the 003 parent `spec.md`: row 20 names ten children, 020.010 cut 1 waits for 019.003 merged (or a PD-15 escape clause) and its approval line Met, 020.009 waits for 020.010 cut 1 merged and its approval line Met, 020.002 waits for 020.009 merged and 020.010 cut 2 waits for 020.007 merged. The 003 goal counts stay 20, 20, 20 and 19. Amend 020.008 as an operator amendment, so its after set is also copied to the skill folder: D2, REQ-007, AC-007, the goal criterion, plan and tasks. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P --strict` prints `RESULT: PASSED`.
- [x] T009 [W3] Add Q075 to Q078 and Q082 to Q085 to `$P/decision-record.md` in the format of Q066 to Q069, with the verbatim appendix. Verify: `rg -c '^### Q0(7[5-8]|8[2-5])$' $P/decision-record.md` prints `8`, and once T007 and T008 land every check of REQ-022 passes (REQ-022).
- [x] T100 (Phase 3 start) Write `Build base: <sha>` under `### Gates`. Verify: `sed -n 's/^Build base: //p' $F/implementation-summary.md` prints a sha.
The W4 rows build in the order of the Build rows of spec.md, not in task number order: T101, then T102 to T104 in one commit, T105, T106, T107, T114, T108, T109, T110, T115, T116, T111, T112, T113, T117 and T119.
- [x] T101 [W4] VR-01: Palette roles, tier rule, status shapes, tile and glyphs of visual-spec.md sections 3 and 4 as values, with an ASCII stand-in for every new glyph. Lifts Orca hue values, shapes and the tile colour, so it writes the Orca section (MIT, Copyright (c) 2026 Lovecast Inc., the pin and the lifted paths of visual-spec.md section 16). Files, tests and breaks: the VR-01 row of spec.md. Verify: `ct vr_01_` prints at least `1` (REQ-008), and the three checks of REQ-016 pass (REQ-016).
- [x] T102 [W4] VR-02: Five chrome rows of section 5 and `body_rows` as `rows - 5`. Files, tests and breaks: the VR-02 row of spec.md. Verify: `ct vr_02_` prints at least `1` (REQ-008).
- [x] T103 [W4] VR-03: Top bar and tab underline of section 7, with its narrow fitting order and the empty right side beside a sidebar. Lifts the foreground tab line. Files, tests and breaks: the VR-03 row of spec.md. Verify: `ct vr_03_` prints at least `1` (REQ-008, REQ-010).
- [x] T104 [W4] VR-04: Status row priority, the notice `● N need you`, the working text that gives way to `Activity read <age>` and the footer's left margin of section 8. Lifts the words of the needs-you line. Files, tests and breaks: the VR-04 row of spec.md. Verify: `ct vr_04_` prints at least `1` (REQ-008).
- [x] T105 [W4] VR-05: Footer lines of section 8: both lines muted whole, labels unchanged. Files, tests and breaks: the VR-05 row of spec.md. Verify: `ct vr_05_` prints at least `1` (REQ-008).
- [x] T106 [W4] VR-06: List panes of section 10: captions in counts without the tab's name, muted group headings, ages at the row's end, the second line of a needs-you row, the three Inbox groups with no tile, selection by bold `❯`, as many blank rows between groups as fit, from the top, with one left under the list and no heading last without a row. Lifts the row and heading anatomy. Files, tests and breaks: the VR-06 row of spec.md. Verify: `ct vr_06_` prints at least `1` (REQ-008).
- [x] T107 [W4] VR-07: The detail text as the bot page of sections 6 and 10, with no border: tile, name and now line on one line, the ask, the facts as one muted block with times relative first and then a short local date, no id, no file path and no empty or zero value, on Routines no line the selected row already shows, Activity and Upcoming rows each under its heading, beside the list from 100 columns on the three list tabs and never on Chat. Lifts the section order and its words. Files, tests and breaks: the VR-07 row of spec.md. Verify: `ct vr_07_` prints at least `1` (REQ-008).
- [x] T108 [W4] VR-08: Empty, loading, error, stale and filter bodies with the title where the first row would stand and no centring, the bots list under an empty Activity below sidebar width in the sidebar's two-line form while every bot fits, and first run as plain lines from the top left. Lifts the empty list's words and the list of what each tab holds. Files, tests and breaks: the VR-08 row of spec.md. Verify: `ct vr_08_` prints at least `1` (REQ-008).
- [x] T109 [W4] VR-09: Chat as one column at every width (section 10): the operator's turn as a band behind its text, the reply as text after `•` with one muted line after it, the operator's facts as one muted line under the band with an age only and no clock time or date, the caption without the conversation's file path, no run id, one blank line between turns, the working line, the folded ask, the composer as two muted rules with the bot's name in the top one and a mark that turns bold while typing and the transcript from the top of its pane on a desktop, the composer one bare row under 8 body rows, the folded ask from 28 body rows and only where the status row does not hold the notice, that is beside the sidebar. Lifts the folded ask. Files, tests and breaks: the VR-09 row of spec.md. Verify: `ct vr_09_` prints at least `1` (REQ-008).
- [x] T110 [W4] VR-10: Docked panels of sections 6, 9 and 10 under one bold rule with no box: approval and question, command menu and help, the body behind at its own weight without its `❯`, the status line only when it says more than ready, the title dropped first when the panel does not fit, with its facts after the question, and no rule or blank row under 6 body rows, the grant's expiry as a local time, the grant's facts in the five phrases of section 10 and the existing `↓N` paging when the panel still does not fit. It also builds the approve guard of OX-06, folded in by the operator (Q082): `y` approves only when the approval panel shows the ask. Lifts the order of the ask. Files, tests and breaks: the VR-10 row of spec.md. Verify: `ct vr_10_` prints at least `1` and `ct vr_10_approve_waits_until_the_ask_is_shown` prints `1` (REQ-008, REQ-010).
- [x] T111 [W4] VR-11: Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11). Files, tests and breaks: the VR-11 row of spec.md. Verify: the `diff` pair of REQ-011 prints nothing and the full crate gate passes (REQ-011, REQ-012).
- [x] T112 [W4] VR-12: Docs: the glyph table, the colour roles and tiers, the `NO_COLOR` line, the five bands, the sidebar, the phone grids, the top bar and the status row. Files, tests and breaks: the VR-12 row of spec.md. Verify: `rg -c '❯' $CR/README.md` and `rg -c '━' $CR/README.md` each print at least `1` (REQ-010).
- [x] T113 [W4] VR-13: The after set: 020.008's harness takes all 87 desktop shots once into `F/captures/after/`, so the set covers every row's After column, and `compare.html` gains the after shot. Files, tests and breaks: the VR-13 row of spec.md. Verify: `ls $F/captures/after/emulated/*.png | wc -l` prints `87` (REQ-014).
- [x] T114 [W4] VR-14: Bots sidebar of section 6 from 132 columns: header, two lines per bot, the six line rules, `▌`, the one-line overflow and `N more`, no sidebar without a bot and the main pane geometry. `model.rs` parses three fields of the status row's `lastRun`, which the status payload already holds. Lifts the sidebar row. Files, tests and breaks: the VR-14 row of spec.md. Verify: `ct vr_14_` prints at least `1` (REQ-008).
- [x] T115 [W4] VR-15: Phone grids of section 11.2: the four docked detail lines under one rule from 28 body rows under 100 columns, and the frame at 46x36, 92x12 and the 16 rows left above the keyboard, the composer in one bare row and the approval without its title at 92x12. Files, tests and breaks: the VR-15 row of spec.md. Verify: each of the three `vr_15_` tests of spec.md prints `1` (REQ-017).
- [x] T116 [W4] VR-16: The phone key rail reaches every needed action of section 11.3: the exact byte sequences the Orca app sends, through a pseudo-terminal at 46x36, with `0c` (Ctrl+L, the redraw) among them. Files, tests and breaks: the VR-16 row of spec.md. Verify: `ct vr_16_` prints at least `1` (REQ-018).
- [x] T117 [W4] VR-17: The after set at the phone grids: 020.008's harness takes Activity, Inbox, Routines, Chat, an approval, the composer while typing and an empty state at 46x36 and at 92x12. Files, tests and breaks: the VR-17 row of spec.md. Verify: `ls $F/captures/after-phone/*.png | wc -l` prints `14` (REQ-019).
- [x] T118 [W4] VR-18 is declined by the operator (2026-12-02, verbatim "Leave it out (Recommended)"), so there is nothing to build. Verify: `rg -c '^[|] VR-18 [|] DECLINED' $F/spec.md` prints `1`.
- [x] T119 [W4] VR-19: Replace the skill folder's `desktop/` set with the after set of VR-13 and put VR-17's phone after set in `mobile/`, in the same change. Verify: REQ-021.
- [ ] T021 (Operator) Open the app in the Orca mobile app on a real phone: portrait, landscape, keyboard open, `More` open, reconnect after a lost connection. Read the cell size, the glyphs `● ◑ ◌ ⊘ ❯ ▌ • ⎿`, the rows left above the keyboard and the taps of section 11.3. The coordinator writes one line under `### Gates` in the form `Phone check: <device>, portrait <cols>x<rows> and landscape <cols>x<rows>, <pass, or fail and what failed>`. Verify: REQ-020.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z1 (Orchestrator) Strict validation on `$F`, `check-goal.cjs` on `$F`, commit, then stop at HANDOFF DESIGN. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [x] Z2 (Fable 5.2 medium, sent by the coordinator) Review the design against the sheet, the constraints and the before set, writing `$F/evidence/review.md` with rows ending `| fable | medium | pass |` or `| fail |`. The verdict on version 2 is the row that starts `| v2 design: ` and the verdict on version 3 the row that starts `| v3 design: `. Verify: REQ-007.
- [x] T010 HANDOFF APPROVAL (coordinator) Ask the operator through AskUserQuestion with `compare.html`. The question says that switching tabs on the phone stays slow until 020.001 lands. It also says that the approve guard of OX-06 (DV-42) is carried to 020.001 and not built here, and that the operator may fold it into VR-10 in the answer. On approval a Vibe worker records the answer as the next free Q row in `$P/decision-record.md`, writes that Q id into the `| **Answer** |` row of `$F/design/visual-spec.md` and sets the last line to `| **Approved** | Met |`. Verify: REQ-006. Answered 2026-12-03 at 06:03: "Approve, fold guard in", recorded as Q082, and the guard joins VR-10.
- [ ] Z3 Fix commits for any review finding, each re-read by Fable. Verify: no `| fail |` row.
- [x] Z4 (Orchestrator) Run the gates, mark each acceptance row Met with its evidence, fill `implementation-summary.md`. Verify: REQ-015.
- [ ] Z5 (Fable 5.2 medium, sent by the coordinator) Review the build diff before merge, writing the row that starts `| build: ` in `$F/evidence/review.md`, ending `| fable | medium | pass |` or `| fail |`. Verify: REQ-007, `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T002 visual-spec, T003 mockups, T004 spec and plan, T005 tasks, acceptance criteria, goal and summary, all file-disjoint | REQ-001 to REQ-005 |
| W2 | 1 | Z2, the Fable 5.2 medium review of the design, sent by the coordinator | REQ-007 |
| W3 | 2 | T007 and T008 parent amendments, T009 the Q rows, after 020.008 merges | Phase 1b gates |
| W4 | 1 | T101 to T117 and T119 in the order of visual-spec.md section 16 in one crate slot, T102 to T104 as one wave with one commit, because the rows share the frame documents and the view files | REQ-008 to REQ-019 |
| W5 | 6 | T011 to T014, the version 2 rewrite of the design, its frames, its Orca reads and the docs that follow | REQ-001 to REQ-005 |

The executor is Vibe `deepseek-flash` at max, at most 4 at once, a failed worker re-runs once on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max` and then on `cli-devin`, and a unit that fails all three is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
- [x] `Q=$(sed -n 's/^[|] [*][*]Answer[*][*] [|] \(Q[0-9]*\) [|]$/\1/p' $F/design/visual-spec.md); test -n "$Q" && rg -q "^### $Q$" $P/decision-record.md && tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Met |` (AC-006).
- [x] `rg -c 'class="pair( declined| weighed)?"' $F/design/mockups/compare.html` prints `58`.
- [x] `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do rg -q "fn vr_${n}_" $CR/src $CR/tests || echo "no test vr_$n"; done` prints nothing.
- [ ] `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, `rg -c '^\| v2 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, `rg -c '^\| v3 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`.
- [x] `ls $F/captures/after/emulated/*.png | wc -l` prints `87`.
- [x] `rg -c '^### Q07[5-8]$' $P/decision-record.md` prints `4` and the other checks of REQ-022 pass.
- [ ] `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the four areas, the eleven decisions, the 22 REQ rows and the files.
- **Plan**: `plan.md` holds the phases, the affected surfaces, the wave table and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the 22 acceptance rows that decide closure.
- **Goal**: `goal.md` holds the durable directive, the decisions and the completion criteria that decide done.
- **Design**: `design/visual-spec.md` holds the four areas, the palette, the glyphs, the frame grammar and the approval record that ends it.
- **Mockups**: `design/mockups/compare.html` puts each of the 58 targets beside its before shot, with the matching Orca screen on the right, and the after shot joins at VR-13.
- **Phase parent**: `../spec.md` holds the 020 terminal UX build, its phase map, which T007 amends to ten children, and the shared files table.
- **Parent packet**: `../../spec.md` holds the 003 openbot parity build, its phase documentation map and the shared records.
- **Research**: `$P/016-improvement-research/006-terminal-ux-research/research/research.md` holds the 28 rows the redesign leaves as they are.
- **Before set**: `$N/008-screen-captures/captures/before/emulated/` holds the 87 before shots, retaken at the merge `5fef2225ede`.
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

- [x] CHK-001 [P0] T000's base is written: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] CHK-002 [P0] The before set is present: `ls $N/008-screen-captures/captures/before/emulated/*.png | wc -l` prints `87`.
- [x] CHK-003 [P0] The approval line reads `| **Approved** | Pending |` until the coordinator sets `Met` after T010: `tail -n 1 $F/design/visual-spec.md` prints `| **Approved** | Pending |` before T010 and `| **Approved** | Met |` after it (REQ-006).
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-004 [P0] No key change and no new dependency, apart from test expectations in `src/keys.rs` that follow the body height (Q091): `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && diff <(git show "$BB:$CR/src/keys.rs" | sed '/^#\[cfg(test)\]/,$d') <(sed '/^#\[cfg(test)\]/,$d' $CR/src/keys.rs) >/dev/null && git diff --quiet "$BB" -- $CR/Cargo.toml && echo unchanged` prints `unchanged`, so it holds when the only changed lines of `keys.rs` sit inside its test module and fails while no build base is written (REQ-009).
- [x] CHK-006 [P0] The crate gate passes: `cargo fmt --check --manifest-path $CR/Cargo.toml` exits 0, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exits 0 and the full `cargo test --locked` through `suite-lock.sh` exits 0 (REQ-012).
- [x] CHK-007 [P0] The frame documents match their packet copies: `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing (REQ-011).
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-005 [P0] Each build row has its passing test: `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do ct vr_${n}_ >/dev/null || echo "no test vr_$n"; done` prints nothing (REQ-008).
- [x] CHK-008 [P0] Mono and ASCII still draw every meaning: `ct vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` and `ct vr_10_ascii_draws_a_stand_in_for_every_new_glyph` each print `1` (REQ-010).
- [x] CHK-009 [P0] The playbook still validates at 58 scenarios: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` (REQ-013).
- [ ] CHK-010 [P0] The review rows read pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, `rg -c '^\| v2 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, `rg -c '^\| v3 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (REQ-007).
- [x] CHK-012 [P1] The after set exists: `ls $F/captures/after/emulated/*.png | wc -l` prints `87` (REQ-014).
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this child fixes no finding of a review phase. Its own review findings close in Z3.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-011 [P0] No secret sits in `$F`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=[A-Za-z0-9]' $F` prints nothing.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-013 [P1] Strict validation passes and no acceptance row reads `Unmet`: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing (REQ-015).
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-014 [P2] `$F/scratch/` holds only `.gitkeep` and `window-font.patch`, the two font lines the window captures add.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 11 | 10/11, CHK-010 open: the build pass row is Opus 5.5 medium, not Fable |
| P1 Items | 2 | 1/2, CHK-013 open on AC-007 |
| P2 Items | 1 | 1/1 |
| Tasks | 49 | 46 of 49 done, T021 (operator), Z3 and Z5 open |
| REQ rows | 22 | 19 Met, 1 Waived (REQ-020), 2 Unmet (REQ-007, REQ-015) |
| Acceptance rows | 22 | 19 Met, 1 Waived (AC-020), 2 Unmet (AC-007, AC-015) |

**Verification Date**: 2026-12-03, after the build re-check Z2 round 3 (Opus 5.5 medium, PASS 0/0/0)
<!-- /ANCHOR:summary -->

---
