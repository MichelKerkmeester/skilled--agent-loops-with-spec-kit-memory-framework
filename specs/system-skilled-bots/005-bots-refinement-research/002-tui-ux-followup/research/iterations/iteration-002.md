# Iteration 2: The chat screen, what happens to a sent line

## Focus

Focus area 2: the composer, sending and waiting states, errors and resend, conversation switching, paste and the external editor. The question is whether a user can always tell what happened to a line they sent, and whether R1 and R13 need extending. I read "what happened to a line" as the send's end state on screen: in the transcript, back in the draft, in the history, or named on the status row. Scrolling was covered by F1 in iteration 1 and is not repeated.

## Actions Taken

1. Read the send, queue, stop and close actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:712-784].
2. Read the whole send-result reducer and its restore helpers [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:872-1061] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1141-1161] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1272-1290].
3. Traced the history across a bot switch [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:291-308] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:411-422].
4. Read the notice row's key choice, its label and its action [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:168-190] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:490-494] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809].
5. Read the tests that cover a send ending while another conversation is shown [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3940-3981], then grepped the 003 and 004 decision records for refusal, resend and switch-away rows.

## Findings

### F3 (P1). "Enter sends it again" can send a different line to a different conversation

- **Failure:** the user sends "hi" to conversation A. While it runs they switch to conversation B, or to another bot, and start typing there. The send to A is refused. The text deliberately goes into no draft on B [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1147-1151]. The status line is still a `ChatSend` line, though, and the notice row offers the resend key whenever the focused draft is not blank [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:178-185]. Its label reads `Enter sends it again` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:493]. The key is a plain Enter [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809], so it sends B's own half-written draft into B. "It" is not the refused line. The same happens after an exit-1 run on A, because that path restores through the same helper [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-985].
- **Why the guard misses it:** the "goes into no draft there" rule is tested [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3962-3968], but the test checks only that the status row speaks. It never checks the key the notice row offers on B.
- **Smallest change:** draw `NoticeKey::Resend` only when the shown bot and conversation are the ones the failed send was for. Otherwise draw no key, as the typing-with-empty-draft branch already does. That needs the send's bot and conversation kept next to the status line. `ChatFailed` already holds them for the refused case [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1041-1046]. Add one assertion to the existing tx_06 test.
- **History:** the tx_06 rows chose "into no draft there" on purpose, and this change keeps that rule. No 003 or 004 decision-record row covers the notice key on another conversation. The 004 grep hit only Q191, which is about review rounds [SOURCE: specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md:49].

### F4 (P2). A refused line sent while another bot is shown leaves no copy anywhere

- **Failure:** a refused send keeps the line only in the shown conversation. The failed turn is set only when `here` is true [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1040-1047], and the draft is restored only when `here` is true [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1147-1151]. Its doc comment says the history still holds the line "on another conversation of the same bot" [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1137-1140]. On another bot, though, the first read replaces the history with that bot's transcript lines [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:291-308]. Going back re-seeds it from the original transcript, and the CLI appended nothing there. The only trace left is a status line such as `bots: chat --message exited 2: nothing appended`, the shape the test uses [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3948], which names neither the bot nor the text. A queued line behind it is dropped the same way. Its note names the bot but not the text [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1287-1290].
- **Why the guard misses it:** the tx_06 tests cover the other-bot case only for the queued line's note [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3902-3938]. No test switches bots, comes back and looks for the refused line.
- **Smallest change:** set `chat_view.failed` whether or not `here` is true. It already carries the bot and conversation, so on return the failed turn shows the text. `start_chat_send` already clears it for any other line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1109-1114]. [INFERENCE: this assumes the failed-turn drawer filters by the shown bot and conversation. Its comment says only the shown conversation keeps one, but I did not open the drawer. Verify it first. If it does not filter, the smaller change is to put the bot name in the refused line's status text, as the queued note does.]
- **History:** no decision-record row. This comes from the same tx_06 design as F3 and is not covered by it.

### Extends R1

R1's fix, exit 6 for `lost-claim` and `not drained`, removes the duplicate-resend case on the shown conversation. Because 6 sits in the `0 | 5 | 6` no-restore set [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980], R1 needs no screen change. It does not reach F3: a true exit-1 run failure still arms `Enter sends it again` on whatever conversation is shown.

### R13 unchanged

A quarantined send exits 1 through the same restore path, so R13's missing cause shows on the same notice row. This iteration found nothing that changes R13's evidence or its one-line fix.

### Held, not recommended

- **The failed line is joined to a draft typed during the wait with one space** [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1155-1159]. The failed-run draft uses the stash instead [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:448-456]. The join is deliberate and tested (`hi later` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3895]), and the failed turn above the composer shows the refused text on its own. No concrete misread is shown, so this is held.
- **The external editor** puts the whole file back and names a failure on the status row [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1240-1265]. A stop before saving restores the line with `stopped before it was sent` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:900-915]. Both say what happened, so there is nothing to fix.

## Ruled Out

- A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761].
- A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039].

## Dead Ends

- None.

## Edge Cases

- Ambiguous input: "what happened to a line" was read as the on-screen end state of one send. Bot-side outcomes, such as the reply carrying the quarantine cause, are R13's and are left there.
- Contradictory evidence: none.
- Missing dependencies: the failed-turn drawer was not opened, so F4's smallest change carries an inference marker.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:395-460,705-860,868-1061,1100-1161,1240-1290`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:285-308`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:165-190`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:96-110,490-496`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs:118-130`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:3895-4010`
- `specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/decision-record.md`, `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` (grep only)

## Assessment

- New information ratio: 0.75
- Questions addressed: the chat screen question
- Questions answered: the chat screen question. The answer is no: a line refused while another conversation or bot is shown can be mislabeled (F3) or lost (F4).

## Questions Answered

- Chat screen: across composer, sending and waiting states, errors and resend, scrolling, conversation switching, paste and external editor, can a user always tell what happened to a line they sent?

## Questions Remaining

- Inbox, answer flow, activity and routines screens.
- Layout robustness.
- Feedback and first run.

## Reflection

- What worked and why: reading the whole send-result reducer once, then following each `here` branch to its drawer and label, showed the gap between "the text is withheld" and "the key still says resend".
- What did not work and why: the decision-record grep is too lexical for rows that use other words. It found no hit, which is weak evidence of absence.
- What I would do differently: open the failed-turn drawer in the same pass as the reducer.

## Recommended Next Focus

Focus area 3: the inbox and answer flow, and the activity and routines screens. Start with R12's `is_open()` against `pending_answers` and R7's Esc draft loss on the answer panel, then the empty states and attention counts. First confirm that the chat failed-turn drawer filters by bot and conversation, which F4's smallest change depends on.
