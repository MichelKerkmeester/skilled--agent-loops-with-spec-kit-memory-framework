---
title: "Implementation Summary"
description: "Planned state of phase 20.9: the visual redesign's design and mockups are written in Phase 1a and wait for the Fable review and the operator's approval, and nothing in the crate has changed."
trigger_phrases:
  - "visual redesign implementation summary"
  - "phase 20.9 planned state"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign"
    last_updated_at: "2026-12-02T20:30:00Z"
    last_updated_by: "020-009-design"
    recent_action: "Wrote the version 2 design docs"
    next_safe_action: "Run tasks.md from T000"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-009-summary"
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
| **Spec Folder** | 009-visual-redesign |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### Phase 9: visual-redesign

The design phase, Phase 1a, writes `design/visual-spec.md`, the mockups and `compare.html`, and stops at HANDOFF DESIGN for the Fable review and the operator's approval. Version 2 of the design moves the look toward Orca and draws the Orca mobile app's terminal, and it wrote 53 mockups, M01 to M53. Nothing in the crate changes before the approval line reads Met.

Version 3 answers the operator's words, "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded", and moves the type and the conversation text toward Claude Code. It now holds 58 mockups, M01 to M58, drawn by `design/mockups/render_sfmono.py` in SF Mono Medium 15.

### Gates

Base: ce58a78e8d9

Build base: d677c9d5287

The before set, run at 020.008's head 211659f8ff2 and committed in WT 638 as 40bcf40eb75, holds 87 emulated PNGs.

T006 check, round 1: the orchestrator viewed the rendered PNGs on 2026-12-02 in montages, and one montage cropped M16, so M16 was not fully viewed and the statement that all 18 were opened was wrong. M07 showed a pending count and a working run on the first-run page, unlike before shot 16, so the orchestrator fixed those two frame rows by hand in the sheet and in design/mockups/frames.md and rebuilt the set.

Round 1 also opened compare.html once in headless Chrome without turning off its background networking, so that run was not shown to make no network call. Round 2 checks the page without a browser.

T006 check, round 2: the orchestrator viewed all 24 rendered PNGs whole on 2026-12-02. M14 still drew the Inbox count, the notice and the card state without bold, so the sheet and design/mockups/frames.md were fixed and the set rebuilt. compare.html was checked by parsing it, with no browser: 24 pairs, the before shot or the note first and the target second, and every image file present.

T012 check, version 2: the orchestrator viewed the rendered PNGs named in the handoff report, and compare.html was checked by parsing it.

T015 check, version 2 round 2: the review of version 2 at 96976382f69 returned REVISE with 4 P1 and 10 P2. Every one was confirmed against the code or the Orca source at the pin before its fix, and none was refuted. Every changed PNG was rendered again and looked at by the orchestrator, and every link of compare.html resolves.

T016 check, 2026-12-02 evening: the integration head `201b418b720` was merged as `5fef2225ede`. 020.008's harness retook all 87 emulated and 7 window shots from a release build of that merge, through the suite lock. Against the set of `40bcf40eb75` one shot differs in content, 16-first-run, which now draws the `bots setup` line. 28 more differ only in ages, a grant time or the temp root name. A first run caught 01-activity-loading before the Inbox read landed, so the set was taken a second time. All 53 frames were rendered again and the orchestrator looked at every after PNG, every before PNG that `compare.html` uses and the seven window shots. The look found frame slips, which were fixed and rendered again: M12, M19 and M52 dropped the `Enter send` label that the app draws, M26 drew a composer at rest beside a before shot that is typing, and M06, M13, M17, M24, M30, M34, M41, M47 and M53 left out the working text of the status row, which section 8 of the design keeps while a panel is docked. Ages in the frames are drawn at 6 days, as of the first capture, and the retaken before shots show 7 days for the archive row.

T018 check, version 3: every after frame was drawn by render_sfmono.py in SF Mono Medium 15 and looked at by the orchestrator, M05, M06, M12, M26, M54, the approvals, the lists, first run, the phone and the keyboard frames among them, and frames that overflowed or read as crowded were drawn again. All 55 PNGs measure columns times 18 by rows times 36 pixels. The 87 emulated shots were retaken at f34615e45da in the same face, exit 0, and the 7 real windows were retaken in Terminal with SFMono-Medium 15. The Terminal default profile read SFMono-Regular 11 before and after.

T023 check, deep review round: the 10-iteration deep review of version 3 by two lineages is synthesized in `review/review-report.md`. Its 7 P1 and 11 P2 and the eight P2 of the Fable re-read were answered in one round. 32 frames changed and were drawn again by `render_sfmono.py`, the other 26 came out byte-identical, and `build.py --check` prints `checked=58 stale=0`. The before and after pairs for the operator are in `design/operator-pairs.md`.

T017 check: one Claude Code window was opened in a private tmux server. The brief said to send no message. The keys meant to clear its input failed once, so the text `//model` was sent as one message by mistake and one short reply came back. The input was checked to be empty before every later key. The window was ended by its pid.

T022 check, version 3 review round 1: the Fable review of version 3 returned REVISE with 3 P1 and 13 P2. Each was confirmed against the frames, the crate or the Orca fixture before its fix. All 58 frames were rendered again and the changed PNGs were looked at.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md` | Planned | The design, ending with the approval record |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md`, `build.py`, `M01-*` to `M58-*` (`.ans`, `.txt`, `.png`), `before/*.png` and `compare.html` | Planned | The 58 mockups and the before and after page |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/render_sfmono.py` | Planned | The renderer that draws every frame in SF Mono Medium 15 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/evidence/review.md` | Planned | The Fable 5.2 medium review rows |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md`, `goal.md` and `002-status-signals/spec.md` | Done | Phase map rows 9 and 10, ten children, PD-1 order, shared-files rows, objective, 002's wait |
| `specs/system-skilled-bots/003-openbot-parity-build/spec.md` and `decision-record.md` | Done | Row 20, the waits rows, Q075 to Q078 and Q082 to Q085 |
| `.skilled/crates/bots-tui/src/theme.rs`, `src/lib.rs`, `src/main.rs`, `src/model.rs`, `src/state.rs`, `src/view/mod.rs`, `view/header.rs`, `view/tabs.rs`, `view/banner.rs`, `view/footer.rs`, `view/panes.rs`, `view/overlay.rs` and `view/sidebar.rs` (new) | Planned | VR-01 to VR-17 |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Planned | VR-01, the Orca section |
| The test files of `.skilled/crates/bots-tui/tests/` that the Breaks column of `spec.md` names per row | Planned | The `vr_NN_` tests and the tests the new look breaks |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` | Planned | The rows whose Breaks column names them |
| The two packet copies of those documents | Planned | The same rows, in the same commit as the document (PD-11) |
| The READMEs of the crate that VR-12 names and `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Planned | VR-12 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/captures/before/` | Planned | The before set of version 3, 87 emulated and 7 window shots in the same face |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/captures/after/` | Planned | VR-13, the after set from 020.008's harness |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/captures/after-phone/` | Planned | VR-17, the phone after set at 46x36 and 92x12 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md` | Planned | The Claude Code screen shapes that version 3 follows for conversation text |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/scratch/window-font.patch` | Planned | The window font the real captures were taken in, SFMono-Medium 15 |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Planned | This folder's own docs, filled as the child runs |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

Phase 1a runs as W1 with four file-disjoint workers and W2 sends the design to Fable 5.2 medium. Phase 1b waits for 020.008 to merge.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: The redesign covers the four areas the operator named (Q076), the operator's request to move the look toward Orca and the operator's request that the app works in the Orca mobile app's terminal, and nothing else, as design/visual-spec.md states them | The operator named layout and empty space, header and tab bar, footer and key hints, colour, borders and framing as the worst parts, so a redesign over any other area would answer a complaint nobody made. The later requests, closer to Orca and the phone, are the same look, so they join those four areas |
| D2: No key change: `src/keys.rs` is not edited, and every footer label keeps its text, line and priority. Key changes a phone needs are named for 020.001 in visual-spec.md section 11.3. One operator amendment (Q082): VR-10's approve guard changes what `y` does in `src/state.rs` | A key change belongs to 020.001's key map, and fewer footer labels is a key-map amendment (visual-spec.md sections 8 and 11.3) |
| D3: crate order: after 020.010 cut 1 has merged and before 020.002 (Q077, Q084) | The crate is held by 019.003 and then by 020.010 cut 1, and the redesign builds before 020.002 so visual-spec.md section 12 places every later row in the new look |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin | The unit brief's executor and cap, so two live workers never write one file |
| D5: one Fable 5.2 medium review of the design before the approval handoff, one of the build diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in | The operator's standing order, and a Fable usage limit stops the review and is reported rather than falling back to Opus |
| D6: each build row VR-01 to VR-10 has a test named `vr_NN_`, VR-14 to VR-16 have tests too, each row updates in its own commit exactly the fixtures with their packet copies (PD-11) and the tests its change breaks, VR-02 to VR-04 are one wave in one commit, the crate suite is green through `suite-lock.sh` after each commit, VR-11 is a final sweep with no copy work, VR-18 is declined and not built, VR-19 is a file row with no `vr_` test, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | Each row's test fails before the row and passes after it, a commit is never red, and PD-3 keeps the dependency set closed |
| D7: no change lets a bot start, queue, schedule or answer another bot. No Anthropic branding, logo or wording | The build goal's D1 to D6 stay closed, and the product carries no Anthropic branding, logo or wording |
| D8: Phase 3 opens only when the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion | The operator approves the look from rendered mockups before any build, so no crate file moves on a look nobody has seen |
| D9: A bots sidebar draws from 132 columns, takes no focus and no key and needs no read the app does not make, so outside Activity its line is a last result worded in the past with its age (visual-spec.md section 6, DV-08) | It is the shape a reader knows Orca by, and it answers which bot needs me on every tab. It fills the rows that stood empty at 140x40, from reads the app already makes |
| D10: Each row that lifts a part of Orca names its path (visual-spec.md section 16), and VR-01 writes the Orca section of THIRD_PARTY_NOTICES.md before any other lifting row. The Orca name, its logo, third-party icons and fonts and every bot-to-bot or run-from-screen surface stay out | Orca is MIT at the pin, so a lifted part carries its notice, and the name, logo and bot-to-bot surfaces stay out |
| D11: Mouse mode stays out unless the operator approves it (visual-spec.md section 11.4), and the mascot of M29 is declined | Mouse mode costs the tap that opens the keyboard, the swipe to Orca's sidebar and text selection. Arrows and Enter already reach every row and reply in one tap each |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| C1, REQ-015: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` | Run at each design handoff (Z1) and it passed. The closing run waits for Z4, because the acceptance rows read `Unmet` until then. |
| C2, REQ-006: `tail -n 1 $F/design/visual-spec.md` prints `\| **Approved** \| Met \|` | Run 2026-12-03: it prints `\| **Approved** \| Met \|`, with `\| **Answer** \| Q082 \|` above it. |
| C3, REQ-004: `rg -c 'class="pair( declined\| weighed)?"' $F/design/mockups/compare.html` prints `58` | Not run. The gate runs at Z4. |
| C4, REQ-008: `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do ct vr_${n}_ >/dev/null \|\| echo "no test vr_$n"; done` prints nothing | Not run. No `vr_` test exists, because Phase 3 has not opened. |
| C5, REQ-007: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, `rg -c '^\| v2 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, `rg -c '^\| v3 design: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` and `rg -c '^\| build: .*\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1` | Not run. The version 1 and version 2 design rows read `pass`, and no build review exists before Phase 3. |
| C6, REQ-014: `ls $F/captures/after/emulated/*.png \| wc -l` prints `87` | Not run. The after set is taken at VR-13. |
| C7, REQ-015: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Not run. Every acceptance row reads `Unmet` today. |
| C8, REQ-019: `ls $F/captures/after-phone/*.png \| wc -l` prints `14` | Not run. The phone after set is taken at VR-17. |
| The crate gate this child found: `cargo fmt --check` and `cargo clippy -D warnings` | Not run. Phase 1a writes no product file, so it leaves the gate it found. |
| No product file changed since `Base:` | Not run. `Base:` is `ce58a78e8d9`, and Phase 1a writes no crate file. |

Nothing has run to a close, so every row but C1 reads Not run. Every command runs from the repository root with `F=specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`, and `ct` is the crate test wrapper of the Task Notation section of `tasks.md`.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The before PNGs are copies.** The before PNGs in `design/mockups/before/` are copies of 020.008's before set, retaken at `f34615e45da` in SF Mono Medium 15 (the T018 set in `captures/before/`), so `compare.html` opens from its own folder.
2. **The operator's approval is the gate.** Phase 3 opens only when the last line of `design/visual-spec.md` reads `| **Approved** | Met |`, so no crate file moves until the operator answers through AskUserQuestion.
3. **The phone cell size and glyph drawing are unproven until T021.** The 46x36 and 92x12 grids come from a 7.8 by 15 pt cell, and no face Orca ships holds `● ◑ ◌ ⊘ ❯ ▌ • ⎿`, so only a real phone shows how they draw.
4. **The screenshots sit under `assets`.** The operator named `screenshots/terminal-screen/` in the skill folder. The set is at `assets/screenshots/terminal-screen/`, because the skill checker allows `assets` and not a root `screenshots` folder.
<!-- /ANCHOR:limitations -->

---
