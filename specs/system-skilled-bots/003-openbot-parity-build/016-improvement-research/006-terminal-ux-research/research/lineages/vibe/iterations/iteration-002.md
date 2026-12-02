# Iteration 2: Terminal and text UIs in the first five context repos

## Focus

Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, specs/system-skilled-bots/context/OpenGhost-main, specs/system-skilled-bots/context/openhuman-main, specs/system-skilled-bots/context/buzz-main, specs/system-skilled-bots/context/hermes-muse-main): Which terminal or text UIs do OpenBot-main, OpenGhost-main, openhuman-main, buzz-main and hermes-muse-main ship, what does each do better than bots-tui, and which of them ship none?

## Actions Taken

1. Listed the top level of each of the five repos to classify the product shape.
2. Grepped every `Cargo.toml` in the five repos for ratatui, crossterm, tui, cursive, termion, indicatif, dialoguer and inquire, which found two Rust crates: `openhuman-tui` and `buzz-cli`.
3. Read `openhuman-main/crates/openhuman-tui/Cargo.toml` and counted its source lines.
4. Read `openhuman-tui`'s `theme.rs`, `cockpit.rs`, `composer.rs`, `viewport.rs`, `activity.rs` and `app/artifacts.rs`.
5. Grepped `openhuman-tui/src` for markdown, diff, code-block, fence and syntax terms.
6. Read `buzz-main/crates/buzz-cli/Cargo.toml` and `src/help_tree.rs`.
7. Read `OpenBot-main/package.json` and `OpenGhost-main/package.json` for a `bin` field or a CLI framework.
8. Read `hermes-muse-main/hermes_muse/entry.py` and `views.py` for the shape of its text surface.

## Findings

1. `openhuman-main` ships `openhuman-tui`, a ratatui 0.30 plus crossterm 0.29 terminal client of about 9600 source lines, which makes it the closest peer to bots-tui in the context set. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:78]
2. `openhuman-tui` carries four themes, System, Dark, Light and Mono, each with an explicit RGB palette, where bots-tui has only the System and Mono palettes. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5]
3. `openhuman-tui` models eighteen overlay kinds, including `Diff`, `HistorySearch`, `Themes`, `Approvals`, `PlanReview`, `Artifacts` and `Files`, where bots-tui has one overlay shape for the approval and question prompt. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8]
4. `openhuman-tui` renders a working-tree diff in an overlay by running `git diff --no-ext-diff --stat --patch`, so a diff is a first-class view rather than transcript text. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:22]
5. `openhuman-tui` filters its slash commands with a `fuzzy_match` predicate, where bots-tui's menu filter matches a name or detail word that starts with the typed text. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:222]
6. `openhuman-tui` keeps a `ViewportCache` whose height index is a dynamic Fenwick tree, so a row lookup stays logarithmic as the transcript grows; bots-tui re-wraps and re-measures the visible pane each frame. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs:34]
7. `openhuman-tui` can export the transcript as Markdown through `export_markdown`, and bots-tui has no transcript export at all. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:182]
8. `buzz-main` ships `buzz`, a clap CLI rather than a TUI, whose `help_tree` renders the whole subcommand tree in one invocation by walking clap's own command definition, so the help cannot drift from the commands that exist. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/help_tree.rs:1]
9. `OpenBot-main` ships no terminal UI: it is a bun workspace of `app`, `shared`, `extension`, `management-agent` and `tokens` plus a Tauri desktop and a mobile app, with no `bin` field and no CLI framework in its manifest. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/package.json:7]
10. `OpenGhost-main` ships no terminal UI: it is an Electron desktop app whose manifest entry is `desktop/main.js`, with no `bin` field and no CLI framework. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/package.json:7]
11. `hermes-muse-main` ships no terminal UI: it is a Hermes plugin whose pre-run entry prints one JSON line for the host to read and whose operator surface is a web dashboard, not a terminal screen. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/hermes_muse/entry.py:3]

## Ruled Out

- Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead.
- Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern.

## Dead Ends

- Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos.

## Edge Cases

- Ambiguous input: "terminal or text UI" could include a JSON-line script. The narrower reading was taken, a UI that draws to a terminal, and `hermes-muse-main` is recorded as shipping none with the evidence that shows why.
- Contradictory evidence: none. Each classification rests on a manifest or an entry-point docstring.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:78
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:22
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:222
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/viewport.rs:34
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:182
- specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/help_tree.rs:1
- specs/system-skilled-bots/context/OpenBot-main/package.json:7
- specs/system-skilled-bots/context/OpenGhost-main/package.json:7
- specs/system-skilled-bots/context/hermes-muse-main/hermes_muse/entry.py:3

## Assessment

- New information ratio: 1.0
- Questions addressed: which of the five repos ship a terminal or text UI, what each does better, and which ship none.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: grepping every `Cargo.toml` for TUI crates found both real terminal clients in one call, and reading each remaining repo's manifest entry point settled the "ships none" cases with a citable line rather than an absence argument.
- What did not work and why: the Python and JavaScript framework grep failed on shell glob expansion, and the fallback to manifests was cheaper anyway because a repo with no `bin` field and no CLI framework cannot ship a terminal UI.
- What I would do differently: read `openhuman-tui`'s key handling in `controls.rs` next time, because the overlay list alone does not say which keys open each overlay.

## Recommended Next Focus

Survey the remaining four context repos, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main, the same way, so the TUI Survey table has one evidence-backed row for each of the nine named repos.
