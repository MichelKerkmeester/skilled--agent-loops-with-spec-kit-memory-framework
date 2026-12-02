# Iteration 6: The context-repo terminal, chat and approval survey

## Focus

The terminal app survey over the context repos: which terminal interface, chat surface or approval surface in OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main and tinychannels-main does something better than the bots-tui crate, and under which licence.

The frontier dealt to this lineage is drained (the `frontier-admit.cjs block` call printed nothing), so this iteration takes the next uncovered area from the topic itself: part two of the brief, the survey of other terminal apps. The earlier iterations read Orca and the crate; this one reads the nine context repos for surfaces the crate does not have.

## Actions Taken

1. Listed each context repo's root, `LICENSE` and package manifests to fix its licence and its shape.
2. Searched all nine repos for a TUI toolkit (`ratatui`, `crossterm`, `bubbletea`, `textual`, `tview`, `termbox`) to find the real terminal apps.
3. Read `openhuman-tui`'s `Cargo.toml`, `theme.rs`, `render.rs`, `cockpit.rs` and `viewport.rs` — the only ratatui app in the set.
4. Read `turnstone`'s `ui/colors.py`, `ui/spinner.py`, the approval prompt and status line in `cli.py`, and `tests/test_cli_tabs.py`.
5. Read `OpenGhost-main/approval-card.js` and `ask-card.js` — the approval and ask surfaces.
6. Read `OpenBot-main/app/src/components/computer/terminal-block.tsx`, `terminal-theme.ts` and `app/tests/approval-words.test.tsx`.
7. Read `rakazo-main/docs/approvals.md` for the approval-card contract.
8. Checked `tinychannels-main/crates/tinychannels-runtime/src/cli.rs`, `hermes-muse-main/dashboard/`, `buzz-main/admin-web/` and `OpenMausBot-main/computer-ask-preview.html` for a rendered terminal surface.

## Findings

1. `openhuman-tui` is the only ratatui app in the context set: `ratatui 0.30` with `crossterm 0.29`, 8024 lines across `src/`, and it is GPL-3.0, so its patterns may be studied but no code or text may be lifted. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1]

2. Its theme is four named themes — System, Dark, Light, Mono — over a nine-role `Palette` (`background`, `surface`, `text`, `muted`, `border`, `accent`, `success`, `warning`, `error`), and `Mono` sets every role to `Color::Reset`, so no-colour is a first-class theme rather than a flag threaded through the renderer. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5]

3. The Dark palette is `#111315` ground, `#1b1e22` surface, `#e7e9ec` text, `#a4abb5` muted, `#3a424d` border, `#79a8f2` accent, `#7cc99a` success, `#e7bd68` warning, `#f18b8b` error; Light is `#fafaf9`, `#ffffff`, `#20242a`, `#59616e`, `#cdd2d9`, `#245eb5`, `#267746`, `#88620d`, `#b52e3d`. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:39]

4. It enforces the same 24x8 floor as the crate and prints `Resize terminal · Ctrl+D exits` instead of a broken frame, which corroborates the floor as a shared terminal convention rather than a local choice. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26]

5. Its header is a brand at `x+1`, a `Chat` button at `x+13`, then a right-aligned nav computed from `area.right() - 39` where each button is `label.len() + 2` wide and a button that would overflow is skipped rather than clipped, so the tab bar degrades by dropping its least important item. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:37]

6. A single rule row sits under the header, `─` repeated `width - 2` in the border colour, so the header is separated by one line of ink rather than by a blank row. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:71]

7. Its footer is one row carrying state first and hints second: ` {run} · {auth}   Ctrl+P commands · Ctrl+J newline · Ctrl+D exit`, all in the muted role. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:95]

8. Its empty state is two lines inset three columns: a bold question `What would you like to work on?` and a muted next action `Describe a task, or open Commands to get started.`, so the empty body names both the reason and the way out. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:159]

9. A pending approval gets a one-row strip between the transcript and the composer, `! Pending approval · Review`, `min(width - 20, 36)` wide, and a waiting plan gets `! Plan review · Open` in the same slot, so the approval is visible without opening a modal. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:221]

10. A `Jump to latest ↓` button appears at the right of that same strip when the transcript is scrolled, and only at width 40 or more, so the scroll escape hatch is width-gated rather than always drawn. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:240]

11. The composer is a bordered box whose border is the accent role when focused and the border role otherwise; its bottom row is a context bar of agent `▾`, model `▾`, `Commands` at width 64 or more, and `Send ↵` or `Queue` plus `Stop`. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:265]

12. The composer reserves 30 columns at width 64 or more, 19 while streaming and 10 otherwise, so the least important control drops first as the terminal narrows. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:330]

13. One overlay system carries 22 kinds — Help, Threads, Rename, ConfirmDelete, Model, Permissions, Status, Usage, Agents, Skills, Mcp, Artifacts, Approvals, PlanReview, Diff, HistorySearch, Files, Themes, Login, Tools, Subagents, ToolDetail — each with a title, rows, a selection, a filter string, a status line and an optional input. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8]

14. Activity and thinking entries carry a `▾` or `▸` disclosure prefix, so a tool call folds to one row and expands in place rather than opening a second surface. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:200]

15. `OpenGhost`'s approval card leads with what the step is for in plain words, says what it does to the computer and where, and keeps the command or the changes one click away; the details fold at 14 lines and the open state is remembered across cards. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4]

16. `OpenGhost`'s ask card caps itself at 4 questions, 4 options and a 24-character header, drops the model's own `Other` option because the card has its own free-text line, and strips a model-written `(recommended)` into the card's own mark, so the model cannot write the card's chrome. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:8]

17. `OpenGhost` turns the composer itself into the ask card while the agent waits and restores it once answered, leaving a short record in the chat, so the question occupies the place the answer will be typed rather than covering the conversation. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:4]

18. `turnstone` gates colour on `NO_COLOR` and `isatty()` at import time, so every colour constant is an empty string when off and the colour-free path is the same code path rather than a second renderer. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13]

19. `turnstone`'s `show_controls` renders C0 controls as Control Pictures (escape as U+241B), DEL as U+2421 and a lone surrogate as U+FFFD, applied before the client adds its own colour, so model or tool text cannot rewrite the approval card or leave the terminal in a hidden-text mode. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:76]

20. `turnstone`'s approval prompt is `Allow {label}? [y/n/a(lways), optional message]`, a batch is one prompt `Allow {N} tools ({labels})?`, and EOF is refused as unanswered while Ctrl-C is the person's no. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:431]

21. `turnstone` prints a one-line strip of active background workstreams, `{sym} {idx}:{name} ({label})` joined by two spaces, so background work is a strip rather than a pane. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809]

22. `turnstone` brackets its readline prompt's SGR with `\001` and `\002`, so the line editor computes the prompt width correctly and the cursor lands where the operator types. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:2205]

23. `turnstone`'s tabs have a lifecycle rule: `/resume` opens a saved workstream in a tab of its own or switches to the tab that already has it, `/new` starts one with the current tab's settings, and a tab closes only once closing it loses nothing. [SOURCE: specs/system-skilled-bots/context/turnstone-main/tests/test_cli_tabs.py:1]

24. `OpenBot`'s terminal block folds output to its last 4 lines with a `+N more` row, and names the outcome in nine words — Running, Computer starting, Stopped: too long, Exit 0, Exit N, Blocked, Declined, Done by you, Didn't run — each with a tone. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx:27]

25. `OpenBot`'s approval card names the tool as `<app>/<tool>` and the target as a human phrase such as `click on example.com`, and the same decision appears in two places: the card in the conversation and the row on the Bot's page. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/tests/approval-words.test.tsx:14]

26. `rakazo`'s approval card never blocks the chat: the operator keeps talking to the bot and answers the card whenever ready, and a notification says a bot is waiting. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38]

27. `rakazo`'s card offers Allow once, Always allow this tool or site, and Deny, where Deny means the bot does not do it and carries on, and a blocked action is refused without a card in every mode. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:32]

28. `rakazo` expires a card from an unattended run after 30 minutes by default while a card from a chat someone is in stays open until answered, so the card's lifetime follows whether anyone is present. [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:40]

29. `tinychannels`' console channel is stdin and stdout with no rendered surface, `hermes-muse`'s dashboard is a plugin manifest plus a `dist` bundle, `buzz`'s admin surface is a Vite web app, and `OpenMausBot`'s ask preview is a web page, so none of the four contributes a terminal pattern. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-runtime/src/cli.rs:1]

30. Terminal translation: the crate's overlay is modal and covers the body, while both `openhuman-tui` and `rakazo` keep the decision visible without covering the conversation, so the crate's approval surface is the outlier among the apps studied. [INFERENCE: based on render.rs:221 and rakazo-main/docs/approvals.md:38]

31. Terminal translation: `openhuman-tui`'s right-aligned, overflow-skipping nav is the terminal form of Orca's tab bar and answers the header complaint without a new key, because the tabs are drawn from the same `Tab` list the crate already has. [INFERENCE: based on render.rs:51 and the crate's existing tab bar]

32. Terminal translation: `turnstone`'s `show_controls` is the one pattern in the survey the crate lacks entirely and that a chat surface cannot safely omit, because a bot's tool output is untrusted text drawn on the same grid as the approval card. [INFERENCE: based on colors.py:76 and the crate's tool-output rendering]

## Ruled Out

- Reading `buzz-main`, `hermes-muse-main`, `rakazo-main`'s app code and `OpenMausBot-main`'s React surfaces for terminal patterns: none of the four ships a terminal renderer, so their contribution is the approval contract in `rakazo`'s docs and nothing more.
- Treating `openhuman-tui` as a source of code: it is GPL-3.0, so only its patterns are usable and any lifted line would contaminate the crate's licence.
- Proposing `openhuman-tui`'s four-theme model as a new crate feature: the crate already has a `--theme` override contract owned by child 005, and a fourth theme would collide with it.

## Dead Ends

- `tinychannels`' console channel: a channel adapter with no rendered surface, so it cannot inform a character grid.
- `hermes-muse`'s dashboard: a plugin manifest and a built bundle, no source surface to read.
- `buzz`'s admin web app: a browser surface, out of scope by the brief's desktop-app exclusion.
- `OpenMausBot`'s ask preview: a 12-line HTML shell that mounts a React page, so the surface is in the app, not in the preview.

## Edge Cases

- Ambiguous input: the brief says "preferring OpenBot-style ones, meaning terminal apps that run, watch, answer or chat with agents or bots", which could mean only terminal apps or any app with a chat or approval surface. Selected interpretation: both, with the terminal apps ranked first and the web surfaces used only for the approval contract, because the brief also says to study the context repos "for any terminal interface, chat surface or approval surface". Deferred alternative: terminal apps only, which would have dropped `rakazo`'s non-blocking card, the strongest single finding of the iteration.
- Contradictory evidence: none. `openhuman-tui` and the crate agree on the 24x8 floor, and no two sources disagree on an approval-card behaviour.
- Missing dependencies: none. Every repo named in the brief is present under `specs/system-skilled-bots/context`.
- Partial success: none. All nine repos were opened; four yielded no terminal surface, which is a finding rather than a failure.

## Sources Consulted

- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:1
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:5
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:39
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:26
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:37
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:71
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:95
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:159
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:200
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:221
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:240
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:265
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:330
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:8
- specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:4
- specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:4
- specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:8
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:76
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:431
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:809
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:2205
- specs/system-skilled-bots/context/turnstone-main/tests/test_cli_tabs.py:1
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/computer/terminal-block.tsx:27
- specs/system-skilled-bots/context/OpenBot-main/app/tests/approval-words.test.tsx:14
- specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:32
- specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:38
- specs/system-skilled-bots/context/rakazo-main/docs/approvals.md:40
- specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-runtime/src/cli.rs:1

## Assessment

- New information ratio: 0.94
- Questions addressed: which context-repo terminal, chat or approval surface does something better than the crate, and under which licence
- Questions answered: the same

## Reflection

- What worked and why: searching the nine repos for a TUI toolkit before reading any of them turned a nine-repo survey into one real terminal app plus eight surfaces, which is why the iteration could spend its budget on `openhuman-tui`'s renderer instead of skimming nine READMEs. The licence check came first for the same reason: it decided in advance that `openhuman-tui` and `tinychannels` are pattern-only.
- What did not work and why: opening `buzz`, `hermes-muse` and `OpenMausBot`'s preview page cost three calls and returned no surface, because the brief's list mixes terminal apps with web apps and the search could not tell them apart before the read.
- What I would do differently: read each repo's `LICENSE` and its top-level directory listing in one call, then decide which to open, rather than searching for a toolkit across all nine first.

## Recommended Next Focus

The online terminal-app survey: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look, each named by source and licence with what it does better than the crate. The context set gave one ratatui app and one approval contract; the online set is where the layout, density and colour patterns the operator asked about will come from.
