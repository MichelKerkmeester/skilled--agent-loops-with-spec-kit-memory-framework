# Iteration 5: RQ6 — folder layout, module graph, the four file splits and the test strategy

## Focus

RQ6: rank the folder layout and module graph, say what each module may import, name a check that fails when a module breaks it, plan the split of `src/state.rs` (6400 lines), `src/keys.rs` (2264), `src/view/panes.rs` (2051) and `src/cli.rs` (1497) with their risks, say how the files move without changing a drawn byte or a key, and name the tests that prove it. This is the last question, and it is the one the design stage will turn into a build plan.

## Actions Taken

1. `grep -n "^// ─|^// [0-9]\.|^// MODULE"` over `src/state.rs`, `src/keys.rs` and `src/cli.rs` for the five-section banner layout each file already uses.
2. `grep -n "^pub struct |^pub enum |^pub fn |^pub type |^impl |^pub const "` over `src/state.rs` for its 40 top-level types and its function set.
3. `sed -n '737,3972p' src/state.rs | grep -n "^pub fn |^fn "` with an offset to list the 60 core-logic functions and their real line numbers.
4. `grep -n "^pub struct |^pub enum |^pub fn |^pub const |^impl |^fn "` over `src/keys.rs` and `src/cli.rs` for their item sets.
5. `grep -n "Tab"` over `src/keys.rs` to find the one state dependency and where it is used.
6. `grep -n "ListLayout|overlay::layout"` over `src/state.rs` to count the state-to-view call sites.
7. `sed -n '5,30p' src/lib.rs` for the ten `pub mod` declarations.
8. `wc -l tests/*.rs tests/*/*.rs` for the test suite size, and `head` of `tests/render_keys.rs` and `tests/pty_smoke.rs` for what each proves.
9. `grep -n "pub fn |fn "` over `tests/common/frames.rs`, `head -25` of `tests/panes/snapshot.rs`, and `grep -n "pub fn "` over `tests/panes/support.rs` for the frame oracle.
10. `sed -n '26,52p' design/README.md` for how a frame is read and where it comes from.
11. `ls` and a PNG count over `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/`.

## Findings

1. All three large files already carry the same five-section banner layout, so a split can follow the banners rather than invent a cut: `src/state.rs` has IMPORTS at `:8`, TYPES at `:21`, CORE LOGIC at `:738` and TESTS at `:3974`; `src/keys.rs` has IMPORTS at `:8`, CONSTANTS at `:14`, TYPES at `:953`, CORE LOGIC at `:1218` and TESTS at `:1379`; `src/cli.rs` has IMPORTS at `:8`, CONSTANTS at `:27`, TYPES at `:37`, CORE LOGIC at `:66` and TESTS at `:976`. [SOURCE: .skilled/crates/bots-tui/src/state.rs:738]

2. `src/state.rs` splits on those banners into three unequal parts: types from `:20` to `:736` (717 lines, 40 top-level items from `EpochMs` at `:25` to `ChatLine` at `:712`), core logic from `:737` to `:3972` (3236 lines, 60 functions from `update` at `:873` to `filtered_view` at `:2649`), and tests from `:3973` to `:6400` (2428 lines, eight `mod` blocks at `:3978`, `:4679`, `:4802`, `:5780`, `:6107`, `:6194`, `:6312`). 38 percent of the file is tests. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3973]

3. The 3236 core-logic lines fall into five named clusters by function name: the reducer (`update` at `:873`, `on_tick` at `:937`, `refresh` at `:961`, `on_resize` at `:1000`, `on_fetched` at `:1006`, `apply` at `:1598`), the four action handlers (`on_shell_action` at `:1996`, `on_list_action` at `:2179`, `on_drill_action` at `:2255`, `on_chat_action` at `:2367`), the palette (`palette_listed` at `:1349`, `palette_armed` at `:1412`, `palette_visible` at `:1430`, `palette_needle` at `:1435`, `arm_first_row` at `:1464`), the help panel (`help_labels` at `:1475`, `help_groups` at `:1495`, `help_title` at `:1556`, `help_lines` at `:1567`, `help_visible` at `:1593`, `scroll_help` at `:1983`), and the chat picker (`chat_bots` at `:1866`, `picker_rows` at `:1885`, `picker_highlighted_row` at `:1909`, `picker_position` at `:1941`, `picker_select` at `:1947`, `reconcile_picker` at `:1965`). [SOURCE: .skilled/crates/bots-tui/src/state.rs:1996]

4. `src/keys.rs` splits into four parts: the four key tables from `:18` to `:951` (938 lines: `SHELL_ROWS` at `:18`, `LIST_ROWS` at `:438`, `OVERLAY_ROWS` at `:506`, `CHAT_ROWS` at `:730`), the nine types from `:952` to `:1216` (`Context` at `:958`, `Key` at `:979`, `KeyMatch` at `:1014`, `When` at `:1025`, `FooterLine` at `:1052`, `Row` at `:1063`, `ExitKey` at `:1080`, `Action` at `:1099`, `Cond` at `:1198`), the resolver from `:1217` to `:1377` (161 lines, `rows` at `:1222` through `action_for` at `:1364`), and tests from `:1378` to `:2264` (887 lines). [SOURCE: .skilled/crates/bots-tui/src/keys.rs:18]

5. `src/cli.rs` splits into four parts: constants at `:27-35`, types at `:37-64` (`Program` at `:42`), core logic from `:66` to `:974` (909 lines, `verb` at `:195`, `read` at `:399`, `chat_transcript` at `:425`, `chat_list` at `:470`, `answer` at `:591`, `send_verb` at `:615`, `answer_detached` at `:660`, `send_verb_detached` at `:685`, `chat_send` at `:732`, `parse_payload` at `:829`, `parse_transcript` at `:869`, `parse_conversations` at `:900`, `first_line` at `:942`, `refusal_name` at `:951`), and tests from `:975` to `:1497` (523 lines). [SOURCE: .skilled/crates/bots-tui/src/cli.rs:66]

6. The `state` to `view` cycle has exactly one cause and one fix. `src/state.rs:18` imports `crate::view::overlay::ListLayout` and calls `crate::view::overlay::layout(state, &overlay)` at seven sites from `:3009` to `:3085`. `ListLayout` and `layout` are pure geometry over `Overlay` and `State`, so they belong in `state`, and `view/overlay.rs` then imports them from `state`. That single move removes the state-to-view edge. [SOURCE: .skilled/crates/bots-tui/src/state.rs:18]

7. The `state` to `keys` cycle has exactly one cause and one fix. `src/keys.rs:11` imports `crate::state::Tab`, and every use is inside an `Action` variant such as `Action::SelectTab(Tab::Activity)` at `src/keys.rs:23`. `Tab` is a screen concept that imports nothing, so it moves to a leaf module (`src/screens/tab.rs`) that both `keys` and `state` import, and neither imports the other. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:11]

8. Rank 1 for the layout is five folders plus the eight flat modules that stay: `src/style/` (the palette, the glyph table and the token table), `src/components/` (one module per named component, each a plain function returning `Line` or `Text`), `src/screens/` (the seven-band shell, the per-tab composition, `paint`, and the `tab.rs` leaf), `src/state/` (types, reducer, actions, palette, help, chat, overlay layout, tests), and `src/keys/` (table, types, resolve, tests), with `app.rs`, `cli/`, `data.rs`, `event.rs`, `lib.rs`, `main.rs`, `model.rs` and `terminal.rs` staying at the top. Cost M, risk medium. [INFERENCE: based on findings 2 to 7 and iteration 1's finding that the 46 style sites and 43 components have no home]

9. The import rule rank 1 needs is a five-line allow-list: `style` may import `model` and `ratatui` only; `components` may import `style`, `model`, `state` types and `ratatui`; `screens` may import `components`, `style`, `state`, `keys` and `ratatui`; `state` may import `model`, `keys`, `style` and `screens::tab` only; `keys` may import `model` and `screens::tab` only. Nothing may import `screens` except `app` and `lib`. [INFERENCE: derived from the two cycles in findings 6 and 7]

10. The check that fails on a broken rule is a test that reads every `src/**/*.rs`, extracts each `use crate::…` line, and asserts it against the allow-list. Cost S, risk low, no new dependency: `tests/common/frames.rs:14` already reads a checked-in document through `include_str!`, so reading source text in a test is an established pattern in this crate. [SOURCE: .skilled/crates/bots-tui/tests/common/frames.rs:14]

11. The byte-level oracle for "no drawn byte changed" already exists and is per row: `tests/panes/snapshot.rs:10` `assert_frame` draws a whole frame and compares every row against the frame the design fixes, `tests/common/frames.rs:14` `load_frame` reads that frame from `design/mockups.md`, and `design/README.md:32` says "A frame changes in its source design file first and here in the same change, because CI diffs each fixture against its source and fails on any difference." [SOURCE: .skilled/crates/bots-tui/tests/panes/snapshot.rs:10]

12. The key-level oracle already exists: `tests/render_keys.rs:5` states "Proves the shell draws every bound key and holds its bands at both sizes. The body rows are skipped, because the panes own them." A restructure that changed a key or a footer label fails there without a new test. [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:5]

13. The end-to-end oracle already exists: `tests/pty_smoke.rs:5` runs the built `bots-ui` binary in a pseudo-terminal against the crate's fake bots CLI, presses the keys that approve one inbox item, and proves the answer was written and the terminal title was set and restored. [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:5]

14. The captured-frame oracle already exists: child 008's before set holds 87 emulated PNGs under `captures/before/emulated`, one per inventory row, plus `index.md`, `contact-sheet.html` and `run.tsv`. A restructure can be diffed against those frames without re-deriving the state list. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1]

15. The suite is already larger than the source it guards: 10,873 test lines across `tests/*.rs` and `tests/*/*.rs` against 18,706 source lines, with `tests/panes/support.rs` at 493 lines as the pane harness and `tests/panes/snapshot.rs` at 85 lines as the frame comparator. The restructure therefore needs no new test type, only the allow-list test from finding 10. [SOURCE: .skilled/crates/bots-tui/tests/panes/support.rs:305]

16. The public surface a split must preserve is small and named: `src/lib.rs:9-27` declares exactly ten `pub mod` lines, and `tests/render_keys.rs:16` imports 22 names from `bots_tui::state` in one `use` block. A folder split that keeps `pub use` re-exports in each `mod.rs` changes neither, so the risk of the split is concentrated in those two places rather than spread across the crate. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:9]

## Ruled Out

- Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function.
- Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type.
- Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change.
- A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user.

## Dead Ends

- Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction.
- Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines.

## Edge Cases

- Ambiguous input: RQ6 says "for example src/components, src/style, src/screens, src/state, though another layout may be better". Selected interpretation: the four named folders are adopted because they match the four things the crate actually has (a palette, 43 drawn parts, a seven-band shell, a reducer), and `src/keys/` is added as a fifth because `keys.rs` is the second-largest file and has no home in the four.
- Contradictory evidence: none. The banner layout, the function clusters and the two cycle causes all agree on where the seams are.
- Missing dependencies: none. Every file and every test named in RQ6 exists.
- Partial success: none. All six parts of RQ6 are answered with a file and line.

## Sources Consulted

- `.skilled/crates/bots-tui/src/lib.rs:9`
- `.skilled/crates/bots-tui/src/state.rs:18`, `:20`, `:25`, `:712`, `:738`, `:873`, `:937`, `:961`, `:1000`, `:1006`, `:1349`, `:1412`, `:1430`, `:1435`, `:1464`, `:1475`, `:1495`, `:1556`, `:1567`, `:1593`, `:1598`, `:1866`, `:1885`, `:1909`, `:1941`, `:1947`, `:1965`, `:1983`, `:1996`, `:2179`, `:2255`, `:2367`, `:2649`, `:3009`, `:3085`, `:3973`, `:3978`
- `.skilled/crates/bots-tui/src/keys.rs:11`, `:18`, `:23`, `:438`, `:506`, `:730`, `:952`, `:958`, `:979`, `:1014`, `:1025`, `:1052`, `:1063`, `:1080`, `:1099`, `:1198`, `:1217`, `:1222`, `:1364`, `:1378`
- `.skilled/crates/bots-tui/src/cli.rs:27`, `:37`, `:42`, `:66`, `:195`, `:399`, `:425`, `:470`, `:591`, `:615`, `:660`, `:685`, `:732`, `:829`, `:869`, `:900`, `:942`, `:951`, `:975`
- `.skilled/crates/bots-tui/tests/common/frames.rs:14`
- `.skilled/crates/bots-tui/tests/panes/snapshot.rs:10`
- `.skilled/crates/bots-tui/tests/panes/support.rs:305`
- `.skilled/crates/bots-tui/tests/render_keys.rs:5`, `:16`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs:5`
- `.skilled/crates/bots-tui/design/README.md:32`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/index.md:1`

## Assessment

- New information ratio: 0.9
- Questions addressed: RQ6 (folder layout, module graph, import rule, the failing check, the four file splits, the no-byte-change proof, the test strategy)
- Questions answered: RQ6

## Reflection

- What worked and why: reading the five-section banners before the function list turned the split from a judgement into a measurement. Each file already declares where its types end and its logic begins, so the cut lines are the banner lines and no function is split.
- What did not work and why: the first attempt to list `state.rs`'s core-logic functions with a plain `grep -n` returned line numbers relative to the whole file but the `sed` range shifted them, so the offsets had to be added back with `awk`. The root cause is that `grep -n` on a piped range numbers from the range, not the file.
- What I would do differently: use `grep -n` on the whole file and filter by line number afterwards, so no offset arithmetic is needed.

## Recommended Next Focus

The loop has reached `maxIterations` 5, so this is the last iteration and the synthesis follows. The synthesis should carry the component inventory table from iteration 1, the module-imports section from iterations 1 and 5, the how-others-do-it table from iteration 2, the ratatui section from iteration 3, the three ranked option tables from iterations 4 and 5, the `state.rs` split from this iteration, the test strategy from this iteration, and the rejected table from every iteration's `Ruled Out` section.
