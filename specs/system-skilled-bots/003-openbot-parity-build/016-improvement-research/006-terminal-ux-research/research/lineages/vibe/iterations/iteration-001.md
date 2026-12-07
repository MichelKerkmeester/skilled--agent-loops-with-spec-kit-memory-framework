# Iteration 1: As-built inventory of the bots-tui terminal app

## Focus

Frontier node F-1-001 (depth 1, scope .skilled/crates/bots-tui (src, tests, design, README.md), specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build (001-trust-gates, 003-screen-fixes, 009-screen-commands, 013-grants-and-skills), .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md, .skilled/skills/system-skilled-bots/USER-GUIDE.md): As built today, what does the bots-tui terminal app do for the prompt box and multiline input, the slash menu and its filtering, the question-mark help, approval prompts, the status line, spinners, transcript and tool-call rendering, markdown and code blocks, colours and no-colour, narrow terminals, scrollback, history, search, notifications, startup and resize, and which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open?

The iteration reads the crate as it stands on disk, not the plan, and then reads the four 018 build children's implementation summaries to separate built rows from open ones.

## Actions Taken

1. Read `.skilled/crates/bots-tui/README.md` sections 1, 7, 8 and 9 for the documented key table, chat calls and glyph table.
2. Read `.skilled/crates/bots-tui/src/README.md` for the module split and the one-axis rule (cli.rs is the only child-process module, terminal.rs the only mode module, keys.rs the only key-row module, view/ the only widget module).
3. Read `.skilled/crates/bots-tui/Cargo.toml` for the dependency set.
4. Grepped `src/` for markdown, diff, code block, syntax, highlight, spinner, search, history, scrollback and notification.
5. Read `src/keys.rs` for the `Context` enum and the Ctrl+L / Ctrl+Z / help / palette rows.
6. Read `src/view/overlay.rs` for the numbered list, the cursor and the paging footer.
7. Read `src/view/mod.rs` for the size floor and the seven bands.
8. Read `src/terminal.rs` for the terminal modes and the alternate screen.
9. Read `src/app.rs` for the poll interval.
10. Read the four 018 children's `implementation-summary.md` frontmatter and What Was Built sections.
11. Read `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` section 1 for the documented scope and key sources.

## Findings

1. The crate is a ratatui 0.30 plus crossterm 0.29 binary, MIT-licensed, whose only other dependencies are serde, serde_json, unicode-width and libc, so no markdown, diff, syntax-highlight or notification crate is linked today. [SOURCE: .skilled/crates/bots-tui/Cargo.toml:22]
2. The key table has eight contexts, `Main`, `Inbox`, `List`, `Overlay`, `Palette`, `TooSmall`, `Chat` and `Help`, and one table feeds both the footer labels and the help panel. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:911]
3. The numbered approval list is built: a decision item draws `1. Approve once`, `2. Deny` and `3. Type an answer…`, a choice item draws each option then `Deny` and `Type an answer…`, and the overlay footer reads `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit`. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:481]
4. `Ctrl+L` redraw and `Ctrl+Z` suspend are bound in every context except `too-small`, both with help-only labels, and `Action::Suspend` reaches `terminal::suspend`. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:112]
5. The help panel is a real eighth context opened by `?`, not a palette alias. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:87]
6. The command menu is opened by `/` and by `Ctrl+P`, and a printable character filters it. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:71]
7. There is no spinner or progress animation: the loop waits on a 250 ms `recv_timeout` and no frame counter or animation state exists, so a long read shows a static loading body. [SOURCE: .skilled/crates/bots-tui/src/app.rs:308]
8. There is no transcript search. The only history is the chat draft recall list, seeded once per bot from the conversation's own human lines. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1089]
9. The only out-of-band signal is an optional terminal bell, rung once when a read finds more open inbox items than the read before; it is off by default and there is no desktop notification path. [SOURCE: .skilled/crates/bots-tui/README.md:115]
10. The narrow-terminal floor is 24 columns by 8 rows, below which the shell draws the single line `Too small · Ctrl+D exit`. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:29]
11. The screen runs on the alternate screen and restores the saved title on exit, so the shell's own scrollback survives but the app keeps no in-app scrollback buffer. [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:39]
12. 018 child 013-grants-and-skills is not built: its implementation summary still describes itself as planned state with nothing built, so UI-30's grant row and its confirm mode are absent from the crate. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/implementation-summary.md:3]
13. 018 children 001-trust-gates and 003-screen-fixes are complete, and 009-screen-commands has its crate wave and surface tasks built, which is why the numbered list, the help panel, the command menu and the redraw and suspend keys are present in the source. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/implementation-summary.md:49]

## Ruled Out

- Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows.
- Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set.

## Dead Ends

- Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration.

## Edge Cases

- Ambiguous input: the focus asks both what the app does today and which 004 rows are built. The narrower reading was taken first, the as-built inventory, and the row-by-row built/open split is deferred to the next iteration because it needs the spec's UI table read against each child's tasks.
- Contradictory evidence: none. The crate source and the 018 summaries agree on what exists.
- Missing dependencies: none. Every named path exists.
- Partial success: none. All eleven actions returned evidence.

## Sources Consulted

- .skilled/crates/bots-tui/README.md:115
- .skilled/crates/bots-tui/Cargo.toml:22
- .skilled/crates/bots-tui/src/README.md
- .skilled/crates/bots-tui/src/keys.rs:71
- .skilled/crates/bots-tui/src/keys.rs:87
- .skilled/crates/bots-tui/src/keys.rs:112
- .skilled/crates/bots-tui/src/keys.rs:911
- .skilled/crates/bots-tui/src/view/overlay.rs:481
- .skilled/crates/bots-tui/src/view/mod.rs:29
- .skilled/crates/bots-tui/src/terminal.rs:39
- .skilled/crates/bots-tui/src/app.rs:308
- .skilled/crates/bots-tui/src/state.rs:1089
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/implementation-summary.md:3
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/implementation-summary.md:3
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/009-screen-commands/implementation-summary.md:49
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/implementation-summary.md:3
- .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md

## Assessment

- New information ratio: 1.0
- Questions addressed: the as-built half of F-1-001, covering the prompt box, slash menu, help, approval prompts, status line, spinners, transcript rendering, colours, narrow terminals, scrollback, history, search, notifications and resize.
- Questions answered: none of the strategy's key questions, because the strategy carries no question lines under expansive depth and the frontier rows are the only question intake.

## Reflection

- What worked and why: reading the crate's own README first gave the documented contract, and grepping the source for the absent features turned a negative into citable evidence. The 018 implementation summaries' frontmatter `description` line states built versus planned in one sentence, which is the cheapest reliable built/open signal in the packet.
- What did not work and why: the first pass tried to answer both halves of the focus at once, and the 004 UI table is 872 lines with a per-row build column, so the row-by-row split needs its own iteration rather than a paragraph here.
- What I would do differently: read the 018 children's `tasks.md` status markers alongside the summaries next time, because a summary can say "crate wave is built" while individual tasks stay open.

## Recommended Next Focus

Read the 004 interaction spec's UI-01 to UI-32 table against the four 018 children's tasks and the crate source, and record for each row whether it is built, partially built or open, so the parity gap list is evidence-backed rather than inferred from the summaries.
