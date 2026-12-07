---
title: "Implementation Summary"
description: "Phase 20.4 built, through fix round 1, the close-up and the Q118 round: the six navigation and help rows, the list row click and the Chat tab's d."
trigger_phrases:
  - "navigation and help implementation summary"
  - "phase 4 navigation and help summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help"
    last_updated_at: "2026-12-04T18:00:00Z"
    last_updated_by: "020-004-r2a"
    recent_action: "Round 2A: rows 4 to 7 built (ADR-016 to ADR-019)"
    next_safe_action: "Round 2B: text selection; then the Opus medium review"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-004-summary"
      parent_session_id: null
    completion_pct: 85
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
| **Spec Folder** | 004-navigation-and-help |
| **Status** | Complete |
| **Completed** | 2026-12-04, Q118 round |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Built on 2026-12-04 from the base below, one commit per row, each with its red run in the commit body. The Z2 review (Fable 5.2 medium) returned pass with 0 P0, 0 P1 and 6 P2 and named a test-fixture flake outside the diff. Fix round 1 answered all seven in new commits, each behaviour fix red first. The narrow re-review (round 2) passed with 0 P0, 0 P1 and 2 P2, and the close-up fixed both. The Q118 round then built what the operator ruled on 2026-12-04: the list row click (#27), the Chat tab's `d` (#26, REQ-012) and the key map's threshold at 100 (#28). All twelve acceptance rows are Met and the unit is Complete, with the Q118 commits waiting on the coordinator's narrow Fable review.

### Phase 4: navigation-and-help

The six rows are built, each with tests named after it. Under Q118 a click on a list row under `--mouse` selects that row through the row map each list screen now exports (ADR-006), and on the Chat tab `d` docks the conversation's fields under the transcript (ADR-010). `d` opens a list row's detail wherever no detail column is drawn (ADR-002), help draws one row per key with its description, the menu lists the opening context's keys and runs each as its key does (ADR-004), the letters a filter matches draw bold, `Esc` returns from a drill with a `from <Tab>` crumb (ADR-005) and `--mouse` turns on the wheel and the tab click, passed through by `bots ui --mouse`.

Fix round 1 changed what the review found: the wheel and the click do nothing without `--mouse`, the crumb draws only where the tab bar still fits it, the detail context closes once its row is gone, the menu leaves the two exit keys out (ADR-009), eight paths gained a test each, and the fake CLI's fd probe retries so a stat race cannot read `open`.

Round 2A (Q123, Q125, Q128) built the held rows. The screen opens on Chat with the composer focused on the bot last chatted with, which the runtime now records per repository and names as `checkout.lastBot` (`3970fb9b50b`, `66e0484765f`, ADR-016). An empty transcript centres a welcome block with a form per empty state and clickable key lines, and the focused composer reads `Message <bot>` (`12d0c438f4d`, ADR-017). Chat failures stand on a notice row above the composer with a clickable key, and a composer click focuses it and places the caret (`f038714b5d4`, ADR-018). An ask's choices take a click through `Enter`'s path (`b3856506fb5`, ADR-019). The surroundings test holds the welcome block and the notice row (`ccd2225ef38`). The unit stays In Progress for round 2B, text selection.

Round 2B (Q129) added Claude Code's in-app selection set, as its fullscreen docs describe it, and closed the unit. Under capture a drag in the body selects text in reading order, a double-click a word, file path or URL and a triple-click the drawn line, read from the frame the screen draws and marked in the new sheet role `selection` (`a7a5c015744`). The release copies through `pbcopy`, `wl-copy`, `xclip` or `xsel`, the tmux buffer inside tmux and OSC 52 over SSH, with a toast naming the path or the failure, and `Ctrl+Shift+C` copies again (`c39649ff90d`). A scrolled transcript offers `Jump to bottom` above the input, and a click or `End` jumps (`376fcc8c1c6`). Cmd-click or Ctrl-click opens an `http` or `https` link through `open` or `xdg-open` (`478949ae68a`), and help and the guides name the set, the native-selection keys and `--no-mouse` (`916b87ea1cc`). ADR-020 records the readings. The same round fixed the four P2 items of 020.005's narrow close check (`68e68898a65`).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/src/selection.rs`, `src/clipboard.rs`, `src/components/selection_mark.rs` | Create | The in-app selection and its text, the copy paths and the toast, and the selection mark (round 2B) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The `detail` context and its rows, the `description` field, the `Esc back` rows and the mouse help labels |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The detail flag, the help key rows, the menu's key entries, the drill origin and the wheel and click messages. Fix round 1: the mouse flag gate, `detail_open` and the exit keys left out of the menu |
| `.skilled/crates/bots-tui/src/screens/activity.rs`, `inbox.rs`, `routines.rs` | Modify | The detail page over the body (TX-03), re-anchored from `view/panes.rs` |
| `.skilled/crates/bots-tui/src/components/pane_frame.rs` | Modify | `Body::detail_page` (TX-03) |
| `.skilled/crates/bots-tui/src/components/palette_panel.rs` | Modify | The name column width (TX-14) and the bold match letters (TX-20) |
| `.skilled/crates/bots-tui/src/components/tab_bar.rs` | Modify | The `from <Tab>` crumb (TX-24) and `tab_at` (TX-26), re-anchored from `view/tabs.rs`. Fix round 1: the form is chosen without the crumb |
| `.skilled/crates/bots-tui/src/components/help_panel.rs` | Modify | One test drawn at 80x60 for the longer help list (TX-09) |
| `.skilled/crates/bots-tui/src/layout/palette.rs` | Modify | Help rows one key per row (TX-09) |
| `.skilled/crates/bots-tui/src/style/metrics.rs` | Modify | `HELP_DESCRIPTION_MIN` (TX-09) |
| `.skilled/crates/bots-tui/src/terminal.rs`, `event.rs`, `lib.rs`, `app.rs` | Modify | Mouse capture under `--mouse`, the wheel and click events, the flag and `State::mouse` (TX-26). Fix round 1: `enter_all` split out of `suspend` so a test holds capture after a stop |
| `.skilled/bin/bots.cjs` | Modify | The `ui` verb passes `--mouse` through (PD-4) |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Modify | The `tx_03_`, `tx_09_`, `tx_14_`, `tx_20_`, `tx_24_` and `tx_26_` state and render tests, and the fix round's cases |
| `.skilled/crates/bots-tui/tests/end_to_end.rs` | Modify | Fix round 1: help names the mouse when the `App` starts with the flag |
| `.skilled/crates/bots-tui/tests/fixtures/bots`, `tests/fixtures/README.md` | Modify | Fix round 1: the fd probe retries five times, and the README says why |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Modify | The `tx_26_` capture and wheel test |
| `.skilled/crates/bots-tui/tests/chat.rs` | Modify | Row 0's `tx_27_` sort case and the `tx_26_` transcript wheel case (ADR-007), which sets the mouse flag since fix round 1 |
| `.skilled/crates/bots-tui/tests/golden/panels.txt`, `lists.txt` | Modify | Rewritten with `BOTS_GOLDEN_WRITE=1`, frames named per commit |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | The `--mouse` pass-through test |
| `.skilled/crates/bots-tui/README.md` | Modify | The `--locked` build line, the key table and the `--mouse` flag row |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | The detail context, the described help, the menu's key entries, `Esc back` and the mouse |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | The menu's key entries, `Esc` after a drill, `d` and `bots ui --mouse` |
| `decision-record.md` | Create | ADR-001 to ADR-009 |
| `evidence/review.md` | Create | The Z2 round 1 build row and one row per finding with its fix commit |

### Gates

T000 ran these at the base. Each result is the command output read at `e4d7ed57a92`.

| Gate | Check | Result |
|------|-------|--------|
| D2 | No `Unmet` row in the four 018 units' `acceptance-criteria.md` or in `016-improvement-research/006-terminal-ux-research/acceptance-criteria.md`, and `git merge-base --is-ancestor <sha> HEAD` exits 0 for each unit's merge sha | Open: each `rg -c` printed nothing |
| Approval | The last line of `001-key-map-delta/design/key-map.md` reads approved and met, so the three key-changing rows may build (REQ-007) | Open: printed `1` |
| 019.003 wait (PD-15) | The whole-unit check, or the approval record with escape A or escape B, as W2 lists them | Open by the whole-unit check: `rg -c '\| Unmet \|'` on 019.003 printed nothing |
| Crate order | No `Unmet` row in `003-composer-editing/acceptance-criteria.md`, the previous crate child (PD-1) | Not met literally: printed `4` (TX-10 held, question #20). Built on the dispatch, ADR-008 |
| Struck rows (PD-17) | The rows of this child the approval record's `Struck rows:` line names, each closed `Waived` | None: the `Struck rows:` line is empty |

The commands, from the repository root:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
for u in 013-grants-and-skills 014-trigger-extensions 016-guide-refresh 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done
rg -c '\| Unmet \|' $P/016-improvement-research/006-terminal-ux-research/acceptance-criteria.md
rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md
rg -c '\| Unmet \|' $N/003-composer-editing/acceptance-criteria.md
```

Base: e4d7ed57a9202151cd368c71b6050b6ca9601d1e
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The orchestrator wrote the crate rows in sequence in its own hands, one commit per row with its red run, and pi workers wrote the guides (ADR-001). Z2, one Fable 5.2 medium review, read the build. Fix round 1 then ran in the same hands: one commit per finding, each behaviour fix with a test that failed on the head first, the fixture flake first and on its own.

| Commit | What |
|--------|------|
| `2f82fe91d32` | Row 0: the `tx_27_` draft-order sort case |
| `ee74a710f19` | Row 0: `--locked` in the crate README |
| `5f4001dea55` | TX-03, `d` opens a list row's detail |
| `a4557239265` | TX-09, one described help row per key |
| `43ca893a189` | TX-14, the opening context's keys in the menu |
| `83e1667dc45` | TX-20, bold match letters |
| `61a3053d946` | TX-24, `Esc` back to the drill origin |
| `98d1bafab7d` | TX-26, the wheel and the tab click under `--mouse` |
| `eb9779da9ef` | TX-26, `bots ui --mouse` |
| `7aa94f3d88c` | The guides |
| `8747baaf4ed` | Fix round 1: the fd probe flake |
| `0da2743b50f` | Fix round 1: P2-1, no mouse without the flag |
| `3025dfb11af` | Fix round 1: P2-3, the detail needs its row |
| `1c4ede9573f` | Fix round 1: P2-2, the crumb only where it fits |
| `1c8135f144f` | Fix round 1: the bound-label test opens the detail over a row |
| `f17f11ae48c` | Fix round 1: P2-6, no exit keys in the menu (ADR-009) |
| `94e23f50712` | Fix round 1: P2-4, eight tests, each proved by its mutation |
| `db698af4441` | Close-up: N-1, a read that leaves no row clears the detail flag |
| `5ea7fb0f1d1` | Close-up: N-2, the fd probe pauses after a failed try |
| `d9da6e111c1` | Q118 #27: a click selects the list row under it (`tx_26_` per list screen) |
| `3348c84574c` | Q118 #26: the Chat tab's `d` docks the chat fields (REQ-012, ADR-010) |
| `aeb025a77ac` | Q118 #28: the key map's `d` threshold reads 100 (ADR-002 confirmed) |
| `a750c13529c` | Q118 #21, 020.002: a failure leads the finished-run line (020.002 ADR-012) |

### Deviations

- D4 names Vibe workers. `vibe-worker.sh` reads the keychain, so the crate rows were written by the orchestrator and the guides by pi workers (ADR-001).
- `d` binds below 100 columns, where no detail column is drawn (ADR-002). The operator confirmed it under Q118 and the key map now says 100.
- The Chat tab's `d` and the click on a list row were held for the operator (ADR-003, ADR-006) and are built under Q118 (ADR-010, ADR-006 resolved).
- Q118 round: the orchestrator wrote the crate code, as ADR-001 records, and cli-pi workers wrote each guide sentence, one change per brief. The spec records were written by hand, because each is a judgement the brief would have had to spell out whole.
- Q118 round: the key map labels both `d` keys `d detail`, and help and the menu read a description by label alone, so the Chat row first made Routines' menu describe its `d` as the chat fields. `keys::description_in` reads the row bound where the panel was opened (ADR-010).
- Round 2A: the welcome block's tab and menu lines read `Alt+1 2 3` and `Esc /`, not the mockup's `1 2 3` and `/`, because Q128 makes a digit and `/` text in the focused composer (ADR-017). The queued-line click waits for 020.007's queue (ADR-018). The crate code was written by the build agent, as in earlier rounds.
- The build started on the dispatch while 020.003 still had held rows, so the literal crate order check under Gates does not pass (ADR-008).
- Fix round 1: P2-3's fix made `every_bound_label_is_drawn` red, because it opened the detail with no row. A separate commit, `1c8135f144f`, moves that case onto a selected row. `tx_24_the_crumb_draws_wide_and_narrow` read the crumb at 60 columns, which P2-2 removes on purpose, so its narrow case moved to 80.
- Fix round 1: the fd probe stress left 1 false `open` in 4,500 after the fix, against 90 in 1,500 before. The close-up adds a 10 ms pause after a failed try so one burst cannot span the five tries. Its gain is argued, not measured: the review's 1,500-run stress gave 0 with and without it, so its commit carries no red run.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| D1: it builds only its six rows, TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26, as section 7 of `$P/016-improvement-research/006-terminal-ux-research/research/research.md` states them, and opens only on the waits in Phase Context | The research's review passed every row and each of the 28 rows lands in exactly one child, so a row built twice or not at all shows up on the phase map |
| D2: it binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` | Three of the six rows change keys, and the operator approves a key change before it ships, so the delta is the only source of a bound key |
| D3: crate order, one crate unit at a time, 019.003 first, closed as a whole unit or released by an escape clause of PD-15, then 020.002 to 020.007 in number order (PD-1) | `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so literal file disjointness is impossible and one owner at a time is the only safe order |
| D4: Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file | A brief that holds one change is reviewable, and the cap keeps two live workers off one file |
| D5: one Fable 5.2 medium review of the child's diff before merge and a narrow Fable re-review per fix commit, with no Opus stand-in | The operator's standing order is to review with Fable only, so a usage limit stops the review and is reported rather than swapped |
| D6: each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml` and the playbook stays at 58 scenarios | A test named after its row is what `ct tx_NN_` finds, and the lock keeps the full suite from running beside another crate unit |
| D7: no change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6, with no Anthropic branding, logo or wording | The child is a terminal UX change, so the bot lifecycle and the branding bar stay as the build goal set them |
| D8: `Esc` per PD-6, TX-03's detail view is a new context `detail` where `d` or `Esc` closes it, and TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, with no drill pending `Esc` there still doing nothing | `Esc` keeps one meaning per context, so the key never closes a detail in one place and steps back in another |
| D9: `--mouse` per PD-4, off by default, it turns on capture so the wheel scrolls lists, the transcript and panels one step and a click selects a tab or a row, and the `ui` verb in `$B` passes it through to `bots-ui` | Capture takes native selection away, so the operator asks for it with a flag and the default leaves the terminal as it was |
| D10: the palette never lists a prompt row, so approve and deny never appear in it, and a verb still waits on the confirm line | A prompt row in the palette would run an approve or a deny without the confirm line, so the palette lists only the actions of its context |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Each result was read from the command's output and exit status at `94e23f50712`, the last code commit of fix round 1, the gates again at `5ea7fb0f1d1`, the last code commit of the close-up, and again at `a750c13529c`, the last code commit of the Q118 round.

| Check | Result |
|-------|--------|
| `ct tx_03_`, `ct tx_09_`, `ct tx_14_`, `ct tx_20_`, `ct tx_24_` and `ct tx_26_` | Each printed at least `1`: render_keys `tx_03_` 7, `tx_09_` 5, `tx_14_` 6, `tx_20_` 3 and `tx_24_` 9 passed, and `tx_26_` 15 across lib, chat, end_to_end, pty_smoke and render_keys |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -D warnings` and the full `cargo test --locked` through `suite-lock.sh` | fmt exit 0, clippy exit 0 with no warning, the suite exit 0 with 807 passed, 0 failed and 1 ignored (797 at the review, plus ten new tests). At the close-up the same: 807 passed, since N-1 added checks to an existing test |
| The playbook validator | `PASS`, `scenarios=58`, `violations=0` |
| The approval line of `001-key-map-delta/design/key-map.md` | printed `1` |
| The npm suite and typecheck through `suite-lock.sh` | npm exit 0 with 73 files and 1,648 tests passed, typecheck exit 0 |
| The Fable 5.2 medium review rows in `evidence/review.md` | The round 1 and round 2 rows read pass, and no row reads fail. The seven round-1 `z2-` rows read closed, and N-1 and N-2 read fixed |
| `validate.sh --strict` and the acceptance rows | `RESULT: PASSED` with 0 errors and 0 warnings, and check-goal `RESULT: PASSED (5/5 checks)`. Nine rows Met; AC-006 and AC-011 Unmet on question #27 |
| Q118 round, at `a750c13529c` | `ct tx_26_` printed `5` and `ct tx_03_` printed `1`. fmt and clippy exit 0. The locked crate suite exit 0 with 881 passed, 0 failed and 1 ignored (807 at the close-up, plus 69 from the 020.005 merge and the five new tests of this round). The golden was rewritten once, for the three `help: the keys on chat 80x24` frames. The npm suite through the lock exit 0 with 74 files and 1,652 tests passed, and typecheck exit 0. The playbook `PASS`, `scenarios=58`, `violations=0`. Strict validation `RESULT: PASSED` on 020.004, 020.002 and `001-key-map-delta`, and `rg -c '\| Unmet \|'` prints nothing for 020.004 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A click selects as the arrow keys do.** In a list scrolled past its top the window then follows the keys' scroll rule, so the clicked row can move on screen while it stays in view.
2. **The Chat fields panel takes rows from the transcript.** While it is open the transcript and the composer draw in the rows above it.
3. **A long detail page is cut at the body's last row.** Nothing scrolls it and no mark names the cut. The side column cuts the same way, and `Enter` opens the whole ask.
4. **Some cells of the tab bar are dead to a click.** The blank between a tab's digit and its label and the ` (n)` count after `Inbox` select nothing; the digit and the label do.
5. **`suspend` itself is not under test.** It stops the whole process group, so a test cannot call it. The modes it sets again on return are held through `enter_all`, but the call from `suspend` is not.
6. **The fd probe can still misread under heavy stress.** Five tries left 1 false `open` in 4,500 beside six processes that stat `/dev/fd/1`; in a suite the only colliders are the fixture's own probes. The pause after a failed try should lower that further, but no run has measured it.
7. **`--mouse` is off by default.** Without the flag the guard never enables capture, and a mouse report that still arrives does nothing, so native selection stays (D9).
<!-- /ANCHOR:limitations -->

---
