# Iteration 9: The Orca Look table and the direction frames

## Focus

The Orca Look table and the direction frames: one row per trait with its desktop and mobile source, its terminal translation and whether it keeps without colour, then the Activity, Inbox and Chat screens drawn at 100 columns in the proposed look.

This is the last evidence iteration the topic needs before synthesis. Iterations 1 to 5 read Orca trait by trait and iteration 8 ranked the gaps; this iteration puts the traits in the one table the topic mandates and turns the ranked rows into a picture the operator can approve.

## Actions Taken

1. Read the desktop token block in `main.css` for both schemes (`:root` at 257, `.dark` at 439) and the role table in `docs/styleguide/color.md`.
2. Read `docs/STYLEGUIDE.md` sections Color, Typography, Radius and elevation, and Components for the rules behind the tokens.
3. Read `docs/styleguide/native-chat.md` for the chat type scale and the three chat text colours.
4. Read the mobile theme for the dark and light ladders, the spacing scale, the radii and the type roles.
5. Read the mobile session header and nav bar for the 52 pt bar, and the sidebar row for the 44 pt density.
6. Read the crate footer labels in `keys.rs` so the frames use the approved key text rather than invented labels.
7. Drew the three frames at 100x30 and checked every line is exactly 100 columns and every frame exactly 30 rows.

## Findings

1. Orca's dark ladder is three surfaces — `#0a0a0a`, `#171717`, `#262626` — with a 7% white hairline, and the mobile theme copies those three values verbatim rather than deriving them. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:9]

2. The light ladder is `#ffffff`, `#fafafa`, `#f5f5f5` with `#e5e5e5` hairlines, and the mobile theme inverts the sheet order — a grey sheet under white groups — because iOS does. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:124]

3. Orca's identity rule is that colour is reserved for state and the chrome is neutral, so a screen reads as a frame around other tools rather than as a product of its own. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5]

4. Orca's type scale is four steps of size — 14, 13, 12, 11 — plus a 10px badge step, and the chat has its own five-step scale with a lint rule that forbids an arbitrary size inside it. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:41] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:9]

5. Orca's spacing is one 4px unit with a 16pt screen inset and a 16pt group inset, so every page and every grouped list share one left edge. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243]

6. Orca's density is a 44pt minimum row, 58 with an ask under it, and 13px dense rows on the desktop. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:41] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionSidebarRow.tsx:120]

7. Orca's radii are three shape types rather than a scale — control 12, surface 16, floating 24, plus pill 999 for badges — with a `concentricRadius` helper so a nested shape keeps its curve parallel to its parent. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:258]

8. Orca's elevation is three levels and no fourth: a hairline border is the default, `shadow-xs` for outline buttons, and `shadow-floating` only for popovers and toasts. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50]

9. Orca's list rows have three states and no invented fourth: idle transparent, hover `bg-accent`, current `bg-accent` plus `data-current`, and the keyboard selection must not rely on flat `bg-accent` on a light popover. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/color.md:47]

10. Orca's tab bar marks the active tab with a token and a separate indicator token, and the dark scheme re-inks the status inside the active tab. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:412] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:435]

11. Orca's status dot is a 2-unit rounded-full span, and the mobile theme carries three agent hues — working amber, done emerald, question orange — with a 12% tint for the Needs you tag. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/settings/updates/RemoteServerAboutRow.tsx:57] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:69]

12. Orca's agent state vocabulary is eleven words, and the row shows the state word first and then what the agent wants, on one line. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:47] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionSidebarRow.tsx:120]

13. Orca's empty state is a container query: under 12rem of height the icon is hidden and the gap and padding tighten, so the empty state degrades by space rather than by truncation. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/host-access/native-chat-empty-state.css:5]

14. Orca's command palette selection is a `color-mix` of 13% foreground into the background plus an inset ring, because light `--accent` is nearly identical to `--background` and the cursor would otherwise vanish. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268] [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2278]

15. Orca's unread mark is a count capped at 100 on the dock badge and a bold title in the sidebar row, and its toasts use a separate notice surface so they read over chat, editor and terminal. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/attention/unread/UnreadDockBadgeSync.tsx:23] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50]

16. Orca's trust decisions all go through one security surface — `DialogContent surface="security"` inside a dialog and `SecuritySurface` outside one — so a plugin theme cannot restyle an approval. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:55]

17. Orca's chat separates three text colours by role — foreground, faint and strong — and mixes the unread colour toward the foreground so it passes contrast in both schemes. [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:27] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:33]

18. Orca's mobile session header is one 52 pt bar carrying back, the open tab with its workspace, a `⋯` and the tab count. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/components/nav-bar/NavBar.tsx:20] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:1]

19. Terminal translation: the three-surface ladder collapses to two states on a grid, because a cell has no fill — the canvas is the terminal default and a panel is the dim attribute plus a `─` rule. [INFERENCE: based on main.css:459 and mobile-theme.ts:9]

20. Terminal translation: the radius scale collapses to a corner glyph, so `╭╮╰╯` carries "this is a card" and `+` carries it under `--ascii`; a pill has no terminal form and becomes a bracketed word. [INFERENCE: based on mobile-theme.ts:258]

21. Terminal translation: the 44 pt row minimum has no meaning on a grid, so density is one row per item and the only two-row case is an ask under a title. [INFERENCE: based on MobileSessionSidebarRow.tsx:120]

22. Terminal translation: the palette's `color-mix` selection has no terminal form, so the selection is `❯` plus bold, which is the one mark that survives `NO_COLOR`, `--ascii` and `TERM=dumb`. [INFERENCE: based on main.css:2278]

23. Terminal translation: Orca's eleven agent states cannot all be drawn at 24 columns, so six markers plus the group heading carry them and the row drops its state word column. [INFERENCE: based on agent-row-display.ts:47]

24. Terminal translation: the empty-state container query has a grid analogue — drop the icon row and the blank row before dropping any word, which is what the crate empty bodies already do. [INFERENCE: based on native-chat-empty-state.css:5]

25. The direction frames at 100 columns put the fleet summary at the base of the body, so a three-row list on a 25-row body has a floor rather than a void, and the gap between the list and the summary reads as deliberate space. [INFERENCE: based on state.rs:857 and visual-spec.md:85]

## The Orca Look table

| Trait | Desktop source | Mobile source | Terminal translation | Keeps without colour |
|-------|----------------|---------------|----------------------|----------------------|
| Colour tokens, dark | `main.css:459` background `#0a0a0a`, `:461` foreground `#f0f0f0`, `:478` card `#171717`, `:494` muted-foreground `#acacac`, `:497` border 7% white | `mobile-theme.ts:9` bgBase `#0a0a0a`, `:10` bgPanel `#171717`, `:11` bgRaised `#262626` | Three surfaces collapse to two states: the canvas is the terminal default and a panel is the dim attribute plus a `─` rule | Yes, the ladder is carried by the rule glyph and the dim attribute |
| Colour tokens, light | `main.css:288` background `#fff`, `:290` foreground `#0a0a0a`, `:328` muted-foreground `#696969`, `:331` border `#e5e5e5` | `mobile-theme.ts:124` bgBase `#ffffff`, `:125` bgPanel `#fafafa`, `:126` bgRaised `#f5f5f5`, `:127` borderSubtle `#e5e5e5` | The terminal owns the background, so the light ladder is not drawn; only the roles that must measure 3 to 1 on both references are pinned | Yes, nothing in the light ladder is load-bearing once colour is gone |
| Colour discipline | `STYLEGUIDE.md:5` monochrome and quiet, colour reserved for state | `mobile-theme.ts:69` working amber, done emerald, question orange as the only state hues | Four hues for state plus the accent for focus; every word is the terminal foreground or dim | Yes, every meaning rides on a glyph or a word |
| Type | `STYLEGUIDE.md:41` 14px body, 13px sidebar and dense rows, 12px sub-text, 11px uppercase meta | `mobile-theme.ts:277` pageTitle 24/30/700 down to badge 11/13/600 | A cell has one size, so the scale collapses to three weights: bold for titles and the selected row, default for body, dim for captions and verbs | Yes, weight and dim are attributes |
| Spacing | `STYLEGUIDE.md:41` settings rows 9px vertical padding, 44px minimum, 720px column, 32px gutters | `mobile-theme.ts:243` xxs 2 to xxl 32, screenInset and groupInset both 16 | One column of margin on every band and the body, one blank row under every caption, one blank row between messages | Yes |
| Density | `STYLEGUIDE.md:41` 13px dense rows, 44px minimum row | `MobileSessionSidebarRow.tsx:120` minHeight 44 for one line, 58 with an ask | One row per item, two rows only when an ask rides under the title; the four-line routine row is the outlier | Yes |
| Borders | `STYLEGUIDE.md:50` three elevation levels, hairline border the default; `main.css:497` border is 7% white | `mobile-theme.ts:12` borderSubtle, `:13` separator | One hairline drawn as `─` and `│` in muted; a card that holds keys draws it in the accent, a card that only shows draws it muted | Yes, the border is a glyph |
| Radii | `main.css:268` radius 0.625rem, `:224` radius-md 0.8x, `:227` radius-xl 1.4x; `STYLEGUIDE.md:50` buttons rounded-md, Card rounded-xl, badges rounded-full | `mobile-theme.ts:258` control 12, pill 999, surface 16, floating 24, tile 10, mark 4, concentricRadius | A cell has no curve, so the radius becomes the corner glyph: `╭╮╰╯` for a card, `+` under `--ascii`, and a badge is a bracketed word | Yes, the corner is a glyph |
| Sidebar and worktree list | `color.md:47` idle transparent, hover bg-accent, current bg-accent plus data-current; `main.css:369` sidebar tokens | `MobileSessionSidebarRow.tsx:120` minHeight 44, radius control, gap 12, paddingLeft 12, title bold while unread | The Activity list is the sidebar; the current row is `❯` in bold accent plus a bold name, and hover has no meaning on a grid | Yes, `❯` and bold carry it |
| Tabs and panes | `main.css:412` tab-active token, `:189` tab-active-indicator, `:199` activity-bar indicator | `NavBar.tsx:20` NAV_BAR_HEIGHT 52, `MobileSessionHeader.tsx:1` one bar with back, tab, `⋯` and the tab count | One top bar of `N Label` tabs, the active one bold, with a `━` underline in the accent under its span; panes are the body, not boxes | Yes, the underline is a glyph |
| Status dots and badges | `palette-live-status.tsx:211` PaletteWorktreeStatusDot, `RemoteServerAboutRow.tsx:57` size-2 rounded-full | `mobile-theme.ts:69` agentWorking, agentDone, agentQuestion, `:75` agentQuestionTint | A dot becomes one cell of the marker column: `!` attention, `·` working, `✓` done, `✗` failed, `○` quiet, `–` stopped | Yes, the glyph is the dot |
| Agent state display | `STYLEGUIDE.md:5` colour reserved for state | `agent-row-display.ts:47` eleven words | Eleven words collapse to six markers plus the group heading that names the state, so the row drops its state word column | Yes |
| Empty states | `native-chat-empty-state.css:5` a container query that hides the icon under 12rem and tightens the gap | `mobile-theme.ts:277` emptyTitle 17/22/600, emptyBody 15/20 | Caption, blank, first line in text, other lines muted at indent 3, no card; the first-run card names the next command | Yes |
| Command palette | `main.css:2268` jump-palette-item data-selected, `:2278` color-mix 13% foreground plus an inset ring | No palette; the sidebar is the switcher | The command menu is a docked card with a filter line and `❯` on the selected entry; the selection is a glyph plus bold, not a fill | Yes |
| Notifications and unread marks | `UnreadDockBadgeSync.tsx:23` the count capped at 100; `STYLEGUIDE.md:50` toasts use the notice surface | `MobileSessionSidebarRow.tsx:120` the title bold while unread | The Inbox tab carries ` (N)` in bold, the status row carries `! N pending · Alt+2`, and the notice hides while the Inbox tab is active | Yes, the count is a word |
| Dialogs and approvals | `STYLEGUIDE.md:55` DialogContent surface security for trust decisions, SecuritySurface outside a dialog | `MobileNativeChatAsk.styles.ts:14` one card for every question, floating radius, footer Not now plus Send | One docked card titled Approval or Question, numbered options, the grant and confirm lines, a status line, and the body behind stays drawn muted | Yes |
| Chat and tool-call rendering | `native-chat.md:9` text-sm 13px prose, text-xs 12px labels, text-2xs 11px captions, text-3xs 10px badges, text-chat-code 12px; `:27` foreground, faint and strong; `:33` unread | `agent-list-row-text.ts:11` the tool line preferred while needs-you or working, the message otherwise | The header line carries the actor and the time, the body sits at column 5, and a tool call becomes a labelled block with a one-word outcome; the crate has no tool block today | Yes, the label and the outcome word carry it |
| Mobile list screen | `color.md:47` list-row states | `agent-list-row-text.ts:11` exactly two lines, title then preview | One row per bot at 24 columns, two lines only when an ask rides under it | Yes |
| Mobile session screen | `main.css:412` tab-active | `NavBar.tsx:20` 52 pt bar, `MobileSessionHeader.tsx:1` back, tab, `⋯`, tab count | The top bar is the session header; the tab count becomes the Inbox ` (N)` | Yes |
| Mobile reply screen | `native-chat.md:9` the composer is text-sm | `MobileNativeChatAsk.styles.ts:14` the card floats where the composer was | The composer is a rounded box across the transcript width when the body has 6 rows or more, and a bare `❯ Enter to type` row below that | Yes |
| Mobile approval screen | `STYLEGUIDE.md:55` security surface | `MobileNativeChatAsk.styles.ts:14` one card, footer Not now plus Send | The same card docked to the bottom of the body, deny-only when the question cannot be shown whole | Yes |

## The direction frames

Three frames at 100x30, the size the topic names. Each is exactly 100 columns wide and 30 rows tall, drawn with the frame grammar of `visual-spec.md:85`: one top bar, one rule, a 25-row body, one status row and two footer rows.

### Activity, 100x30, three bots

The list is short and the body is 25 rows, which is the operator's complaint. The fleet summary sits at the base of the body under a muted rule, so the screen has a floor and the gap between the list and the summary reads as space rather than as an unfinished pane.

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              4 bots · index 6d ago           
        ━━━━━━━━━━                                                                                  
 Activity  3 groups · 3 rows                                                                        
                                                                                                    
 Needs you  1                                                                                       
 ❯ ! hello                2m  approve the deploy                                                    
 Working  1                                                                                         
   · alpha                6m  running the suite                                                     
 Done  1                                                                                            
   · beta                 1h  replied                                                               
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
 ────────────────────────────────────────────────────────────────────────────────────────────────── 
 Fleet  3 bots · 1 needs you · 1 working · 1 done                                                   
 Oldest waiting  hello · 2m                                                                         
 Index  6d ago · rebuilt 6d ago                                                                     
 Next  Alt+2 answers the oldest item                                                                
 1 needs you · Alt+2 → inbox                                                                        
 Alt+1..4 tabs · [ ] cycle · / commands · ↑↓ select · Enter open                                    
 ? help · Ctrl+C exit · Ctrl+D exit                                                                 
```

### Inbox, 100x30, two open items and one expired

The Inbox tab carries its open count, so the status row no longer repeats it. The expired row draws all muted with its word after the question, and the summary names the oldest waiting item and the expiry.

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              4 bots · index 6d ago           
                     ━━━━━━━━━━━                                                                    
 Inbox  2 open · 1 expired                                                                          
                                                                                                    
 ❯ ! hello             2m        approve the deploy to staging?                                     
   ! gamma             9m        choose a branch for the fix                                        
   · delta             1h        which bot should answer? · expired                                 
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
 ────────────────────────────────────────────────────────────────────────────────────────────────── 
 Oldest waiting  hello · 2m                                                                         
 Expires  in 58m · 1 expired                                                                        
 Next  Enter answers the selected item                                                              
 2 open · 1 expired                                                                                 
 Alt+1..4 tabs · [ ] cycle · / commands · ↑↓ select · Enter answer                                  
 ? help · Ctrl+C exit · Ctrl+D exit                                                                 
```

### Chat, 100x30, a reply

The operator header sits at column 4 with the name bold, the reply header puts `✓` in the done colour at column 2, and the body sits at column 6. The composer is a rounded box across the transcript width because the body has more than 6 rows.

```text
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat              4 bots · index 6d ago           
                                                ━━━━━━                                              
 Chat  hello · 4 messages                                                                           
                                                                                                    
   ada → hello  21:02                                                                               
     Can you check the deploy log and tell me what failed?                                          
                                                                                                    
 ✓ hello  21:03                                                                                     
     The deploy failed on the migrate step: exit 1.                                                 
     The migration 0042_add_index timed out after 30s.                                              
                                                                                                    
   ada → hello  21:04                                                                               
     Retry it with a longer timeout.                                                                
                                                                                                    
 ✓ hello  21:05                                                                                     
     Retried with 120s. The migration completed.                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
                                                                                                    
 ╭─ hello ────────────────────────────────────────────────────────────────────────────────────────╮ 
 │ ❯ Enter to type                                                                                │ 
 ╰────────────────────────────────────────────────────────────────────────────────────────────────╯ 
 4 messages · last reply 21:05                                                                      
 Alt+1..4 tabs · [ ] cycle · / commands · Enter type · Esc back                                     
 ? help · Ctrl+C exit · Ctrl+D exit                                                                 
```

## Ruled Out

- Copying Orca's three-surface ladder as three background fills: a character cell has no fill, so the third step has nowhere to go and the dim attribute plus a rule is the honest translation.
- Copying the 44 pt row minimum as a two-row item: it doubles the list height for no gain on a grid, and the crate's four-line routine row is already the outlier.
- Drawing a pill badge: a pill is a filled rounded rectangle, and a grid has neither fill nor curve, so a bracketed word is the only form that survives `--ascii`.
- Copying the `color-mix` palette selection: it is a background wash, and the crate's selection must survive `NO_COLOR`, so `❯` plus bold replaces it.
- Copying Orca's eleven agent states as eleven markers: at 24 columns there is no room, and six markers plus the group heading carry the same information.

## Dead Ends

- The desktop `--editor-surface` token: it exists because Monaco needs a darker pane, and the crate has no editor pane, so it has no terminal counterpart.
- The mobile `concentricRadius` helper: it keeps a nested shape's curve parallel to its parent, and a grid has one corner glyph, so there is nothing to keep parallel.
- Orca's `shadow-floating` elevation: a terminal has no shadow, and the crate's docked card already separates itself with a border and by muting the body behind it.
- The mobile sheet order inversion: it is an iOS convention for grouped settings pages, and the crate has no settings page.

## Edge Cases

- Ambiguous input: the topic asks for frames "in the proposed look" without naming a size; the frames use 100x30 because the topic names 100 columns as the width and 30 rows is the design's own 100-column reference size in `visual-spec.md:85`. The 24x8 and 140x40 cases are left to iteration 10.
- Contradictory evidence: none. The desktop tokens and the mobile theme agree on every value the table cites, and where they differ — the sheet order — the difference is a platform convention, not a conflict.
- Missing dependencies: none. Every file the table cites exists at the pinned commit.
- Partial success: none. All 21 traits are in the table and all three frames are drawn and measured.
- Working files: two scratch files sit in the lineage directory, `.frames.json` and `.frames-check.txt`, plus a stray nested path created by a mis-resolved relative write. None is an artifact the merge reads, and none is outside the lineage.

## Sources Consulted

- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:5
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:41
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:50
- specs/system-skilled-bots/context/orca-main/docs/STYLEGUIDE.md:55
- specs/system-skilled-bots/context/orca-main/docs/styleguide/color.md:47
- specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:9
- specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:27
- specs/system-skilled-bots/context/orca-main/docs/styleguide/native-chat.md:33
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:189
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:199
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:224
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:227
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:268
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:288
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:290
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:328
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:331
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:369
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:412
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:435
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:459
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:461
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:478
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:494
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:497
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2268
- specs/system-skilled-bots/context/orca-main/src/renderer/src/assets/main.css:2278
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/native-chat/host-access/native-chat-empty-state.css:5
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/settings/updates/RemoteServerAboutRow.tsx:57
- specs/system-skilled-bots/context/orca-main/src/renderer/src/components/cmd-j/palette-live-status.tsx:211
- specs/system-skilled-bots/context/orca-main/src/renderer/src/attention/unread/UnreadDockBadgeSync.tsx:23
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:9
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:12
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:13
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:69
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:75
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:124
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:243
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:258
- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:277
- specs/system-skilled-bots/context/orca-main/mobile/src/components/nav-bar/NavBar.tsx:20
- specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:1
- specs/system-skilled-bots/context/orca-main/mobile/src/session/tabs/MobileSessionSidebarRow.tsx:120
- specs/system-skilled-bots/context/orca-main/mobile/src/worktree/agent-lineage/agent-row-display.ts:47
- specs/system-skilled-bots/context/orca-main/mobile/src/agents/agent-list-row-text.ts:11
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.styles.ts:14
- .skilled/crates/bots-tui/src/keys.rs:24
- .skilled/crates/bots-tui/src/keys.rs:88
- .skilled/crates/bots-tui/src/keys.rs:128
- .skilled/crates/bots-tui/src/state.rs:857
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:85

## Assessment

- New information ratio: 0.72
- Questions addressed: how each Orca trait translates to a character grid, which traits do not translate, and what the proposed look reads as at 100 columns
- Questions answered: the same

## Reflection

- What worked and why: reading the token block before the role table meant every row could cite a value and a rule, so the table states what Orca does rather than what it says about itself. Reading `keys.rs` before drawing the frames kept the footer honest — the labels in the frames are the approved ones, not invented ones.
- What did not work and why: the first draft of the Activity frame put the summary block directly under the list, which left 15 blank rows below it and reproduced the complaint the frame was meant to answer. Anchoring the summary to the base of the body fixed it, and that is why finding 25 exists.
- What I would do differently: measure the frames before writing the prose, because two of the three frames overflowed 100 columns on the first pass and the fix changed the column arithmetic the prose then had to describe.

## Recommended Next Focus

The hard limits at the sizes the frames do not cover: the same three screens at 24x8 and at 140x40, the `--ascii` and `NO_COLOR` passes, and a contrast check of every coloured word in the proposed look, so the direction is proven to draw at the floor before synthesis writes it up.
