# Iteration 5: Ranking the gaps against operator value and effort

## Focus

Turn the gaps of iterations 1 to 4 into a ranked list. For each candidate: re-check the current-behaviour citation in the crate, check the topic's guards (no reopening D1 to D6, no bot starting, queuing, scheduling or answering another bot, no approved 004 key rule reopened, no state file of the crate's own), set Value and Cost, and decide whether the key map changes. Also close the two surfaces not yet read: the status mode's `terminal-screen.md` reference and the terminal app section of `USER-GUIDE.md`, plus the startup path.

## Actions Taken

1. Read the reference `terminal-screen.md` section list, its palette and help key tables, and `USER-GUIDE.md` section 6 on the terminal app and 6.6 on plain output.
2. Read the pane geometry, the startup path in `app.rs` and the loading body, to settle the narrow-detail and startup claims.
3. Re-read the key table rows the candidates would touch (`Enter` while a send is out, `Home`/`End`, `n`/`N`, `d`, `Esc` in `main`) to confirm which keys are free.
4. Scored each candidate and checked it against the guards.

## Findings

1. Below 120 columns the pane geometry builds no detail rectangle at all, so on an 80-column terminal the Activity detail (bot, identity, state, time, actor, run id) and the Inbox detail are never on screen. This makes a detail toggle the highest-value cheap change for the common terminal width. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:283] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]
2. Startup already draws before data: the binary sets the title and draws a loading body naming the CLI verb it waits on before the first read lands, so the first frame does not wait for Node. No public startup number exists for Claude Code, so the only fair startup row is a budget check of our own first frame, taken from openhuman's `--bench` idea. [SOURCE: .skilled/crates/bots-tui/src/app.rs:288] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:428] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/README.md:128]
3. The reference and user guide document Mono as reading the same as System because glyphs and labels carry every meaning, so any new theme preset must keep that rule and add no colour-only meaning. [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:299] [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:924]
4. The help panel lists labels only, titled `Keys · <tab> tab`, so a help row with a plain description is an addition that changes no key. [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:211] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1543]
5. Free keys for the candidate rows: `d` and `Esc` are unbound in `main` and `inbox`, `Home`, `End`, `n`, `N` and `Ctrl+F` are unbound on the Chat tab outside typing, and `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+G`, `Ctrl+R`, `Shift+Enter` and `Alt+Enter` are unbound while typing. `Enter` while a send is out is bound to nothing, so a queue row gives it a meaning without taking one away. [SOURCE: .skilled/crates/bots-tui/README.md:122] [SOURCE: .skilled/crates/bots-tui/README.md:137]
6. Guard check, queueing: a queued chat line is the operator's own next message to the same bot and conversation, sent by the screen after the operator's own send returns; it never lets one bot queue or start another, so it passes the topic's guard. [INFERENCE: based on the chat send path in README.md:194 and the topic's guard]
7. Guard check, rejected on rule grounds: a user status-line command, a keybinding file, theme files in a config directory and a persistent history file each need the crate to read a file of its own, against its "opens no state file" rule; fuzzy menu matching reopens UI-17; a session grant row is UI-30, owned by 013; shell mode, permission-mode cycling and steering a running turn have no contract in the bots runtime or would weaken the trust gates. [SOURCE: .skilled/crates/bots-tui/README.md:21] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md:152]
8. A diff view has no data to show: no status, activity, inbox or routines payload carries a file change, so Codex's and crush's diff rendering is rejected until a payload carries one. [SOURCE: .skilled/crates/bots-tui/src/model.rs:5] [SOURCE: https://raw.githubusercontent.com/openai/codex/main/codex-rs/tui/src/diff_render.rs]
9. Run steps stay the one High-value, Large-cost row: UI-31 needs the activity payload to carry steps, which is a contract change beyond the crate, so it ranks below the medium rows that change the crate alone. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:780] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md:166]
10. Liftable code is limited to Codex CLI (Apache-2.0) for the notification, markdown and external-editor rows; every other row mirrors the interaction only, so its plan seed reads Licence none. A lifted file keeps its Apache-2.0 notice and the crate README's licence section names it. [SOURCE: https://github.com/openai/codex] [SOURCE: .skilled/crates/bots-tui/README.md:275]

## Questions Answered

- The ranked order of 22 opportunities, with the 15 that lead and the patterns rejected and why.

## Questions Remaining

- Exact crate versions compatible with ratatui 0.30 for `pulldown-cmark` integration and `ratatui-textarea`, to be checked at plan time.

## Ruled Out

- Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8.

## Dead Ends

- None.

## Edge Cases

- Ambiguous input: "value to the operator against effort" read as Value first within each Cost band, High-S before High-M before Medium-S, with High-L after Medium-M.
- Contradictory evidence: none.
- Missing dependencies: none; startup was read from the code, not measured, because building the crate would write outside the lineage.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md
- .skilled/skills/system-skilled-bots/USER-GUIDE.md section 6
- .skilled/crates/bots-tui/src/view/panes.rs, src/app.rs, src/state.rs, src/model.rs, README.md
- specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research/research.md
- iterations 001 to 004 of this lineage

## Assessment

- New information ratio: 0.45
- Questions addressed: ranking and guard checks
- Questions answered: ranking and guard checks

## Reflection

- What worked and why: re-reading the geometry turned a vague "zoom" idea into a hard fact, no detail below 120 columns, which moved it to the top.
- What did not work and why: startup could not be measured without a build, so it is ranked as a check to add rather than a gap.
- What I would do differently: read the reference doc in iteration 1, since it states the Mono rule every theme row must keep.

## Recommended Next Focus

Synthesis: write research.md with the TUI Survey, the ranked Recommendations, the Top 15 and the Rejected table.
