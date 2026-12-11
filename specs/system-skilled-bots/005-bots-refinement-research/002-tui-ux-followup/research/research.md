# Skilled Bots Refinement Research: Terminal App and UX Follow-up

Five-iteration follow-up on the bots screen at `.skilled/skills/system-skilled-bots/runtime/bots-tui`. Prior state: `specs/system-skilled-bots/005-bots-refinement-research/research/research.md` (R1-R13, O1-O10) and `specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup/research/research.md` (R14-R19, O11-O12). Executor `cli-claude-code`, model `claude-opus-5-5`, effort medium, stop policy max-iterations. Read only: no screen code, mockup or doc changed.

---

## 1. Executive Summary

The screen's foundations hold. Resize, wide and combining characters, the approve gate after a resize, empty states, first-run wording and the stale flag each have one owner that measures live, and all were ruled out as defects. The gaps sit where one piece of state is read by several cues that disagree, or where a key or label outlives the context it was written for.

Seven new recommendations pass the five-part bar, R20 to R26:

- **R20:** after a send to conversation A fails while conversation B is shown, the notice row on B still reads `Enter sends it again`, and Enter sends B's own draft into B.
- **R21:** a typed answer that is sent, then refused after the panel was closed, is lost. R7's fix does not reach it.
- **R22:** three needs-you predicates disagree on an answer in flight, so R12's one-line fix would leave the tab-bar count wrong.
- **R23:** the transcript marker says `PgUp` while the composer is focused, and PgUp does nothing there.
- **R24:** the tab strip says `read 0s ago` above a tab whose read failed.
- **R25:** a line refused while another bot is shown leaves no copy anywhere, and the status line names neither the bot nor the text.
- **R26:** Alt+T opens the theme list on every tab but Inbox.

R1 and R13 stand unchanged. R7 stands and gains a cause and an extension (R21). R12 stands with a widened fix (R22).

## 2. Research Question and Scope

Read the terminal app as a whole in five focus areas, one per iteration: navigation and discoverability, the chat screen, the inbox and answer flow with the activity and routines screens, layout robustness, and feedback and first run. Challenge or extend the prior screen-side items R1, R7, R12, R13, O3, O9 and O11. Every recommendation passes five checks:

1. a concrete failure a user hits, not a taste preference;
2. `path:line` evidence;
3. why the existing guard or test misses it;
4. the smallest change;
5. a history check against the 004 chat UX redesign and the 001, 003 and 004 decision records.

## 3. Answer Overview

| Area | Verdict | Key evidence |
|---|---|---|
| Navigation and discoverability | Two dead keys: PgUp while typing, Alt+T on Inbox | `scroll_marker.rs:74`, `context.rs:101-106`, `keys/chat.rs:38-47`, `keys/shell.rs:137-141` |
| Chat screen, fate of a sent line | No: a send that fails while another conversation or bot is shown is mislabeled or lost | `layout/chat.rs:178-185`, `update/chat.rs:1040-1047,1147-1151` |
| Inbox, answer flow, activity, routines | Typed answer lost after a closed-panel refusal; needs-you counts disagree; empty states hold | `update/overlay.rs:82-87,436-443`, `answers.rs:59-64`, `state/status.rs:145-153` |
| Layout robustness | Holds for resize, wide characters and the approve gate; narrow and ASCII cases kept as observations | `layout/overlay.rs:485-500`, `text/mod.rs:64-89`, `style/ascii.rs:36-42` |
| Feedback and first run | Read label contradicts a failed tab; first-run wording and stale flag hold | `components/header.rs:189-198`, `first_run.rs:93-98`, `header.rs:104-117` |
| R1 | Stands; needs no screen change; does not reach R20 | `update/chat.rs:980` |
| R7 | Stands; Esc is safe on Chat and lossy in the answer panel; extended by R21 | `keys/chat.rs:164`, `keys/overlay.rs:149-157` |
| R12 | Stands; fix too narrow; widened by R22 | `inbox_row.rs:52-54`, `attention.rs:43-47`, `state/status.rs:145-153` |
| R13 | Unchanged | `update/chat.rs:980-985` |

## 4. Method and Evidence Limits

Each of the five iterations covered one focus area and verified cleanly with narrative, route proof and delta. Dispatch times ran 202 to 237 seconds. The orchestrator re-opened the cited lines for every recommendation (section 18), and corrected one smallest change (R25). Nothing was run against a live screen. The decision-record history checks were lexical greps, so a ruling worded differently could have been missed. A miss is weak evidence of absence, and each recommendation says so where it applies.

## 5. Navigation and Discoverability

Each screen state resolves its keys against one context stack with no fallback [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:100-107]. That turns "is this key live here" into a mechanical check per context. Two keys fail it: PgUp with a focused composer (R23) and Alt+T on Inbox (R26).

Esc while typing keeps the draft on Chat [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:164] and drops the typed answer in the answer panel, whose `Esc close` row is gated only on `NotConfirming` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:149-157]. A user trained by Chat that Esc is safe walks into R7. That raises R7's priority without changing its fix.

The composer has no Alt+S, Alt+T or Ctrl+P row, so health, themes and the command menu need Esc first. `Esc leave` and `? every key` point the way out, so this stays an observation (O17).

## 6. The Chat Screen

A second send cannot race the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued. A queued line behind a failed send is put back, never sent out of order. The external editor and a stop before saving both say what happened.

The gap is a send that ends while another conversation or bot is shown. The refused text is deliberately kept out of that conversation's draft [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1136-1152], but the notice row still offers the resend key (R20). On another bot the line is gone everywhere (R25).

R1's exit-6 fix lands in the `0 | 5 | 6` no-restore set [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980], so it needs no screen change. It does not reach R20, because a true exit-1 failure still arms the resend key on whatever conversation is shown. R13's missing cause shows on the same notice row and is unchanged.

## 7. Inbox, Answer Flow, Activity and Routines

Empty states hold: each list has its own empty title, a failed read with no rows has its own note, and a filter that keeps nothing says "Nothing matches" [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:31-50]. An answer error is never invisible, because `last_error` takes the line on every tab.

R7 still stands: `Action::Close` drops the overlay with no draft save [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87]. Closing while an answer is in flight is allowed by design, and a refusal that arrives after the close loses the typed text (R21).

R12 still stands, and the predicate it names has two siblings: `open_count` feeds the tab bar and also ignores `pending_answers`, while the chat status line and the next-waiting key use `waiting` (R22).

The next-waiting jump clears the Inbox filter and leaves the user on Inbox with no return tab. The clear is deliberate and nothing is lost, so this stays an observation (O19).

## 8. Layout Robustness

Ruled out on code:

- **Resize mid-answer:** `ask_shown` recomputes from the current size on every key and the approve key checks it at press time [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:485-500] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:101-106].
- **Wide and combining characters:** `clip` walks by display width and never splits a double-width character [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs:64-89]; `wrap_draft` and `draft_caret` measure by `UnicodeWidthChar`.
- **ASCII status marks:** each site picks its own stand-in, so `!` and `+` do not collide.

Kept as observations: the narrow-screen cut of a failure line (O13), the short-body chat failure losing its key (O14), `--ascii` replacing a user's own non-ASCII letters (O15) and the too-small line naming no size (O16).

## 9. Feedback and First Run

The first-run index row matches the user guide [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs:93-98], and the status bar's stale flag puts `status failed` ahead of the stale age [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:104-117]. Both hold.

The tab strip's read label is the gap (R24). It also extends the prior O9: the one failure frame the design pins carries the contradiction [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:543-546], so a golden frame built from it would pin the bug.

The no-rows error page names no recovery key, the error page keeps one stderr line, and two prefixes name pane failures. Each is held as an observation (O20 to O22).

## 10. Challenges to Prior Screen-Side Items

- **R1:** stands. No screen change needed; it does not reach R20.
- **R7:** stands. Gains a cause (the Esc inconsistency with Chat) and an extension (R21) its fix does not cover.
- **R12:** stands. Its smallest change is too narrow; R22 replaces it.
- **R13:** unchanged.
- **O3:** unchanged; no new evidence.
- **O9:** extended. The pinned failure mockup carries R24's contradiction.
- **O11:** unchanged. A scenario seam would let one pty case pin R20's notice key.

## 11. Recommendations

These extend the list from R20. They are ranked by severity (a wrong send, then lost input, then a misleading cue), then by how often an ordinary path hits them, then by change size. Each one passed the orchestrator's re-read (section 18).

### R20. Offer the resend key only on the conversation the failed send was for

- **Failure:** the user sends "hi" to conversation A, switches to conversation B (or another bot) and starts typing. The send to A is refused or exits 1. B's notice row reads `Enter sends it again`. Enter sends B's own half-written draft into B, which is neither "it" nor the conversation it was written for.
- **Evidence:** `chat_notice` returns `NoticeKey::Resend` for any `Source::ChatSend` line once the draft is not blank, with no check on the bot or conversation [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:176-185]. The label is `Enter sends it again` while typing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:490-494]. The refused text is kept out of B's draft on purpose [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1136-1152].
- **Why the guard misses it:** the tx_06 test asserts that B's draft stays clean and that the status row speaks, never which key the notice row offers [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3962-3968].
- **Smallest change:** keep the failed send's bot and conversation beside the status line, and draw `NoticeKey::Resend` only when they match the shown ones; otherwise draw no key, as the empty-draft branch already does. Add one assertion to the tx_06 test.
- **History:** the tx_06 rule "into no draft there" stays. No 003 or 004 row covers the notice key on another conversation; the 004 grep hit only Q191, about review rounds.

### R21. Keep a typed answer that is refused after the panel closed

- **Failure:** the user types an answer, sends it, and presses Esc while it is in flight. The answer is refused. The status bar shows the refusal; reopening the item shows an empty Idle panel. The typed text is gone.
- **Evidence:** `Action::Close` leaves the pending answer in flight [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87]. `overlay_on_answered` returns at once when no panel is open [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:436-443], so the `Refused` phase that keeps the buffer is never reached. `on_answered` receives the sent `text` but on an error only writes the status line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/answers.rs:24-64].
- **Why the guard misses it:** R7's fix saves a typing buffer on close, but here the phase is `Sending`. The next-waiting walk's save skips `Sending` too [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:334-342].
- **Smallest change:** in the `Err` arm of `on_answered`, when no open panel holds this item and the answer is a typed one (scope `Once`, text not `approve` and not one of the item's options), push `(id, text)` into `answer_drafts`. One reducer test: type, send, Esc, deliver a refusal, reopen, expect Typing with the text. Ship with R7.
- **History:** no 001, 003 or 004 ruling on answer drafts was found (lexical grep).

### R22. Draw every needs-you cue from one predicate (widens R12)

- **Failure:** with one answer in flight, the Chat tab draws Inbox `1` on the tab bar and no waiting count on the status line under the composer at the same moment, and Alt+N says nothing waits.
- **Evidence:** `is_open` ignores `pending_answers` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs:51-54]. `open_count`, which feeds the tab bar, ignores it too [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs:145-153] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs:193]. `waiting` honors it [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:43-47] and feeds the chat status line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/chat_status.rs:75].
- **Why the guard misses it:** the attention test pushes a pending answer only to check where the next-waiting key lands; nothing pins the counts against each other. R12's fix touches `is_open` alone and would leave the tab bar disagreeing.
- **Smallest change:** make `attention::waiting` crate-visible and have `is_open` and `open_count` call it. One test: one item pending, assert `open_count == waiting_items().len() == 0`. This replaces R12's smallest change.
- **History:** Q186 in the 004 chat UX redesign added the needs-you count to the chat status line [SOURCE: specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:44] and names no predicate. No ruling on which predicate the counts use was found.

### R23. Let PgUp and PgDn scroll the transcript while the composer is focused

- **Failure:** a user typing a reply sees `↑ 12 lines above · PgUp`, presses PgUp to reread the message they are answering, and nothing moves.
- **Evidence:** the marker draws `· PgUp` with no mode check [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:73-75] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:553-557]. A focused composer resolves against `Chat` alone [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:103-106]. PgUp and PgDn rows exist only for `Main` on the Chat tab [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:38-56], and an unresolved key does nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:446-449].
- **Why the guard misses it:** every PgUp chat test leaves typing mode first [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:2903-2911], and the golden key table pins PgUp only for `Main`, `Help` and `List`. The code already knows the gap: the transcript search remaps exactly these keys from a focused composer [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:186-203].
- **Smallest change:** two `Chat` rows, PageUp and PageDown under `[Typing]`, that scroll the way the search remap does and leave the draft untouched. PgUp and PgDn bind nothing in the composer today, so nothing is taken away.
- **History:** 003 Q091 concerns page distance and Q125 the typing footer; neither covers typing-mode scrolling. The 004 records were grepped lexically with no hit.

### R24. Date the read label from the visible tab's own read

- **Failure:** the Activity read fails while the status read succeeds. The tab strip says `read 0s ago` above a page that says `No rows yet. The last read failed.` On Inbox and Routines the label never reflects their reads at all.
- **Evidence:** `read_label` takes the newest of `activity.last_ok_at` and `status.last_ok_at` only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:189-198]. The empty page's failed-read note is at [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:50]. The mockups draw this pairing for Activity and Inbox [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:543-546] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:847-850].
- **Why the guard misses it:** the label tests assert success states only, and a golden frame built from the mockup would pin the contradiction.
- **Smallest change:** take the age from the visible tab's own last good read, or leave the label empty while that tab's last read failed.
- **History:** a grep of every `decision-record.md` under `specs/system-skilled-bots` for the read label found no ruling (lexical).

### R25. Name the bot and the line when a send is refused on a bot that is not shown

- **Failure:** the user sends a line to bot X, switches to bot Y, and the send is refused. X's history is replaced by Y's on the first read and re-seeded from the transcript on return, where the CLI appended nothing. The only trace is a status line such as `bots: chat --message exited 2: nothing appended`, which names neither the bot nor the text.
- **Evidence:** the failed turn and the draft restore both require `here` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1040-1050] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1147-1151]. The other bot's read replaces the history [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:291-308]. The queued line's note already names the bot, but not the text [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1287-1290].
- **Why the guard misses it:** the tx_06 tests cover the other-bot case only for the queued line's note; none switches bots, comes back and looks for the refused line.
- **Smallest change (orchestrator-corrected):** when `here` is false, write the refusal's status line as `<bot>: not sent: <first words of the line>: <reason>`, so the text survives on screen long enough to retype. The leaf proposed setting `chat_view.failed` regardless of `here`. That does not work: `drop_stale_failed_turn` clears any failed turn whose bot or conversation is not the shown one [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:88-97].
- **History:** no decision-record row; same tx_06 design as R20.

### R26. Bind Alt+T on the Inbox tab

- **Failure:** a user who learned `Alt+T theme` on Activity, Routines or Chat presses it on Inbox and nothing happens. The command menu opened from Inbox has no theme entry either.
- **Evidence:** only `Main` binds Alt+T [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:137-141]. Inbox resolves against `[Inbox, List]` with no `Main` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/context.rs:101]. The menu lists keys from the same stack [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:221-226].
- **Why the guard misses it:** help lists the rows of the stack it was opened from, so on Inbox it agrees with the dead key, and `keys/tests.rs` has no theme assertion.
- **Smallest change:** one `Inbox` row for `Alt('t')` mirroring `shell.rs:137`.
- **History:** 003 Q119 covers theme colour and Esc-restore only. No 004 row found.

### Observations

- **O13:** on a narrow screen a failure line keeps its `bots-ui: ... did not start:` prefix and loses its cause, because the status bar draws the first line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:35-41] and the builders put the cause last [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs:387]. Which call clips the bar row was not read, so the head-keeping cut is inference.
- **O14:** on a short body the chat failure moves to the status row, which carries no key [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:165-171]. Whether the footer still names the resend key there was not checked.
- **O15:** `--ascii` replaces every non-ASCII symbol outside its table with `?` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs:36-42], so `café` reads `caf?` and a CJK or emoji chat line becomes `?`s. The guide states the rule [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:1478] but not that it reaches the user's own text, and the usage line lists `[--ascii]` with no meaning [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:591]. A guide sentence pointing such users at `--mono` would fit. Not a recommendation: the replacement is a deliberate contract, and no 004 history check ran.
- **O16:** below the 24x8 floor the screen draws `Too small · Ctrl+D exit` with no size [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs:22-29]. Low severity, because few users see it.
- **O17:** the focused composer has no Alt+S, Alt+T or Ctrl+P row; `Esc leave` and `? every key` show the way out.
- **O18:** Ctrl+C closes Help, Health, the palette, the panel and the picker but not the theme list or the detail. 003 K2 says Ctrl+C stays unbound in the new modes [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:1953]; whether K2 meant Help and Health is UNKNOWN.
- **O19:** the next-waiting jump clears the Inbox filter and keeps no return tab [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:346-351]. Deliberate; nothing is lost.
- **O20:** the error page keeps the first stderr line only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:145-152]. Whether any read verb prints its fix on a second line is UNKNOWN.
- **O21:** the no-rows error page shows no recovery key; `r refresh` sits on the help line only. Held, because the poll re-reads on its own.
- **O22:** a timeout reads `bots-ui: {verb} timed out after 10s` while an exit reads `bots: {call} exited {code}: ...`. Two speakers for one pane failure; it matters only through O13's width cost.

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|---|---|---|---|
| Re-gating approve after a resize | `ask_shown` is recomputed at press time | `layout/overlay.rs:485-500`, `update/overlay.rs:101-106` | 4 |
| A width fix for wide or combining characters | `clip`, `wrap_draft` and the caret already measure display width | `text/mod.rs:64-89`, `text/draft.rs:90-111` | 4 |
| Changing the ASCII last pass | It is the documented no-high-byte contract; the fix, if any, is a guide sentence (O15) | `style/ascii.rs:11-15` | 4 |
| Reworking empty states | Each list, failed read and filter miss already has its own line | `empty_state.rs:31-50`, `screens/inbox.rs:260-275` | 3 |
| Ctrl+C on the theme list and detail | Held by 003 K2 | `003 decision-record.md:1953` | 1 |
| Setting the failed turn regardless of `here` (R25 as first proposed) | `drop_stale_failed_turn` clears it on the next view change | `update/mod.rs:88-97` | 2, orchestrator |
| A guard against a second send racing the first | `SendText` refuses while a send is out; one line can queue | `update/chat.rs:717-719,756-761` | 2 |
| Joining the refused line to a draft typed during the wait differently | Deliberate and tested (`hi later`) | `tests/chat.rs:3895` | 2 |
| Treating the `t` and `d` keys as conflicts | Different contexts, different drawn labels | `keys/chat.rs`, `keys/lists.rs` | 1 |
| First-run wording changes | The checklist matches the user guide | `first_run.rs:93-98`, `USER-GUIDE.md:1246` | 5 |
| Changing the stale flag | It reports the status read honestly | `header.rs:104-117` | 5 |

## Divergence Map

No pivots ran and no direction saturated. Each iteration answered its own strategy question, five of five. The convergence graph recorded a source-diversity blocker on two questions, which the max-iterations stop policy overrides. Carried forward: the multi-line stderr check (O20), the footer on a short body (O14), the bar-row clip call (O13) and K2's scope (O18).

## 12. Open Questions

1. Does any read verb print its fix on a second stderr line? A grep of `.skilled/bin/bots.cjs` for multi-line stderr writes on the read verbs settles O20.
2. On a short body, does the footer still name the resend key (O14)?
3. Which call clips the status bar row, and does it keep the head (O13)?
4. Did 003 K2 mean Help and Health as "new modes" (O18)?
5. Was any of R20 to R26 ruled on in a 004 decision under other wording? Every history check here was lexical.

## 13. Decision Record Alignment

Nothing here reopens a decision:

- **R20** keeps the tx_06 rule that a refused line goes into no other draft.
- **R21** keeps "the answer in flight still lands" on close.
- **R22** keeps Q186's chat-status count and makes the other counts agree with it.
- **R23** adds rows to the help line and leaves Q125's typing footer as it is.
- **O18** follows 003 K2.

## 14. Implementation Order and Observable Checks

1. **R20 and R25** in one chat pass. The tx_06 test asserts no resend key on B; a refusal on another bot leaves a status line naming that bot and the line's first words.
2. **R21 with R7.** A reducer test closes while sending, delivers a refusal and reopens in Typing with the text.
3. **R22, replacing R12's fix.** One pending item: `open_count == waiting_items().len() == 0`.
4. **R23 and R26** as one key-table pass. A typing-mode PgUp scrolls the transcript; Alt+T on Inbox opens the theme list.
5. **R24.** With a failed Activity read and a good status read, the label on Activity is empty or dated from Activity's own read.

## 15. Evidence Boundaries

Every recommendation's code anchors were re-opened by the orchestrator. R25's smallest change is the orchestrator's correction, not the leaf's. O13, O14 and O20 rest on an unread step each. Nothing was run against a live screen, and no golden frame was regenerated.

## 16. Workflow and Scope Notes

This run lives in child phase `002-tui-ux-followup` of the phase parent `005-bots-refinement-research`. Every `dispatch-iteration.cjs` call set `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` inline, the documented operator switch for an intentional host-session dispatch (`deep-research/references/protocol/loop-protocol.md:315`), which relaxes only the ancestry and env layers. No dispatch was refused.

The run departs from the workflow defaults in two ways:

- **Timeout:** the executor timeout was set to 1800 seconds instead of the default 900.
- **Duration budget:** `maxDurationMinutes` was set to 240 instead of the default 120.

Neither limit was approached.

## 17. References

- Prior syntheses: `specs/system-skilled-bots/005-bots-refinement-research/research/research.md`, `specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup/research/research.md`
- Iterations: `research/iterations/iteration-001.md` to `iteration-005.md`
- Registry and resource map: `research/findings-registry.json`, `research/resource-map.md`

## 18. Orchestrator Verification

| Claim | File opened | Result |
|---|---|---|
| R20: resend key offered on any conversation | `layout/chat.rs:165-190`, `state/chat.rs:488-497`, `update/chat.rs:1136-1161`, `tests/chat.rs:3960-3968` | Confirmed: no bot or conversation check before `NoticeKey::Resend`; the test asserts the draft and the status row only |
| R21: refusal after close drops the text | `update/overlay.rs:80-88,434-444`, `update/answers.rs:22-66` | Confirmed: early return with no panel; the `Err` arm writes only `last_error` |
| R22: three predicates disagree | `inbox_row.rs:48-55`, `attention.rs:38-48`, `state/status.rs:143-155`, `tab_bar.rs:193`, `chat_status.rs:75` | Confirmed |
| R23: marker says PgUp, key dead while typing | `scroll_marker.rs:70-105`, `layout/chat.rs:548-557`, `context.rs:95-107`, `keys/chat.rs:36-56`, `update/mod.rs:428-451`, `update/chat.rs:184-204` | Confirmed: no `Chat` PageUp row; the marker has no mode check |
| R24: label ignores the visible tab's failure | `header.rs:180-199` | Confirmed: only activity and status `last_ok_at` feed it |
| R25: refused line lost on another bot | `update/chat.rs:1030-1050,1136-1152`, `layout/chat.rs:144-151`, `update/mod.rs:84-98` | Failure confirmed; the leaf's fix refuted by `drop_stale_failed_turn`, smallest change corrected |
| R26: Alt+T missing on Inbox and its menu | `keys/shell.rs:135-141`, `context.rs:101`, `state/palette.rs:215-235` | Confirmed: one `Alt('t')` row, `Main` only; the menu filters by the same stack |
| O15: ASCII pass hits user text | `style/ascii.rs:30-44`, `lib.rs:589-592`, `USER-GUIDE.md:1470-1480` | Confirmed; the guide states the rule without naming user text |

## Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 5
- Questions answered: 5 / 5
- Remaining questions: 0
- Last 3 iteration summaries: run 3: inbox, answer flow, activity and routines (0.70); run 4: layout robustness (0.60); run 5: feedback and first run (0.55)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
