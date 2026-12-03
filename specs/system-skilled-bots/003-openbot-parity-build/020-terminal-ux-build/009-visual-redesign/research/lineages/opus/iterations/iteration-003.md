# Iteration 3: What fills a large screen when there are few rows

## Focus
Frontier node F-2-005 (depth 2, scope online terminal apps: dashboards, mail and chat clients): What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it?

Which content good apps place below or beside a short list, and which of our own reads already hold such content on each tab.

## Actions Taken
- Fetched lazygit config, gh-dash defaults, taskwarrior-tui and atuin layout code and agent-of-empires last_prompt
- Read state.rs polling and surfaces, panes.rs row and detail builders and the pane geometry

## Findings
1. Status and Inbox are read on every poll whatever the tab, Activity and Routines only while their tab is active and Chat only for the chosen bot, so content from status rows and open inbox items can fill the space on every tab with no new read. [SOURCE: .skilled/crates/bots-tui/src/state.rs:970] [SOURCE: .skilled/crates/bots-tui/src/state.rs:991]
2. The inbox detail never shows the question text in full: the question is only in the list row, clipped at the list width, while the detail shows id, botId, kind, state, at, expiresAt and options. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:990] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:966]
3. Activity already holds every row of a bot across all groups in memory, so a history of the selected bot needs no read, only a filter over groups by bot id. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:527] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:740]
4. Routine rows carry next_fire_at and last_run with outcome, so a next-up list sorted by time and a last-outcomes list need no new verb, but only on the Routines tab or after it was visited. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1104] [SOURCE: .skilled/crates/bots-tui/src/state.rs:979]
5. gh-dash opens its preview by default at 45 percent width, and below the list at 40 percent height when the terminal is narrow, so a wide and a narrow screen both show the selected thing. [SOURCE: https://github.com/dlvhdr/gh-dash/blob/main/docs/src/content/docs/configuration/defaults.mdx] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:284]
6. lazygit keeps a command log panel with a random tip under the main view by default, 8 lines high, and can make the focused side window taller; empty space is assigned to a running record of what happened. [SOURCE: https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L277-L329] [SOURCE: .skilled/crates/bots-tui/src/view/footer.rs:112]
7. taskwarrior-tui (MIT) splits the report and the task details 50 to 50 by height, giving the detail half the screen rather than a fixed column. [SOURCE: https://github.com/kdheepak/taskwarrior-tui/blob/main/src/app.rs#L697-L711] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:36]
8. atuin (MIT, ratatui) computes a preview height from the selected command's length up to a maximum and picks compact layouts by size, so the preview is as tall as its text and no taller. [SOURCE: https://github.com/atuinsh/atuin/blob/main/crates/atuin/src/command/client/search/interactive.rs#L873-L935] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:980]
9. agent-deck's empty preview adds a block of live system stats under the empty-state card, and its no-selection state names what to do instead of only saying nothing is selected. [SOURCE: https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L779-L799] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:112]
10. agent-of-empires paints the last prompt sent to the selected session as one line above the status bar, so the list tells what each agent was asked; our Activity row shows only a name, a state word and a time. [SOURCE: https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/last_prompt.rs#L1-L15] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:762]
11. The four rows Textual and gh-dash style empty states spend on a centred title, one reason and one next step beat a top-left three-line note, because at 140 columns the eye starts at the centre; ours starts at column 2. [SOURCE: https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:570]

## Questions Answered
- What do terminal dashboards and inboxes put in the space below a short list, such as summary strips, upcoming timers, recent history and a preview of the selected item, and at which heights and widths do they drop it?

## Questions Remaining
- Orca traits
- Context repo surfaces
- Fit with VR rows

## Ruled Out
- A new poll to fill the space: every filler named here uses an already-held read, so a second read adds load for no requirement
- A random tip line: content unrelated to state, and the approved footer already names ? help

## Dead Ends
- None.

## Edge Cases
- None.

## Sources Consulted
- .skilled/crates/bots-tui/src/state.rs:970
- .skilled/crates/bots-tui/src/state.rs:979
- .skilled/crates/bots-tui/src/state.rs:991
- .skilled/crates/bots-tui/src/view/footer.rs:112
- .skilled/crates/bots-tui/src/view/panes.rs:1104
- .skilled/crates/bots-tui/src/view/panes.rs:112
- .skilled/crates/bots-tui/src/view/panes.rs:284
- .skilled/crates/bots-tui/src/view/panes.rs:36
- .skilled/crates/bots-tui/src/view/panes.rs:527
- .skilled/crates/bots-tui/src/view/panes.rs:570
- .skilled/crates/bots-tui/src/view/panes.rs:740
- .skilled/crates/bots-tui/src/view/panes.rs:762
- .skilled/crates/bots-tui/src/view/panes.rs:966
- .skilled/crates/bots-tui/src/view/panes.rs:980
- .skilled/crates/bots-tui/src/view/panes.rs:990
- https://github.com/asheshgoplani/agent-deck/blob/main/internal/ui/home_view_preview.go#L779-L799
- https://github.com/atuinsh/atuin/blob/main/crates/atuin/src/command/client/search/interactive.rs#L873-L935
- https://github.com/dlvhdr/gh-dash/blob/main/docs/src/content/docs/configuration/defaults.mdx
- https://github.com/dlvhdr/gh-dash/blob/main/internal/tui/components/sidebar/sidebar.go#L79-L89
- https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md#L277-L329
- https://github.com/kdheepak/taskwarrior-tui/blob/main/src/app.rs#L697-L711
- https://github.com/njbrake/agent-of-empires/blob/main/src/tui/home/last_prompt.rs#L1-L15

## Assessment
- New information ratio: 0.55
- 8 of 11 findings are new; three confirm iteration 1 patterns with a second source.

## Reflection
- Worked: reading the poll rule first showed what is free to draw.
- Failed: dashboards have little to say about 10 rows.
- Next: Orca.

## Recommended Next Focus
Orca desktop and mobile traits and their translation.

