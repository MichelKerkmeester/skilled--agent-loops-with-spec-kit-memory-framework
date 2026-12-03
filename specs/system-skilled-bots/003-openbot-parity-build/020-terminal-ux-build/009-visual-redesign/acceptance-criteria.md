---
title: "Acceptance Criteria: Phase 9: visual-redesign"
description: "The criteria this packet must satisfy before it may be closed, one row per requirement of the visual redesign, each met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "visual redesign acceptance criteria"
  - "phase 20 visual redesign criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign"
    last_updated_at: "2026-12-03T20:00:00Z"
    last_updated_by: "020-009-close"
    recent_action: "Recorded the Opus build re-check pass, AC-007 still Unmet"
    next_safe_action: "Get a Fable build pass or a decision that accepts the Opus pass"
    blockers:
      - "AC-007 asks for a Fable 5.2 medium build pass and the pass came from Opus 5.5 medium"
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-009-ac"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 9: visual-redesign

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste the helper block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/009-visual-redesign
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given `design/visual-spec.md`, When it is checked, Then it covers the four areas, each with a Current, a Target and a Change section | `rg -c '^## [6-9]\. (LAYOUT AND EMPTY SPACE\|HEADER AND TAB BAR\|FOOTER AND KEY HINTS\|COLOUR, BORDERS AND FRAMING)$' $F/design/visual-spec.md` prints `4` and `rg -c '^### (Current\|Target\|Change)$' $F/design/visual-spec.md` prints `12` Observed 2026-12-03: the two commands print `4` and `12` | Met | - |
| AC-002 | REQ-002 | Given the colour roles of `design/visual-spec.md`, When they are checked, Then each is a named role mapped to a 16-colour, a 256-colour and a truecolor value | `rg -c '^[\|] (text\|muted\|accent\|attention\|working\|done\|error) [\|]' $F/design/visual-spec.md` prints `7` Observed 2026-12-03: it prints `7` | Met | - |
| AC-003 | REQ-003 | Given the mockups folder, When it is checked, Then the 58 mockups exist as ANSI files and are rendered to PNG with this unit's `render_sfmono.py` in SF Mono Medium 15 at line height 1 | `ls $F/design/mockups/M*.ans \| wc -l` and `ls $F/design/mockups/M*.png \| wc -l` each print `58`, and `/usr/bin/python3 $F/design/mockups/build.py --check` prints `checked=58 stale=0`: it rebuilds every `.ans` and `.txt` from `frames.md` in memory, compares each with the file and checks that each PNG measures its columns times 18 by its rows times 36 pixels, the cell `render_sfmono.py` draws in SF Mono Medium 15 Observed 2026-12-03: the counts print `58` and `58`, and `build.py --check` prints `checked=58 stale=0` | Met | - |
| AC-004 | REQ-004 | Given `compare.html`, When it is checked, Then each target sits between its before shot on the left and, on the right, the matching Orca screen in words with its source path and the Claude Code shape in words, and no screenshot of either is embedded | `rg -c 'class="pair( declined\| weighed)?"' $F/design/mockups/compare.html` prints `58`, and `rg -o 'src="[^"]+"' $F/design/mockups/compare.html \| sed 's/^src="//;s/"$//' \| while read p; do test -f "$F/design/mockups/$p" \|\| echo "missing $p"; done` prints nothing Observed 2026-12-03: it prints `58` and the image loop prints nothing | Met | - |
| AC-005 | REQ-005 | Given `spec.md`, When its build rows are checked, Then VR-01 to VR-19 are listed, each naming its files and a test, and VR-18 names itself declined | `rg -c '^[\|] VR-[0-9]{2} [\|]' $F/spec.md` prints `19`, `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do rg -q "^[\|] VR-$n [\|].*vr_${n}_" $F/spec.md \|\| echo "no test in VR-$n"; done` prints nothing, `rg -c '^[\|] VR-18 [\|] DECLINED' $F/spec.md` prints `1` and `rg -c '^[\|] VR-19 [\|].*vr_19_' $F/spec.md` prints nothing Observed 2026-12-03: the checks print `19`, nothing, `1` and nothing | Met | - |
| AC-006 | REQ-006 | Given the approval record of `design/visual-spec.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|` only after the operator approves through AskUserQuestion, with the answer as a Q row whose id stands in the `\| **Answer** \|` row above that line | `Q=$(sed -n 's/^[\|] [*][*]Answer[*][*] [\|] \(Q[0-9]*\) [\|]$/\1/p' $F/design/visual-spec.md); test -n "$Q" && rg -q "^### $Q$" $P/decision-record.md && tail -n 1 $F/design/visual-spec.md` prints `\| **Approved** \| Met \|`, so it fails while the answer row reads `Pending` or names a Q row the decision record lacks Observed 2026-12-03: `Q` reads `Q082`, `### Q082` is in the record and the command prints `\| **Approved** \| Met \|` | Met | - |
| AC-007 | REQ-007 | Given `evidence/review.md`, When its rows are checked, Then a Fable 5.2 medium review of each design version and one of the build record a pass, the rows of the version 2 and version 3 design reviews start `\| v2 design: ` and `\| v3 design: `, the build review's row starts `\| build: ` and no fail is open | `rg -c '[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `2`, `rg -c '^[\|] v2 design: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1`, `rg -c '^[\|] v3 design: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1`, `rg -c '^[\|] build: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1` and `rg -c '[\|] fail [\|]$' $F/evidence/review.md` prints nothing Observed 2026-12-03 after Z2 round 3: the design checks print as required and the fail count prints nothing, but the `build:` Fable check prints nothing. The build's one Fable 5.2 medium review (round 1) reads `revise`, and its two re-checks (rounds 2 and 3, `review-020-009-z2-r2.md` and `-r3.md`) ran on Opus 5.5 medium, so the build pass row reads `opus \| medium \| pass`. No Fable review of the build has read a pass, which this row and D5 ask for | Unmet | - |
| AC-008 | REQ-008 | Given the crate's tests, When each build row is checked, Then VR-01 to VR-10 and VR-14 to VR-16 each have their passing `vr_NN_` test, VR-10's approve guard included | `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do ct vr_${n}_ >/dev/null \|\| echo "no test vr_$n"; done` prints nothing, and `ct vr_10_approve_waits_until_the_ask_is_shown` prints `1` Observed 2026-12-03: the loop prints nothing and the guard test prints `1`; the refused-panel sweep `vr_10_a_refused_panel_never_approves_an_ask_out_of_view` passes beside it | Met | - |
| AC-009 | REQ-009 | Given the build diff from the build base, When `src/keys.rs` and `Cargo.toml` are checked, Then no key change and no new dependency appear, apart from test expectations in `src/keys.rs` that follow the body height (Q091) | `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && diff <(git show "$BB:$CR/src/keys.rs" \| sed '/^#\[cfg(test)\]/,$d') <(sed '/^#\[cfg(test)\]/,$d' $CR/src/keys.rs) >/dev/null && git diff --quiet "$BB" -- $CR/Cargo.toml && echo unchanged` prints `unchanged`, so it holds when the only changed lines of `keys.rs` sit inside its test module and fails while no build base is written Observed 2026-12-03: it prints `unchanged` against `d677c9d5287` | Met | - |
| AC-010 | REQ-010 | Given `NO_COLOR` and `--ascii`, When the screen is drawn, Then every meaning still draws | `ct vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` (it draws the Mono frame) and `ct vr_10_ascii_draws_a_stand_in_for_every_new_glyph` (it reads `=`, `>` and `+` where the frame holds `━`, `❯` and `┬`) each print `1`. Neither test exists at `5642c84f779`, so both print nothing until the build Observed 2026-12-03: both print `1` | Met | - |
| AC-011 | REQ-011 | Given the crate's two frame documents, When each is diffed against its packet copy, Then they match | `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing Observed 2026-12-03: both diffs print nothing | Met | - |
| AC-012 | REQ-012 | Given the crate, When its gate runs, Then `cargo fmt --check`, `cargo clippy` with `-D warnings` and the full `cargo test` all exit 0 | `cargo fmt --check --manifest-path "$CR/Cargo.toml"`, `cargo clippy --locked --manifest-path "$CR/Cargo.toml" --all-targets -- -D warnings` and `bash "$L" "$PWD" cargo test --locked --manifest-path "$CR/Cargo.toml"` all exit 0. `$L` is the suite lock of the build machine, kept outside the repository, so this row runs only there Observed 2026-12-03: fmt and clippy exit 0, and the crate suite through the lock passes 726 with 0 failed and 1 ignored | Met | - |
| AC-013 | REQ-013 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed 2026-12-03: it prints `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 ... violations=0 warnings=0` | Met | - |
| AC-014 | REQ-014 | Given 020.008's harness, When the after set is taken, Then 87 emulated PNGs exist | `ls $F/captures/after/emulated/*.png \| wc -l` prints `87` Observed 2026-12-03: it prints `87`, the set retaken at `a39b6ebe74a` and drawn in SF Mono Medium 15 (2520x1440 at 140x40) | Met | - |
| AC-015 | REQ-015 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '[\|] Unmet [\|]' $F/acceptance-criteria.md` prints nothing Observed 2026-12-03: strict prints `RESULT: PASSED`, and the Unmet count prints `2`, AC-007 and this row, because AC-007 has no Fable build pass row | Unmet | - |
| AC-016 | REQ-016 | Given the notices, When the Orca section is checked, Then it exists with its copyright line and the MIT permission notice | `rg -c '^## Orca$' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints `1` and `rg -c 'Lovecast' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1` and `sed -n '/^## Orca$/,/^## /p' $TP \| rg -c 'Permission is hereby granted'` prints `1` Observed 2026-12-03: the checks print `1`, `2` and `1` | Met | - |
| AC-017 | REQ-017 | Given the phone grids of `design/visual-spec.md` section 11.2, When the crate's tests run, Then Activity, Inbox, Routines, Chat, an approval and an empty state draw at 46x36 and 92x12, and the bottom 16 rows of portrait hold the selected item, the replies and the composer | `for t in vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows vr_15_landscape_draws_every_screen_without_a_cut_key vr_15_a_turn_redraws_the_whole_frame; do test "$(ct $t)" = 1 \|\| echo "no $t"; done` prints nothing Observed 2026-12-03: the loop prints nothing | Met | - |
| AC-018 | REQ-018 | Given the phone key rail of `design/visual-spec.md` section 11.3, When the exact bytes the Orca app sends are fed through a pseudo-terminal at 46x36, Then every needed action is reached | `ct vr_16_` prints at least `1` Observed 2026-12-03: it prints `1` | Met | - |
| AC-019 | REQ-019 | Given 020.008's harness, When the phone after set is taken, Then 14 PNGs exist at the phone grids | `ls $F/captures/after-phone/*.png \| wc -l` prints `14` Observed 2026-12-03: it prints `14`, the set retaken at `a39b6ebe74a` and drawn in SF Mono Medium 15 (828x1296 at 46x36, 1656x432 at 92x12) | Met | - |
| AC-020 | REQ-020 | Given `implementation-summary.md`, When the operator's phone check is read, Then one `Phone check: ` line under `### Gates` states the device, the grid and the result | `sed -n '/^### Gates$/,/^### /p' $F/implementation-summary.md \| rg -c '^Phone check: .+, portrait [0-9]+x[0-9]+ and landscape [0-9]+x[0-9]+, (pass\|fail)'` prints `1`, a line under `### Gates` that names the device, the two grids read on the phone and the result Waived by the operator (ADR-001, the epic Q106 "continuje, real phone check is not a blocker"): T021 stays open as an operator task | Waived | ADR-001 |
| AC-021 | REQ-021 | Given `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/`, When it is checked, Then it holds real captures of the current app, desktop grids in `desktop/` and the phone grids in `mobile/`, with its head, its binary version and its font in `index.md` | `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/*.png \| wc -l` prints `87`, `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/mobile/*.png \| wc -l` prints `14` and `rg -c '^(Head\|bots-ui\|font): ' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `3` Observed 2026-12-03: the checks print `87`, `14` and `3`, with `Head: a39b6ebe74a...` in `index.md` | Met | - |
| AC-022 | REQ-022 | Given the parent folders after Phase 1b, When they are checked, Then the 020 parent names this child and 020.010 in its phase map and this child in PD-1, 020.002 waits for it, the 003 parent's row 20 names ten children and has a waits row for it, and Q075 to Q078 and Q082 to Q085 exist | `rg -c '^### Q0(7[5-8]\|8[2-5])$' $P/decision-record.md` prints `8`, `rg -c '^[\|] 9 [\|] .009-visual-redesign/' $N/spec.md` prints `1`, `rg -c '^[\|] 10 [\|] .010-ui-architecture/' $N/spec.md` prints `1`, `rg -c '^[\|] PD-1 [\|].*020\.009' $N/spec.md` prints `1`, `rg -c '020\.009' $N/002-status-signals/spec.md` prints at least `1`, `rg -c '^[\|] 20 [\|] .*ten children' $P/spec.md` prints `1` and `rg -c '^[\|] 020\.009 [\|]' $P/spec.md` prints `1` Observed 2026-12-03: the seven checks print `8`, `1`, `1`, `1`, `1`, `1` and `1` | Met | - |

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

The build is done and its Fable 5.2 medium review, Z2 round 1 at `9dd42675faa`, returned REVISE with 0 P0, 5 P1 and 4 P2. Two fix rounds followed. Opus 5.5 medium re-checked them: round 2 returned REVISE 0/1/1 and round 3, at `2b33559d8cc`, PASS 0/0/0, all recorded in `evidence/review.md`. Every row is Met except three. AC-020 is Waived by the operator (ADR-001, epic Q106), with T021 open as an operator task. AC-007 stays Unmet: it and D5 ask for a Fable 5.2 medium pass of the build, and the pass came from Opus 5.5 medium. AC-015 waits on AC-007. The packet closes once a Fable 5.2 medium review of the build reads pass, or once a recorded decision accepts the Opus pass.
<!-- /ANCHOR:closure -->
