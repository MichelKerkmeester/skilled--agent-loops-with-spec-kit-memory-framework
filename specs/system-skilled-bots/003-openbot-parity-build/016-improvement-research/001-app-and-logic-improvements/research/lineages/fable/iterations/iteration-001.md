# Iteration 1: bots-tui navigation, discoverability, live status and inline approval against comparable terminal tools

## Focus

Frontier node F-1-001 (depth 1). Compare the `bots-ui` terminal screen's key table, palette, list handling, refresh model and answer overlay with k9s, lazygit, Textual and agent consoles, and name the patterns that would improve the screen most. Selected interpretation: read the shipped key table and README of `.skilled/crates/bots-tui` as the product truth, and use the web only for the comparison side. The frozen decision "no desktop app" stays untouched: every pattern below lives in the existing terminal binary.

## Actions Taken

1. Read `.skilled/crates/bots-tui/src/README.md` and the crate `README.md` (keys, chat tab, exit codes).
2. Read the key table, the palette builder and the action enum in `src/keys.rs`.
3. Read the answer argv and scope in `src/cli.rs` and `src/state.rs`, and the scope and ladder definitions in the runtime's `needs-you.ts` and `approval-ladder.ts`.
4. Web search on k9s command and filter modes, lazygit keybindings menu and filter, the Textual command palette and Codex approval policy.
5. Read `013-manual-testing-scenarios/scratch/failures.md` for operator friction (used again in later iterations).

## Findings

1. The command palette is a key cheat sheet, not a command surface. Its entries are the key rows of the shell, list and overlay tables, one per distinct label, so it lists "Alt+1..4 tabs", "[ ] cycle", "Ctrl+C exit" and the list keys, and nothing that names a bot operation [SOURCE: .skilled/crates/bots-tui/src/keys.rs:791] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:808]. The filter is a lowercase substring match in table order and the palette shows four lines [SOURCE: .skilled/crates/bots-tui/src/keys.rs:818] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:556]. Textual's built-in palette fuzzy-matches and takes commands from provider classes with a `discover` method that lists commands before any typing (https://textual.textualize.io/guide/command_palette/), and k9s opens a `:` command field that accepts resource names and aliases (https://k9scli.io/topics/commands/). A palette that carried operator verbs such as "run <bot> now", "pause routine", "open inbox item" and "go to bot" would be the single largest discoverability gain.
2. No list on any tab can be filtered or searched. The list rows are select, page and `Enter open` only [SOURCE: .skilled/crates/bots-tui/README.md:137] [SOURCE: .skilled/crates/bots-tui/README.md:139]. k9s filters any resource view with `/`, with regex, inverse and fuzzy forms (https://k9scli.io/topics/commands/), and lazygit filters the current view with `/` (https://sources.debian.org/src/lazygit/0.57.0%2Bds1-1/docs/keybindings/Keybindings_en.md). With many bots the Activity and Routines tabs have no way to narrow to one bot or one state.
3. `Enter` opens a row only on the inbox tab: the row is bound `when: &[When::InboxTab]` [SOURCE: .skilled/crates/bots-tui/src/keys.rs:288]. Activity and Routines rows show an inline detail block (`activity_detail`, `routines_detail`) but have no action [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:605] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:912]. There is no jump from a `needs_you` activity row to its inbox item, from a routine to its last run, or from a run to its log or run folder. k9s and lazygit both make `Enter` drill into the selected row on every view (https://k9scli.io/topics/commands/).
4. The screen has exactly one write. The binary "draws the bots CLI's JSON reads and answers a needs-you item" [SOURCE: .skilled/crates/bots-tui/README.md:17], and the worker module is described as running "every read and the one write" [SOURCE: .skilled/crates/bots-tui/src/README.md:83]. The Routines tab is read-only, so an operator who sees a misbehaving routine must leave the screen to pause, resume or run it from the CLI. Operator-initiated verbs from the screen keep the no-bot-to-bot rule intact, because the actor is still the person at the keyboard.
5. The answer overlay offers `y approve once`, `n deny`, numbered picks and a typed line [SOURCE: .skilled/crates/bots-tui/src/keys.rs:330] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:317], because the runtime knows only the scopes `once` and `deny` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30] and the TUI mirrors them [SOURCE: .skilled/crates/bots-tui/src/state.rs:487]. The approval ladder implements only the first rung and the bot fallback, and every decision asks [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:7] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:69]. Agent consoles expose approval as a policy the operator sets per session, not only per prompt (https://developers.openai.com/codex/agent-approvals-security.md). A bounded standing grant (one action kind, one bot, an expiry) is the pattern that removes repeat-prompt fatigue without removing the operator.
6. Help and the palette share one key: `Ctrl+P` or `?` both open the palette [SOURCE: .skilled/crates/bots-tui/README.md:120]. k9s gives `?` a dedicated help screen with resource-specific keys in their own column and general keys beside them (https://k9scli.io/topics/commands/), and lazygit's `?` opens a filterable keybindings menu for the current panel (https://sources.debian.org/src/lazygit/0.57.0%2Bds1-1/docs/keybindings/Keybindings_en.md). List motion is `Up` and `Down` only [SOURCE: .skilled/crates/bots-tui/README.md:137], where lazygit also binds `j` and `k` (https://manpages.debian.org/unstable/lazygit/lazygit.1.en.html). Both are cheap: outside typing contexts the printable keys are free.
7. Live status is polled by child process. The event source ticks once a second [SOURCE: .skilled/crates/bots-tui/src/event.rs:27], each read is a `bots <verb> --json` child with a 10 second deadline [SOURCE: .skilled/crates/bots-tui/src/cli.rs:77], and the chat transcript is re-read every 5 seconds while the tab is open [SOURCE: .skilled/crates/bots-tui/README.md:177]. The header shows the read's age and a stale title on a failed read [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:366]. No manual refresh key exists in the key table, so an operator who just answered an item in another terminal waits for the next cycle. [INFERENCE: based on the key table in README.md:114-157 holding no refresh row and the tick-driven refresh in state.rs:668] A `r` refresh key and a visible "refreshing" mark are the low-cost form; a streaming read is the higher-cost form.

## Questions Answered

- How do comparable terminal UI tools and agent consoles handle navigation, discoverability, live status and inline approval, and which of those patterns would most improve the bots-tui terminal screen after the parity build? Answered: command-carrying palette, per-list filter, universal `Enter` drill-in, operator verbs on the Routines tab, bounded standing grants, a dedicated help view and a refresh key, in that order of value.

## Questions Remaining

- F-1-003 (routines and schedulers) and F-1-005 (conversations and channels) are untouched.
- Whether a bounded standing grant fits the unimplemented ladder rungs or needs a new store is open; it belongs to the approvals reading of a later iteration.

## Ruled Out

- A separate graphical or desktop surface for discoverability: outside the frozen decisions, not considered.
- Mouse support as a discoverability answer: none of the compared tools lean on it for their core flows, and the crate turns on no mouse mode in `terminal.rs`; not pursued.

## Dead Ends

- The Codex approval-prompt option list ("don't ask again") could not be confirmed from a primary page in one search; the claim was narrowed to "approval is a policy" which the official page supports.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: Textual sources disagree on the palette key (ctrl+backslash in the 0.37 post, ctrl+p in the current guide); irrelevant to the finding, which rests on the provider and discover model.
- Missing dependencies: the workflow's pre-init `spec.md` mutation and `spec_check_result` step target a file outside this lineage's write surface; skipped and recorded here per the dispatcher's write limits.
- Partial success: none.

## Sources Consulted

- .skilled/crates/bots-tui/README.md:17, :114-157, :167
- .skilled/crates/bots-tui/src/README.md:83
- .skilled/crates/bots-tui/src/keys.rs:288-294, :317, :330, :556, :791-824
- .skilled/crates/bots-tui/src/state.rs:487-492, :668
- .skilled/crates/bots-tui/src/cli.rs:77, :93-104
- .skilled/crates/bots-tui/src/event.rs:27
- .skilled/crates/bots-tui/src/view/panes.rs:366, :605, :912
- .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30
- .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:7, :32, :69
- specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md
- https://k9scli.io/topics/commands/
- https://sources.debian.org/src/lazygit/0.57.0%2Bds1-1/docs/keybindings/Keybindings_en.md
- https://manpages.debian.org/unstable/lazygit/lazygit.1.en.html
- https://textual.textualize.io/guide/command_palette/
- https://developers.openai.com/codex/agent-approvals-security.md

## Assessment

- New information ratio: 0.93
- Questions addressed: F-1-001
- Questions answered: F-1-001

## Reflection

- What worked and why: reading the key table first. `keys.rs` is the only module that defines a key row, so one file gave the complete action surface and made every gap a checkable absence.
- What did not work and why: the Codex approval search returned third-party pages that disagree on mode names, so the specific prompt options stayed unconfirmed.
- What I would do differently: fetch one primary page per comparison tool instead of a broad search.

## Recommended Next Focus

Frontier node F-1-003: routines. Read `routine.ts`, `routine-state.ts`, `cron-translator.ts` and OpenBot's `docs/routines.md`, then compare run history, retries, catch-up and pause with systemd timers, launchd and agent schedulers.
