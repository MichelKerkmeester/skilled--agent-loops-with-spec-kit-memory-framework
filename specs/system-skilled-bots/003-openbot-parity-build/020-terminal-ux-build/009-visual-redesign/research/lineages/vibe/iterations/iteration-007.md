# Iteration 7: The online terminal-app survey

## Focus

The online terminal-app survey: coding-agent terminal apps, agent supervisors and session managers, chat and inbox terminal apps, and dashboard terminal apps that are praised for their look, each named by source and licence with what it does better than the crate.

Iteration 6 read the nine context repos and found one ratatui app (`openhuman-tui`, GPL-3.0) and one approval contract (`rakazo`). This iteration goes outside the repository for the apps the brief names as the second half of part two, and it reads the crate's own frame geometry so each pattern can be stated as a delta rather than as praise.

## Actions Taken

1. Searched for terminal apps praised for their look and for agent-facing terminal apps.
2. Read the `awesome-ratatui` and `awesome-tuis` indexes for the agent-TUI entries.
3. Opened `tapin`'s README and confirmed its licence.
4. Opened `thurbox`'s README and confirmed its licence.
5. Opened `agent-inbox`'s repository and confirmed its licence.
6. Searched the licences of `tenere`, `opencode`, `crush`, `lazygit`, `k9s` and `btop`.
7. Read the crate's `bands()` frame split, `tabs.rs` and `header.rs` to state each pattern as a delta.

## Findings

1. `tapin` (MIT) is the closest published analogue to the crate: an inbox for AI coding agents that shows every session in one terminal inbox and puts the ones waiting on you at the top. [SOURCE: https://github.com/Thevi99/tapin]

2. `tapin` sorts by what needs the operator: permission requests first, then finished turns, then busy agents, then idle ones, and the cursor goes to the oldest request. [SOURCE: https://github.com/Thevi99/tapin]

3. `tapin` approves with `y` or `n` and shows the full command under the row, and input too long to show is deny-only, so nothing the operator has not seen in full can be approved. [SOURCE: https://github.com/Thevi99/tapin]

4. `tapin` answers a question with a number key `1` to `9`, with the options listed under the row. [SOURCE: https://github.com/Thevi99/tapin]

5. `tapin`'s row carries the agent's own mark — `✻` Claude, `>_` Codex, `✦` Gemini — so identity is a glyph rather than a word. [SOURCE: https://github.com/Thevi99/tapin]

6. `tapin` shows context fullness as `ctx 64%`, turning yellow at 80% and red at 95%, and falls back to the size `ctx 132k` when the window is not known for sure. [SOURCE: https://github.com/Thevi99/tapin]

7. `tapin` prints a one-line status `NEEDS 1 · DONE 2` for a tmux status bar or a shell prompt. [SOURCE: https://github.com/Thevi99/tapin]

8. `tapin` ties an answer to one request, so a stale or duplicate `y` cannot approve a newer request. [SOURCE: https://github.com/Thevi99/tapin]

9. `tapin`'s hooks fail open: a timeout never denies anything and the hook never exits with a code an agent reads as block. [SOURCE: https://github.com/Thevi99/tapin]

10. `thurbox` (MIT) runs coding agents side by side in one terminal, each a session that keeps working when the interface quits, with a worktree per session so agents never fight over a checkout. [SOURCE: https://github.com/Thurbeen/thurbox]

11. `thurbox`'s session list spans every machine, so a Fleet on the laptop and one over ssh or WSL appear in the same list. [SOURCE: https://github.com/Thurbeen/thurbox]

12. `thurbox` makes every pane, the session list included, a Lua file the operator can edit, so the interface is owned rather than fixed. [SOURCE: https://github.com/Thurbeen/thurbox]

13. `agent-inbox` (MIT) is one place for agents to ask and for the operator to send questions back, local-only with zero dependencies, capturing review, approve, test and awareness requests with clear next steps. [SOURCE: https://github.com/joooooooooooe/agent-inbox]

14. `tenere` (GPL-3.0) is a TUI for LLMs in Rust: a chat surface with a model picker, not an agent supervisor. [SOURCE: https://github.com/pythops/tenere]

15. `opencode` (MIT) is a terminal coding agent whose full-screen TUI is the reference for a single-agent session, with a session list, a transcript and a composer. [SOURCE: https://opencode.ai/]

16. `crush` (FSL-1.1-MIT, source-available and not OSI-approved) is Charm's agentic coding TUI built on bubbletea and glamour, so its markdown rendering is the pattern to study while its licence forbids lifting any of it. [SOURCE: https://github.com/charmbracelet/crush]

17. `lazygit` (MIT) is the reference for a multi-pane TUI: a focused pane with its own border, a bottom key-hint bar that changes with the focused pane, and a commit graph in the main pane. [SOURCE: https://github.com/jesseduffield/lazygit]

18. `k9s` (Apache-2.0) is the reference for a resource dashboard: a header naming the context, a dense table, and a command mode entered with `:`. [SOURCE: https://github.com/derailed/k9s]

19. `btop` (Apache-2.0) is the reference for density: boxes of braille graphs with a legend, so a large terminal is full of measured data rather than empty. [SOURCE: https://github.com/aristocratos/btop]

20. The crate's frame is seven bands: a one-row header, a one-row tab bar, a one-row rule, a body of `h - 7`, a one-row banner, a one-row status and a two-row footer, so at 24 rows the body is 17 and at 40 rows it is 33. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:84]

21. The crate's tab bar already brackets the active tab — `[1 Activity]` against ` 2 Inbox ` — so the active tab reads with colour and reverse video both off, which is the same guarantee `openhuman-tui` gets from its accent border. [SOURCE: .skilled/crates/bots-tui/src/view/tabs.rs:23]

22. The crate's header carries the bot count, the index age, the stale-read warning and the listener warning, so it is a status line rather than a title, and it has no room left for a product name or a right-aligned control. [SOURCE: .skilled/crates/bots-tui/src/view/header.rs:5]

23. Terminal translation: `tapin`'s priority order is the direct answer to the operator's empty-space complaint, because the crate's activity list is ordered by bot id, so on a large terminal with little data the top of the list is whatever sorts first rather than what needs the operator. [INFERENCE: based on tapin's sort and the crate's activity row]

24. Terminal translation: `tapin`'s deny-only rule for unshowable input is a safety rule the crate's overlay lacks, because the overlay wraps the question but never refuses an approval it cannot show in full. [INFERENCE: based on tapin's rule and overlay.rs:213]

25. Terminal translation: `lazygit`'s per-pane key-hint bar is the pattern the crate's footer already follows, because the footer follows the context stack and each tab and the palette draw their own keys, so the gap is the hint's wording rather than its mechanism. [INFERENCE: based on lazygit's hint bar and footer.rs:229]

26. Terminal translation: `btop`'s density is the one pattern the crate cannot copy, because the crate has no measured series to plot and a braille graph would need a new dependency and would not survive `--ascii`. [INFERENCE: based on btop's graphs and the no-dependency limit]

27. Terminal translation: `thurbox`'s Lua panes and `tapin`'s tmux jump are both rejected rather than recommended, because the first needs a scripting dependency and the second needs a new key, and D2 forbids the key while the brief forbids the dependency. [INFERENCE: based on thurbox's Lua panes, tapin's Enter jump and D2]

## Ruled Out

- Recommending `crush`'s markdown renderer as a dependency: it is FSL-1.1-MIT and not OSI-approved, so neither its code nor its `glamour` dependency may enter the crate.
- Recommending `thurbox`'s Lua-defined panes: a scripting layer is a new dependency and a new configuration surface, both outside the brief.
- Recommending `tapin`'s `Enter` jump to a tmux pane: it is a new key and a new integration, and D2 forbids the key.
- Recommending `btop`'s braille graphs: no measured series exists in the crate and braille does not survive `--ascii`.

## Dead Ends

- `tenere`: a chat surface with no agent supervision, so it adds nothing the crate's chat tab does not already have.
- `agent-inbox`: a file-protocol inbox with a web view, so its contribution is the "clear next steps" wording rather than a terminal pattern.
- `k9s`'s `:` command mode: the crate already has `/` for the palette and `?` for help, and a second command entry would be a key change.

## Edge Cases

- Ambiguous input: "terminal apps online" could mean only apps with a public repository or any app with a published look. Selected interpretation: apps with a public repository and a verifiable licence, because the brief requires each to be named by source and licence. Deferred alternative: commercial terminal apps with no repository, which cannot be cited and so cannot be recommended.
- Contradictory evidence: `crush` is described in its own README as "glamourous" and by its issue tracker as not OSI-approved; both are true and the licence governs, so it is recorded as FSL-1.1-MIT and pattern-only.
- Missing dependencies: none. Every app named was reachable and its licence confirmed from its own repository or its own site.
- Partial success: none. Nine apps were confirmed with a licence; the four rejected patterns are recorded above rather than dropped.

## Sources Consulted

- https://github.com/Thevi99/tapin
- https://github.com/Thurbeen/thurbox
- https://github.com/joooooooooooe/agent-inbox
- https://github.com/pythops/tenere
- https://opencode.ai/
- https://github.com/charmbracelet/crush
- https://github.com/jesseduffield/lazygit
- https://github.com/derailed/k9s
- https://github.com/aristocratos/btop
- https://github.com/rothgar/awesome-tuis
- https://github.com/ratatui/awesome-ratatui
- .skilled/crates/bots-tui/src/view/mod.rs:84
- .skilled/crates/bots-tui/src/view/tabs.rs:23
- .skilled/crates/bots-tui/src/view/header.rs:5
- .skilled/crates/bots-tui/src/view/footer.rs:229

## Assessment

- New information ratio: 0.91
- Questions addressed: which online terminal apps do something better than the crate, and under which licence
- Questions answered: the same

## Reflection

- What worked and why: searching the two curated TUI indexes first turned an open-ended web survey into a named list, which is why nine apps could be licence-checked inside the budget instead of reading one app's README at length. Reading the crate's `bands()` before judging any app is what let finding 23 state the empty-space complaint as an ordering defect rather than as a taste question.
- What did not work and why: opening `agent-inbox`'s repository cost a call and returned a web inbox rather than a terminal pattern, because the name promised a TUI and the repository is a file protocol with a browser view.
- What I would do differently: check the licence in the same call as the README, since the licence decided the disposition of three of the nine apps and each check cost a separate search.

## Recommended Next Focus

The recommendation set: turn the Orca traits from iterations 1 to 5 and the survey patterns from iterations 6 and 7 into ranked `OX` rows with an area, a value, a cost, a VR row, a key-map verdict, a licence verdict, the files each touches and its first acceptance check, then pick the top twelve and record the rejected patterns with their reasons.
