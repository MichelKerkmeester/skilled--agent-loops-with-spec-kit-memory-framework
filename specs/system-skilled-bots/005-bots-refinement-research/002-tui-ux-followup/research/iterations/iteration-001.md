# Iteration 1: Navigation and discoverability

## Focus

Focus area 1: the key maps in `src/keys` (shell, lists, chat, overlay, health, theme), the help panel, the palette and the footer hints. The question is which bindings are undiscoverable, conflicting or bound differently for the same action across screens. The prior runs' screen-side items (R1, R7, R12, R13, O3, O9, O11) are about send state, answer drafts and test seams, so only R7 touches this focus. It is extended below, not re-derived.

## Actions Taken

1. Read the run state (config, state log, strategy) and located R1, R7, R12, R13 in the parent synthesis and O3, O9, O11 in the 001 synthesis.
2. Dumped every key row of `shell.rs`, `lists.rs`, `overlay.rs`, `chat.rs`, `theme.rs` and `health.rs` into one compact table (context, key, conditions, action, label, footer line).
3. Read the context-stack builder to learn which rows a key can reach from each screen state.
4. Traced `PageUp` through the update layer, the scroll marker, the chat tests and the golden key table.
5. Searched the 003 decision record for PgUp, Ctrl+C and theme decisions as the history check.

## Findings

### F1 (P1, new). The transcript marker tells a typing user to press PgUp, and PgUp does nothing while the composer is focused

- **Failure.** A user typing in the Chat composer sees `↑ <n> lines above · PgUp` above the transcript, presses PgUp to reread the reply they are answering, and nothing moves. The scroll marker draws `· PgUp` with no check on the chat mode [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:103]. The composer is the usual Chat state, because the screen opens on Chat in typing mode [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:319-323] and the quote path puts it back there [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:459-460].
- **Why no key reaches it.** A focused composer resolves keys against the `Chat` context alone [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:103-106]. The PgUp and PgDn rows exist only for `Main` on the Chat tab [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:38-47], and the `Chat` context binds Up and Down to history instead [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:264-273]. An unresolved key falls to `None => Vec::new()` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:436-450]. The code already knows the gap. The transcript search alone remaps PgUp and PgDn from a focused composer, with the comment that "the table would give the scroll keys to the caret and the history" [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:186-203].
- **Why the guards miss it.** Every PgUp chat test drives the `Main` mode first, for example by asserting `ChatMode::Main` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/flow.rs:1116-1119] or by pressing Esc before the scroll [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:2903-2911]. The golden key table pins PgUp only for `Main`, `Help` and `List` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/keys.txt:15-16]. No test pairs the marker's `PgUp` word with a key that works in the same state.
- **Smallest change.** Add two `Chat` rows, PageUp and PageDown with `[Typing]`, that scroll the transcript the way the search remap at `update/chat.rs:188-203` already does, leaving the draft untouched. PgUp and PgDn bind nothing in the composer today, so no binding is taken away. The other option, dropping `· PgUp` from the marker while typing, removes the only hint and leaves the wheel as the one way up.
- **History check.** The 003 decision record's PgUp rows concern page distance and moving the hint to help (Q091, line 1953), not typing-mode scrolling [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:127]. Q125 shortened the typing footer to `Enter send · Ctrl+J new line · Esc leave · ? every key` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:161]. Adding scroll rows that stay on the help line does not reopen it. The 004 chat UX redesign and its decision records were not searched this iteration, so part 5 of the bar is **partial** until that check runs.

### F2 (P2, new). Alt+T opens the theme list on every tab but Inbox

- **Failure.** A user who learned `Alt+T theme` on Activity, Routines or Chat presses it on Inbox and nothing happens. The `Main` context binds Alt+T [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:137]. The Inbox tab resolves against `[Inbox, List]` with no `Main` fallback [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:101]. The `Inbox` block copies every other global, from Alt+1..4 through Ctrl+D and Alt+N, Alt+J/K, `a` and Alt+S, but has no Alt+T row [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:182-308] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:560-614].
- **Why the guards miss it.** Help lists the rows of the stack it was opened from [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:115-118], so on Inbox it never names Alt+T and the panel agrees with the dead key. `keys/tests.rs` has no Alt+T or theme assertion (a grep for `Alt('t')` and `OpenThemes` returned no hits). [INFERENCE: the palette also filters its entries by the `Main`, `Inbox` and `List` contexts (`state/palette.rs:224`), so whether the theme entry stays reachable from the Inbox palette needs one read of that filter.]
- **Smallest change.** One `Inbox` row for `Alt('t')` mirroring `shell.rs:137`.
- **History check.** No 003 decision row names Alt+T. The theme rows (Q119) cover colour and Esc-restore only [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:155]. The 004 records were not searched, so this is partial on part 5.

### F3 (P2, partially new). The focused composer drops three globals with no hint

The `Chat` context keeps Alt+1..4, Alt+N and Alt+J/K while typing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:173-200] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:525-543]. It has no row for Alt+S health, Alt+T theme or Ctrl+P commands, and `/` types a character. So the command menu, the health page and the themes need Esc first. This is a weaker failure than F1, because `? every key` and the footer's `Esc leave` point the way out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:236] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:164]. It fails part 1 of the bar (concrete failure) as a recommendation, so it is a note, not a change. The Alt-chord globals that do not collide with editing (Alt+S, Alt+T) are the only candidates if a later iteration finds a user report.

### F4 (P1, extends prior R7). The same Esc gesture keeps a draft on Chat and drops it in the answer panel

The parent run confirmed that Esc drops a typed answer (R7, `overlay.rs:50-95`, `lists.rs:325-345`). The navigation angle adds why a user walks into it. On the Chat tab, Esc while typing is `Esc leave` and the composer keeps the draft across a tab change [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:164] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:553-555]. In the answer panel, Esc while typing resolves to the same-looking `Esc close` row, which has only `NotConfirming` and no `Typing` guard [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:149]. A user trained by Chat that Esc is safe loses the answer. This raises R7's priority. It does not change R7's smallest fix (keep the typed text on close), which also removes the inconsistency. No separate change is proposed.

### F5 (held by a decision, contradictory evidence). Ctrl+C closes Help, Health, the palette, the panel and the picker, but not the theme list or the detail

Ctrl+C is `Close` in Palette, Help, Overlay, Health and the bot picker [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:398] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:488] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/health.rs:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:489]. The `Themes` and `Detail` contexts have no Ctrl+C row [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/theme.rs:20-74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/lists.rs:110-146]. The 003 decision record says "`Ctrl+C` stays unbound in the new modes, where `Esc` closes (K2)" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:1953]. That supports Themes and Detail but contradicts the Help and Health rows if those count as new modes. The harm is small, because Ctrl+C there does nothing rather than quitting. **Not recommended.** It is held by K2. The contradiction is recorded for the synthesis: which modes K2 covers is UNKNOWN until K2's own text in the 003 key-map design is read.

## Questions Answered

- Navigation and discoverability: across the key maps in src/keys, the help panel, the palette and footer hints, which bindings are undiscoverable, conflicting or inconsistent for the same action across screens? Answered for the key table: F1 (PgUp hint with a dead key while typing) and F2 (Alt+T missing on Inbox) pass parts 1 to 4 of the bar. F4 strengthens R7 and F5 is held by K2. Part 5 is partial for F1 and F2 (the 004 records still need a search).

## Questions Remaining

- Chat screen send states (iteration 2).
- Inbox, answer flow, activity and routines (iteration 3).
- Layout robustness (iteration 4).
- Feedback and first run (iteration 5).
- Carried open items: the 004 decision-record history check for F1 and F2, the palette filter at `state/palette.rs:224` for the Inbox theme entry, and K2's exact scope.

## Ruled Out

- The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other.
- `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works.
- The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters.

## Dead Ends

- None this iteration.

## Edge Cases

- Ambiguous input: "same action bound differently" was read as the same key giving different outcomes (F4) or a global key missing from one screen's context (F2, F3), not as different keys for the same action.
- Contradictory evidence: K2 at decision-record line 1953 against the Help and Health Ctrl+C rows (F5), unresolved.
- Missing dependencies: the 004 chat UX redesign decision records were not read within this budget, so part 5 of the bar is partial for F1 and F2.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/{mod,shell,lists,overlay,chat,theme,health}.rs`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:72-118`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:184-230,315-324,452-461`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:436-450,545-573`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:74,103`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:2900-2915`, `tests/chat/flow.rs:1110-1125`, `tests/golden/keys.txt:15-16`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md:68,1094`
- `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:127,155,161,1953`
- `specs/system-skilled-bots/005-bots-refinement-research/research/research.md:102,142,170,175`
- `specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup/research/research.md:84,173`

## Assessment

- New information ratio: 0.80
- Questions addressed: navigation and discoverability
- Questions answered: navigation and discoverability

## Reflection

- What worked and why: dumping every row into one table, then reading the context-stack builder, showed that each screen state resolves against one context with no fallback. That turned "is this key bound here" into a mechanical check per context.
- What did not work and why: the 004 decision records were not reached within the budget, because the 003 record held the hits and took the history-check calls.
- What I would do differently: open the 004 decision records alongside 003 in the first history grep.

## Recommended Next Focus

Focus area 2, the chat screen: composer, sending and waiting states, errors and resend, scrolling and long messages, conversation switching, paste and external editor. Start with the resend notice key logic at `src/layout/chat.rs:170-190` against R1, and run the 004 decision-record history check for F1 and F2 in the same pass.
