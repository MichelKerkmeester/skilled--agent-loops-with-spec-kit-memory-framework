---
title: "Implementation Summary"
description: "State of the ui-architecture child: the research, the design and both cuts of the build are done, reviewed and closed."
trigger_phrases:
  - "ui architecture implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture"
    last_updated_at: "2026-12-05T12:00:00Z"
    last_updated_by: "unit-close"
    recent_action: "Closed the unit: component pictures, the 87 shots of each cut, the review rows and the gates"
    next_safe_action: "None, the unit is closed"
    packet_purpose: "Purpose: One documented place styles the app by named role, every visual part is one named component shown in a gallery, and the folders, file names and module imports follow one stated direction, with no drawn byte and no key changed."
    blockers: []
    key_files:
      - "research/research.md"
      - "design/ui-architecture.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-ui-architecture"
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
| **Spec Folder** | 010-ui-architecture |
| **Status** | Complete (2026-12-05) |
| **Completed** | 2026-12-05 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Both cuts are built and the unit closed on 2026-12-05. Stage 1 answered how to style the terminal app from one place, hold its visual parts in a component library and lay out its files and modules. The answers with their ranks are in `research/research.md`. Stage 2 wrote the design, `design/ui-architecture.md`, its second version after review r1 and its third after review r2: one readable Rust style sheet, 29 named components with a gallery, a frame writer, a layout with one import direction and two cuts of 32 and 31 migration steps. The operator approved it on 2026-12-03 (Q083 to Q085).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` | Created | The draft docs with the questions and the boundaries, then the generated research findings in `spec.md` |
| `design/ui-architecture.md` | Created, then revised | The architecture, the move map and the approval line. Version 2 answers review r1 in its section 20 |
| `scratch/survey/` | Created | Five surveys of the crate that the build briefs use |
| `research/` | Created | The deep-research packet with two lineages, the merge, the resource map and `research.md` |

### Gates

| Gate | Result |
|------|--------|
| Base: b4ee6a8b259 | Read by `git log -1` |
| Ranked options headings | `rg -c` prints `3` |
| Component inventory headings | `rg -c` prints `1` |
### Cut 1 build

Base of cut 1: cd4893e3e24

The base test names, from `cargo test --locked -- --list`, are in `scratch/base-tests-cut1.txt` (484 tests). Line ranges of design section 11 were re-read on this base: `S/view/` and `S/theme.rs` did not change since `b4ee6a8b259`, so only the `state.rs` cite of `confirm_text` and the `cli.rs` row moved.

The golden, measured at its completion: 840 frames in three files (622 lists, 99 chat, 119 panels), 767,207 bytes, 31,454 bytes gzipped, and 0.41 s for its four tests, twice in a row.

| Step | Executor | Verify |
|------|----------|--------|
| C1-01 5cce077007d | cli-pi DeepSeek V4.1 Flash max | Golden 2x pass, neg colour fails, CG ok |
| C1-02 b3ca20e5399 | cli-pi DeepSeek V4.1 Flash max | Three workers (a, b, c), golden 2x pass, CG ok, 471 frames added |
| C1-03 7db89dcfb1b | cli-pi DeepSeek V4.1 Flash max | Golden 2x pass, neg drop-state fails completeness, CG ok, 840 frames 767,207 B 0.41 s |
| C1-04 36a9f31a115 | cli-pi DeepSeek V4.1 Flash max | Arch 4 pass, debt import 0 look 31, neg both fail, CG ok |
| Group A suite | Orchestrator, through the suite lock | 491 passed 0 failed 1 ignored, exit 0 |
| C1-05 aef8e759584 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, `rg crate::theme state.rs` empty, names ok |
| C1-06 8d17c92fb84 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, `rg sizes` empty, PANEL_PADDING in 3 files |
| Group B suite | Orchestrator, through the suite lock | 491 passed 0 failed, exit 0 |
| C1-07 72a6cfe6ee3 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-08 6c531a7036d | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-09 42ca21df977 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x (scrolled panel states included), names ok, no assert removed |
| C1-10 d5f41048978 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, `rg crate::view state.rs` empty, names ok |
| Group C suite | Orchestrator, through the suite lock | 492 passed 0 failed, exit 0 |
| C1-11 3af05a5a601 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok, import debt +3 theme (temporary) |
| C1-12 61687703f75 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-13 fb563188dfd | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-14 79be154d0a1 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-15 9b341997cd7 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-16 77f61727d82 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-17 c61813badf2 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-18 0e2b9a0fb96 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-19 0e55413b7c7 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-20 875c63485e1 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-21 995beab7d07 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok, `src/view` gone, arch rule lets `screens/body.rs` call the pane screens (deviation) |
| Group D suite | Orchestrator, through the suite lock | 492 passed 0 failed, exit 0 |
| C1-22 bf64b9f4432 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, `sheet_` 5 pass, sheet == design 6.1, bad hex: compile error `a colour is #RRGGBB, with hex digits only` at `sheet.rs:11`, import debt +2 `style/mod.rs` (components, model) temporary |
| C1-23 4e8da82559a | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok, `too_small` keeps the non-ASCII debt (the TOO_SMALL sentence) until C1-25, mono exception not needed |
| C1-24 184ca8cc256 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok |
| C1-25 0bd16c87c4a | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, names ok, LOOK_DEBT empty, clip sig count 1, TOO_SMALL moved to `layout/frame.rs` with a `pub use` in `too_small.rs` (deviation) |
| C1-26 f978c7fa618 | cli-pi DeepSeek V4.1 Flash max | CG ok, golden 2x, `rg SYSTEM\|MONO\|GLYPHS` empty, IMPORT_DEBT empty, five unit tests replaced: `mono_resets_every_colour` became `colors_match_the_sheet_inks`, `ascii_glyphs_are_ascii` and `every_marker_has_an_ascii_counterpart` became `sheet_glyphs_are_one_cell` and `sheet_stand_ins_are_ascii`, `focus_mark_and_rule_follow_ascii` became `sheet_stand_ins_are_ascii` and the golden ascii, `mono_draws_the_same_symbols` became `sheet_mono_holds_no_colour` and the golden mono |
| Group E suite | Orchestrator, through the suite lock | 492 passed 0 failed, exit 0 |
| C1-27 8e191db5e92 | cli-pi DeepSeek V4.1 Flash max | Six workers (the harness and 5 parallel entry files), gallery 4 pass in 0.44 s, nocapture prints 29 names, neg drop entry fails coverage, CG ok |
| C1-28 2968ed84e63 | cli-pi DeepSeek V4.1 Flash max | The script on the unchanged crate writes nothing (exit 0), a scratch copy with `○` changed to `◌` writes 3 rows into `mockups.md`, CI has no `BOTS_FRAMES_WRITE`, shellcheck ok, CG ok |
| C1-29 7f31c3ab3ba | cli-pi DeepSeek V4.1 Flash max, `@markdown` | `rg components/` prints 29, README link 1, parent-skill-check OK, one tense fixed by hand |
| Group F suite | Orchestrator, through the suite lock | 496 passed 0 failed, exit 0 |
| C1-30 f9882ee79ca | cli-pi DeepSeek V4.1 Flash max | CG ok (gallery and end_to_end added), `rg` old paths empty, no assert removed in `tests/`, both debt lists empty |
| C1-31 87f448f4a6b | cli-pi DeepSeek V4.1 Flash max | Five workers (a, b, c and e in parallel, then d), `rg` old paths empty, `test_readme_manifest` shows no `FAILURES` (reproduced=True, regenerated with `--write`), links resolve |
| C1-32 | Orchestrator, through the suite lock | The whole gate at 87f448f4a6b: `cargo fmt --check` exit 0, clippy `-D warnings` exit 0, the whole suite through the lock 496 passed 0 failed 1 ignored exit 0, the release build ok. The golden, the manifest, the lock file and every assertion are unchanged |

End of cut 1: 87f448f4a6b

The whole gate ran from the final state. `cargo fmt --check` and clippy with `-D warnings` exited 0, the whole suite through `suite-lock.sh` reported 496 passed, 0 failed and 1 ignored with exit 0, and the release build was ok. The golden has not changed since C1-03 (`git diff --stat 7db89dcfb1b 87f448f4a6b -- .skilled/crates/bots-tui/tests/golden/` prints nothing). `Cargo.toml` and `Cargo.lock` have not changed since `cd4893e3e24` (`git diff --stat cd4893e3e24 87f448f4a6b -- .skilled/crates/bots-tui/Cargo.toml .skilled/crates/bots-tui/Cargo.lock` prints nothing). No assertion was removed (`git diff -M cd4893e3e24 87f448f4a6b -- .skilled/crates/bots-tui/tests | rg '^-.*assert'` prints nothing), and every base test name still runs except the five unit tests replaced at C1-26, which its row names beside their replacements.

The 87 shots: 020.008's harness was copied to `scratch/capture` with two lines changed, so the binary may be given by `BOTS_UI_BIN` and the output goes to `scratch/capture/out`. It ran `--no-window` on the base binary (built from cd4893e3e24 in a scratch folder) as set `before` and on the head binary as set `after`, 87 `.ans` files each. With ages masked, 83 are equal and 4 differ: shots 46 and 47 by the wall-clock expiry time (HH:MM UTC), 63 by the temp root path, and 64 by a message count that also varied between runs of the same base binary (4 or 6). With the clock time and the temp path also masked, and shot 64 re-taken until the counts matched, all 87 are equal. Shots 03 and 13 never showed the text `stale` in either set, which is the harness's timing and the same in both. The PNGs were not kept, because a picture is not a proof.

Four deviations were accepted.

1. `tests/architecture.rs` lets `screens/body.rs` call the pane screens, because body is the dispatcher that picks the pane. The design's rule named only the screens root.
2. `TOO_SMALL` lives in `src/layout/frame.rs` beside the floor, with a `pub use` in `components/too_small.rs` that keeps the move map's path, because a component file may hold no glyph.
3. Five unit tests that only read the removed theme tables were replaced at C1-26, and its row names each one.
4. The orchestrator made four small edits by hand: the T009 base record and the section 11 cites, one tense in the component reference and two lines of the copied capture harness.

### Cut 1 review fixes

The Fable medium Z2 of `BASE1..END1` gave REVISE with 0 P0, 4 P1 and 9 P2 (F1 to F13). Each finding was checked against the code first. A mutation is one added or changed line in a scratch copy of `src/`, or in a backed-up file restored right after, and an architecture mutation compiles `tests/architecture.rs` alone with `rustc --test` against the scratch copy. Each mutation also ran against the END1 version of the check, where it passed.

| Finding | Commit | Executor | Mutation proof | Verify |
|---------|--------|----------|----------------|--------|
| F1 (P1) `super::super` and `crate as` | 9af63f8fa21 | cli-pi DeepSeek V4.1 Flash max | `use super::super::cli::Program;` in `components/rule.rs`, `use super::super::components::panel;` and `use crate as root;` in `layout/pane.rs` each fail `imports_follow_the_table`, and pass at END1 | architecture 4 pass |
| F2 (P1) ratatui column, `layout/` and `text/` read for looks | e93eb1981d4 | cli-pi DeepSeek V4.1 Flash max | `use ratatui::style::Color;` in `layout/pane.rs`, `use ratatui::text::Line;` in `text/mod.rs` and a `Color::Red` in `layout/pane.rs` each fail, and pass at END1 | architecture 4 pass |
| F3 (P1) frame writer before the load | 0e07abfc69c | cli-pi DeepSeek V4.1 Flash max | In a detached worktree with the `separator` glyph changed, `write-frames.sh` run twice: at END1 the second run still wrote 5 rows of `mockups.md`, at the fix it wrote 0. The tests still red after one run are the test lines that spell the glyph and the rows under a correction, which the writer leaves by design | panes, chat, answer_flow and end_to_end pass, no assert line removed |
| F4 (P1) chat and expired notes through the `note` role | 7f003bd5eb7 | cli-pi DeepSeek V4.1 Flash max | With `note` made bold, the golden's first chat failure is `Chat, loading` and the lists one is the expired note of `Shell, Inbox tab`. With the END1 screens it is `Chat, sending`, so those notes did not follow the role before | golden 2x pass unchanged, gallery 4 pass |
| F5, F6, F7 (P2) the test-only cut, the look words, the empty walk, the three untested rules, the border `match` | 43633100f00 | cli-pi DeepSeek V4.1 Flash max, the `match` in `tests/gallery.rs` and a one-line close of a one-line test item by the orchestrator | `#[cfg(test)]` over one `use` then a `crate::cli` import, and `Color::Red` after the tests module of `screens/mod.rs`, fail. Each of nine look forms in `components/rule.rs` fails. An empty `src/` fails the walk check. A second `BorderKind` stops `tests/gallery.rs` compiling with E0004. All pass at END1 | architecture 4 pass, gallery 4 pass |
| F8, F11 (P2) tier tests, accessors without a caller removed | a44395211ac | cli-pi DeepSeek V4.1 Flash max | `tiers` returning the truecolor value at 256 fails `tiers_reads_one_value_per_tier`, a lower-case hex digit off by one fails `hex_reads_six_digits` | lib `style::look` 7 pass, no caller of the three accessors |
| F9 (P2) distinct run glyphs, Mono symbols equal colour | 067d097c650 | cli-pi DeepSeek V4.1 Flash max | Two equal stand-ins fail `sheet_run_glyphs_are_distinct`, a look that draws stand-ins under Mono fails `mono_draws_the_same_symbols` at `Shell, Activity tab, rows` row 2 | golden 5 pass twice, no golden file written |
| F10 (P2) palette test on the panel's own box | e5bdbfd2690 | cli-pi DeepSeek V4.1 Flash max | A wider padding in `Look::panel_box` fails `palette_inner_matches_the_bordered_block`, and the END1 test passed with it | lib `palette_inner` passes |
| F12 (P2) gallery README, `screens::draw`, the stale comments | 0970385ecc1 and 43633100f00 | cli-pi DeepSeek V4.1 Flash max for the README, the orchestrator for the one-word fix | Not a test fix | `test_readme_manifest.py` reproduces after the frozen manifest gained `src/text` |
| F13 (P2) Mono and ASCII at 120x40 | d737354687f | The orchestrator: two lines in `shots()`, the frames written on `BASE1` in a detached worktree with the golden harness of C1-03, removed after | The 60 new blocks are insertions only (`git diff --minimal` deletes 0 lines), no existing block changed | golden passes on `BASE1` and twice at the head |

The parent's amendment is commit 9c9469db752, written by cli-pi DeepSeek V4.1 Flash max workers: PD-3, PD-23, the Files to Change rows and the Shared files table of the 020 `spec.md`, and the 24 sibling checks of design section 19, each re-run at the head and finding what it looks for.

Gates at the end of the fixes: `cargo fmt --check` exit 0, clippy `--all-targets -D warnings` exit 0, the whole suite through `suite-lock.sh` 505 passed, 0 failed and 1 ignored with exit 0 (496 at END1, the 9 new tests are the difference), and `write-frames.sh` on the unchanged head exit 0 with nothing written.

### Cut 2 build

Base of cut 2: 2c389fca444

The integration head merged into this worktree as a fast-forward. The base test names, from `cargo test --locked -- --list`, are in `scratch/base-tests-cut2.txt` (1023 tests, 275 of them `tx_` tests). At the base the step guard (fmt, clippy `-D warnings`, the CG test set and the golden twice) and every `tx_` test passed. The line ranges of design sections 10 and 11 were re-read on this base by `scratch/survey/items.py` into `scratch/survey/cut2-items.md` (278, 40 and 51 top-level items in `state.rs`, `keys.rs` and `cli.rs`, each equal to `rg -c` of top-level items). The Cycles paragraph of section 10 keeps its old line cites, because it records what cut 1 already cut.

Every step runs the step guard plus `cargo test tx_`.

| Step | Commit | Executor | Verify |
|------|--------|----------|--------|
| C2-01 | e6c71a38d39 | cli-pi DeepSeek V4.1 Flash max, two workers (survey, design) | item counts equal rg -c (278, 40, 51), section 10 names every state item (0 missing of 258), guard ok |
| C2-02 | 6767b1a0b0e | cli-pi DeepSeek V4.1 Flash max | golden re-taken in write mode with no frame file changed, keys.txt 164 lines, golden 2x pass, two swapped rows in a scratch copy of keys.rs fail keys.txt at line 2, guard ok |
| C2-03 | 2f191e4c01d | cli-pi DeepSeek V4.1 Flash max, two workers (rows, then a char literal fix in the scanner) | import debt 11 recorded, the char literal case red by mutation then green, guard ok |
| C2-04 | - | Not run here | deferred to the unit close by the coordinator's cut 2 ruling, with AC-009 and the component PNGs |
| C2-05 | bf7025f2420 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, import debt 11 to 8 |
| C2-06 | 57ea03ef42c | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean (visibility lines only) |
| C2-07 | 054e391b0c2 | Orchestrator (git mv, by hand) | guard ok, golden 2x, tx_ ok, git diff -M shows state.rs => state/mod.rs 0 lines, eight debt paths renamed |
| C2-08 | 21731c32e23 | cli-pi DeepSeek V4.1 Flash max (first launch stopped by the orchestrator: an empty brief, nothing written) | guard ok, golden 2x, tx_ ok, move check clean |
| C2-09 | b7b8ddbdab3 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, the four window tests stay with the chat tests (they use that module's helpers) |
| C2-10 | 35fa1c4e949 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok, debt +state/mod.rs -> update (temporary) +update/lists.rs -> screens (window start of a pane) |
| C2-11 | d67d6c4003c | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok |
| C2-12 | 28324cfca56 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok |
| C2-13 | c88c07f4de9 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok, debt +update/reads.rs -> selection |
| C2-14 | 131078afe3a | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok |
| C2-15 | ae55a1d26f1 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, move check clean, names ok, palette_keys widened to pub(crate) |
| C2-16 | 079e6f367a8 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok, state calls nothing in update (one re-export line), readline_edit and palette_on_paste in update/mod.rs, state debt layout/components/ratatui/screens moved to update/mod.rs |
| C2-17 | 546222d2194 | cli-pi DeepSeek V4.1 Flash max | guard ok (no fail fast: only the keys tests scan, then fixed), golden 2x, tx_ ok, names ok, clipboard debt follows Msg to state/messages.rs |
| C2-18 | d04c59f99d5 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok |
| C2-19 | ef52ce9e765 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok, two debt lines follow the file list into state/chat.rs (applied by hand) |
| C2-20 | 5961bff93b3 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok, theme_choices placed with the functions |
| C2-21 | 487616175a1 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok |
| C2-22 | d112566677e | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok |
| C2-23 | 1a4a1af472b | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok, state/mod.rs holds exactly the section 10 list |
| C2-24 | 70641fd3ded | cli-pi DeepSeek V4.1 Flash max (cli-devin refused: weekly quota, no retry spent) | guard ok, golden 2x incl. keys.txt, tx_ ok, names ok |
| C2-25 | 2882fb640a3 | cli-pi DeepSeek V4.1 Flash max, two workers (move, then the scanner's test-only file skip) | guard ok, golden 2x incl. keys.txt, tx_ ok, names ok, test-only skip red by mutation (three keys/tests.rs breaches) then green |
| C2-26 | 58f2fadb561 | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok |
| C2-27 | f76504f77af | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok |
| C2-28 | bd51c80393f | cli-pi DeepSeek V4.1 Flash max | guard ok, golden 2x, tx_ ok, names ok, cli/mod.rs holds the module list, re-exports, test helpers and tests |
| C2-29 | b996770021f | cli-pi DeepSeek V4.1 Flash max, five workers (tests imports, src imports, three cycle moves, Selection into state, re-exports out and table settled), one comment sentence fixed by hand | guard ok, golden 2x, tx_ ok, names ok, IMPORT_DEBT empty, rg pub use crate:: empty |
| C2-30 | eb97668426e | cli-pi DeepSeek V4.1 Flash max, seven workers (four folder READMEs in two, crate READMEs, ARCHITECTURE.md, three playbook and catalog batches) | T019 scan prints nothing, manifest refreshed with --write then no FAILURES, playbook package PASS 88 scenarios 0 violations, sampled cites land on their items |
| C2-31 | - | Orchestrator | the gate below |

End of cut 2: eb97668426e

The gate at the end of cut 2. `cargo fmt --check` exit 0 and clippy `--all-targets -D warnings` exit 0 at eb97668426e. The whole suite through `suite-lock.sh` at b996770021f, the last code commit, reported 1024 passed, 0 failed and 1 ignored with exit 0 (the 1023 base tests plus the key table golden and the test-only scanner test). `write-frames.sh` through the lock exit 0 with nothing written. `IMPORT_DEBT` and `LOOK_DEBT` are empty and `rg -n 'pub use crate::' src` prints nothing. The golden has not changed since C2-02 (`git diff --stat 6767b1a0b0e eb97668426e -- tests/golden/` prints nothing), `Cargo.toml` and `Cargo.lock` have not changed since the base, and every base test name is still listed. The 87 shots and the component PNGs wait for the unit close, by the coordinator's ruling.

Three removed lines with `assert` in `tests/` are path rewrites with the same assertion: two `bots_tui::state::chat_max_scroll` became `bots_tui::layout::chat::chat_max_scroll` in `tests/render_keys.rs`, and `view::TOO_SMALL` became `TOO_SMALL` in `tests/panes.rs`.

Deviations, each an AUTO-DECISION under the overnight order:

1. The scanner of `tests/architecture.rs` skips a bracket inside a char literal and a file its parent declares `#[cfg(test)]`, each with a scanner test seen red first. Both were false breaches the split exposed.
2. The import table grew past design section 4: `update` may name `components`, `screens`, `selection`, `clipboard`, `style` and `ratatui::layout`, because the mouse hit tests that 020.002 to 020.007 added ask the drawing code where a cell was drawn, and no drawing module calls `update`. `state` may name `clipboard`, `style::look::ThemeName` and `ratatui::layout`, because the state holds the copy reply, the chosen theme and the rectangle of a selection, and none of them imports the state.
3. Three cycles were cut by moving items the design did not list: `chat_ask_item`, `chat_notice`, `transcript_matches`, `chat_held_step` and `chat_search_line` to `layout/chat.rs`, `file_list_passes` and `FILE_LIST_MAX` to `state/chat.rs`, and the `Selection` type into `state/mod.rs` with its methods left in `selection.rs`.
4. `readline_edit` and `palette_on_paste` went to `update/mod.rs` and not to `text/draft.rs` or `state/palette.rs`, because both apply a key action that changes the draft, and `text` may not name `keys`.
5. The four chat window tests went with the chat tests to `update/chat.rs`, not to `layout/chat.rs`, because they use that test module's helpers.
6. cli-devin refused C2-24 with a weekly quota message, so every step ran on cli-pi. The first C2-08 launch was stopped by the orchestrator before it wrote anything, because its brief had lost its task body.
7. The orchestrator wrote by hand: C2-07's `git mv` and its eight debt path renames, two debt lines after C2-19, one `footer_keys.rs` path between C2-20 and C2-29, one false comment sentence in `tests/architecture.rs`, and this record.

### Unit close

The unit closed on 2026-12-05 at the integration head `2a9388c5ad0`, which holds cut 2's end, 020.011's build with the three cut 2 fix rows and 020.012's move of the crate to `.skilled/skills/system-skilled-bots/runtime/bots-tui/`. No crate code changed at the close. A command that compares a cut's base with its end reads the crate at `.skilled/crates/bots-tui/` at those shas, and a command on the head reads the new path.

C2-04, the component pictures. `scratch/gallery/shoot.sh` runs the gallery's `gallery_shows_every_component`, reads the 29 names of the component reference and renders each gallery file with `scratch/capture/render.py`, this child's copy of 020.008's renderer (Menlo 14). No gallery entry is drawn on the 46x36 or 92x12 phone grid, so all 29 pictures sit in `components/desktop/` and `components/mobile/` is not made. The reference's picture column links each one. The design named a second renderer copy under `scratch/gallery/`, and the script reads the existing copy instead, which is the same file. The crate now holds 35 component files: the six the siblings added after cut 1 (`highlight`, `markdown`, `selection_mark`, `sidebar`, `theme_list` and `welcome`) are drawn by the gallery but have no row in the reference and no picture, because AC-009 counts the 29 of this design.

The 87 shots, AC-013. Each base and end binary was built with `cargo build --release --locked` in a detached worktree of its sha, with its own target folder under the session scratch folder, and the worktrees were removed after. 020.008's harness in `scratch/capture` ran `--no-window` once per binary through `BOTS_UI_BIN`, and each set was copied out before the next run, so the committed `out/` sets were put back unchanged. Each set counts 87. With ages masked, 84 are equal in each cut and shots 46, 47 and 63 differ: 46 and 47 by the wall-clock expiry time and 63 by the run's temp root. With those two also masked, all 87 are equal in cut 1 (`cd4893e3e24` against `87f448f4a6b`) and all 87 in cut 2 (`2c389fca444` against `eb97668426e`). Cut 2's end binary is `eb97668426e` and not the integration head, because 020.011 restyled the screen after it. In cut 2, 59 of the 87 shots never showed the text 020.008's shot list waits for, because the list predates 020.009's redesigned text. Each was taken at its timeout, the same 59 in both sets. Shots 03 and 13 never showed `stale` in any set, as at cut 1.

The gates at the close, at `2a9388c5ad0` with the crate unchanged: `cargo fmt --check` exit 0, clippy `--all-targets -D warnings` exit 0 with no output, the whole suite through `suite-lock.sh` 1090 passed, 0 failed and 1 ignored with exit 0, the release build ok, `--test golden --test architecture --test gallery` exit 0 and the playbook validator `PASS ... scenarios=88 ... violations=0`. A `use crate::cli::Program;` added to `components/rule.rs` failed `imports_follow_the_table` with `new breach components/rule.rs -> cli`, and the file was restored. All 1022 names of `scratch/base-tests-cut2.txt` are in the head's `--list`. In cut 1 the `--list` at `87f448f4a6b` names 496 tests and every base name except the five C1-26 replaced.

Since the move put the crate under the skill folder, the T019 scan also reads the crate's `design/` folder. There it prints two lines of `design/mockups.md` that cite another repository's own `src/theme.rs` as a source, which is not a path of this crate, and with those two left out it prints nothing. `test_readme_manifest.py` prints no `FAILURES` (`manifest=reproducible`).

The reviews are recorded in `evidence/review.md` under Q127: cut 1's Fable medium Z2 and its Opus medium re-check, the N1 to N4 round and cut 2's Opus medium Z2 with its three fix rows, which 020.011 built as `d7f09b375ef`, `55a48111a55` and `cefabe56671`. Both fix tests pass in the whole suite at the close.

The orchestrator of the close wrote every change by hand and briefed no worker, because the close is records and pictures with no crate code: `scratch/gallery/shoot.sh`, the 29 pictures and the reference's picture column, the review rows and the doc updates.

<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The scaffold came from `create.sh --level 2 --with-goal`. The fan-out ran two lineages at concurrency 2 under max-iterations: vibe (cli-mistral-vibe, `deepseek-flash`) and pi (cli-pi, `llmgateway/deepseek-v4.1-flash-1017`, max). Each state file holds five complete iterations with the stop reason maxIterationsReached. Vibe answered no 402 or 429, so no lineage moved to cli-pi. The merge gave 155 key findings. The orchestrator wrote the synthesis and read every crate line it keeps.

Stage 2: five Vibe `deepseek-flash` workers read the crate and the sibling rows and wrote the surveys (`OUTCOME exit_code=0` each, none moved to pi). The orchestrator decided the design and wrote it and the docs, because the choices are the deliverable and the bulk is in the surveys.

Review r1: every finding was checked against the crate before it was answered (design section 20). Two Vibe `deepseek-flash` workers did the read-only checks, the sibling checks that read a moved path and the coverage of the new move map (`OUTCOME exit_code=0` each). Two throwaway prototypes in the session scratch folder measured the `const fn hex` compile error and the frame writer. The orchestrator wrote the second version and the doc edits, because each edit was a decision.

Review r2: its eight findings, the `ellipsis` item and the unverified prototype measurements were checked against the crate before they were answered (design section 20). DeepSeek V4.1 Flash workers wrote the doc edits from the orchestrator's fix sheet, and the orchestrator verified each diff. The three prototype rows of design section 1 are now marked as estimates, because their scratch copies were not kept, and C1-03, C1-22 and C1-28 measure them again.

Review r3: its one P2 and the rule 9 item were answered in design section 20. The commit shas became `BASE1`, `END1` and `BASE2` so they no longer share a name with boundaries B1 and B2. `status_text` moves to `layout/overlay.rs` and not into component 26, so the status line keeps its glyphs and no drawn byte changes.

The downloaded web pages of the pi lineage (4.4 MB of third-party HTML under its `.work/web`) were moved to the session scratch folder and are not committed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| DA-1 to DA-13 of `design/ui-architecture.md` | Section 2 of the design |
| AD-1 to AD-5 of `spec.md` | Logged under the operator's overnight order and the coordinator's rulings on review r1 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Lineage citations | pi 196, vibe 213 distinct file and line pairs. 194 and 211 resolve by path |
| Synthesis citations | All 188 file and line pairs of `research.md` outside section 14 resolve to a line with text, checked by script, and the component lines were printed and read. All 15 URLs answered 200. The four lineage pairs that did not resolve are not used |
| Survey spot check | All 389 quoted values of `style.md` stand on their line, and all 167 items of a second parser have the same range in `state.md`, by script. The state totals of `tests.md` do not add up (104 beside 17, 13 and 144), so the design uses its rows and not its totals |
| Measurements | Build and test times, the golden prototype, the `const fn hex` compile error and the frame writer prototype, section 1 of the design, taken in scratch copies outside the tree that were not kept |
| Durable directory manifest | `test_readme_manifest.py` fails at the base by five folders that this unit did not add. The build regenerates it |
| Claims dropped or corrected | The 11 of `research/research.md` section 14 |
| Unverified items | Section 15 of `research/research.md` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The run stopped at its cap.** The new-information ratios of the last iterations were 0.9 and 0.8, so convergence is not claimed.
2. **The style form was the operator's.** The operator picked the Rust sheet at approval (Q083), and the JSON file stays unbuilt.
3. **The build order was the operator's.** Cut 1 ran before 020.009's build and cut 2 after 020.007 (Q084 and Q085).
4. **The pictures are not a proof.** A font differs by machine, so the golden is the proof and the 29 pictures only show the parts.
5. **The import check reads text, not Rust.** Two import forms pass it: `use super::{super::...}`, which climbs to the crate root inside a group, and `use ratatui as rt`, which lets a module name any ratatui path through the alias. Good-faith code writes neither, so the check flags the forms code does use (`super::super`, `crate::{` and `crate as`) and leaves these two to review. The module comment at the top of `tests/architecture.rs` names all four forms.
6. **The look check misses two colour forms.** A colour named by its full path, as in `"red".parse::<ratatui::style::Color>()`, and a colour reached through `use ratatui::style::*` both pass it. Good-faith code writes neither, and review catches them.
7. **133 items are `pub(crate)` where the design planned 18.** The cut 2 review's P2-1 was ruled no narrowing, and design section 11 records the count. Closed 2026-12-05 by `4a6e2dd831f`: under Q143 every folder item the compiler accepts narrower was narrowed, 137 folder items to 18, each survivor called from another folder; design section 11 states both counts.
<!-- /ANCHOR:limitations -->

---
