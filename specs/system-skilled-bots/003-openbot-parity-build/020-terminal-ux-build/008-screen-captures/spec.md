---
title: "Feature Specification: Phase 8: screen-captures"
description: "Plans the capture of every screen and UI state of the `bots-ui` terminal app as PNG in two sets, a before set taken now and an after set taken once 020.007 has merged, each with an inventory, an index and a contact sheet."
trigger_phrases:
  - "screen captures"
  - "phase 8 screen captures"
  - "bots-ui screenshots"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 8: screen-captures

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete (2026-12-05) |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 8 of 10 |
| **Predecessor** | `007-composer-extras` |
| **Successor** | None |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and both sets are committed with their index and contact sheet. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the 020 terminal UX build, the eighth of its ten children.

**Scope Boundary**: Every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set (D1). It writes no file under `.skilled/` other than the skill folder's capture set, which its closing change replaces with the after set (D2), because the harness is spec-folder tooling under `$H` and not product code, and it holds no crate file order and no shared file, because it only reads the crate and runs its release binary (D2).

**Dependencies**:
- Before set: no wait (operator, Q071: "Now"). It runs on the integration head as it stands and does not wait for 019.003, for 001's approval or for any crate child.
- After set: 020.007 merged into `system-skilled-bots`, which means 002 to 007 have all merged in crate order.
- 008 writes no crate file, so it holds no crate file order (PD-1) and no shared file.

**Deliverables**:
- The capture harness under `scratch/capture`: `capture.sh`, `render.py`, `window.sh`, `sheet.py`, `shots-before.tsv`, `shots-after.tsv`, `payloads/` and `selftest/sample.ans`.
- `inventory.md`, the inventory of every screen and UI state derived from the crate source.
- The before set at `captures/before` with its `index.md` and `contact-sheet.html`.
- The after set at `captures/after` with its `index.md` and `contact-sheet.html`.
- `evidence/review.md`, the review rows.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator asked on 2026-12-02: "Also we need to make screenshots of every single screen and ui ux part of the custom terminal app we made, do this through computer use or emulation". The operator wants a picture of every screen and UI part of the `bots-ui` terminal app. None exists. The 020 build will change the key map, add a help overlay, markdown replies and history search, so a record taken only after the build loses the before state.

### Purpose
A re-runnable capture harness, an inventory of every screen and UI state derived from the crate source, a before set taken now and an after set taken once 020.007 has merged, each set with an index and a contact sheet.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `ba0d80ba49b`, from the repository root.

```text
$ find specs/system-skilled-bots/003-openbot-parity-build -name '*.png' | rg -c .
(exit 1)
$ rg -c 'fn tx_' .skilled/crates/bots-tui/tests
(exit 1)
$ rg -n 'pub const MIN_COLS|pub const MIN_ROWS|pub const WIDE|pub const DETAIL_BAND' .skilled/crates/bots-tui/src/style/metrics.rs
12:pub const MIN_COLS: u16 = 24;
15:pub const MIN_ROWS: u16 = 8;
21:pub const WIDE: u16 = 120;
24:pub const DETAIL_BAND: u16 = 48;
```

Re-pointed after 020.010 cut 1, which moved `src/theme.rs` and `src/view/` into `src/style/`, `src/layout/`, `src/components/` and `src/screens/`: the check that read a moved path reads its new home and was re-run at `c705341a768`.

No picture of the screen exists in the packet, and no 020 row is built yet, so a before set taken now shows the screen as the 020 build finds it. The crate's `design/mockups.md` frames are hand-drawn text and its tests assert text, never pixels.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Build the capture harness under `scratch/capture`: `capture.sh`, `render.py`, `window.sh`, `sheet.py`, `shots-before.tsv` and `shots-after.tsv`.
- Write `inventory.md`, the inventory of every screen and UI state derived from the crate source.
- Take the before set at `captures/before`, with its `index.md` and `contact-sheet.html`.
- Take the after set at `captures/after`, with its `index.md` and `contact-sheet.html`.
- Record the review rows in `evidence/review.md`.

### Decisions

| D | Decision |
|---|---|
| D1 | Scope: every screen and UI state of `bots-ui`, captured as PNG in two sets. The before set is taken now at the `Base:` sha, before any 020 crate change (Q071). The after set is taken once 020.007 has merged into `system-skilled-bots`. The child closes only after the after set. |
| D2 | Writes no file under `.skilled/`, except one operator amendment of 2026-12-03, the rule that app screenshots live in the skill folder: the change that closes this child also copies the after set's emulated PNGs to `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/` and its real-window PNGs to the same folder with a `window-` filename prefix (epic Q107), replacing the set there, and its `index.md` and `contact-sheet.html` to `terminal-screen/`, with every image path under `desktop/` and the head, the binary version and the font in that `index.md`. Every shot of the set is at a desktop grid, so `terminal-screen/mobile/` is left as it is (second operator amendment of 2026-12-03, ADR-001). The spec sets stay. The harness is spec-folder tooling under `$H`, not product code. 008 holds no crate file order and no shared file, because it only reads the crate and runs its release binary. |
| D3 | Both methods (Q072). The emulated set runs the real `bots-ui` release binary in tmux and renders each frame to PNG. The real-window set uses the `screencapture` fallback (Q073). `window.sh` opens one Terminal.app window with `osascript` (`do script`), every `osascript` call wrapped `with timeout of 10 seconds`, attached to the shot's tmux session. Before it shoots, it sets that window's `number of columns` and `number of rows` to the shot's size with `osascript` and checks that `tmux -L <socket> display -p -t <session> '#{client_width}x#{client_height}'` prints `<cols>x<rows>`, polled for up to 5 seconds. A mismatch fails that window shot, and its index cell records the client size seen. Then it shoots with `screencapture -l <window id> -o -x`, detaches and closes only the window whose id it recorded. Keys always go through `tmux send-keys`. No computer use. |
| D4 | Emulation: tmux 3.8 on a private socket `tmux -L bots-cap-<pid>-<random>` with `-f /dev/null`, `status off`, `default-terminal xterm-256color`, `window-size manual` and `resize-window -x <cols> -y <rows>` per shot, one uniquely named session per shot. Each shot saves `tmux capture-pane -e -p` into `<shot>.ans` and plain `capture-pane -p` into `<shot>.txt`, then reads the caret with `tmux -L <socket> display -p -t <pane> '#{cursor_x} #{cursor_y} #{cursor_flag}'` and appends it to the `.txt` as its last line, `cursor <x> <y> <flag>`. |
| D5 | Rendering: `render.py` runs as `/usr/bin/python3 <absolute path of render.py>`, never with `-I` and with the real `HOME`, because PIL 11.3.0 is installed only in the user site `~/Library/Python/3.9`, which `-I` and a temp `HOME` both hide, and `/opt/homebrew/bin/python3` has no PIL. Its inputs are this harness's own captures, not downloaded files. It handles SGR 0, 1, 2 (dim), 7 (reverse), 22, 27, 30 to 37, 39, 40 to 47, 49, 90 to 97, 100 to 107, `38;5;n`, `48;5;n`, `38;2;r;g;b` and `48;2;r;g;b`, and advances each cell by its display width, two cells for an East Asian wide character. It draws in Menlo (`/System/Library/Fonts/Menlo.ttc`), which holds every glyph the crate draws at the base sha: `─ │ ┌ ┐ └ · … ↑ ↓ → ← › ❯ ✓ ✗ ○ ↻ –`. For a glyph Menlo lacks, such as the braille spinner frames `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` that 020.002 adds, it falls back to `/System/Library/Fonts/Apple Symbols.ttf`, and a glyph neither font holds is a hard error. A fallback glyph wider or taller than its cell, such as an Apple Symbols braille frame drawn 14 px wide against a 12 px Menlo cell, is scaled down to fit inside its cell and centred there, so it never spills into the next cell. The self-test holds one braille frame and checks that the cell after it keeps the background colour. It draws the caret cell reversed when the `.txt` line `cursor <x> <y> <flag>` has flag `1`. `--self-test` renders a synthetic sample holding each SGR kind, the glyph set and a caret, plus one real `capture-pane -e` sample kept at `$H/selftest/sample.ans`, checks one pixel per colour kind and the caret cell, and prints `self-test ok`. `sheet.py` runs the same way, `/usr/bin/python3 <absolute path of sheet.py>`. |
| D6 | Data comes only from a harness shim at `<tmp>/tree/.skilled/bin/bots.cjs`, the screen's one program path (`src/cli.rs:71`), modelled on `write_shim` in `tests/pty_smoke.rs:162`. `bots-ui` is pointed only at the shim, through `--skilled-tree <tmp>/tree --repo <tmp>/repo`, and the shim never runs the real `.skilled/bin/bots.cjs`. There is no `world.sh` fallback and no real runtime. On every call the shim reads `<tmp>/scenario`, a per-verb map of lines `<verb>=<value>`, with the keys `status`, `activity`, `inbox`, `routines`, `chat-transcript`, `chat-list`, `chat-message`, `answer` (the answer call) and `verb` (the operator verbs the screen sends: `run`, `pause`, `resume`, `enable` and `disable`). A verb not named means `ok`. A value is `ok`, `empty`, `fail` or `slow` (the fake CLI's `ok`, `empty`, `fail-<verb>` or `slow` scenario for that one call), another fake CLI scenario name such as `chat-park`, `chat-fail`, `chat-sleep` or `refuse-not-approved`, or `file:<name>`, which makes the shim print that payload: a file of `$CR/tests/fixtures/payloads/` such as `inbox.grant.json`, `chat-redacted.json` or `chat-unanswered.json`, or a harness-owned payload under `$H/payloads/` such as `status-stale.json` and `status-listener-down.json`, written in Phase 2 from `status.json` with only the stale and listener fields changed. The `answer` key takes `hold-answer`, `refuse-<reason>` or `hang`, and the `verb` key takes `verb-refuse-<reason>` or `hang`. `hang` is the shim's own value: the shim never answers and exits on its own after 60 seconds, which outlasts the screen's 30-second answer timeout (`src/cli.rs:80`, `src/cli.rs:533-545`) and the 45-second wait cap. The screen kills the hung shim when that timeout fires (`src/cli.rs:267`, `:287`), and no harness step kills it. The harness builds one temp root per run with `mktemp -d /tmp/bc.XXXXXX` and uses it for every shot, so the paths the screen prints stay short. Every forwarded call runs `bash $CR/tests/fixtures/bots --fixture-log <tmp>/log --fixture-scenario <scenario> <args>`, so sent chat lines persist through the fake CLI's `chat-appended.jsonl`. An Empty list tab uses `status=ok` with that list verb set to `empty`, so the status read still names bots and the first-run page (`src/view/panes.rs:498`, `:510`) does not draw. The first-run page uses `status=empty`. The `bots-ui` command inside tmux, and only it, carries `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID HOME=<tmp>/home XDG_STATE_HOME=<tmp>/xdg SKILLED_BOTS_STATE_ROOT=<tmp>/state TMPDIR=<tmp>/tmp PATH=<tmp>/fakebin:<node dir>:/usr/bin:/bin`. `<tmp>/fakebin/security` prints a keychain not-found line and exits 44, as 017's `pbots` does (`017-user-and-install-guides/scratch/world.sh:19`, `:28`). `capture.sh` never exports `HOME`, `XDG_STATE_HOME`, `SKILLED_BOTS_STATE_ROOT` or `TMPDIR`. A state the shim cannot serve is listed in the inventory as unreachable with its reason. |
| D7 | Sizes: every shot is 140 columns by 40 rows unless its row names another size. Narrow is 100 by 30, under the `WIDE` breakpoint of 120 (`src/view/panes.rs:36`). Wide is 140 by 40, with the `DETAIL_BAND` 48 detail column (`src/view/panes.rs:39`). The floor is 23 by 8, one under `MIN_COLS` 24 (`src/view/mod.rs:34`), which draws `Too small · Ctrl+D exit`. The tight layouts are 24 by 8, one row per tab (Activity, Inbox, Routines and Chat), showing the shortened tab bar (`src/view/mod.rs:298`), the dropped header title (`src/view/mod.rs:263`) and the bare composer (`src/view/panes.rs:1640`). Mono has two routes, `NO_COLOR=1` and `TERM=dumb` (`src/lib.rs:101`), one row each. ASCII is `--ascii` (`src/lib.rs:134`, `src/view/mod.rs:343`), one row per tab with rows plus one overlay row. |
| D8 | Settle and names. Every shot names its expected text, a fixed string that must appear in the plain frame. After the shot's last step the harness polls `capture-pane -p` every 200 ms until the expected text shows, and only then until two reads in a row match, each wait at most 10 seconds. A shot whose expected text never shows, or that never gives two equal reads, is `failed` in the index, and `capture.sh` finishes the other shots and then exits non-zero. A shot whose steps hold `nosettle`, an animated state such as a spinner, is saved as soon as its expected text shows. The index Settle cell reads `settled`, `nosettle` or `failed`. Inventory rows are `B01` upward and `A01` upward, and a shot is `<nn>-<state>` with `.png`, `.ans` and `.txt` side by side in `<set>/emulated/` and the window shot at `<set>/window/<nn>-<state>.png`. |
| D9 | Window set: the main screens only, seven shots per set (Activity, Inbox, Routines and Chat with rows, the answer flow, the first-run page and one overlay). Two permission failures are handled the same way, with no retry loop: `screencapture` failing for lack of Screen Recording permission (a non-zero exit, no file or a shot whose pixels inside the frame are all one colour) is recorded as `window: no Screen Recording permission`, and an `osascript` call that exits non-zero, returns `-1743` or times out is recorded as `window: no Automation permission`. Either one skips the remaining window shots of the set, the emulated set still finishes and the outcome is reported. A window failure never changes the exit code of `capture.sh`. The window acceptance rows count only shots taken: they read `Met` when the seven PNGs exist with their client size recorded, or `Waived` against a decision row when the operator waives them after a recorded failure. |
| D10 | Host safety: no `launchctl`, `brew`, keychain or network call (the only `security` on the `bots-ui` PATH is the fake), and no write to `~/Library/LaunchAgents` or to the real state root `~/.local/state/system-skilled-bots`. tmux runs only on the private socket. An `EXIT` trap in `capture.sh` runs `tmux -L <socket> kill-server` for its own socket only and closes only the window id it recorded. The harness kills no process by pid, by name or by pattern. The harness never deletes its temp root: it prints the path and the orchestrator removes it with `clean-path.sh`. `capture.sh` refuses to run when `git status --porcelain -- .skilled/crates/bots-tui` prints anything, and writes the head sha (`git rev-parse HEAD`) and the `bots-ui --version` line into the set's `index.md` as `Head: <40-char sha>` and `bots-ui: <version line>`. A `cargo build --locked --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` is not a suite and needs no lock. |
| D11 | Executors and review: Vibe `deepseek-flash` workers at thinking max, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set, each row in `$F/evidence/review.md` ending `\| fable \| medium \| pass \|` or `\| fail \|`. No Opus stand-in (PD-22): a Fable usage limit stops the review and is reported. |
| D12 | After-set mechanism: once 020.007 has merged, the coordinator cuts a fresh sk-git worktree from the integration head, and the after set runs there with this same harness. This unit's worktree never merges anything. |
| D13 | Shot steps. The `steps` field of a shot list holds steps separated by ` ; `. `key <tmux key name>` sends one key with `tmux send-keys`. `type <text>` sends literal text with `tmux send-keys -l`. `scenario <verb>=<value> [<verb>=<value> ...]` rewrites `<tmp>/scenario` in the middle of the shot. `wait <expected text> [<seconds>]` polls until that text shows, else the shot fails. An optional last token that is a whole number from 1 to 45 is the limit in seconds, and the default is 10. `nosettle` marks an animated state (D8). Stale is a good read, then a scenario switch to failure, then a wait for the stale marker: start `-`, `wait <a row text>`, `scenario <verb>=fail`, `key r` (`r refresh`, `src/keys.rs:93`) and `wait stale`. |

### Specified shot rows

Three rows need the `answer` key of D6 and are written here in full, so every one of the 87 required slugs is specified reachable. The keys come from `src/keys.rs`: `Alt+2` opens the Inbox tab, where the Inbox and List contexts are both active (`src/state.rs:1266`), `Enter` opens the selected item (`src/keys.rs:492`) and `y` approves it once (`src/keys.rs:583`). The fixture's first inbox item asks "Ship the release?".

| State | Size | Scenario | Expect | Steps |
|-------|------|----------|--------|-------|
| `overlay-sending` | 140x40 | `answer=hold-answer` | `keys locked` | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait keys locked` |
| `overlay-refused` | 140x40 | `answer=refuse-not-approved` | `not-approved` | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait not-approved` |
| `status-rerun` | 260x40 | `answer=hang` | `landed Re-run:` | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait landed Re-run: 40` |

`overlay-sending` draws `sending… keys locked` (`src/view/overlay.rs:74`) for the two seconds `hold-answer` holds. `status-rerun` is 260 columns wide because the status row names the re-run command only when the whole line fits (`src/view/footer.rs:139`, `:152`), and with the short temp root of D6 the line runs to about 160 characters. Its expected text is `landed Re-run:`, which only the status row holds on one line, because the overlay prints `Re-run: <command>` on a line of its own (`src/view/overlay.rs:260`). Its `wait` takes 40 seconds to outlast the 30-second answer timeout.

### Out of Scope
- Any file under `.skilled/` - D2 bars it, because the harness is spec-folder tooling and not product code.
- Any TX row or `fn tx_` test - 008 owns no TX row and adds no crate test.
- Any crate or fixture change - 008 only reads the crate and runs its release binary.
- Computer use (Q073) - the real-window part uses the `screencapture` fallback, because computer-use tools are not connected.
- Any change to the real state root - D10 bars a write to `~/.local/state/system-skilled-bots`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/capture/capture.sh` | Create | The driver. `bash $H/capture.sh --set before` or `--set after`, with `--only <nn>` for one shot. Builds the temp world and the shim, reads the set's shot list, runs each shot in its own tmux session on the private socket, writes the `.ans` and `.txt`, calls `render.py`, calls `window.sh` for each row marked for the window set, and prints its temp root at the end. |
| `scratch/capture/shots-before.tsv` and `scratch/capture/shots-after.tsv` | Create | The shot lists, tab separated, no header line, ten fields per row: `nn`, `state` (the inventory slug), `cols`, `rows`, `scenario` (the starting per-verb map, space separated `verb=value` pairs, or `-` for all `ok`), `env` (`-`, `NO_COLOR=1` or `TERM=dumb`), `args` (`-`, `--ascii` or `--mono`), `window` (`yes` or `no`), `expect` (the expected text of D8) and `steps`. Written from the inventory's `yes` rows. |
| `scratch/capture/render.py` | Create | The `.ans` to PNG renderer with `--self-test` (D5). |
| `scratch/capture/window.sh` | Create | One real-window shot: `bash $H/window.sh <socket> <session> <out.png> <cols> <rows>` opens one Terminal.app window attached to that tmux session, shoots it, detaches and closes only that window (D3, D9). |
| `scratch/capture/sheet.py` | Create | `/usr/bin/python3 $PWD/$H/sheet.py --set before` or `--set after` writes the set's `index.md` and `contact-sheet.html`. |
| `scratch/capture/payloads/` | Create | The harness-owned status payloads of D6, `status-stale.json` and `status-listener-down.json`, written in Phase 2 from `status.json` with only the stale and listener fields changed. |
| `scratch/capture/selftest/sample.ans` | Create | The real `capture-pane -e` sample of D5 that `render.py --self-test` renders beside its synthetic sample. |
| `inventory.md` | Create | The inventory. A `## Before set` table of `B` rows and, in Phase 3, a `## After set` table of `A` rows re-derived from the source at the 020.007 merge head. Columns: `\| Row \| State \| Reached by \| Size \| Source \| Shot \|`. `Reached by` names the scenario and the key sequence, `Source` names the drawing line as `src/<file>.rs:<line>`, and `Shot` reads `yes` or `unreachable: <reason>`. |
| `captures/before/index.md` | Create | Starts with the lines `Head: <sha>`, `bots-ui: <version line>` and `window: <outcome>`, then one row per shot: `\| Shot \| State \| Args \| Env \| Steps \| Size \| Settle \| Emulated \| Window \|` (D8, D10). |
| `captures/before/contact-sheet.html` | Create | One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`). |
| `captures/after/index.md` | Create | Starts with the lines `Head: <sha>`, `bots-ui: <version line>` and `window: <outcome>`, then one row per shot: `\| Shot \| State \| Args \| Env \| Steps \| Size \| Settle \| Emulated \| Window \|` (D8, D10). |
| `captures/after/contact-sheet.html` | Create | One self-contained HTML page with inline CSS, no script and no external URL, showing every PNG of the set with its caption, each image by relative path (`emulated/<nn>-<state>.png` or `window/<nn>-<state>.png`). |
| `captures/before/` | Create | The before set's PNG, ANS and TXT shots, under `emulated/` and `window/` (D8). |
| `captures/after/` | Create | The after set's PNG, ANS and TXT shots, under `emulated/` and `window/` (D8). |
| `evidence/review.md` | Create | The review rows (D11). |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build; F=$N/008-screen-captures
CR=.skilled/skills/system-skilled-bots/runtime/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
PY=/usr/bin/python3
```

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance check |
|----|-------------|------------------|
| REQ-001 | `$F/inventory.md` holds the `## Before set` table, derived from the crate source at the `Base:` sha, with one row for every required slug and any more the source draws. Each row names its scenario map and steps, its size, the `src/<file>.rs:<line>` that draws it, and `yes` or an unreachable reason. | `for s in activity-loading activity-error activity-stale activity-empty activity-rows inbox-loading inbox-error inbox-stale inbox-empty inbox-rows routines-loading routines-error routines-stale routines-empty routines-rows chat-loading chat-error chat-stale chat-empty chat-rows chat-no-bots chat-no-bot chat-picker-bots chat-picker-conversations chat-typing chat-sending chat-working chat-unanswered chat-parked chat-failed chat-redacted chat-earlier-newer first-run header header-status-failed header-stale header-listener-down tabs-bar banner status-working status-failure-line status-rerun status-notice status-exit-hint footer-main footer-inbox footer-list footer-overlay footer-palette footer-too-small footer-chat footer-help overlay-approval overlay-question overlay-typing overlay-sending overlay-refused overlay-gone overlay-grant-row overlay-grant-confirm inbox-approved inbox-denied inbox-answered inbox-expired-note palette palette-filter palette-confirm-panel palette-confirm-compact help-panel row-filter row-filter-miss detail-wide no-row-selected narrow wide floor-too-small tight-activity tight-inbox tight-routines tight-chat no-color term-dumb ascii-activity ascii-inbox ascii-routines ascii-chat ascii-overlay; do rg -q "^\| B[0-9]{2} \| $s \|" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c '\| (yes\|unreachable: [^\|]+) \|$'` prints nothing |
| REQ-002 | The harness re-runs end to end and keeps every host-safety rule of D6 and D10. | `bash $H/capture.sh --set before` exits 0 on two runs in a row and both runs leave the same `ls $CB/emulated` name list. `rg -n 'launchctl\|brew \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots\|world\.sh' $H` prints nothing, `rg -n '^\s*export (HOME\|XDG_STATE_HOME\|SKILLED_BOTS_STATE_ROOT\|TMPDIR)\b' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` and `rg -c '^trap ' $H/capture.sh` each print at least `1`, and `git status --short -- .skilled` prints nothing after the run |
| REQ-003 | The renderer meets D5. | `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0 |
| REQ-004 | The emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and its `.txt` ending in a `cursor` line, every shot settled or nosettle, taken at the `Base:` sha. | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && tail -1 $b.txt \| rg -q '^cursor [0-9]+ [0-9]+ [01]$' \|\| echo "missing $b"; done` prints nothing, `rg -c '\| failed \|' $CB/index.md` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing |
| REQ-005 | The real-window before set holds the seven main-screen shots of D9, each with the client size it was taken at, or the row reads `Waived` against a decision row after a recorded permission failure. | `ls $CB/window/*.png \| rg -c .` prints `7` and `rg '^\| [0-9]{2} \|' $CB/index.md \| rg 'window/' \| rg -v -c '\([0-9]+x[0-9]+\)'` prints nothing, or AC-005 reads `Waived` with a decision row in its Waiver cell and `rg -c '^window: no (Screen Recording\|Automation) permission' $CB/index.md` prints `1` |
| REQ-006 | `$CB/index.md` starts with the `Head:`, `bots-ui:` and `window:` lines and holds one row per shot, and `$CB/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL. | `rg -c '^Head: [0-9a-f]{40}$' $CB/index.md` and `rg -c '^bots-ui: ' $CB/index.md` each print `1`, `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated\|window)/[^"]+\.png"' $CB/contact-sheet.html \| rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png 2>/dev/null \| rg -c .`, and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing |
| REQ-007 | No commit of this child writes a file under `.skilled/` outside the skill folder's capture set (D2, operator amendment). | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -v '^\.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/' \| rg -c '^\.skilled/'` prints nothing |
| REQ-008 | Once 020.007 has merged, in the fresh worktree of D12, `$F/inventory.md` holds the `## After set` table of `A` rows re-derived from the source at that head, with every required slug that still draws and every state the 020 build adds, and the emulated after set meets the REQ-004 checks. | `After base:` under `### Gates` names that head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, and the REQ-004 checks with `$CA` for `$CB`, `A` for `B` and `After base:` for `Base:` |
| REQ-009 | The after set meets the REQ-005 and REQ-006 checks. | The REQ-005 and REQ-006 checks with `$CA` for `$CB` (and AC-009 for AC-005) |
| REQ-010 | One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set record a pass and no open fail (D11). | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing |
| REQ-011 | Strict validation passes and no acceptance row reads `Unmet`. | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `inventory.md` holds the `## Before set` table, derived from the crate source at the `Base:` sha, covering every state the list names, each row with its scenario and keys, its size, its source line and `yes` or an unreachable reason.
- **SC-002**: The harness re-runs end to end and keeps every host-safety rule of D10.
- **SC-003**: The renderer draws bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs in Menlo, and its self-test prints `self-test ok`.
- **SC-004**: The emulated before set holds one PNG per `yes` row of the before table, each with its `.ans` and `.txt`, taken at a `Base:` sha where no 020 row is built.
- **SC-005**: The real-window before set holds the seven main-screen shots of D9 in `captures/before/window/`, or the permission failure is recorded and the row stays `Unmet`.
- **SC-006**: `captures/before/index.md` holds one row per shot and `captures/before/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL.
- **SC-007**: No commit of this child writes a file under `.skilled/`.
- **SC-008**: Once 020.007 has merged, `inventory.md` holds the `## After set` table of `A` rows re-derived from the source at that head, and the emulated after set holds one PNG per `yes` row with its `.ans` and `.txt`.
- **SC-009**: The after set has its seven real-window shots, its `index.md` and its `contact-sheet.html`, held to the SC-005 and SC-006 checks.
- **SC-010**: One Fable 5.2 medium review of the before set and one narrow Fable 5.2 medium re-review of the after set record a pass and no open fail.
- **SC-011**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | Screen Recording permission is missing for `screencapture` | High | D9: no retry loop, the outcome is recorded, the emulated set still finishes and the coordinator asks the operator |
| Risk | Automation permission is missing for osascript | High | D9: recorded once, no retry loop, the emulated set still finishes |
| Risk | A frame saved before the wanted state draws | Med | D8's expected text |
| Risk | A state needs a product change to reach | Med | D6: it is listed as unreachable with its reason, never skipped silently |
| Risk | A capture run touches the real state root or another unit's `bots-ui` | High | D10: temp roots, a private tmux socket, kill only the own tmux server, never a process by pid, name or pattern |
| Dependency | 020.007 merged | The after set cannot run | The before set closes first at `HANDOFF BEFORE-SET`, and the after-set rows stay `Unmet` until then |
| Dependency | Fable 5.2 medium | No review | D11: a usage limit stops the review and is reported |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: One shot settles within 10 seconds, because the harness polls `capture-pane -p` every 200 ms until two reads in a row match and stops at the cap (D8).

### Security
- **NFR-S01**: No network call and no credential, because D10 bars a network call and no file carries a token.

### Reliability
- **NFR-R01**: The harness re-runs end to end and kills only its own tmux server, on the private socket and by the name it started (D10).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- /ANCHOR:edge-cases -->

- Unsettled frame: a shot that never settles keeps its last frame and its index row reads `unsettled` (D8).
- Missing Screen Recording permission: `screencapture` fails with a non-zero exit, no file or a shot whose pixels inside the frame are all one colour, so the harness writes `window: no Screen Recording permission` into the set's `index.md`, finishes the emulated set and reports, and the window row stays `Unmet` (D9).
- A state that needs a product change: it is listed in the inventory as unreachable with its reason, never skipped silently (D6).
- Missing Automation permission: an `osascript` call exits non-zero, returns `-1743` or times out, so the harness writes `window: no Automation permission` into the set's `index.md`, skips the remaining window shots, finishes the emulated set and reports, and the window row stays `Unmet` (D9).
- A glyph neither Menlo nor Apple Symbols holds: `render.py` stops with a hard error rather than drawing a blank cell (D5).

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- /ANCHOR:complexity -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | The harness files under `scratch/capture`, the inventory and two capture sets with their index and contact sheet, with no crate file and no shared file (D2) |
| Risk | 6/25 | A real-window shot needs Screen Recording permission, a frame may never settle and a state may need a product change, each with a recorded outcome (D6, D8, D9) |
| Research | 4/20 | The crate source names every state and its drawing line, and the sheet holds the sizes and the fake CLI (D6, D7) |
| **Total** | **18/70** | **Level 2** |

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- /ANCHOR:questions -->

- None block the plan.
- Q070 to Q074 in `../../decision-record.md` hold the operator's answers.

---
