# Review Record

Round one is a Fable 5.2 medium review of the design at `32612d71bcf`. It returned VERDICT revise with 0 P0, 5 P1 and 8 P2. Round two is a narrow Fable 5.2 medium review at `328d291956c`. It returned VERDICT pass, and each r1 row reads `pass` because round two read its fix.

Round two left one P2, r2-1: on the Routines tab both routine names were bold, so only the accent mark showed the selection. It is fixed after round two: an unselected routine name draws in plain text (section 10, VR-06, M04). No review has read that fix, so it has no verdict row.

Version 2 of the design, toward Orca and for the Orca mobile app's terminal, was written after both rounds at `5642c84f779`. A Fable 5.2 medium review read it at `96976382f69`. It returned VERDICT revise with 0 P0, 4 P1 and 10 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-v2-r1.md`. Each finding has a `v2-` row below with its fix. A narrow Fable 5.2 medium re-check read the fixes at `45df5292859` and returned VERDICT pass with 0 P0, 0 P1 and 4 P2, so each `v2-` row reads `pass`. It is `.skilled/skills/.state/openbot-build/review-020-009-v2-r2.md`. Its four P2 are fixed after the pass and no review has read those fixes. The operator's 10-iteration deep review follows and is not recorded here.

Version 3, toward Claude Code's conversation, was written at `7ab69faba83` with the app's screenshots at `a536dd0a499`. A Fable 5.2 medium review read it at `a536dd0a499`. It returned VERDICT revise with 0 P0, 3 P1 and 13 P2, and a list of what still read as vibecoded. The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r1.md`. Each finding was confirmed against the frames, the crate or the Orca fixture and has a `v3-` row below with its fix. Those rows read `open` until a re-check reads the fix. The pass row of that re-check is the reviewer's to add.

A Fable 5.2 medium re-read of the version 3 fixes at `1abef0280c0` returned VERDICT pass with 0 P0, 0 P1 and 8 P2: every v3 row is fixed or held for a reason that holds. The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r2.md`. A 10-iteration deep review by two lineages, `gpt-6-luna` through cli-codex and `swe-2-max` through cli-devin, read the same commit. Its report is `review/review-report.md`, with 0 P0, 7 P1 and 11 P2 after the merge. The rows `v3r2-` and `dr-` below answer both in one round at the next commit.

A narrow Fable 5.2 medium re-check of that round at `11811d0321a` returned VERDICT revise with 0 P0, 1 P1 and 6 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r3.md`. It confirmed the rows `v3r2-1` to `v3r2-8` and all 18 deep review findings, so those rows and the `dr` row read `pass`. The `v3r2-left` row stays `open`: M16 and M26 still drew a clock time on a turn, which is r3's P1-1. Each r3 finding has a `v3r3-` row below with its fix. No review has read that round yet, so those rows read `open`.

A narrow Opus 5.5 medium re-check of that round at `254effc8fec` returned VERDICT pass with 0 P0, 0 P1 and 1 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r4.md`. It confirmed every `v3r3-` fix and the dated-turn part of `v3r2-left`, so those rows read `pass`. Its one P2, three summaries of VR-09 that said an age and no date, is fixed after the pass: they now say an age only and no clock time or date, as the test note in the same row already did.

The build, diff `d677c9d5287..9dd42675faa`, was read by a Fable 5.2 medium review (Z2 round 1) at `9dd42675faa`. It returned VERDICT revise with 0 P0, 5 P1 and 4 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r1.md`. Each finding has a `z2-` row below with its fix commit, each a new commit on that head. Round 2 below read every fix and confirmed F1 to F9 resolved, so each `z2-` row reads `pass`.

An Opus 5.5 re-check of that fix round, range `9dd42675faa..9148b4eb975` (Z2 round 2), returned VERDICT revise with 0 P0, 1 P1 and 1 P2. It confirmed F1 to F9 resolved. The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r2.md`. Its two findings, the operator's folder ungroup (epic Q107) and the shot 39 retake the coordinator added are the last rows below and they read `pass` since round 3.

An Opus 5.5 medium re-check of fix round 2, range `9148b4eb975..2b33559d8cc` (Z2 round 3), returned VERDICT pass with 0 P0, 0 P1 and 0 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r3.md`. It confirmed N1, N2, the Q107 ungroup and the shot 39 retake resolved and found nothing new, so those four rows read `pass` and its own row is the last below.

The Fable 5.2 medium build pass that REQ-007 and D5 ask for (Z5) read the build diff `d677c9d5287..2b33559d8cc` at `d60ac19376a` and returned VERDICT pass with 0 P0, 0 P1 and 1 P2. The review is `.skilled/skills/.state/openbot-build/review-020-009-z5-fable.md`. It re-read every fix commit of both rounds and confirmed each finding resolved. Its one P2, Z5-1, is recorded under Known Limitations in `implementation-summary.md` and not fixed in this unit. Its row is the last below.

| Finding | Fix in round 2 | Model | Effort | Verdict |
|---------|----------------|-------|--------|---------|
| r1-1 P1: the margin drops a label at 80 columns | Footer rows keep a left margin only, so the 79-column typing line fits 80 columns (section 5, DV-16, M19) | fable | medium | pass |
| r1-2 P1: the crate gate is red from VR-01 to VR-10 | Each row updates the fixtures with their packet copies and the tests it breaks in its own commit, VR-02 to VR-04 are one wave in one commit, VR-11 is a final sweep with no copy work (D6, plan.md section 5, VR-11) | fable | medium | pass |
| r1-3 P1: the files table omits the real test files | The files table and each VR row name the real test files | fable | medium | pass |
| r1-4 P1: VR-01 cannot pass on its files | VR-01 asserts the theme values in `src/theme.rs` only, the drawn style moved to VR-06 | fable | medium | pass |
| r1-5 P1: words in hue fall under 3:1 on a light terminal | Hue only on glyphs, markers, rules and borders, every word at least 3:1 on both backgrounds (section 3, DV-19) | fable | medium | pass |
| r1-6 P2: context keys on line 2 draw faint | Line 2 draws muted whole only when it holds `? help` (section 8) | fable | medium | pass |
| r1-7 P2: `type` drawn as a key | `type` is a verb and draws muted (section 8) | fable | medium | pass |
| r1-8 P2: panel column and notice rule unstated | Full-width docked panels, the notice hidden while one is open, the full stop in `Enter answers it.` (sections 8 and 9, DV-11) | fable | medium | pass |
| r1-9 P2: dangling sheet references | References name `visual-spec.md` sections | fable | medium | pass |
| r1-10 P2: AC-009 and AC-010 pass without proof | AC-009 prints `unchanged` only with a build base, AC-010 runs two tests that do not exist at base | fable | medium | pass |
| r1-11 P2: states without a mockup | Mockups M19 to M24 added | fable | medium | pass |
| r1-12 P2: VR-12 misses READMEs | VR-12 names the READMEs of the crate | fable | medium | pass |
| r1-13 P2: 005 light theme and quiet states | Section 12 says 005's `light` must not put blue on a quiet state | fable | medium | pass |
| r2: the round 2 design at `328d291956c`, VERDICT pass with 0 P0, 0 P1 and 1 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-design-r2.md`. It read each r1 fix and found all thirteen fixed in substance | fable | medium | pass |
| v2-1 P1: frames show a working sidebar and count on tabs that do not read Activity | No read added. Outside Activity the sidebar line is a last result worded in the past with its age, and the status row gives way to `Activity read <age>` after 30 s. M02 to M06, M11, M12, M19, M23, M24, M26, M27, M31, M34, M38, M44 to M46 and M50 redrawn, the limit stated in section 6, VR-04 and VR-14 tests named | fable | medium | pass |
| v2-2 P1: rule 5 calls a parked run failed | Rule 5 names the failing classes of `run-record.ts:52` and leaves out `operator` with `awaiting-decision`. Rule 6 reads `Last run ended <age>`. Both cases are in the named test | fable | medium | pass |
| v2-3 P1: nothing carries the phone key items to 020.001 | T007 amends 020.001's scope with the three items and OX-13, section 11.3 and T010 say phone tab switching stays slow until it lands | fable | medium | pass |
| v2-4 P1: lifted words without a path | Section 16 names each path in the VR-04, VR-06, VR-07 and VR-08 rows | fable | medium | pass |
| v2-5 P2: wrong footer citation | Replaced by Orca's landing key list (section 8) | fable | medium | pass |
| v2-6 P2: hues are light-palette values | Section 3 says so with the dark values and their contrast. The working hue is now `#be8104` | fable | medium | pass |
| v2-7 P2: taps for digits | Section 11.3: 3 for a number, 5 for a tab by digit | fable | medium | pass |
| v2-8 P2: a tap can open a link or a path | Section 11.1, the tap row | fable | medium | pass |
| v2-9 P2: 20 to 23 columns | Section 11.2 names the `Too small` line | fable | medium | pass |
| v2-10 P2: TX-26 not named | Section 11.4 names it | fable | medium | pass |
| v2-11 P2: TX-03 wording | Section 13 reads where no card is drawn, T007 carries it to PD-6 | fable | medium | pass |
| v2-12 P2: stale risk row and PD-5 | Risk row rewritten, sections 12 and 13 and T007 name `needs_you` | fable | medium | pass |
| v2-13 P2: the review criterion passes on version 1 rows | REQ-007, AC-007, CHK-010 and the goal criterion require a `v2 design: ` row | fable | medium | pass |
| v2-14 P2: mockup and doc slips | The age on a sidebar's first line is defined (section 6), M01 reads `now`, M11 and M28 redrawn, the bold collapsed digit is stated (section 7), the summary's files and C1 row fixed | fable | medium | pass |
| v2-15: three weak points on empty space and the brown working mark | M07 and M29 centred over the tab list, the card beside the list from 100 columns (M09, M31), the chat transcript from the top with a fuller card (M05, M12, M26), the hue `#be8104` | fable | medium | pass |
| v2 design: the version 2 design at `45df5292859`, VERDICT pass with 0 P0, 0 P1 and 4 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-v2-r2.md`. It read each v2 fix and found all fourteen findings and the T013 rewording fixed in substance | fable | medium | pass |
| v3 design: the version 3 design at `a536dd0a499`, VERDICT revise with 0 P0, 3 P1 and 13 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r1.md`. Its findings and fixes are the rows below | fable | medium | revise |
| v3-1 P1: `tests/answer_flow/refusal.rs` breaks and no list names it | Added to the wave's Breaks list, VR-10's and the Files row of spec.md | fable | medium | pass |
| v3-2 P1: landscape draws two compactions the prose does not state | Under 8 body rows the composer is one bare row, and a panel that does not fit drops its title first, then the rule and blank rows under 6 (sections 10 and 11.2, VR-09, VR-10, VR-15, tests at 7 and 8 rows) | fable | medium | pass |
| v3-3 P1: one `❯` on the screen is not what the frames draw | P10 and DV-33 reworded: one bold mark where the keys act, a muted one on a turn's band, none on a panel with no chosen reply | fable | medium | pass |
| v3-4 P2: the folded ask has no draw condition | It draws from 28 body rows (section 10, VR-09) | fable | medium | pass |
| v3-5 P2: M52 lacks `Enter sends` | Drawn | fable | medium | pass |
| v3-6 P2: M41 and M53 split the title from its facts | Joined on one line | fable | medium | pass |
| v3-7 P2: facts wrapping is drawn but not stated | Section 5 states it, M56 draws 132 columns | fable | medium | pass |
| v3-8 P2: no mono chat frame | M57, and section 4 says how place tells the ASCII doubles apart | fable | medium | pass |
| v3-9 P2: T021 lists `╭` | T021 lists the glyphs of section 11.5 | fable | medium | pass |
| v3-10 P2: Z2 and the completion line name only the `v2 design:` row | Both name the `v3 design: ` row | fable | medium | pass |
| v3-11 P2: CC-01's hang is the input area | CC-01 says so | fable | medium | pass |
| v3-12 P2: CC-08 has two spaces, M07 one | M07 draws two | fable | medium | pass |
| v3-13 P2: the screenshot home differs from the operator's words | One sentence in VR-19 and in the summary: the skill checker allows `assets` and not a root `screenshots` folder | fable | medium | pass |
| v3-14: raw machine values, dangling values, lone `✓ Done`, floating labels | P11 and DV-36 to DV-39: an age, then a short local date, no id in resting text, an empty or zero value draws nothing, a heading over the rows, the turn's facts under the turn at every width. Every frame swept (section 18) | fable | medium | pass |
| v3-15: blank rows dropped in M09 and M37 | They stay as far as they fit, from the top (P9, DV-41) | fable | medium | pass |
| v3-16: the band and the secondary text on light | Muted is `#808080`, 3.78 on light and 4.22 on dark (DV-38). No band is quiet on both, so the light pair waits for 005 and section 3 says why (DV-40, M55, M58) | fable | medium | pass |
| v3-17: the approval shows no chosen reply | A change of what two keys do, so it is named for 020.001 (section 11.3, T007) and the frames stay as the app is | fable | medium | pass |
| v3 design: the version 3 design re-read at `1abef0280c0`, VERDICT pass with 0 P0, 0 P1 and 8 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-v3-r2.md`. The deep review of the same commit is `review/review-report.md`. The eight P2 and the deep review findings are the rows below | fable | medium | pass |
| v3r2-1 P2: M28's notice ends three columns short | Three spaces added, the notice ends at the last column but one | fable | medium | pass |
| v3r2-2 P2: the grant's facts give one rung of five | Section 10 gives one phrase for each of the five rungs | fable | medium | pass |
| v3r2-3 P2: VR-10's local expiry only in spec.md | Copied to plan.md and tasks.md | fable | medium | pass |
| v3r2-4 P2: M47 row 3 blank | `2 need you · 1 expired` drawn on it | fable | medium | pass |
| v3r2-5 P2: the folded ask's short form unstated | The folded ask draws only beside the sidebar, so its long form always fits (DV-46) | fable | medium | pass |
| v3r2-6 P2: stated words never drawn | Named in the tests of VR-07 and VR-10 | fable | medium | pass |
| v3r2-7 P2: panel compaction mixes two criteria | A panel that still does not fit pages with the existing `↓N` | fable | medium | pass |
| v3r2-8 P2: M04 and M56 give nightly-report two ages | No change: section 15 states why the two frames differ | fable | medium | pass |
| v3r2-left: dated turn facts, paths, repeated Routines lines, the ask twice on the phone | DV-43 to DV-46 and 32 frames drawn again. The footer's two rows and the two held items stay as held | fable | medium | pass |
| dr: the deep review's 7 P1 and 11 P2 | Each answered in `review/review-report.md`: 17 fixed and 1 carried with its reason | fable | medium | pass |
| v3r3-1 P1: the chat turn's time rule contradicts itself, and M16 and M26 draw a clock time | Every turn gives an age only, today's turns too, never a clock time or a date (section 10, P11, DV-43). M16 and M26 drawn again with `7d ago` and `now` | fable | medium | pass |
| v3r3-2 P2: the Routines detail cell still lists the lines its row shows | The old list dropped: the detail holds the description, the last run and the last fire (DV-45) | fable | medium | pass |
| v3r3-3 P2: plan.md names DV-01 to DV-41 | DV-01 to DV-46 | fable | medium | pass |
| v3r3-4 P2: T107 lacks two clauses of VR-07 | No file path and on Routines no line the selected row already shows, as in spec.md and plan.md | fable | medium | pass |
| v3r3-5 P2: T010 does not write the Q id into the Answer row | T010 writes it, as AC-006 needs | fable | medium | pass |
| v3r3-6 P2: the carried approve guard is not in the approval question | T010's question, `design/operator-pairs.md` and goal.md name it as carried (DV-42) | fable | medium | pass |
| v3r3-7 P2: goal.md and tasks.md test the approval with a bare `tail -n 1` | Both use AC-006's command | fable | medium | pass |
| build: the build diff `d677c9d5287..9dd42675faa`, Z2 round 1, VERDICT revise with 0 P0, 5 P1 and 4 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r1.md`. Its findings and fix commits are the rows below | fable | medium | revise |
| z2-F1 P1: the approve guard lets `y` through after a refusal | `3be5f5d951d`: a panel in any phase but idle is measured with the status line it draws, and a sweep over widths 24 to 92, heights 8 to 15 and every PageDown step asserts `y` approves only while the question's last line is drawn | fable | medium | pass |
| z2-F2 P1: a question with options is listed under `Permission needed` | `a234536962e`: the group and the detail's words decide by the replies an item offers, and the pane test uses the runtime's real shape, no kind with options | fable | medium | pass |
| z2-F3 P1: one Up press draws `↓ 0 newer messages` | `5d0ad9b5c2f`: the marker is drawn only when a message is below the window, with a one-press test at four sizes and a zero check in the window sweep | fable | medium | pass |
| z2-F4 P1: shots 03 and 13 filed as stale show a fresh pane | `8606fbed46a`: the capture shim fails a surface's part of the merged refresh, rows 03 and 13 wait for `stale` again, and both after sets were retaken at `b4e7556ac74` | fable | medium | pass |
| z2-F5 P1: thirteen frames of `design/mockups.md` draw the old look | `b5f1b8fafc0`: tests now compare every one of them, the writer rewrote them from the drawn cells, the refused frame is compared whole and the Chat placeholder section is gone | fable | medium | pass |
| z2-F6 P2: the chat window sweep starts at 2 rows | Kept: `implementation-summary.md` Known Limitations says why a one-row transcript window cannot occur in a drawn frame | fable | medium | pass |
| z2-F7 P2: an orphan bot line above the panel at 92x12 | `b4e7556ac74`: a one-row Inbox window keeps the question line, with a pane test at 92x12 | fable | medium | pass |
| z2-F8 P2: `acceptance-criteria.md` says the build has not started | The close commit rewrites the closure statement and marks every row with its evidence | fable | medium | pass |
| z2-F9 P2: the VR-19 row names `desktop/window/` | `acbd5db41df`: the row says the folder stays empty until 020.008's after set retakes the window shots | fable | medium | pass |
| build: the fix range `9dd42675faa..9148b4eb975`, Z2 round 2, VERDICT revise with 0 P0, 1 P1 and 1 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r2.md`. Its findings and fix commits are the rows below | opus | medium | revise |
| z2r2-N1 P2: the 80x24 gone frame groups a question under `Permission needed` behind a skip | `a39b6ebe74a`: the item-left case compares every row, red at row 4 first, and the write pass redrew that row in both copies | opus | medium | pass |
| z2r2-N2 P1: the retaken shots are drawn in Menlo 14 while the index says SF Mono Medium 15 | `7f36d1546fd`: the harness renders every set with `render_sfmono.py`, both sets retaken at `a39b6ebe74a` (2520x1440 desktop, 828x1296 and 1656x432 phone) and copied to the skill folder and the compare page | opus | medium | pass |
| Q107: the desktop screenshots sit in an `emulated` subfolder | `7f36d1546fd`: the 87 shots sit at the root of `terminal-screen/desktop/`, a window shot takes a `window-` prefix, and every live reference follows | opus | medium | pass |
| Shot 39 draws no newer-messages marker | `7f36d1546fd`: its row presses Up three times and waits for `newer message`, and the shot draws `1 newer message` | opus | medium | pass |
| build: the fix range `9148b4eb975..2b33559d8cc`, Z2 round 3, VERDICT pass with 0 P0, 0 P1 and 0 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-z2-r3.md`. It confirmed N1, N2, Q107 and shot 39 resolved, the crate suite at 726 passed and 0 failed, fmt, clippy and `build.py --check` clean, and found nothing new | opus | medium | pass |
| build: the build diff `d677c9d5287..2b33559d8cc` read at `d60ac19376a`, Z5, VERDICT pass with 0 P0, 0 P1 and 1 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-009-z5-fable.md`. It read the fix range `9dd42675faa..2b33559d8cc` and the final tree, confirmed F1 to F9, N1, N2, Q107 and the shot 39 retake resolved, the guard fix and the grouping fix each by mutation, the crate suite at 726 passed and 0 failed, fmt, clippy and `build.py --check` clean. Its one P2, Z5-1, is a missing cue when a scroll cuts a newest message longer than the window | fable | medium | pass |
