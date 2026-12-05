---
title: "Implementation Summary"
description: "The desktop-grade look from research to close: the research, the design and all 17 build rows landed, the crate gate is green and the Opus medium build review passed on its narrow re-check."
trigger_phrases:
  - "desktop grade look implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-011-close"
    recent_action: "Closed the packet after the z2 r2 re-check passed 0/0/1"
    next_safe_action: "None. AC-011 stays a step the operator runs"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 011-desktop-grade-look |
| **Status** | Complete (2026-12-05) |
| **Completed** | 2026-12-05. Stages 1 to 3 handed off on 2026-12-03 and 2026-12-04, the build landed on 2026-12-05, its Opus medium review returned REVISE 0/1/5, the fix round landed the same day and the narrow z2 r2 re-check returned PASS 0/0/1 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Stages 1 to 4. The child exists, and the 020 parent and the epic's row 20 name it. The research run gathered cited opportunities, and the synthesis ranked them and was fixed after its peer review. The design turns them into values, rules, 18 mockups and 17 build rows, fixed after its own review. The build then draws every row in the crate and leaves the mono, 16-colour and `--ascii` frames as they were.

### Desktop-grade look for the terminal app

You get a terminal app that reads like a dedicated desktop app. One research lineage of 12 DeepSeek flash max iterations covered our crate, Warp, the context repos and an online survey of desktop-grade TUIs and terminal protocols. The design turns its cited opportunities into surface pairs, values and 17 build rows. The build draws them at truecolor, 256 colours, 16 colours, mono and `--ascii`, with the phone and mono form named for every row.

The 17 rows now built:

| Row | What landed |
|-----|-------------|
| DL-01 | Surface pairs and the surface-scoped look: six inks per surface and polarity, the four chip inks, `Look::on(surface)` for every role, the derived fills with the design's section 3.5 guard and the fixed greys when the terminal does not reply |
| DL-02 | The background query: OSC 11 then device attributes read with `libc::poll` for 200 ms before the key loop, the 0.18 luminance threshold, the swallow rule for one late reply and `BOTS_NO_BG_QUERY=1` |
| DL-03 | Synchronized output: every drawn frame inside `CSI ? 2026 h` and `CSI ? 2026 l`, the end written on a failed draw and `leave_all` writing the end first on a panic, only while a bracket is open |
| DL-04 | The chrome top bar on the chrome pair at every width |
| DL-05 | The active tab cut out of the chrome strip onto the page |
| DL-06 | The docked panel, the command menu and the help panel raised under their rule, blank rows included |
| DL-07 | The detail column and the dock raised beside the list, absent at 92x12 |
| DL-08 | The selection band edge to edge in the lists, the command menu, the picker and the sidebar, following the `❯` and leaving `row_selected` as weight only |
| DL-09 | `●` on a needs-you row and `✗` on a failed row, each on its chip pair |
| DL-10 | The open ask filled across its whole block on the chrome pair with no border and one raised cell between the ask and the column's edges |
| DL-11 | `http` and `https` links written as OSC 8 pairs under the `TERM_PROGRAM` allow-list of Orca, iTerm.app, WezTerm and ghostty |
| DL-12 | `--theme` picks the polarity and skips the query, a live switch flips the pairs and `system` after a skipped query takes the no-reply pairs |
| DL-13 | The crate README, `src/style/README.md`, `src/components/README.md` and the terminal screen reference name the surfaces, the query and its skip switch, the bracket, the composer, the Chat blocks and the links |
| DL-14 | 16 after shots in `captures/after/emulated/`: the desktop and phone grids at 46x36 and 92x12, one `NO_COLOR` frame and one light shot |
| DL-15 | The composer as a Warp-style input editor on the raised pair, with the focused, resting and held looks and no new rule |
| DL-16 | Each Chat exchange raised as one block across the body's width, the gap rows on the page and a failed exchange keeping the raised pair with its mark on the failed chip |
| DL-17 | The Chat welcome block on the raised pair across its rectangle, with no rule and no row added |

### Files Changed

Crate paths in the rows below are relative to `.skilled/crates/bots-tui/`.

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `decision-record.md`, `implementation-summary.md` | Created | The Level 3 child docs |
| `research/` | Created | The research topic, matrix, frontier seed, root config and the `pi` lineage's state |
| `../spec.md` | Modified | Phase map row 11, PD-1's crate order and eleven children |
| `../../spec.md` | Modified | Row 20's Focus names 011 and eleven children |
| `research/research.md` | Modified | The nine peer review findings fixed |
| `research/review.md` | Created | One row per finding with its fix and status |
| `design/visual-spec.md` | Created | The design: surface pairs, the scoped look, the background query, sync output, chrome, fills, selection, chips and links |
| `design/mockups/` | Created | `frames.md`, `build.py`, the renderer copy and the frames D01 to D12 |
| `decision-record.md` | Modified | ADR-002 to ADR-009 under Q110 |
| `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md` | Modified | The DL build rows, the stage 4 order and the stage 4 acceptance rows |
| `design/review.md` | Created | The design review's 13 findings, each with its fix and status |
| `design/visual-spec.md`, `design/mockups/` | Modified | The review fixes: the late-reply rule and skip switch, derived fills, the 0.18 threshold, the ask on the chrome pair, the band role, the Warp composer and Chat blocks with a parity table, and the frames D13 to D18 |
| `decision-record.md` | Modified | ADR-007 and ADR-009 reasons corrected, ADR-010 to ADR-014 added under Q110 |
| `decision-record.md` | Modified | ADR-015 to ADR-019 under Q116: the bracket flag, the raised panels and detail, the band's row finding, the OSC 8 pass and the sweep's pinned-frame point |
| `spec.md`, `tasks.md`, `acceptance-criteria.md` | Modified | The 17 build rows, the stage 4 order and the stage 4 acceptance rows |
| `design/visual-spec.md` | Modified | The build clarifications for the live switch, the bracket close, the whole ask block, the composer's three looks, the failed exchange and the welcome block |
| `graph-metadata.json` | Modified | The generated packet graph |
| `src/style/sheet.rs`, `src/style/look.rs`, `src/style/mod.rs` | Modified | The surface pairs, the four chip inks, `row_band`, the derived fills and the no-reply greys |
| `src/terminal.rs`, `src/event.rs`, `src/app.rs`, `src/lib.rs`, `src/main.rs` | Modified | The query and its 200 ms window, the late-reply swallow, the sync bracket, `--theme` and the `TERM_PROGRAM` read |
| `src/components/` | Modified | The top bar and the tab cut-out, the raised panel, menu, help and theme list, the detail block, the row band and the chips, the composer, the Chat turn and the welcome |
| `src/screens/` | Modified | The activity, inbox and routines bodies and the Chat screen pass the look |
| `src/text/mod.rs` | Modified | The OSC 8 pass over the drawn cells |
| `src/state/chat.rs`, `src/update/overlay.rs` | Modified | Test modules for the file-list keys and the grant confirm step |
| `tests/panes.rs` and `tests/panes/` | Modified and created | One module per row for the `dl_04` to `dl_12` and `dl_15` to `dl_17` tests |
| `tests/chat.rs`, `tests/pty_smoke.rs`, `tests/gallery.rs`, `tests/golden.rs`, `tests/golden/tiers.txt` | Modified | The `vr_09` expectation, the query and bracket tests, the surface tests and the pinned tiers frame |
| `README.md`, `src/style/README.md`, `src/components/README.md` | Modified | DL-13: the surfaces, the query and its skip switch, the bracket, the composer, the Chat blocks and the links |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modified | DL-13: the terminal screen reference names the same forms |
| `captures/after/emulated/` | Created | DL-14: 16 PNGs with their `.ans` and `.txt` siblings, plus `run.tsv` and `run-meta.txt` under `captures/after/` |
| `scratch/capture/` | Created | The harness copy: `capture.sh`, `render.py`, `sheet.py`, `window.sh`, `shots-after.tsv`, the payloads and the selftest samples |
| `scratch/perf/` | Created | The three measurement reports, their `.jsonl` files and their `cases` files |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

`recommend-level.sh` set the level and `create.sh` scaffolded the child. `fanout-run.cjs --preview --only-lineage pi` showed the lineage command before the real run, and the run then went in the background with `PI_BLACKHOLE_PASSIVE=true`. Strict validation and the epic goal counts ran before the handoff commit.

Every build row ran as one worker brief on `cli-pi` with `llmgateway` `deepseek-v4.1-flash-1017` at thinking `max`. The orchestrator verified each row before it landed and made small fixes by hand: the chip span split in `turn.rs`, two test expectations (`dl_16`'s band cells and `vr_09` in `tests/chat.rs`), the raised look passed to `welcome_rows` in `chat.rs` as two arguments, the welcome heading's ink on a fill in `welcome.rs`, the sweep's argument count for clippy and the shot sizes in `shots-after.tsv`.

The build review's fix round ran nine `cli-pi` DeepSeek briefs, up to five at once on separate files, one finding each. The orchestrator saw each new test red under the old code or the review's mutation before committing it, and made small edits by hand: the tile-edge tolerance in the sweep tied to a cell that holds a band, the `Swallow` doc sentence, ADR-007, ADR-019, ADR-020, AC-005, AC-011 and this record.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The seven open questions settled under the overnight order Q110 (ADR-002 to ADR-008) | The coordinator's rulings, each the recommendation of the synthesis and its review, saved for the operator at 07:00 |
| Frames laid over 009's built bodies by a script (ADR-009) | No word or glyph can drift from 009, so the mockups show only the fills |
| One `pi` lineage through `--only-lineage` (ADR-001) | It keeps 019.001's lineage layout the coordinator asked for, and this stage stops before the synthesis Fable writes |
| The design review's choices under Q110 (ADR-010 to ADR-014) | The coordinator's rulings on the review: swallow a late reply, derive the fills, split the ask from the band, take Warp's composer and blocks, and draw the missing frames |
| Six seed nodes over our crate, Warp, two halves of the context repos, the online survey and the protocols | Each context repo sits in exactly one node, and every topic the order names has a node |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Research run | `ls research/lineages/pi/iterations/iteration-*.md \| wc -l` printed `12`. The runner exited 0 with `succeeded`, and `findings-registry.json` reads `COMPLETE` with 117 key findings |
| Strict validation of this child and the 020 parent | `validate.sh --strict --quiet` printed `RESULT: PASSED` for each at the handoff commit |
| Epic goal counts | The counts command of the epic goal printed `20`, `20`, `20` and `19` |
| Synthesis review | `rg -c '\| (P0\|P1) \|.*\| open \|' research/review.md` printed nothing, and the nine rows read `fixed` |
| Mockups | `/usr/bin/python3 design/mockups/build.py --check` printed `checked=18 stale=0` after the design review's fixes |
| Build rows | `rg -c '^\| DL-[0-9]{2} \|' spec.md` printed `16` at the design handoff and `17` after DL-17 was added |
| Design review | `rg -c '\| fixed \|' design/review.md` printed `13` |
| Worker checks | Two read-only DeepSeek workers through `pi-worker.sh`: every one of the 65 paths in the build table exists (`MISSING_COUNT=0`), and an independent recompute of the 15 derived fills and 75 ink figures matched section 3.5 with `FLOOR_FAILS=0` |

### Build

| Check | Result |
|-------|--------|
| Crate gate | `cargo fmt --check` exit 0, `cargo clippy --locked --all-targets -- -D warnings` exit 0 and the full suite through `suite-lock.sh` exit 0 with 1085 passed and 0 failed over 14 test binaries |
| Row tests | `ct dl_NN_` counts: `dl_01` 1, `dl_02` 2, `dl_03` 2, `dl_04` to `dl_12` 1 each, `dl_15` 1, `dl_16` 1, `dl_17` 1, matching `spec.md` section 3. `dl_sweep_every_recorded_state_keeps_its_cells` passes |
| Goldens | `git diff 8fdc8cea78c..HEAD` on `tests/golden/lists.txt`, `panels.txt` and `chat.txt` prints nothing |
| z2 r2 re-check | PASS with 0 P0, 0 P1 and 1 P2. Nine mutations of the fixed rules each turned a test red, and the full suite through `suite-lock.sh` exited 0 with 1090 passed and 0 failed over 14 test binaries. AC-012 reads Met |
| Review fix round | `cargo fmt --check` exit 0, `cargo clippy --locked --all-targets -- -D warnings` exit 0 and the full suite through `suite-lock.sh` exit 0 with 1090 passed and 0 failed over 14 test binaries, five tests more than the build. Each finding's commit and red-first test is in `evidence/review.md` |
| Dependencies | `git diff 7df6b83805f -- .skilled/crates/bots-tui/Cargo.toml` prints nothing |
| Mockups | `/usr/bin/python3 design/mockups/build.py --check` prints `checked=18 stale=0` on the final tree |
| DL-13 | `rg -c 'OSC 11\|surface pair'` prints 5 for `README.md` and 7 for `src/style/README.md` |
| DL-14 | `ls F/captures/after/emulated/*.png \| wc -l` prints 16, with one light shot `16-chat-rows-light.png` taken with `--theme light`, shots at 46x36 and 92x12 and one `NO_COLOR` frame. The run used `--no-window`, so no real window was driven |
| AC-011 | Skipped on 2026-12-05. Running the real-window check would drive the operator's own terminal windows, which the build may not do (ADR-007), so the check stays for the operator |

### Measurements

The measurement check ran three times per case through 019's harness. Medians are over the good runs and a range is the min to max where the record carries one. The before set ran the release binary from `8fdc8cea78c`, the head before the first look commit, and the report's Head column names the measuring head, `a3c9430a71a`. Records: `scratch/perf/before.md`, `after-skip.md`, `after-silent.md` and their `.jsonl` and `cases` files.

**Before**, release binary from `8fdc8cea78c`:

| Metric | Median | Min to max |
|--------|--------|------------|
| `ui-idle` ready | 157 ms | 147 to 289 ms |
| `ui-idle` idle wake-ups | 8.63 per s | - |
| `ui-idle` cpu | 0.1 percent | - |
| `ui-idle` rss | 4.9 MB | - |
| `ui-redraw` cpu per key | 0.55 ms | 0.55 to 0.55 ms |
| `ui-inbox-large` first frame | 162 ms | 158 to 165 ms |

**After, skip** (`BOTS_NO_BG_QUERY=1`):

| Metric | Median | Min to max |
|--------|--------|------------|
| `ui-idle` ready | 156 ms | 145 to 156 ms |
| `ui-idle` idle wake-ups | 8.64 per s | - |
| `ui-idle` cpu | 0.2 percent | - |
| `ui-idle` rss | 4.9 MB | - |
| `ui-redraw` cpu per key | 0.65 ms | 0.65 to 0.65 ms |
| `ui-inbox-large` first frame | 162 ms | 161 to 166 ms |

**After, silent** (no reply to the query):

| Metric | Median | Min to max |
|--------|--------|------------|
| `ui-idle` ready | 461 ms | 416 to 473 ms |
| `ui-idle` idle wake-ups | 8.63 per s | - |
| `ui-idle` cpu | 0.4 percent | - |
| `ui-idle` rss | 4.9 MB | - |
| `ui-redraw` cpu per key | 0.65 ms | 0.60 to 0.65 ms |
| `ui-inbox-large` first frame | 470 ms | 426 to 474 ms |

**After the review fix** (`BOTS_NO_BG_QUERY=1`, release binary from `8a936980899`, stdout's kind read once and the bracket open sent in the frame's flush), `ui-redraw` only, record `scratch/perf/after-fix.md`:

| Metric | Median | Min to max |
|--------|--------|------------|
| `ui-redraw` cpu per key | 0.45 ms | 0.25 to 0.55 ms |

Verdict by PD-21, an after median at most the before median plus the larger max-minus-min spread of the two sets:

- `after-skip` passes on ready, wake-ups, rss and first frame.
- `after-skip` failed its cpu per key bar. The median was 0.65 ms against 0.55 ms with no spread. After the review fix the median is 0.45 ms, within the bar, so no waiver is needed. The fix run's spread is wide, 0.25 to 0.55 ms over three runs at a load of about 4.5.
- `after-silent` ready is 305 ms over `after-skip`, where the bar allows 200 ms plus the larger spread. Here that spread is 57 ms, so the bar allows 257 ms. ADR-020 accepts it and leaves the plan's lever, starting the read workers before the query, for the operator.
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Nothing is rendered in a real window.** The contrast figures are computed, and macOS Terminal was not checked (ADR-007). The real-window check AC-011 was skipped on 2026-12-05 because running it would drive the operator's own terminal windows. The operator confirmed the waiver under Q136, and the check stays a step the operator runs.
2. **The frontier cannot grow past depth 1.** The six seed nodes fill the node cap of six at 12 iterations, so leaves record follow-up questions without new nodes. The synthesis reads them from the registry.
3. **CPU per key met its bar only after the review fix.** The build measured 0.65 ms against 0.55 ms. After the fix the median is 0.45 ms over three runs, with a wide 0.25 to 0.55 ms spread.
4. **The silent window costs 305 ms at start, and keys typed in it are dropped.** With no reply to the query, ready is 461 ms against 156 ms with `BOTS_NO_BG_QUERY=1`, and the bar allows 257 ms. ADR-020 accepts both. The plan's lever is to start the read workers before the query.
5. **A cut or wrapped link carries only its drawn part.** The OSC 8 pass writes the cells that are drawn, so a link cut by the column edge or wrapped across rows links only its visible part (ADR-018). The link is not a list row and not the full-screen viewer.
6. **The light shot sits on a dark page.** The capture harness renders the page in its own dark background, so `16-chat-rows-light.png` shows light surfaces on a dark page, not a light page.
7. **The shots sit in an `emulated/` subfolder.** The harness writes PNGs there, so DL-14's `ls F/captures/after/*.png` finds none. `ls F/captures/after/emulated/*.png | wc -l` prints 16.
8. **A link's bytes grow with the square of its length.** Every cell of a link carries the whole OSC 8 pair, so a partial redraw never leaves a link open. A 120x40 list whose every row holds a 100-char link writes 460296 bytes against 4296 with links off. The cost falls only on cells the diff repaints. A backend that writes one pair per run of same-target cells, or a length cap on linked targets, is on the 020 follow-up list (z2 r2 P2-1, deferred). Closed 2026-12-05 by `4a6e2dd831f`: `pane_frame::LinkRuns` writes one pair per run, so the same frame writes 8856 bytes (ADR-018's amendment).
<!-- /ANCHOR:limitations -->
