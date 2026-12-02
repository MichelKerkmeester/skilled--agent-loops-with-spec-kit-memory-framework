# Iteration 4: Terminal and text UIs in the nine context repos

## Focus

The three frontier nodes are answered, so this iteration broadens to the topic's context-repo requirement: every terminal or text UI that buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main ship, what each does better than bots-tui, and the evidence for each repo that ships none.

## Actions Taken

1. Searched every manifest (`Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, requirements) for terminal UI libraries (ratatui, crossterm, bubbletea, ink, blessed, textual, prompt_toolkit, curses, rich, clack, inquirer, termion).
2. Searched source outside tests and node_modules for interactive terminal markers (raw mode, readline, `input(`, termios, isatty).
3. Read the hits: openhuman's `openhuman-tui` crate README and terminal guard, turnstone's `cli.py`, `ui/markdown.py`, `ui/spinner.py` and `ui/colors.py`, OpenMausBot's `server/cli-prompts.ts`, OpenBot's `scripts/setup-learning.ts`, buzz's `buzz-terminal` crate and rakazo's `terminal-server.ts`.
4. Read each repo's licence.

## Findings

1. openhuman-main ships `openhuman-tui`, a ratatui 0.30 and crossterm 0.29 crate, the same stack as ours, under GPL-3.0, so only patterns may be taken; bots-tui already read it as a design reference. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/Cargo.toml:78] [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1] [SOURCE: .skilled/crates/bots-tui/README.md:277]
2. openhuman-tui does more in the composer and transcript than ours: Enter steers a running turn, Ctrl+Q queues a follow-up during a run, Shift+Enter or Ctrl+J add a newline, Tab focuses controls, a jump-to-latest control returns to the live tail and Enter or a click expands a tool or reasoning row. Ours leaves Enter unbound while a send is out, takes Ctrl+J only and shows no tool rows. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:43] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:50] [SOURCE: .skilled/crates/bots-tui/README.md:137] [SOURCE: .skilled/crates/bots-tui/README.md:141]
3. openhuman-tui captures the mouse for wheel scrolling and clicks, with `--no-mouse` to keep native selection and `/mouse` to toggle it while running; ours reads no mouse event. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:59] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/terminal.rs:42] [SOURCE: .skilled/crates/bots-tui/src/event.rs:190]
4. openhuman-tui offers System, Dark, Light and Monochrome themes chosen in-process, with `NO_COLOR` starting Monochrome; ours has System and Mono only. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:60] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21]
5. openhuman-tui redraws only dirty state, coalesces live paints at 16 ms, keeps the transcript's scroll anchor across a resize and ships a `--bench` mode that measures the viewport and renderer offline. Ours polls every 100 ms and ticks once a second and has no benchmark target. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:114] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:128] [SOURCE: .skilled/crates/bots-tui/src/event.rs:24]
6. openhuman-tui exports the transcript as Markdown from a slash command; ours has no way to take a conversation out of the screen. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/composer.rs:37] [SOURCE: .skilled/crates/bots-tui/README.md:132]
7. turnstone-main ships a readline REPL (Apache-2.0, Python): tab completion over its slash commands, a 1000-line history, a line-buffered streaming markdown-to-ANSI renderer, a braille spinner and NO_COLOR plus isatty colour gating. Its markdown and spinner are the two things it does better than ours. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:176] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:25] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py:12] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13] [SOURCE: specs/system-skilled-bots/context/turnstone-main/LICENSE:1] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1495]
8. turnstone's approval prompt takes `y`, `n` or `a` for always plus an optional message typed on the same line; ours has no always row while UI-30 is unbuilt, and a message with an answer is not offered. turnstone also rings the bell and rewrites the line above when a background prompt waits. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:433] [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:2144] [SOURCE: .skilled/crates/bots-tui/README.md:168]
9. OpenMausBot-main ships a setup wizard (Apache-2.0, TypeScript) built on `@clack/prompts` select, confirm, text and password prompts, falling back to plain readline when stdout is not a TTY, `TERM` is dumb or `NO_COLOR` is set. Ours draws a first-run page that names what is missing and points at `/bots:create`, with no guided step in the screen. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/cli-prompts.ts:1] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/cli-prompts.ts:73] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/package.json:15] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:590]
10. OpenBot-main (MIT) ships no TUI; its terminal text UI is a setup script that asks for a numbered project choice on readline, and its main surface is a web app. Nothing in it beats our screen. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/scripts/setup-learning.ts:87] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/LICENSE:1]
11. buzz-main (Apache-2.0) ships no TUI; it ships a terminal emulator engine, `buzz-terminal`, that its desktop app embeds, with byte fences against hostile output and line damage tracking. Ratatui already diffs frames, and our screen already masks control characters, so neither carries over. [SOURCE: specs/system-skilled-bots/context/buzz-main/desktop/src-tauri/crates/buzz-terminal/src/lib.rs:1] [SOURCE: specs/system-skilled-bots/context/buzz-main/Cargo.toml:46] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:257]
12. rakazo-main (Apache-2.0) ships no TUI; its terminal code is a PTY server that relays a login shell inside a per-bot computer to a web client, which sits under the frozen no-browser-computer-per-bot decision and is out of scope. [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/core/src/node/terminal-server.ts:2] [SOURCE: specs/system-skilled-bots/context/rakazo-main/LICENSE:1]
13. OpenGhost-main (MIT) ships no TUI; it is an Electron desktop app whose entry is `desktop/main.js`, and its approval UI is a desktop card. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/package.json:7] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/LICENSE:1]
14. hermes-muse-main (MIT) ships no TUI; it is a plugin whose own surface is dashboard plugin pages, and the CLI and TUI it mentions are its host's user surfaces, not code it ships. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/README.md:19] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/README.md:71] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/LICENSE:1]
15. tinychannels-main (GPL-3.0) ships no TUI; it is a channel library whose dependency list holds no terminal crate, and its README's "terminal" means a command's final state. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:103] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/README.md:55] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/LICENSE:1]

## Questions Answered

- Which terminal or text UIs the nine context repos ship: openhuman (full ratatui TUI), turnstone (readline REPL), OpenMausBot and OpenBot (setup prompts); buzz, rakazo, OpenGhost, hermes-muse and tinychannels ship none.

## Questions Remaining

- Ranking: which of the gaps from iterations 1 to 4 give the operator the most value per unit of effort, and the plan seed for each.

## Ruled Out

- rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot.
- buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters.
- Lifting from openhuman-tui or tinychannels: GPL-3.0.

## Dead Ends

- Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it.

## Edge Cases

- Ambiguous input: "terminal or text UI" read to include REPLs and setup prompts, not only full-screen TUIs.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/context/*/ manifests and licences
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md, Cargo.toml, src/terminal.rs, src/composer.rs
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py, ui/markdown.py, ui/spinner.py, ui/colors.py
- specs/system-skilled-bots/context/OpenMausBot-main/server/cli-prompts.ts, package.json
- specs/system-skilled-bots/context/OpenBot-main/scripts/setup-learning.ts
- specs/system-skilled-bots/context/buzz-main/desktop/src-tauri/crates/buzz-terminal/src/lib.rs
- specs/system-skilled-bots/context/rakazo-main/packages/core/src/node/terminal-server.ts
- .skilled/crates/bots-tui/README.md, src/event.rs, src/theme.rs, src/view/panes.rs

## Assessment

- New information ratio: 0.67
- Questions addressed: context repo survey
- Questions answered: context repo survey

## Reflection

- What worked and why: pairing a manifest search with a source-marker search caught both library-based and standard-library TUIs.
- What did not work and why: the marker search returns many false positives in web code (`input(` in JS), so each hit had to be read.
- What I would do differently: search for `[project.scripts]` and `bin` entries first, since every shipped CLI has one.

## Recommended Next Focus

Rank the gap list from iterations 1 to 4 against operator value and effort, verify the current-behaviour citation for each candidate row, and write the plan seed for each.
