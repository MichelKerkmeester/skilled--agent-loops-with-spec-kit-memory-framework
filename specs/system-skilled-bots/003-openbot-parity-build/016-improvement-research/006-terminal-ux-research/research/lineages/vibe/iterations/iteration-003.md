# Iteration 3: Terminal and text UIs in the last four context repos

## Focus

Frontier node F-1-005 (depth 1, scope specs/system-skilled-bots/context/OpenMausBot-main, specs/system-skilled-bots/context/rakazo-main, specs/system-skilled-bots/context/tinychannels-main, specs/system-skilled-bots/context/turnstone-main): Which terminal or text UIs do OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main ship, what does each do better than bots-tui, and which of them ship none?

## Actions Taken

1. Listed the top level of each of the four repos.
2. Grepped every `Cargo.toml` in `tinychannels-main` for ratatui, crossterm, clap, indicatif, dialoguer and inquire, and looked for a `[[bin]]` target.
3. Read `turnstone-main/pyproject.toml` for its `project.scripts` entry points.
4. Read `turnstone-main/turnstone/cli.py` for the `TerminalUI` shape and the readline setup.
5. Read `turnstone-main/turnstone/ui/colors.py`, `markdown.py` and `spinner.py`.
6. Read `OpenMausBot-main/companion/package.json` and `companion/src/index.ts` for its only `bin` entry.
7. Read `rakazo-main/package.json` and listed its `apps` and `packages`.
8. Read the first three lines of each repo's `LICENSE` to fix the licence column.

## Findings

1. `turnstone-main` ships a line-oriented terminal CLI, `turnstone`, whose `TerminalUI` implements a `SessionUI` protocol over a readline REPL, so it is a text UI rather than a full-screen TUI. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:1]
2. `turnstone-main` ships a line-buffered markdown-to-ANSI renderer that tracks fenced code blocks across lines and shows a model's control characters before rendering, where bots-tui draws transcript text with no markdown pass at all. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:1]
3. `turnstone-main` ships a braille-frame spinner that redraws on a daemon thread every 0.08 seconds and clears its line on stop, where bots-tui has no spinner and shows a static loading body. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py:1]
4. `turnstone-main` suppresses colour when `NO_COLOR` is set or when stdout is not a terminal, where bots-tui reads `NO_COLOR` and `TERM=dumb` but never checks whether stdout is a tty. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13]
5. `turnstone-main` sets a 1000-line readline history and completes on the whole line, so its slash commands complete on tab, where bots-tui's chat history is per-bot draft recall with no completion. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:178]
6. `tinychannels-main` ships no terminal UI: it is a Rust library workspace of five crates with no binary target and no TUI crate in any manifest. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1]
7. `rakazo-main` ships no terminal UI: it is a pnpm workspace of `api`, `desktop`, `mobile`, `web`, `worker` and `www` apps plus web packages, with no `bin` field in its manifest. [SOURCE: specs/system-skilled-bots/context/rakazo-main/package.json:1]
8. `OpenMausBot-main` ships no terminal UI: its only `bin` entry is `openmausbot-companion`, an HTTP sidecar that pairs a phone to the harness and draws nothing. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/companion/package.json:7]
9. The licence split decides what may be lifted: `openhuman-main` and `tinychannels-main` are GPL-3.0, `turnstone-main`, `buzz-main`, `rakazo-main` and `OpenMausBot-main` are Apache-2.0, `hermes-muse-main`, `OpenBot-main` and `OpenGhost-main` are MIT, so the two richest terminal peers split one permissive and one copyleft. [SOURCE: specs/system-skilled-bots/context/openhuman-main/LICENSE:1]

## Ruled Out

- Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`.
- Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI.

## Dead Ends

- `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none.

## Edge Cases

- Ambiguous input: "terminal or text UI" again needed a boundary. A line-oriented REPL that draws ANSI to a terminal was counted as a text UI, and a server process with a `bin` entry was not.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:1
- specs/system-skilled-bots/context/turnstone-main/turnstone/cli.py:178
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:1
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/spinner.py:1
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13
- specs/system-skilled-bots/context/tinychannels-main/Cargo.toml:1
- specs/system-skilled-bots/context/rakazo-main/package.json:1
- specs/system-skilled-bots/context/OpenMausBot-main/companion/package.json:7
- specs/system-skilled-bots/context/openhuman-main/LICENSE:1
- specs/system-skilled-bots/context/turnstone-main/LICENSE:1
- specs/system-skilled-bots/context/tinychannels-main/LICENSE:1
- specs/system-skilled-bots/context/buzz-main/LICENSE:1
- specs/system-skilled-bots/context/rakazo-main/LICENSE:1
- specs/system-skilled-bots/context/OpenMausBot-main/LICENSE:1
- specs/system-skilled-bots/context/OpenGhost-main/LICENSE:1
- specs/system-skilled-bots/context/hermes-muse-main/LICENSE:1

## Assessment

- New information ratio: 1.0
- Questions addressed: which of the last four repos ship a terminal or text UI, what each does better, which ship none, and the licence of every context repo.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth.

## Reflection

- What worked and why: reading `pyproject.toml`'s `project.scripts` found turnstone's terminal surface in one call, and its `ui/` folder then yielded three separate gaps at once, markdown, spinner and tty-aware colour, because that folder is where a text UI keeps exactly those concerns.
- What did not work and why: the first classification pass looked only for TUI crates, which would have missed turnstone entirely, since a readline REPL links no TUI crate. The manifest entry points are the better first signal.
- What I would do differently: read each repo's `LICENSE` in the same pass as its manifest next time, because the licence decides whether a pattern can be lifted and it is one line per repo.

## Recommended Next Focus

Read the 004 interaction spec's UI-01 to UI-32 table against the four 018 children's tasks and the crate source, so the parity gap list is evidence-backed rather than inferred from the summaries.
