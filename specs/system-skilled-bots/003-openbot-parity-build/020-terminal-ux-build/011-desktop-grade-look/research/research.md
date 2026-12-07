# A desktop-grade look for bots-tui: compiled research

Compiled by Fable 5.2 from the one `pi` lineage of this unit's research run: 12 iterations on DeepSeek flash max, 117 findings and 24 proposed `DG-` opportunities. The lineage's own report, registry and iteration files stay in `research/lineages/pi/`. This file is the stage 2 synthesis that REQ-002 asks for. Its Opus medium peer review returned REVISE with 0 P0, 2 P1 and 7 P2, and each finding is fixed in this file and recorded in `research/review.md`.

## 1. Summary

The app already has a desktop structure. It has a tab bar, a bots sidebar from 132 columns, a list with a detail column, docked panels, a command menu and a framed composer. What it lacks is depth. Every region stands on the terminal's own background, a selected row is a mark and a weight, and only two parts carry a fill: the bot's initial tile and the operator's turn band.

The research proposed 24 changes. This synthesis keeps 15, merges one into another and drops eight. Seven kept rows are High value, six are Medium and two are Low.

Three results matter most for the design stage:

1. **One prerequisite unlocks most of the look.** A small set of surface roles in the style sheet (DG-12) turns the top bar, the docked panels, the detail column, the selected row and the active tab into role changes. Five of the seven High rows depend on it.
2. **The lineage understated one constraint, and this synthesis moves it to the front.** The app does not know whether its terminal is dark or light, and its text is the terminal's own foreground. A fill under that text is unreadable on the other polarity: dark text on `#262626` measures 1.10 to 1. So a surface must be a pair of a text colour and a fill, as the turn band already is, and the operator must choose what `system` draws. Section 9 asks that question first.
3. **Three of the lineage's claims were corrected against the pinned crates and the cited pages.** OSC 8 links do not need a custom backend, because ratatui-core 0.1.2 holds a forced-width cell option made for them. The underline colour is on by default in ratatui 0.30.2. Warp's palette page names typed prefixes but no fixed last item.

Nothing was rendered and no terminal was exercised, by the lineage or by this synthesis. The contrast figures in this file are computed from hex values with the WCAG formula. Each support claim in section 6 is marked confirmed with its source, or unknown.

## 2. Research question and scope

How can the `bots-ui` terminal app look like a dedicated desktop app, like the apps in the context repos and like Warp, while it stays a terminal app, and which changes are worth designing first?

In scope are window chrome drawn in cells, blocks and cards, rhythm, colour depth and surfaces, type inside a terminal, focus and pointer, the palette and the composer, the terminal protocols, and what degrades on the Orca phone grids and in mono. A real desktop app and a web view are out of scope by the epic's D6.

The build stage of this unit is last in the crate order: after 020.009, 020.002 to 020.007 and 020.010 cut 2 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:108]. So by the time a row here is built, the theme flag of TX-17, the mouse flag of TX-26 and the wider palette of TX-14 are planned to exist [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:170]. Each row's `Ours:` describes the crate at `dcb270ff343`, and names a planned row where one changes the picture.

## 3. Method and evidence base

- **The lineage.** Six evidence iterations (the built crate, Warp's public docs, two groups of context repos, public terminal UIs, the protocols), then six iterations that proposed, checked, re-scored and ranked 24 opportunities.
- **This synthesis re-read the crate.** Every `.skilled/` line cited below was opened at `dcb270ff343`. The lineage's call-site claims held, with the exceptions section 8 names.
- **This synthesis re-read sources it leans on.** The Warp block, block-appearance and palette pages, the OSC 8 adoption list, the sixel table, the synchronized-output specification, lazygit's config reference, and the pinned crossterm 0.29.0, ratatui 0.30.2 and ratatui-core 0.1.2 sources in the cargo registry.
- **Context repos.** They are read-only clones under `specs/system-skilled-bots/context/` of the integration worktree, not files of this branch. A citation such as `context/orca-main/...` means that folder.
- **Limits.** Cost is a judgement over files and tests, not a measured effort: S is one to three files and one test, M is a type or layout change with several call sites, L is a new input path. Sources this synthesis did not re-read are marked "lineage-cited".

## 4. What bots-tui draws today

| Part | What exists | Evidence |
|---|---|---|
| Frame | Five bands: a top bar, a rule, the body, a status row and two footer rows. No bezel: the terminal window is the app window | [SOURCE: .skilled/crates/bots-tui/src/layout/frame.rs:72] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:19] |
| Tabs | A typographic row. The active label is bold, and a heavy `━` run sits under it on the rule row | [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:40] [SOURCE: .skilled/crates/bots-tui/src/components/rule.rs:32] |
| Sidebar | A column of bots from 132 columns, a `│` divider, a `▌` mark on the shown bot. No key acts on it | [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:23] [SOURCE: .skilled/crates/bots-tui/README.md:343] |
| Detail | A column beside the list from 100 columns, or four docked lines under a rule from 28 body rows | [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:146] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:49] |
| Panels | Docked at the bottom of the pane under one accent rule, never floating. The command menu clears its rows first | [SOURCE: .skilled/crates/bots-tui/src/components/panel.rs:27] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:41] |
| Selection | A `❯` mark and bold. The role carries no ink and no fill | [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50] |
| Surfaces | Two fills only: the bot tile and the operator's turn band. Both set a text colour and a fill together, and neither fill has a 16-colour value. The tile's text does: `BLACK` | [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:49] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:60] |
| Tiers and mono | Truecolor, 256 and 16 colours from `COLORTERM` and `TERM`. Mono drops every colour and keeps every weight | [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:645] |
| Fill fallback | `filled` and `banded` already say whether a fill draws at this tier, so a part can draw a stand-in | [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:660] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:673] |
| Terminal modes | Raw mode, the alternate screen, bracketed paste, the hidden cursor and the title. No mouse, no synchronized output, no OSC 8 | [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36] |
| Caret | The terminal's own cursor, placed at the composer cell | [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:202] |
| Flags | `--mono`, `--ascii`, `--bell` and `--version`. No theme flag yet | [SOURCE: .skilled/crates/bots-tui/src/lib.rs:174] |

The 009 redesign set rules that every row here must respect or reopen with the operator. P5 reads "No box anywhere", and a rule separates only where the keys change hands [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:49]. Chrome takes five rows [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:48]. Every meaning rides on a glyph or a word, so mono loses nothing [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:46].

## 5. What desktop-grade means here

Seven principles. Each ranked row serves at least one.

1. **Depth comes from surfaces, not lines.** A region reads as raised because its fill differs from the page, as Warp's blocks, Orca's tab strip and OpenMausBot's `raised` and `card` roles do. Borders stay out, so P5 holds.
2. **A surface is a pair.** Every fill carries its own text colour, because the terminal's foreground is unknown, and a role drawn inside the surface resolves against the pair's inks, never the terminal's. The turn band is the pattern [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:60].
3. **Three surfaces at most.** Chrome, page and raised, plus one selection fill. An eight-step web ladder does not survive a cell grid or a phone.
4. **Selection is a band, focus is a rule.** The selected row is filled edge to edge. The region that holds the keys is marked by its accent rule, which already exists.
5. **Colour only repeats.** Mono and the 16-colour tier draw today's frames. A fill never carries a meaning that a glyph, a weight or a word does not.
6. **The phone gets the same look in fewer parts.** A fill costs no row and no column, so it survives 46 columns. Anything that costs a row is gated on the body's height.
7. **Use a protocol only where its absence is harmless.** A sequence the terminal ignores is safe. A sequence that needs a reply, an image or a font is not.

## 6. Terminal capabilities

"Phone" is the Orca mobile app's terminal: xterm.js `6.1.0-beta.336` with the unicode11 and webgl add-ons [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/package.json:32]. "Confirmed" names the source that shows it. "Unknown" means no source in this research shows it either way.

| Protocol | Use it? | Detection rule | Fallback | Orca phone | macOS Terminal |
|---|---|---|---|---|---|
| Truecolor | Yes, as today | `COLORTERM` of `truecolor` or `24bit`, else a `TERM` holding `256color`, else 16 colours [SOURCE: .skilled/crates/bots-tui/src/lib.rs:134] | The 256 table, then the 16 words. Surfaces take values at truecolor and 256 only | Confirmed for a PTY that Orca spawns: it sets `COLORTERM=truecolor` and `TERM=xterm-256color` [SOURCE: specs/system-skilled-bots/context/orca-main/src/main/providers/local-pty/local-pty-spawn-environment.ts:64] | Unknown. The app draws whatever tier its `COLORTERM` and `TERM` name, so a wrong guess cannot draw a value the terminal lacks |
| Synchronized output, DEC mode 2026 | Yes (DG-23) | None. Write the begin and end sequences around each frame on a terminal. A query exists (`CSI ? 2026 $ p`) but its reply is a new read among the keys https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md | A terminal that does not know the mode is expected to ignore it. That is the lineage's reading of the specification, not an observation | xterm.js is listed as supported in the specification's adoption list. Whether the phone's relay passes the mode through was not observed | Unknown. It is not in the adoption list |
| OSC 8 links | Only as an approved row (DG-24) | No reliable probe: Orca forces `FORCE_HYPERLINK=1` because probes reject it by name [SOURCE: specs/system-skilled-bots/context/orca-main/src/main/providers/local-pty/local-pty-spawn-environment.ts:69]. Rule: emit when `TERM_PROGRAM` is on a short allow-list and the frame is not mono, else plain text | The label draws as plain text | Confirmed: xterm.js since 5.0.0 https://github.com/Alhadis/OSC8-Adoption and a tap handler reads the link service [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts:24], and the phone's session snapshot carries `oscLinks` ranges into the view [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/session/streaming/use-mobile-session-terminal-subscription.ts:208] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/session/streaming/use-mobile-session-terminal-subscription.ts:221]. The live stream path was not observed | Unknown. The adoption list does not name it |
| Sixel | No | Not applicable | Not applicable | Not available: xterm.js needs the image add-on the table names, `jerch/xterm-addon-image` https://www.arewesixelyet.com/ and the phone's package lists none [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/package.json:32] | Confirmed unsupported: "Could not find any SIXEL references in documentation" https://www.arewesixelyet.com/ |
| Kitty graphics | No | Not applicable | Not applicable | Unknown, and no add-on for it is listed. The Orca desktop handles kitty graphics replies [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/terminal/protocol/queries/terminal-query-reply.ts:18], which says nothing of the phone's view | Unknown |
| Undercurl and underline colour | No | Not applicable | Not applicable | Unknown. The lineage read support in xterm.js's input handler, which this synthesis did not re-read | Unknown |
| Mouse | Not in this unit. TX-26 in 020.004 owns an opt-in flag | A flag, never a default | Keys reach every row today | Costs the tap that opens the keyboard, Orca's sidebar swipe and drag selection [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:326] | Unknown |
| Background query, OSC 11 | Yes, question 1 answered C with A as the fallback | A query at startup with a short timeout, before the key loop | The dark surface pairs | Confirmed for a PTY Orca owns: the PTY owner answers OSC 4, 10, 11 and 12 colour queries [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/terminal/protocol/queries/terminal-query-reply.ts:38] [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/terminal/pty/ingress/pty-owner-color-query-replies.ts:1] and the `?997` colour-scheme report from the background's luminance [SOURCE: specs/system-skilled-bots/context/orca-main/src/shared/terminal/protocol/queries/terminal-view-attributes.ts:88]. The phone views a PTY the Orca host owns, so the reply comes from that owner | Unknown |
| Nerd Font glyphs | No | None exists for a font | Not applicable | Bundled: an "Orca Nerd Font Symbols" face covers the private-use ranges [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/fonts/terminal-font-face-css.mjs:23] | Unknown, and a desktop font cannot be assumed |

Three notes on what the pinned crates can do, each read from the registry source:

- **Synchronized output.** crossterm 0.29.0 holds `BeginSynchronizedUpdate`, `EndSynchronizedUpdate` and a `SynchronizedUpdate` trait at `crossterm-0.29.0/src/command.rs:186`. No dependency is added.
- **Links.** ratatui-core 0.1.2 holds `CellDiffOption::ForcedWidth` at `ratatui-core-0.1.2/src/buffer/cell.rs:31`, and its buffer tests write an OSC 8 pair into one cell at `ratatui-core-0.1.2/src/buffer/buffer.rs:1220`. The lineage said a link needs a custom backend. It does not.
- **Underlines.** The `underline-color` feature is in ratatui 0.30.2's default set (`ratatui-0.30.2/Cargo.toml:79`), so `Style::underline_color` is available today. A curly underline is not: crossterm names `Undercurled` at `crossterm-0.29.0/src/style/types/attribute.rs:108`, but ratatui's style has no way to ask for it. No row uses either, because half the meaning would be lost where a terminal ignores the style.

Images are left out for a second reason beside support: the app has nothing to show as an image.

## 7. Recommendations

Ranked for the design stage. The prerequisite comes first. Then High value with S cost, High with M, Medium with S, Medium with M and Low. Inside a band, a row that works on the phone at every width ranks above one that needs a wide frame, and an S row ranks above an M row.

Every fill in this table follows one rule from DG-12: it has no value at the 16-colour tier and it is dropped under mono, so those two frames draw exactly as they do today. The phone lands on the truecolor tier.

| ID | Rank | Opportunity | Area | Value | Cost | Phone and mono | Evidence | Plan seed |
|---|---|---|---|---|---|---|---|---|
| DG-12 | 1 | Source: OpenMausBot's colour roles `frame`, `panel`, `raised`, `card`, `menu-active` and `hairline`, also openhuman-tui's `Palette` with a `surface`, whose System theme leaves it at `Reset`. Ours: 18 inks, and the only fills are the tile and the turn band, each a pair whose fill has no 16-colour value (the tile's text has one, `BLACK` [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:25]). `Look::role` already takes an optional fill through `Role::on`, and mono already rebuilds the style from weights alone. Target: three surface pairs in the sheet, `chrome`, `raised` and `selection`. Each pair is a fill with its own text, muted text and hue inks, a value at 256 and truecolor, `DEFAULT` at 16 colours and nothing under mono. Candidate dark values to test: `raised` at 235 `#262626`, which stands 1.10 from `#1e1e1e` and 1.13 from the phone's `#1a1b26`, about the 1.12 of the iOS grouped pair that rakazo tests against. On it, muted `#808080` measures 3.83, question 4.25, working 4.56 and failed 3.11. At 237 `#3a3a3a` muted falls to 2.88 and failed to 2.33, under the floor of 3. The values are computed, not rendered. Each pair also needs a look scoped to the surface, for example `look.on(Surface::Raised)`: a component that draws inside a surface takes that look, and every role then resolves its ink against the pair's inks, so a role whose own ink is `DEFAULT` (`text`, `accent`, `unknown`) draws in the pair's text colour and never in the terminal's foreground. Without that resolver a fill under today's roles puts dark text on `#262626` on a light terminal, 1.10 to 1. | Surfaces | High | M | Phone: draws at truecolor, costs no row or column. Mono and 16 colours: no fill, today's frames. Light terminal under `system`: open question 1 decides | [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:11] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:632] [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:660] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/shared/theme.ts:31] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61] [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/ui-tokens/src/appearance.test.ts:148] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:79] | Licence: patterns only, no value lifted; openhuman is GPL-3.0 and is mirrored as a pattern. Files: bots-tui src/style/look.rs, src/style/sheet.rs, src/style/mod.rs, tests/gallery.rs. First check: at 256 and truecolor, no role drawn through a surface-scoped look resolves its foreground to `Reset`, for every role and every surface. Then a sheet sweep finds every surface ink `Reset` at 16 colours, a value at 256 and truecolor, and `filled` false under mono. |
| DG-23 | 2 | Source: btop's synchronized-output setting (lineage-cited), and the mode's specification. Ours: `try_draw` hands one frame to ratatui with no frame bracket, and the guard turns on five modes, none of them 2026. Target: each frame is written between the begin and end sequences when stdout is a terminal, so a wide redraw with fills never shows half painted. It draws only when a frame is drawn, so it adds no redraw (NFR-P01). | Protocols | High | S | Phone: xterm.js is listed as supporting the mode; the relay was not observed. Mono: unchanged, no cell differs | [SOURCE: .skilled/crates/bots-tui/src/app.rs:262] [SOURCE: .skilled/crates/bots-tui/src/terminal.rs:36] https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md | Licence: none. Files: bots-tui src/app.rs, src/terminal.rs, tests/pty_smoke.rs. First check: in a pty, each frame's bytes sit between `CSI ? 2026 h` and `CSI ? 2026 l`, and a test backend sees neither. |
| DG-01 | 3 | Source: Orca's `--tab-bar`, the "strip behind tabs, including the title bar", also OpenMausBot's `frame`, "the top bar and the rail around the app", and OpenBot's test that the frame is darker than the panel. Ours: the top bar is one `Paragraph` over its whole row with no style of its own, on the terminal's background. Target: the top-bar row takes the `chrome` pair, so the app opens with a title strip. The rule row under it stays, because the heavy run under the active tab is what mono keeps. The design decides whether the status row and the two footer rows take the same pair, which are separate calls in `draw_shell`. S holds given DG-12's surface-scoped resolver: the top bar's five roles then take the chrome pair's inks with no change of their own. | Chrome | High | S | Phone: draws at every width, one row, no cost. Mono and 16 colours: no fill; the bold label and the `━` run carry the tab | [SOURCE: .skilled/crates/bots-tui/src/components/header.rs:213] [SOURCE: .skilled/crates/bots-tui/src/screens/mod.rs:71] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:53] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/shared/theme.ts:40] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/tests/design-tokens.test.ts:57] | Licence: patterns only. Files: bots-tui src/components/header.rs, src/components/tab_bar.rs, src/style/sheet.rs, tests/golden/. First check: at truecolor every cell of row 0 carries the chrome fill, and the mono golden is byte-identical. |
| DG-14 | 4 | Source: Orca's `--popover` for "menus, popovers and dialogs", OpenMausBot's `menu` role, and opencode's raised background steps (lineage-cited). Ours: a panel docks under one accent rule and draws its rows in the `panel` role on the page's own background. The command menu clears its rows, then draws the same way. Target: the docked panel, the command menu and the help panel take the `raised` pair under their rule, so a panel reads as a sheet over the pane. The rule stays as the edge, and no border is added. S holds given DG-12's surface-scoped resolver, which reaches the 8 roles of `palette_panel.rs` and the 7 of `overlay_panel.rs` without a change to each. | Surfaces | High | S | Phone: draws; the panel is where a phone's keys go, so this is the phone's most visible gain. Mono and 16 colours: the accent rule alone, as today | [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:148] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:41] [SOURCE: .skilled/crates/bots-tui/src/components/panel.rs:27] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:14] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/shared/theme.ts:42] | Licence: patterns only. Files: bots-tui src/components/overlay_panel.rs, src/components/palette_panel.rs, src/components/help_panel.rs, src/style/sheet.rs, tests/golden/. First check: at truecolor every cell of an open panel's rectangle carries the raised fill, blank rows included, and the mono golden is unchanged. |
| DG-15 | 5 | Source: Orca's `--card` for "cards and panels", OpenMausBot's `raised`, "content surfaces", and OpenBot's test that a card is lighter than its panel. Ours: the detail text is a `Paragraph` in the `detail` role in its own rectangle, beside the list from 100 columns or docked under a muted rule on a tall narrow frame. Beside the sidebar no line stands between the list and the detail at all. Target: the detail rectangle takes the `raised` pair, so list and detail read as two surfaces. Kept apart from DG-14 so the operator can approve the panels and not the column. S holds given DG-12's surface-scoped resolver, which reaches the 23 roles `detail_block.rs` resolves. Without it this row is M. | Surfaces | High | S | Phone: the dock draws from 28 body rows, so 46x36 gets it and 92x12 does not. Mono and 16 colours: the divider or the dock's rule, as today | [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:146] [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:163] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:158] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:12] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/tests/design-tokens.test.ts:57] | Licence: patterns only. Files: bots-tui src/components/pane_frame.rs, src/components/detail_block.rs, src/style/sheet.rs, tests/golden/. First check: at 140 columns and truecolor the detail rectangle is filled and the list is not, and the mono golden is unchanged. |
| DG-17 | 6 | Source: lazygit's `selectedLineBgColor`, a background on the selected line with bold-only as the documented older form, also Orca's `--accent` for "hover and selected fills" and OpenBot's test that a highlight must differ from both surfaces. Ours: `row_selected` adds bold and nothing else. A row is a line of spans, and the patch reaches only the name, so a fill must be set on every span and on the gap. Target: the selected row draws on the `selection` pair from its first cell to the list's last, in the lists, the command menu and the picker. The `❯` and the bold stay. The sidebar's shown bot takes the same band, which merges DG-05 into this row. | Focus | High | M | Phone: draws at every width, down to 24 columns. Mono and 16 colours: `❯` and bold, as today | [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:50] [SOURCE: .skilled/crates/bots-tui/src/components/activity_row.rs:107] [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:130] https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:22] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/tests/design-tokens.test.ts:67] | Licence: patterns only. Files: bots-tui src/style/sheet.rs, src/components/activity_row.rs, inbox_row.rs, routine_row.rs, picker_row.rs, palette_panel.rs, sidebar.rs, tests/golden/. First check: at truecolor every cell of the selected row's width carries the selection fill and the state glyph still clears 3 to 1 on it, and the mono golden is unchanged. |
| DG-02 | 7 | Source: Orca's `--tab-active` fill and `--tab-active-indicator` line. Ours: the active tab is a bold label over a heavy rule run, and the row is built from a digit run and a label run with gaps between tabs. Target: on a filled top bar the active tab's run, digit to label with one cell of padding each side, draws on the page's background, so the tab joins the page under it. Depends on DG-01. | Chrome | High | M | Phone: the compact forms still show the active tab's label, so the cut-out can stay; the design shows it at 46 columns. Mono and 16 colours: bold label and `━` run, as today | [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:182] [SOURCE: .skilled/crates/bots-tui/src/components/tab_bar.rs:189] [SOURCE: .skilled/crates/bots-tui/src/components/rule.rs:32] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:54] | Licence: patterns only. Files: bots-tui src/components/tab_bar.rs, src/components/header.rs, tests/golden/. First check: at 80 columns and truecolor the active run carries no chrome fill and every other top-bar cell does, and the mono golden is unchanged. |
| DG-06 | 8 | Source: Warp's failed block, "a red background and red sidebar". Ours: a row spends one cell on its state glyph in the state's hue, after a two-cell lead that holds the focus mark. Target: a failed row and a needs-you row carry a one-cell chip in the state's hue where the glyph stands, with the glyph drawn in the chip's own text colour. Quiet states keep the bare glyph. A full-height bar is not possible, because the first column is the focus mark. | Blocks | Medium | S | Phone: one cell, draws at every width. Mono and 16 colours: the glyph alone, as today | [SOURCE: .skilled/crates/bots-tui/src/components/activity_row.rs:109] https://docs.warp.dev/terminal/blocks/block-basics.md | Licence: none. Files: bots-tui src/components/activity_row.rs, src/components/inbox_row.rs, src/style/sheet.rs, tests/golden/. First check: at truecolor a failed row's glyph cell carries the failed fill and a done row's carries none, and the mono golden is unchanged. |
| DG-04 | 9 | Source: Orca's `--border` for "borders and separators" and Warp's block dividers. Ours: the pane keeps one blank row between its title and its list. Target: that blank row draws a muted hairline across the list's width only, since the detail column starts at the pane's first row. The lineage ranked this High. This synthesis ranks it Medium: it puts a second rule two rows under the tab rule, and it adds a rule where no key changes hands. | Chrome | Medium | S | Phone: no row cost, draws at every width. Mono: the rule glyph | [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:99] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:142] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:24] | Licence: none. Files: bots-tui src/components/pane_frame.rs, tests/golden/. First check: the rule spans the list's columns and none of the detail's, and the list's height is unchanged at 24x8. |
| DG-08 | 10 | Source: Warp's block dividers, "horizontal lines that separate individual command input and output", on by default. Ours: the detail page joins its blocks with one blank line. Target: from 100 columns that blank line draws as a muted hairline, so the tile line, the ask, the run facts and the lists read as blocks. No row is added. It adds a rule where no key changes hands, so it needs open question 2. | Blocks | Medium | S | Phone: the docked four lines hold one block, so nothing changes. Mono: the rule glyph, or `-` under `--ascii` | [SOURCE: .skilled/crates/bots-tui/src/components/detail_block.rs:273] https://docs.warp.dev/terminal/appearance/blocks-behavior.md [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:49] | Licence: none. Files: bots-tui src/components/detail_block.rs, tests/golden/. First check: at 140 columns `page` puts a rule line between two blocks, and at 92 a blank one. |
| DG-24 | 11 | Source: the OSC 8 adoption list, and Orca's phone, which reads the link under a tap. Ours: no link is written, and every string from a bot passes `printable`, which replaces control characters. Target: a URL or a file path in the detail text and in a reply is wrapped in an OSC 8 pair, written into one cell with a forced width. The lineage costed this L for a custom backend. The pinned ratatui-core has the cell option, so it is M. The target must pass a scheme allow-list, because it comes from bot output. | Protocols | Medium | M | Phone: tappable, but a label is cut at 46 columns, so only short labels gain. Mono: no link is written, plain text | [SOURCE: .skilled/crates/bots-tui/src/text/mod.rs:25] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/document/surface-input/osc-link-tap.ts:24] https://github.com/Alhadis/OSC8-Adoption | Licence: none. Files: bots-tui src/text/mod.rs, src/components/detail_block.rs, src/screens/mod.rs, tests/panes.rs. First check: with `TERM_PROGRAM=Orca` a detail URL's first cell holds the OSC 8 opener and its target, a `javascript:` target writes none, and `--ascii` and mono write none. |
| DG-07 | 12 | Source: OpenMausBot's `card` role, "cards and the bot's bubble", and Warp's blocks, which are fills, not boxes. Ours: the open ask is lines in the detail page, and P5 forbids a box. Target: the lineage proposed a bordered `Ask` card and flagged the conflict. This synthesis retargets it: from 100 columns the ask block draws on the `selection` or a `card` pair inside the raised column, with no border, so it is the one block the eye lands on. Open question 2 asks whether a filled block is inside P5. | Blocks | Medium | M | Phone: the dock shows the ask's lines without the fill gain, since the dock is one block. Mono and 16 colours: the heading and the blank lines, as today | [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:146] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:397] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/shared/theme.ts:41] https://docs.warp.dev/terminal/blocks/block-basics.md | Licence: patterns only. Files: bots-tui src/components/detail_block.rs, src/style/sheet.rs, tests/golden/. First check: at 140 columns the ask's lines are filled to the column's width and no border glyph is drawn. |
| DG-13 | 13 | Source: openhuman-tui's System, Dark, Light and Mono themes, and rakazo's tokens, where a card is lighter than the page in dark and darker in light. Ours: no theme flag at `dcb270ff343`. TX-17 in 020.005 adds `--theme` before this unit builds, and 009 already left the band's light pair to it. Target: under `--theme light` each surface pair of DG-12 takes a light value, and under `--theme dark` the dark one. The lineage costed this L because it counted the flag. With the flag built by 005, it is M. Its value falls from the lineage's High to Medium because, with question 1 answered by a background query, the light pairs already reach a light terminal that answers. `--theme` then only corrects a terminal that does not answer, or forces a choice. Candidate light value to test: 254 `#e4e4e4`, 1.22 from `#fafafa`, with muted at 3.11 and failed at 3.83; question at 2.80 and working at 2.61 fail there, so the light pair needs its own hues. | Surfaces | Medium | M | Phone: its default theme is dark, so `system` is right there. Mono: PD-18 puts mono first, so no fill whatever the theme | [SOURCE: .skilled/crates/bots-tui/src/lib.rs:174] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:125] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:406] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:27] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/terminal-webview-html/theme.ts:4] | Licence: patterns only. Files: bots-tui src/style/sheet.rs, src/style/mod.rs, src/style/look.rs, tests/panes.rs. First check: with `--theme light` every surface ink resolves to its light value, and with `NO_COLOR=1` beside it no cell carries a colour. |
| DG-11 | 14 | Source: Warp's spacing, where Compact mode is the option and air is the default. Ours: the composer's top rule draws on the row straight above its first line, against the transcript's last line. Target: from 20 body rows one blank row stands above that rule. | Rhythm | Low | S | Phone: dropped under 20 body rows, so 92x12 and a keyboard-open frame lose nothing. Mono: unchanged | [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:178] [SOURCE: .skilled/crates/bots-tui/src/style/metrics.rs:78] https://docs.warp.dev/terminal/appearance/blocks-behavior.md | Licence: none. Files: bots-tui src/components/pane_frame.rs, src/layout/pane.rs, tests/golden/. First check: at 140x40 a blank row stands above the composer's rule, and at 92x12 none does. |
| DG-20 | 15 | Source: Warp's palette prefixes, `w:`, `p:`, `n:`, `files:` and `actions:`. Ours: the menu holds five verbs and filters by word start. TX-14 in 020.004 widens it to the rows of the context. Target: once TX-14 has landed, a prefix scopes the menu to bots, items or routines. The lineage also proposed a fixed last row; the Warp page names none, so that part is dropped. Its value falls from the lineage's Medium to Low because the dropped fixed row was half its gain and the other half waits on TX-14. It changes the filter's grammar, not a key. | Palette | Low | M | Phone: optional, and a prefix costs taps. Mono: unchanged | [SOURCE: .skilled/crates/bots-tui/src/state.rs:1546] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:170] https://docs.warp.dev/terminal/command-palette.md | Licence: none. Files: bots-tui src/state.rs, src/components/palette_panel.rs, tests/panes.rs. First check: a filter of `b:he` lists only bots whose name starts a word with `he`. |

### Top 10

| Rank | ID | Why |
|---|---|---|
| 1 | DG-12 | Five High rows are a role change once the sheet holds three surface pairs and a look scoped to each, and none can be drawn before it |
| 2 | DG-23 | Three lines of crossterm that stop a filled frame from showing half painted, with no cell changed and no dependency |
| 3 | DG-01 | A filled title strip is the first thing that separates an app window from program output, and it costs one style on one row |
| 4 | DG-14 | Panels are where the keys go on a phone, so a raised panel is the phone's largest gain |
| 5 | DG-15 | List and detail become two surfaces at 100 columns and wider, where today only a `│` or three blank columns part them |
| 6 | DG-17 | A full-width selection band is the desktop cue that works at every width, down to 24 columns |
| 7 | DG-02 | A tab that joins the page under it reads as a tab, and it only needs DG-01's fill to cut out of |
| 8 | DG-06 | Failed and waiting rows gain Warp's block marking in one cell, at every width |
| 9 | DG-04 | A free rule under the pane title at every width, ranked down because it stacks under the tab rule |
| 10 | DG-08 | The detail page reads as blocks for no extra row, from 100 columns only, so it ranks under the two rows that draw at every width |

### What would make a High row wrong

- **DG-12** fails if a surface ink has a value at 16 colours or a mono frame changes.
- **DG-23** fails if a terminal the operator uses shows a stale or torn frame, or if a test backend receives the sequence.
- **DG-01, DG-14 and DG-15** fail if muted text or a state hue falls under 3 to 1 on its fill at the 256 or truecolor values the design picks.
- **DG-17** fails if the state glyph or the focus mark is lost on the band.
- **DG-02** fails if the cut-out reads as a hole at 46 columns, where the row holds digits and one label.

## 8. Merged and dropped

Nine of the lineage's 24 ids do not appear in the table.

| Pattern | ID | Outcome | Why |
|---|---|---|---|
| A fill behind the sidebar's shown bot | DG-05 | Merged into DG-17 | The same band on the same kind of row. The sidebar's header already exists [SOURCE: .skilled/crates/bots-tui/src/components/sidebar.rs:316] |
| A hairline gutter at both window edges from 100 columns | DG-03 | Dropped | Its only source is a web app's rail, which DG-01's strip already answers. It costs four columns, and two vertical lines at the edges are the sides of the box P5 removed |
| A named spacing scale | DG-09 | Dropped | The lineage found it draws no different cell. `rhythm` already is the policy [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:213]. It is a refactor for 020.010, not a look |
| A one-column inset of the main pane | DG-10 | Dropped, already built | Every split insets its list by one column, and the sidebar split uses the divider's blank column [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:100] [SOURCE: .skilled/crates/bots-tui/src/layout/pane.rs:160] |
| Emphasis roles and no ad-hoc bold | DG-16 | Dropped, already built | Every weight is a line of the sheet, and components name roles [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:35] |
| A focus edge on the panel that holds the keys | DG-18 | Dropped, already built | A docked panel's top rule draws in the accent role, bold, and the composer's mark turns accent while typing [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:73] [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:65]. The lineage's claim that a panel dims the body behind it is not what its cited line shows: that line dims a panel while its line is being sent [SOURCE: .skilled/crates/bots-tui/src/components/overlay_panel.rs:118] |
| An opt-in mouse flag | DG-19 | Dropped, owned elsewhere | TX-26 in 020.004 is the same flag, already planned and already weighed by 009 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:170]. Hover has no path without it |
| A palette preview column at 120 columns | DG-21 | Dropped | Each entry already draws its command's detail beside its name [SOURCE: .skilled/crates/bots-tui/src/components/palette_panel.rs:122], and no cited source shows a preview column |
| An app-drawn caret | DG-22 | Dropped, already built | The terminal's own cursor is placed at the composer cell, and the phone draws it as a bar [SOURCE: .skilled/crates/bots-tui/src/components/pane_frame.rs:202] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/terminal/terminal-webview-html/theme.ts:33] |

Patterns the lineage ruled out before it numbered them, kept here so the design does not reopen them:

| Pattern | Source | Why rejected |
|---|---|---|
| A Nerd Font icon set | lazygit's `nerdFontsVersion`, empty by default | A desktop font cannot be detected, and 009 kept to plain Unicode with ASCII stand-ins [SOURCE: .skilled/crates/bots-tui/src/style/sheet.rs:79] |
| Warp's font, ligature, blur and background-image settings | Warp's appearance docs (lineage-cited) | The terminal owns them; a cell grid cannot draw them |
| Hover states | Orca, OpenMausBot `raised-hover` | Every hover needs the pointer path the app does not have |
| An eight-step surface ladder | openhuman's web tokens (lineage-cited) | Three surfaces are what a cell grid and a phone can keep apart |
| A fill at the 16-colour tier | openhuman-tui's System theme | A named ANSI colour would override the operator's own palette, which is why System leaves its surface at `Reset` [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:61] |
| Sixel or kitty graphics | Section 6 | Not on the phone, not in macOS Terminal for sixel, and the app has no image to show |
| Undercurl as a state mark | kitty's underline styles (lineage-cited) | ratatui cannot ask for it, and a terminal that ignores it loses the mark |
| Half-block meters | btop (lineage-cited) | The app has no meter |
| A rule between list groups | Warp's dividers | It costs a row on the phone |
| A scrollbar | rakazo's themed scrollbar, lineage finding 4.5 | It costs a column on the 46-column phone, and the up and down count marker already gives the position in mono [SOURCE: .skilled/crates/bots-tui/src/components/scroll_marker.rs:26] |
| A bordered box on any region | lazygit's rounded border default | P5 and DV-31: boxes of different widths were the first cause of the hand-drawn look [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:397] |

Rows of other units that already answer part of the theme, named so the design builds on them:

- **Themes** are TX-17 in 020.005. DG-13 adds surface values to it.
- **The mouse** is TX-26 in 020.004.
- **A wider palette and match highlight** are TX-14 and TX-20 in 020.004. DG-20 builds on TX-14.
- **A sticky header while scrolled**, Warp's sticky command header, is TX-22 in 020.006.
- **Readline editing, modified Enter and the paste chip**, the nearest things to Warp's input editor, are TX-02, TX-11 and TX-27 in 020.003.

## 9. Proposed stage 3 design scope

### Design first: the surface pack

DG-12, DG-01, DG-14, DG-15, DG-17 and DG-02 are one look and should be drawn together, because the values of one fill decide whether the next reads. DG-23 joins the build list with no mockup, since it changes no cell.

Each mockup of the pack is needed at these frames, which are the ones 009 used:

- 140x40 on a dark terminal, the desktop case;
- 140x40 on a light terminal under `system`, which shows what open question 1 costs;
- 46x36 portrait and 92x12 landscape, the phone grids [SOURCE: .skilled/crates/bots-tui/README.md:349];
- 24x8, the floor;
- mono and the 16-colour tier, which must match today's frames cell for cell.

The design should measure every text and hue ink on every fill at the 256 and truecolor values it picks. The figures in DG-12 and DG-13 are starting points computed against `#1e1e1e`, `#1a1b26` and `#fafafa`, the references 009 used.

### Design second, if the operator answers question 2 with yes

DG-08, DG-06, DG-04 and DG-07, the block treatment inside the surfaces.

### Hold

- DG-13 until 020.005 has merged its theme flag.
- DG-24 until the operator answers question 4.
- DG-20 until TX-14 has landed.
- DG-11, which the design can fold into the composer's mockup or leave.

### Open questions for the operator

The coordinator settled all seven on 2026-12-03 under the epic's overnight order Q110, each on the recommended answer, and saved them for the operator's confirmation at 07:00. `decision-record.md` holds them as ADR-002 to ADR-008.

1. **What does `system` draw on a terminal whose background the app cannot know?** Four answers:
   - **A.** `system` draws the dark surface pairs, as 009 decided for the turn band (DV-40). A light terminal then shows dark slabs with light text, readable and loud, until the operator passes `--theme light` (DG-13).
   - **B.** `system` draws no surface, and the look appears only under `--theme dark` or `--theme light`. Nothing is ever wrong, and the default look does not change.
   - **C.** The app asks the terminal for its background once at startup (OSC 11) and picks the pair. lazygit ships this rule: "Lazygit asks the terminal whether its background is dark or light. If your terminal doesn't tell, lazygit assumes a dark background", with `gui.colorScheme` to override it (https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md). The Orca PTY owner answers the query (section 6). macOS Terminal is unknown.
   - **C with A as the fallback, recommended.** The query of C, and the dark pairs of A when no reply arrives inside the timeout. A light terminal that answers gets the light pairs, and one that does not gets A's readable dark slabs. 009's concern, a reply that arrives among the keys, still applies, so the query runs before the key loop, as section 6 says. Choose B only if the operator wants the default look unchanged.
2. **Is a filled block inside P5?** P5 says no box and a rule only where the keys change hands. Fills are not boxes, so the surface pack reads as inside it. DG-08 and DG-04 add rules where no key changes hands, and DG-07 makes the ask a filled card. Does P5 stand as written, or does it relax to "no border"? Recommended: P5 stands for rules, and a fill counts as inside it. That keeps DG-07 as a filled ask with no border, and holds DG-08 and DG-04, which add rules where no key changes hands.
3. **How far does the chrome go?** The top bar alone, or the status row and the two footer rows as well. The second gives a framed window at the cost of a quieter page between two strips on a 24x8 phone frame. Recommended: the top bar only for now, because two strips on the 24x8 and 92x12 frames squeeze the body the phone keeps.
4. **Are links worth a row?** DG-24 is M, not L. Its gain is a tap on the phone and a click in a terminal that supports OSC 8, for the URLs and paths a bot writes. What should be a link: URLs only, or file paths too? Recommended: URLs only, with an `http` and `https` scheme allow-list. A path has no meaning on the phone, so paths can wait.
5. **Does `--ascii` keep the surfaces?** Today an ASCII frame drops the turn band [SOURCE: .skilled/crates/bots-tui/src/style/look.rs:673]. The same rule for every surface is the simple answer, and it means `--ascii` on a truecolor terminal looks like today.
6. **Should the design check macOS Terminal by hand?** Every support claim for it in section 6 is unknown except sixel. One operator pass with 020.008's capture harness would settle truecolor, the tier it lands on and mode 2026 before the build.
7. **Does the mouse stay with 020.004?** This synthesis leaves it there and adds nothing to TX-26. The spec's open question on mouse support is answered that way unless the operator wants click targets designed here.

## 10. Constraint check

- **Product files.** None changed. This synthesis writes `research/research.md` and ticks its own task row.
- **D6.** No row adds a desktop app or a web view. Every row draws cells.
- **No bot drives a bot.** No row lets a bot start, queue, schedule or answer another bot. Every row is drawing, one frame bracket or one link.
- **Dependencies.** No row adds one to `Cargo.toml`. DG-23 and DG-24 use what crossterm 0.29.0 and ratatui-core 0.1.2 already hold (REQ-007).
- **Phone and mono.** Every row states both (REQ-006). Every fill is dropped under mono by the resolver itself, and PD-18's mono-first rule is restated in DG-13.
- **Keys.** No row binds a key. DG-20 changes what a typed filter means inside the menu.
- **Licences.** No code or value is lifted. Orca and OpenMausBot are cited for token roles, openhuman-tui (GPL-3.0) for a pattern only. A row that later lifts a value names its licence in `THIRD_PARTY_NOTICES.md`.
- **Performance.** DG-23 writes two sequences per drawn frame and draws no extra frame (NFR-P01).

## 11. What this research cannot support

- **macOS Terminal.** No source in the run covers its truecolor, OSC 8, synchronized-output, undercurl or mouse support. Section 6 marks each unknown, and question 6 offers the check.
- **Rendered proof.** No frame was drawn. Whether a 1.10 step between page and raised surface is visible on the operator's display is a design-stage observation.
- **The phone's relay.** xterm.js supports mode 2026 and OSC 8. For OSC 8 the phone's session snapshot carries link ranges into the view, but the live stream path was not observed. For mode 2026 neither path was observed.
- **Measured cost.** S, M and L are judgements.
- **Warp's look beyond its docs.** Warp is closed source. The rows cite what its public pages say, not how its renderer draws.

## 12. Sources

Our crate, at `dcb270ff343`:

- `.skilled/crates/bots-tui/src/style/sheet.rs`, `look.rs`, `metrics.rs`, `mod.rs`
- `.skilled/crates/bots-tui/src/components/header.rs`, `tab_bar.rs`, `rule.rs`, `pane_frame.rs`, `panel.rs`, `overlay_panel.rs`, `palette_panel.rs`, `detail_block.rs`, `activity_row.rs`, `sidebar.rs`
- `.skilled/crates/bots-tui/src/layout/frame.rs`, `pane.rs`, `src/screens/mod.rs`, `src/app.rs`, `src/terminal.rs`, `src/lib.rs`, `src/text/mod.rs`, `src/state.rs`
- `.skilled/crates/bots-tui/README.md`

Packet documents:

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md`
- `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`

Context repos, read-only:

- `context/orca-main/docs/reference/plugin-theme-tokens.md`, `mobile/package.json`, `mobile/src/terminal/`, `src/main/providers/local-pty/local-pty-spawn-environment.ts`
- `context/OpenMausBot-main/shared/theme.ts`
- `context/openhuman-main/crates/openhuman-tui/src/theme.rs`
- `context/OpenBot-main/app/tests/design-tokens.test.ts`
- `context/rakazo-main/packages/ui-tokens/src/appearance.test.ts`

Pinned crates, in the cargo registry: `crossterm-0.29.0`, `ratatui-0.30.2`, `ratatui-core-0.1.2`.

Public pages re-read by this synthesis:

- https://docs.warp.dev/terminal/blocks/block-basics.md
- https://docs.warp.dev/terminal/appearance/blocks-behavior.md
- https://docs.warp.dev/terminal/command-palette.md
- https://github.com/jesseduffield/lazygit/blob/master/docs/Config.md
- https://github.com/Alhadis/OSC8-Adoption
- https://www.arewesixelyet.com/
- https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md

Public pages the lineage cites and this synthesis did not re-read are listed in `research/lineages/pi/research.md` section 16.
