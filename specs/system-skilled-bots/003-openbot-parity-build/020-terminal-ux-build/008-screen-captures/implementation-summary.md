---
title: "Implementation Summary"
description: "Records the planned state of phase 20.8: the screen-capture harness, the inventory and both sets are planned and nothing is captured yet."
trigger_phrases:
  - "screen captures implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures"
    last_updated_at: "2026-12-02T09:10:53Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the child"
    next_safe_action: "Run tasks.md from its first task"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-008-summary"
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
| **Spec Folder** | 008-screen-captures |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing yet. The plan is written.

The shorthands are `$P` for `specs/system-skilled-bots/003-openbot-parity-build`, `$N` for `$P/020-terminal-ux-build`, `$F` for `$N/008-screen-captures`, `$CR` for `.skilled/crates/bots-tui`, `$H` for `$F/scratch/capture`, `$CB` for `$F/captures/before`, `$CA` for `$F/captures/after` and `$L` for the suite lock at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

### Phase 8: screen-captures

The operator wants a picture of every screen and UI part of the `bots-ui` terminal app, and none exists. The purpose is a re-runnable capture harness, an inventory of every screen and UI state derived from the crate source, a before set taken now and an after set taken once 020.007 has merged, each set with an index and a contact sheet (D1). The before set is taken at the `Base:` sha, before any 020 crate change, and the after set is taken once 020.007 has merged into `system-skilled-bots`, so the child closes only after the after set (D1). Both methods run (Q072): the emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG, and the real-window set uses the `screencapture` fallback (Q073), where one Terminal.app window opened by `osascript` (`do script`) attaches to the same tmux session and is shot with `screencapture -l <window id> -o -x`, then closed by the id it recorded, with keys always going through `tmux send-keys` so no Accessibility permission is needed and no computer use runs (D3). The data comes from the crate's fake bots CLI `$CR/tests/fixtures/bots` and its payloads, reached through a harness shim the harness writes at `<tmp>/tree/.skilled/bin/bots.cjs`, because the screen runs `node <skilled tree>/.skilled/bin/bots.cjs` (`src/cli.rs:71`), and a state that still needs a product change is listed in the inventory as unreachable with its reason, never skipped silently (D6).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `scratch/capture/capture.sh` | Created | The driver: `--set before` or `--set after`, with `--only <nn>` for one shot, builds the temp world and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py` and `window.sh`, then prints its temp root at the end (D4, D6, D8, D10) |
| `scratch/capture/shots-before.tsv` | Created | The before shot list, tab separated: `nn`, `state`, `cols`, `rows`, `scenario`, `env`, `window` and `keys`, written from the inventory's `yes` rows (D6, D7, D8) |
| `scratch/capture/shots-after.tsv` | Created | The after shot list, the same columns, written from the after table's `yes` rows (D6, D7, D8) |
| `scratch/capture/render.py` | Created | The `.ans` to PNG renderer with `--self-test`, drawing bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs in Menlo (D5) |
| `scratch/capture/window.sh` | Created | One real-window shot: opens one Terminal.app window attached to the tmux session, shoots it with `screencapture -l`, then closes only the window whose id it recorded (D3, D9) |
| `scratch/capture/sheet.py` | Created | `--set before` or `--set after` writes the set's `index.md` and `contact-sheet.html` (D8, D9) |
| `inventory.md` | Created | The inventory: a `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows, each with its scenario and keys, its size, its source line and `yes` or an unreachable reason (D1, D6, D7, D8) |
| `captures/before/` | Created | The before set's PNG, ANS and TXT shots under `emulated/` and `window/`, with its `index.md` and `contact-sheet.html` (D8, D9) |
| `captures/after/` | Created | The after set's PNG, ANS and TXT shots under `emulated/` and `window/`, with its `index.md` and `contact-sheet.html` (D8, D9) |
| `evidence/review.md` | Created | The review rows, each ending `\| fable \| medium \| pass \|` or `\| fail \|` (D11) |

### Gates

T000, T007 and T012 run each check and record its result here.

| Gate | Check | Result |
|------|-------|--------|
| Base sha | `git rev-parse HEAD` written as the `Base:` line | Not run |
| No 020 row at Base | `rg -c 'fn tx_' $CR/tests` prints nothing at that sha | Not run |
| Screen Recording permission | The outcome of the first `window.sh` shot, recorded once and never retried in a loop (D9) | Not run |
| After base | The head that holds 020.007, written as `After base: <sha>` at T012, and `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0 | Not run |

Base: (written at T000)
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. The close fills this section.

### Waves to Come

| Wave | Workers | Tasks | Verify |
|------|---------|-------|--------|
| W1 | 4 | T001 to T004, four workers in parallel on disjoint files: `$F/inventory.md`, `$H/render.py`, `$H/capture.sh` and `$H/sheet.py` | REQ-001, REQ-002, REQ-003 and REQ-006 |
| W2 | 2 | T005 and T006, two workers in parallel: `$H/shots-before.tsv` and `$H/window.sh` | REQ-004 and REQ-005 |
| W3 | 1 | T007, build the release binary and run `bash $H/capture.sh --set before` twice | REQ-002, REQ-004 and REQ-005 |
| W4 | 1 | T008, `python3 -I $H/sheet.py --set before` | REQ-006 |
| W5 | 1 | Z1, one Fable 5.2 medium review of the before set into `$F/evidence/review.md` | REQ-010 |
| W6 | 1 | Z2, one fix commit per finding, each with a narrow Fable 5.2 medium re-review row | REQ-010 |
| W7 | 1 | Z3, close the before set: mark AC-001 to AC-007 `Met` with evidence and stop at `HANDOFF BEFORE-SET` | REQ-001 to REQ-007 |
| W8 | 1 | T010, the `## After set` table at the 020.007 merge head | REQ-008 |
| W9 | 1 | T011, `$H/shots-after.tsv` from the after table's `yes` rows | REQ-008 |
| W10 | 1 | T012, rebuild the release binary at the merge head and run `bash $H/capture.sh --set after` | REQ-008 and REQ-009 |
| W11 | 1 | T013, `python3 -I $H/sheet.py --set after` | REQ-009 |
| W12 | 1 | Z4, one narrow Fable 5.2 medium re-review of the after set | REQ-010 |
| W13 | 1 | Z5, close: every acceptance row `Met`, strict validation, the 020 map row for 008 set to `Done` | REQ-011 |

### Deviations

The plan unit recorded these deviations from the phase's default shape, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The harness is spec-folder tooling under `$H` and writes no product file, so the child holds no crate file order and no shared file | D2 |
| 2 | The real-window set uses the `screencapture` fallback and not computer use, because computer-use tools are not connected | Q073, D3 |
| 3 | The child stays open until the after set, which waits for 020.007 merged into `system-skilled-bots` | Q071, D1 |
| 4 | The data comes from the crate's fake bots CLI through a harness shim, not from a real runtime, and a state that needs a product change is listed as unreachable | D6 |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| D | Decision | Why |
|---|----------|-----|
| D1 | Scope: every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set. | A record taken only after the build loses the before state, and the after set cannot exist before 020.007 merges. |
| D2 | Writes no file under `.skilled/`. The harness is spec-folder tooling under `$H`, not product code. 008 holds no crate file order and no shared file, because it only reads the crate and runs its release binary. | The child only reads the crate and runs its release binary, so it needs no crate file order and no shared file. |
| D3 | Both methods (Q072). The emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG. The real-window set uses the `screencapture` fallback (Q073): one Terminal.app window opened by `osascript` (`do script`) attaches to the same tmux session and is shot with `screencapture -l <window id> -o -x`, then closed by the id it recorded. Keys always go through `tmux send-keys`, so no Accessibility permission is needed. No computer use. | Computer-use tools are not connected (Q073), and `tmux send-keys` needs no Accessibility permission. |
| D4 | Emulation: tmux 3.8 on a private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>` per shot, one uniquely named session per shot. Each shot is saved with `tmux capture-pane -e -p` into `<shot>.ans` and plain `capture-pane -p` into `<shot>.txt`. | A private socket and one session per shot keep each frame isolated and leave no state behind. |
| D5 | Rendering: `$H/render.py` turns an `.ans` into a PNG with PIL 11.3.0 and the system Menlo font `/System/Library/Fonts/Menlo.ttc`. It handles SGR bold, reverse, 16-colour, 256-colour and truecolor foreground and background plus the box-drawing glyphs. `python3 -I $H/render.py --self-test` prints `self-test ok`. | PIL and the system Menlo font draw the cells and colours without a terminal, and the self-test proves one pixel of each colour kind. |
| D6 | Data: the crate's fake bots CLI `$CR/tests/fixtures/bots` and its payloads, reached through a harness shim the harness writes at `<tmp>/tree/.skilled/bin/bots.cjs`, because the screen runs `node <skilled tree>/.skilled/bin/bots.cjs` (`src/cli.rs:71`). The shim reads the scenario name from `<tmp>/scenario` on every call, so the harness switches Rows (`ok`), Loading (`slow`), Error (`fail-<verb>`) and Empty and the first-run page (`empty`) between key presses. `bots-ui` runs with `--repo <tmp>/repo --skilled-tree <tmp>/tree`, and `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT` point inside the same `mktemp -d` root. A state the fake CLI cannot reach may use a copy of 017's `world.sh` (`mkworld` and `pbots` only, never `sbots`, which uses the real home for launchd). A state that still needs a product change is listed in the inventory as unreachable with its reason, never skipped silently. | The fake CLI reaches every state the screen can draw without a real runtime, and an unreachable state is named rather than skipped. |
| D7 | Sizes: every shot is 140 columns by 40 rows unless its inventory row names another size. The narrow row is 100 by 30, under the `WIDE` breakpoint of 120 columns (`src/view/panes.rs:36`), so no detail column draws. The wide row is 140 by 40, with the detail column of `DETAIL_BAND` 48 (`src/view/panes.rs:39`). The floor row is 23 by 8, one column under `MIN_COLS` 24 (`src/view/mod.rs:34`), which draws `Too small · Ctrl+D exit`. The `NO_COLOR` row runs with `NO_COLOR=1`. | The four sizes cross the `WIDE` breakpoint, the `DETAIL_BAND` column and the `MIN_COLS` floor, so each layout branch is drawn. |
| D8 | Settle and names. After each key the harness polls `capture-pane -p` every 200 ms until two reads in a row match, at most 10 seconds. A shot that never settles keeps its last frame and its index row reads `unsettled`. Before-set inventory rows are `B01` upward and after-set rows `A01` upward. A shot is `<nn>-<state>` with `nn` the row's two digits and `state` the row's kebab-case name, with `.png`, `.ans` and `.txt` side by side in `<set>/emulated/` and the window shot at `<set>/window/<nn>-<state>.png`. | Two matching reads prove the frame settled, and one naming rule keeps a shot findable from its inventory row. |
| D9 | Window set: the main screens only, seven shots per set: Activity, Inbox, Routines and Chat with rows, the answer flow, the first-run page and one overlay. If `screencapture` fails for lack of Screen Recording permission (a non-zero exit, no file, or a shot whose pixels inside the frame are all one colour), the harness does not retry in a loop. It writes `window: no Screen Recording permission` into the set's `index.md`, finishes the emulated set and reports. The window acceptance row then stays `Unmet` until the operator grants the permission or waives the row by a decision row. | Seven main screens show the real font rendering, and a missing permission is recorded once instead of retried. |
| D10 | Host safety: no `launchctl`, `brew`, keychain or network call, and no write to `~/Library/LaunchAgents` or to the real state root `~/.local/state/system-skilled-bots`. tmux runs only on the private socket, and the harness kills only that server (`tmux -L <name> kill-server`) and only pids it started, never by name or by pattern. The Terminal.app script closes only the window whose id it recorded. The harness never deletes its temp root: it prints the path, and the orchestrator removes it with `clean-path.sh`. A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no lock. | A temp root, a private socket and a kill by recorded id keep the run off the operator's real state and off other units. |
| D11 | Executors and review: Vibe `deepseek-flash` workers at thinking max, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set, each row in `$F/evidence/review.md` ending `\| fable \| medium \| pass \|` or `\| fail \|`. No Opus stand-in (PD-22): a Fable usage limit stops the review and is reported. | One change per brief keeps a review small, and Fable only is the operator's standing order (PD-22). |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| REQ-001 `$F/inventory.md` holds the `## Before set` table covering every state, each row with its source line and `yes` or an unreachable reason | Not run. `inventory.md` does not exist yet |
| REQ-002 `bash $H/capture.sh --set before` exits 0 twice in a row and the D10 host-safety greps print nothing | Not run. `scratch/capture/capture.sh` does not exist yet |
| REQ-003 `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0 | Not run. `scratch/capture/render.py` does not exist yet |
| REQ-004 `ls $CB/emulated/*.png \| rg -c .` equals the `yes` rows of the before table, and each PNG has its `.ans` and `.txt` | Not run. `captures/before/emulated/` holds no PNG |
| REQ-005 `ls $CB/window/*.png \| rg -c .` prints `7`, or the permission failure is recorded and the row stays `Unmet` (D9) | Not run. `captures/before/window/` holds no PNG |
| REQ-006 `$CB/index.md` holds one row per shot and `$CB/contact-sheet.html` shows every PNG by relative path with no script and no external URL | Not run. Neither file exists yet |
| REQ-007 `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -c '^\.skilled/'` prints nothing | Not run. No commit carries that `Spec:` trailer yet |
| REQ-008 `After base:` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, and `ls $CA/emulated/*.png \| rg -c .` equals the `yes` rows of the after table | Not run. No `After base:` line exists and `captures/after/` does not exist yet |
| REQ-009 The REQ-005 and REQ-006 checks with `$CA` in place of `$CB` | Not run. `captures/after/window/`, its `index.md` and its `contact-sheet.html` do not exist yet |
| REQ-010 `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Not run. `evidence/review.md` does not exist yet |
| REQ-011 `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Not run. Every acceptance row reads `Unmet` at plan time |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The window set needs Screen Recording permission.** A missing permission is recorded once in the set's `index.md` as `window: no Screen Recording permission`, never retried in a loop, and the window row stays `Unmet` until the operator grants the permission or waives the row by a decision row (D9).
2. **A state that needs a product change is unreachable.** It is listed in the inventory as `unreachable: <reason>` and never skipped silently (D6).
3. **An emulated PNG is a redraw, not a photograph.** It redraws the terminal's cells in Menlo, so it shows the cells and colours but not a real terminal's font rendering, which the window set shows (D3, D5).
<!-- /ANCHOR:limitations -->

---
