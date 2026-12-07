# Iteration 9: Colour, narrow terminals, resize, startup, notifications and history

## Focus

Frontier node F-1-001, second angle: what the crate does for colours and no-colour, narrow terminals, resize, startup, notifications, scrollback, history and search, read against what the surveyed terminal UIs do.

## Findings

1. The colour decision reads exactly two inputs: `NO_COLOR` asks for mono when it is set to a value that is not empty, and `TERM` asks for it when it is `dumb`. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101]
2. No `is_terminal` check exists anywhere in `src`, so a piped or redirected run keeps its colour unless the operator sets `NO_COLOR` by hand. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101]
3. turnstone suppresses colour when `NO_COLOR` is set **or** when stdout is not a terminal, which is the two-condition rule the crate is missing its second half of. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13]
4. The crate has two palettes, `SYSTEM` and `MONO`, and `colors()` picks between them on one boolean, so there is no third palette and no way to reach one without a code change. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:167]
5. openhuman-tui carries four themes, `System`, `Dark`, `Light` and `Mono`, in one `ALL` array, so its theme list is data the UI can iterate rather than a branch. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:27]
6. The narrow-terminal floor is 24 columns by 8 rows, and below it the shell draws one line, `Too small · Ctrl+D exit`, and nothing else. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:29]
7. Resize is a first-class message, `Msg::Resize { cols, rows }`, so a resize is handled by the same reducer as every other event rather than by a separate path. [SOURCE: .skilled/crates/bots-tui/src/state.rs:421]
8. Nothing is drawn until the first resize arrives, because the frame before the loop knows its size stays empty, which is the crate's one startup blank frame. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:212]
9. The loop waits on its channel with a 250 ms timeout, so a read that lands between events is picked up within a quarter second rather than on the next keypress. [SOURCE: .skilled/crates/bots-tui/src/app.rs:308]
10. The terminal guard turns on five modes, raw input, the alternate screen, bracketed paste, the hidden cursor and the terminal title, and restores every one of them however the loop leaves. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:39]
11. `--bell` rings the terminal bell once when a read finds more open inbox items than the read before, and it is off by default. [SOURCE: .skilled/crates/bots-tui/README.md:115]
12. The bell is the only out-of-band signal the crate has: there is no OSC 9 or OSC 777 desktop notification and no terminal-title change on a new item. [SOURCE: .skilled/crates/bots-tui/src/app.rs:175]
13. Composer history is seeded from the conversation's own human messages, skips a repeat of the immediately previous one, has no cap and is not persisted across runs, so a restart loses it. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1089]
14. k9s keeps its palette in a skins directory, so a colour scheme is a file the operator drops in rather than a build-time constant. [SOURCE: https://github.com/derailed/k9s]
15. gitui ships a themes document alongside its theme change path, so its palette is documented as a surface. [SOURCE: https://github.com/extrawurst/gitui]
16. crush previews each theme live as the operator moves through the theme list, so a theme is seen before it is taken. [SOURCE: https://github.com/charmbracelet/crush]
17. Claude Code's status line is fed from a JSON payload rather than computed in the renderer, which is what lets an operator replace it without touching the app. [SOURCE: https://docs.claude.com/en/docs/claude-code/statusline]

## Ruled Out

- A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first.
- Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in.
- A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost.

## Dead Ends

- Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch.
- The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up.

## Edge Cases

- Ambiguous input: none. The node's question names every surface read here.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the startup blank frame is recorded from the code's own comment rather than from a measured run, so its cost in milliseconds is not established.

## Sources Consulted

- .skilled/crates/bots-tui/src/lib.rs:101
- .skilled/crates/bots-tui/src/theme.rs:167
- .skilled/crates/bots-tui/src/view/mod.rs:29
- .skilled/crates/bots-tui/src/view/mod.rs:212
- .skilled/crates/bots-tui/src/state.rs:421
- .skilled/crates/bots-tui/src/state.rs:1089
- .skilled/crates/bots-tui/src/app.rs:175
- .skilled/crates/bots-tui/src/app.rs:308
- .skilled/crates/bots-tui/src/terminal.rs:39
- .skilled/crates/bots-tui/README.md:115
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/colors.py:13
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:27
- https://github.com/derailed/k9s
- https://github.com/extrawurst/gitui
- https://github.com/charmbracelet/crush
- https://docs.claude.com/en/docs/claude-code/statusline

## Assessment

- New information ratio: 1.0
- Questions addressed: the crate's colour, narrow-terminal, resize, startup, notification and history behaviour, and the matching patterns in the surveyed UIs.
- Questions answered: the node's colour, narrow-terminal, resize, startup, notification and history parts. The search part is answered by absence: there is no search over any pane.

## Reflection

- What worked and why: reading the colour decision at its single source, `env_mono`, settled both what it does and what it omits in one read, because the whole rule is four lines in one function.
- What did not work and why: hunting for a scrollback implementation found nothing, because the alternate screen is the design and the crate deliberately has none. The search was aimed at a feature the design excludes.
- What I would do differently: check the terminal-mode list before hunting for a feature, because a mode the guard already turns on tells you which behaviours are deliberate rather than missing.

## Recommended Next Focus

Rank the collected opportunities by value to the operator against effort, fix each row's licence and key-map consequence, and record the patterns that were considered and rejected, so the synthesis has a ranked table rather than a list.
