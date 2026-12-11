# Iteration 3: Inbox, answer flow, activity and routines screens

## Focus

Focus area 3: attention cues, empty states, draft keeping and what a user must remember between screens, extending or challenging R7 (Esc drops a typed answer) and R12 (an answer in flight is drawn as waiting). The interpretation taken is the answer-panel lifecycle plus every count or mark that says "something waits on you". Activity and routines row layout beyond their empty and detail states is deferred to the layout iteration.

## Actions Taken

1. Re-opened R7 and R12 in the prior synthesis and checked both still stand in the current code.
2. Read the answer panel reducer (`update/overlay.rs`) for every path that drops the panel or its buffer, and the reply reducer (`update/answers.rs`) for what a refusal does when the panel is already closed.
3. Traced every caller of `is_open` and every needs-you count (tab bar, chat status line, next-waiting key, activity detail page).
4. Read the empty-state wording and the filter-miss branches on the three list screens.
5. History check: grepped the 001, 003 and 004 decision records for answer-panel, draft and needs-you-count rulings.

## Findings

1. **R7 still stands, unchanged.** `Action::Close` sets the overlay to `None` with no draft save [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87]. Esc closes the panel straight from the typing phase, because its row is gated only on `NotConfirming` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:149-157], and Ctrl+C maps to the same `Close` with no gate [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:298-306]. The draft save exists only on the next-waiting walk [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:334-342] and is restored on open [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:57-69].

2. **R7 extension (new): a typed answer that is sent, then refused after the panel closed, is lost too, and R7's smallest change does not cover it.** Closing while the answer is in flight is allowed by design ("The answer in flight still lands") [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87]. When the refusal arrives, `overlay_on_answered` returns at once if no panel is open [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:436-443], so the `Refused` phase that keeps the buffer for editing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:281-285] is never reached. The reply reducer receives the sent `text` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs:24-30] but on an error only writes the status line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs:59-64]. The user sees the refusal on the status bar, reopens the item, and gets an empty Idle panel. R7's fix ("save a non-empty typing buffer in Close") misses it, because by then the phase is `Sending`, and the walk's save also skips `Sending` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:336]. Smallest change: in the `Err` arm of `on_answered`, when no panel holds this item and the scope is `Once` with text that is not `approve` and not one of the item's options, push `(id, text)` into `answer_drafts`. One reducer test: type, send, Esc, deliver a refusal, reopen, expect Typing with the text.

3. **R12 still stands, and its smallest change is too narrow (extension).** `is_open` ignores `pending_answers` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54] while `waiting` honors it [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:41-47]. A third predicate, `open_count`, feeds the tab bar's Inbox count and also ignores `pending_answers` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs:145-153], [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs:193-216]. The chat status line's needs-you count, the Q186 addition, uses `waiting_items` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/chat_status.rs:75], [SOURCE: specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:44]. The concrete failure: with one answer in flight, the Chat tab draws Inbox `1` on the tab bar and no waiting count on the status line under the composer at the same moment, and Alt+N answers "nothing waits on you" [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:319-327]. `is_open` also feeds the activity detail page's waiting count and its open-item lookup [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:62-69], [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:127-134], so fixing `is_open` alone leaves the tab count disagreeing. Smallest change: make `attention::waiting` crate-visible and have `is_open` and `open_count` call it, so one predicate draws every needs-you cue. The existing attention test pushes a pending answer only to check where the next-waiting key lands [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/attention_tests.rs:151], so nothing pins the counts against each other. One test: one item pending, assert `open_count == waiting_items().len() == 0`.

4. **Empty states hold up (ruled out as a recommendation).** Each list has its own empty title and sentence [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:31-47], a failed read with no rows has its own note [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:50], and a filter that keeps nothing says "Nothing matches" rather than reading as empty on both the Empty and Stale panes [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/inbox.rs:260-275], [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/routines.rs:85-100].

5. **Observation, fails part 1 of the bar: the next-waiting jump clears the Inbox filter and leaves the user on the Inbox tab.** `open_waiting` clears `filters.inbox` and sets the Inbox tab with no record of the tab it came from [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:346-351]. The filter clear is deliberate and commented (a filter could hide the item), and no return-tab state exists anywhere in the crate. The chat draft is held in chat state, so nothing is lost, only a keypress back. Recorded as an observation, not a recommendation, because no lost work was shown.

## Ruled Out

- Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4).
- The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2).

## Dead Ends

- Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence.

## Edge Cases

- Ambiguous input: "draft keeping" read as the answer panel's typed text, not the chat composer, which iteration 2 covered.
- Contradictory evidence: three needs-you predicates disagree on an in-flight answer (finding 3). Both sides are cited, and `waiting` is better supported because the Q186 status line and the next-waiting key use it.
- Missing dependencies: none.
- Partial success: the activity and routines row layouts were not read beyond empty and detail states. They are deferred to the layout iteration.

## Questions Answered

- Inbox, answer flow, activity and routines screens: where do attention cues, empty states or draft keeping fail, and what must a user remember between screens?

## Questions Remaining

- Layout robustness under narrow and short terminals, resize, no-colour and ASCII fallbacks, wide and combining characters.
- Feedback and first run: loading, stale data, CLI failure and timeout states, first-run and health pages, wording against the CLI and the user guide.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:28-87,236-289,440-470`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs:24-66`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:318-357`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:140-160,280-310`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:38-81`, `state/attention.rs:41-64`, `state/status.rs:145-153`, `components/chat_status.rs:75`, `components/tab_bar.rs:193-216`, `components/detail_block.rs:62-134`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:31-53`, `screens/inbox.rs:249-280`, `screens/routines.rs:74-100`
- `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:44`, `003-open-items-closeout/decision-record.md` (no hit)

## Assessment

- New information ratio: 0.70
- Questions addressed: the inbox, answer flow, activity and routines question
- Questions answered: the same

## Reflection

- What worked and why: listing every caller of the predicate R12 names showed two more surfaces and a third predicate. The one-line fix R12 proposed would have left the tab count disagreeing with the status line.
- What did not work and why: the decision-record grep is lexical, so a ruling worded differently would be missed.
- What I would do differently: read `open_count`'s callers before `is_open`'s, because the count is the cue a user sees from every tab.

## Recommended Next Focus

Focus area 4, layout robustness: narrow and short terminals (`components/too_small.rs`), resize mid-answer (does `ask_shown` re-gate approve after a resize?), the ASCII and mono fallbacks in `style/ascii.rs`, and truncation of the inbox question and the answer panel's ask on wide or combining characters.
