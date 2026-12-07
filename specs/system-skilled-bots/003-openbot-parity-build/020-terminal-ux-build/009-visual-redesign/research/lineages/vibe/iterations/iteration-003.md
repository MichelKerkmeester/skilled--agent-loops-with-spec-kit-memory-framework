# Iteration 3: The Orca desktop visual system and the mobile tab model (frontier node F-1-002, closed)

## Focus

Frontier node F-1-002 (depth 1, scope `specs/system-skilled-bots/context/orca-main/mobile`): how the Orca mobile app shows agents, sessions, replies, approvals, unread marks and notifications in a narrow space, and which of those patterns fit a 24 to 100 column terminal.

Iteration 1 read the mobile theme and the three surfaces but deferred two things it named: the tab model that the sidebar row and the tab bar both project, and the desktop token layer the mobile theme states it derives from. This iteration reads both, which is what closes the node: the mobile theme's own comment says it keeps mobile on desktop's `main.css` tokens per scheme, so the desktop token blocks are the parent read of the mobile node rather than a separate topic.

## Actions Taken

1. Read `docs/STYLEGUIDE.md` colour, typography and list-row sections for the role rules.
2. Read the `:root` and `.dark` token blocks and the radius scale of `src/renderer/src/assets/main.css`.
3. Read `docs/reference/plugin-theme-tokens.md` for the closed token vocabulary and the tab-bar family.
4. Read `docs/styleguide/components.md` for buttons, icons and shortcut chips.
5. Read `src/renderer/src/components/agent/status/AgentStateDot.tsx` for the state glyph and its label.
6. Read `src/renderer/src/components/sidebar/workspace-card/activity/worktree-card-compact-agents.tsx` for the grouped agent summary.
7. Read `src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx` and `src/renderer/src/components/bots/SidebarBotsEmptyState.tsx` for the two empty states.
8. Read `mobile/src/session/tabs/mobile-session-tab-rows.ts` for the tab model iteration 1 deferred.

## Findings

1. Desktop tokens pair a surface with a foreground that meets contrast on it, and the roles are fixed: `background` the app canvas, `card` panels lifted off it, `popover` floating menus, `input` form-field background only, `primary` the single affirmative action, `secondary` its lower-emphasis sibling, `muted` de-emphasized text and never body copy, `accent` hover and active backgrounds for ghost buttons and list rows, `destructive` delete and error states and never Cancel, `border` all hairlines, `ring` focus-visible outlines and selection halos and never persistent decoration. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:31]

2. The light token block is `background #fff`, `foreground #0a0a0a`, `card #fff`, `primary #171717`, `muted #f5f5f5`, `muted-foreground #696969`, `accent #f5f5f5`, `border #e5e5e5`, `ring #a1a1a1`, `sidebar #fafafa`, `sidebar-accent #f5f5f5`, `sidebar-border #e5e5e5`, with `--radius: 0.625rem`. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288]

3. The dark token block is `background #0a0a0a`, `foreground #f0f0f0`, `card #171717`, `primary #e5e5e5`, `muted #262626`, `muted-foreground #acacac`, `accent #404040`, `border rgb(255 255 255 / 0.07)`, `ring #737373`, `sidebar #171717`, `sidebar-accent #262626`, `sidebar-border rgb(255 255 255 / 0.07)`. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459]

4. The radius scale is one base multiplied out: `--radius-sm` 0.6, `-md` 0.8, `-lg` 1.0, `-xl` 1.4, `-2xl` 1.8, `-3xl` 2.2, `-4xl` 2.6 times `--radius`, so every corner in the app is a multiple of one number. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:224]

5. Typography is Geist for sans and `var(--font-mono)` for paths, code, terminal-adjacent UI and anything literal, on four common steps: 14px body and default buttons, 13px sidebar items and dense rows, 12px sub-text and paths, 11px uppercase meta and captions, with `text-2xs` 11px and `text-3xs` 10px as named steps rather than arbitrary sizes. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:47]

6. A list row has three states and no invented fourth: idle transparent, hover `bg-accent` (`bg-sidebar-accent` in the sidebar), and keyboard-selected a `color-mix` of foreground into background plus an inset ring, because light `--accent` is nearly identical to `--background` so a flat accent cursor vanishes; the persistent current row is `bg-accent` plus `data-current="true"`. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:63]

7. The jump palette's selection surface is a named token, `--jump-palette-selection-surface`, `color-mix(in srgb, var(--foreground) 13%, var(--background))` in light and `var(--accent)` in dark, exposed so nested cutouts such as status pips can match it. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268]

8. The agent state dot is a glyph plus a word, never a colour alone: eleven states each with an accessible label, and a progress ring replaces the spinner or glyph when the program reports 0 to 100, with the percentage appended to the label. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:24]

9. The sidebar's compact agent summary groups agents by state with a count per state and expands in place behind a chevron, so a workspace card carries its agents without a separate screen. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/workspace-card/activity/worktree-card-compact-agents.tsx:206]

10. The worktree list empty state is centred, 11px, muted, and offers one secondary `xs` button to clear filters when filters are the reason, so it names the cause in words instead of showing a blank pane. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:31]

11. The bots empty state is a raised card with three overlapping mascot faces, a 13px semibold title, a primary `xs` New bot button and a ghost Skip, ringed at `foreground/[0.08]` inset, so the first-run state teaches the next action rather than saying no data. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:20]

12. The tab bar has its own token family: `--tab-bar` the strip behind tabs, `--tab-active`, `--tab-active-foreground`, `--tab-active-indicator` the line marking the active tab, `--tab-inactive`, `--tab-inactive-foreground` and `--split-divider`, so the active tab is marked by a line and a surface step rather than by colour alone. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:52]

13. The theme token contract is a closed vocabulary of named keys each with a documented fallback chain, and any other key is refused, so a theme cannot introduce a role the app does not already draw. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:7]

14. Buttons have six variants in priority order, default, secondary, outline, ghost, link and destructive, with the rule that destructive is never Cancel, and sizes matched to the surrounding row height rather than to taste. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:22]

15. Icons are one library at `size-4` by default, `size-3` or `size-3.5` for metadata and dense rows, `size-7` and above for empty-state heroes only, inheriting colour from the surrounding text rather than carrying a token of their own. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:72]

16. Keyboard shortcut chips are one component and never a hand-rolled `kbd`, and they never appear on Cancel, Dismiss or link-variant actions. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:88]

17. The mobile tab model is the single projection the tab bar, the sidebar row and the all-tabs sheet all read: a summary carries title, agentId, dotState, group (needs-you, working, other) and unread, and a row adds stateWord, content and timeAt. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/mobile-session-tab-rows.ts:31]

18. A split tab is one entry whose panes the phone lists one by one, and the split's own dotState, group and unread are the most urgent pane's, so urgency propagates upward rather than being averaged. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/mobile-session-tab-rows.ts:52]

19. Terminal translation: Orca's `--tab-active-indicator` line maps exactly onto the redesign's `━` underline under the active tab, and `--tab-inactive-foreground` maps onto the muted inactive label, so the redesign's top bar is already the terminal form of Orca's tab bar. [INFERENCE: based on plugin-theme-tokens.md:52 and visual-spec.md:133]

20. Terminal translation: Orca's three row states collapse to two on a character grid because there is no hover, so the keyboard-selected row must carry both the cursor and the current-row meaning, which is why the redesign's `❯` mark plus bold name is the right single carrier. [INFERENCE: based on STYLEGUIDE.md:63 and visual-spec.md:174]

21. Terminal translation: `--jump-palette-selection-surface` exists because a flat accent cursor vanishes on a light surface; the character-grid equivalent is a reverse-video cursor that vanishes when reverse video is off, so the cursor must be a glyph rather than a fill. [INFERENCE: based on main.css:2268 and tabs.rs:28]

22. Terminal translation: Orca's empty states always name the reason and offer the next action, clear filters or new bot; the crate's empty states draw a caption and a line of text, so the missing trait is the offered action, not the wording. [INFERENCE: based on EmptyState.tsx:31 and SidebarBotsEmptyState.tsx:20]

23. What does not translate at all: the radius scale, the shadow, the inset ring hairline, the 8px scrollbar lane, the hover state, the progress ring, the mascot artwork and the icon library are unavailable or forbidden on a character grid, so they must be dropped rather than approximated. [INFERENCE: based on main.css:224 and components.md:72]

## Ruled Out

- Reading the desktop dialog and approval components: the mobile ask card already gave the one-card-for-every-question pattern, and the desktop dialog is a Radix modal whose focus trap has no character-grid analogue.
- Reading the desktop notification surface: it is a `sonner` toast, which is a transient overlay with no terminal equivalent beyond the status row the redesign already owns.

## Dead Ends

- Orca's radius scale as a terminal geometry source: eliminated in iteration 1 and confirmed here, the scale is one base multiplied out and a cell has no corner.
- Orca's hover state as a terminal state: eliminated, a character grid has no pointer, so the three row states are two.

## Edge Cases

- Ambiguous input: the node names "notifications", which iteration 1 deferred. Selected interpretation: the unread mark and the needs-you ask line are the rendered surfaces; the desktop toast and the mobile push pipeline are not screens. Deferred alternative recorded here and in iteration 1.
- Contradictory evidence: none. The mobile theme's stated derivation from desktop `main.css` is confirmed by the values read in findings 2 and 3.
- Missing dependencies: none for this iteration.
- Partial success: none. All eight planned reads succeeded.

## Sources Consulted

- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:31
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:47
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:63
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:224
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268
- specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:7
- specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:52
- specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:22
- specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:72
- specs/system-skilled-bots/context/orca-main/docs/styleguide/components.md:88
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/agent/status/AgentStateDot.tsx:24
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/workspace-card/activity/worktree-card-compact-agents.tsx:206
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/sidebar/worktree-list/listing/EmptyState.tsx:31
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/bots/SidebarBotsEmptyState.tsx:20
- specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/mobile-session-tab-rows.ts:31
- specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/mobile-session-tab-rows.ts:52

## Assessment

- New information ratio: 0.91
- Questions addressed: the F-1-002 mobile narrow-space question, completed
- Questions answered: the F-1-002 question

## Reflection

- What worked and why: reading the desktop token blocks as the parent of the mobile theme rather than as a separate topic made the two halves one read, and it is why finding 19 could state that the redesign's top bar is already the terminal form of Orca's tab bar instead of proposing a new one.
- What did not work and why: the desktop dialog and toast reads were opened and closed without value, because both are modal or transient surfaces whose defining behaviour is a focus trap or a timeout, neither of which a character grid has.
- What I would do differently: read `plugin-theme-tokens.md` before `main.css`, because the token contract names the closed vocabulary and would have told me which roles exist before I read their values.

## Recommended Next Focus

The context repos under `specs/system-skilled-bots/context`, OpenBot-main above all, for any terminal interface, chat surface or approval surface, because the Orca half is now read on both platforms and the brief's second part has not been started. The frontier's own remaining nodes are crate-side questions this lineage has already answered in substance, so the dispatch context's explicit requirement for the terminal-app survey takes precedence over them.
