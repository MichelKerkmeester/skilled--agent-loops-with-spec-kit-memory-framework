# Iteration 4: operator-visible friction already on record for the screen, routines and channels

## Focus

The three dealt frontier nodes (F-1-001, F-1-003, F-1-005) were answered in iterations 1 to 3, and the stop policy is max-iterations, so this iteration deepens the same share with the third source the topic names: the 015 deep-review findings and the 013 run results. Selected interpretation: only advisories an operator would see or feel on the terminal screen, in routine status or in a chat, and only inside this lineage's share. The CLI surface, approvals logic and memory and skills are frontier nodes F-1-002, F-1-004 and F-1-006, dealt to another lineage, and are not worked here.

## Actions Taken

1. Read `015-deep-review/review/review-report.md` in full.
2. Filtered `review/fix-ledger.md` for deferred rows whose file is in the bots-tui crate, a routine module or a channel or conversation module.
3. Read those findings' titles from `review/deep-review-findings-registry.json`.
4. Read the head of the 013 verdict files for the activity screen.

## Findings

1. The review left 123 P2 advisories deferred and names them "the starter for a later packet" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md:104]. Of the deferred rows in this lineage's share, eleven are things an operator sees on the terminal screen, and they have never been ranked by operator value. The rows below are the ones worth a build phase; the Rust style rows (F125 to F136) are not.
2. The approval overlay cuts a long question and long options to one line (F111) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:116]. This is the one place where the operator decides whether a bot may act, so a clipped question means approving text that was not read. It also weakens iteration 1's finding 5: any wider grant scope would be granted from a view that may hide the action. Wrapping the question and the options, with a scroll when they exceed the panel, has to land before any change to grant scopes.
3. The chat tab carries four deferred defects that make it feel unfinished: the composer never places the cursor, so typing draws no caret (F110) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:115]; the bot picker has no window, so the selection can leave the screen (F112) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:117]; the picker selects by row index, so a status read can change the bot `Enter` chooses (F107) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:112]; and changing the bot while a send is out draws the send under the other conversation (F106) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:111]. F107 and F106 can put a message, or its display, on the wrong bot.
4. Failure paths on the screen leave the operator without a next step. A timed-out answer draws no command to re-run it (F105) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:110], and a read cancelled at quit is classified as a timeout (F030) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:35]. The answer deadline is 30 seconds [SOURCE: .skilled/crates/bots-tui/src/cli.rs:78], so on a busy host the operator can press `y`, see a timeout and not know whether the answer landed.
5. The screen can show the wrong data for a moment. The first poll draws another checkout's activity rows until the status read lands (F109) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:114], and a payload object without its envelope key reads as an empty list (F108) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:113], so a contract break looks like "nothing to do".
6. Small and plain terminals are under-served. Between the size floor and the mockup size, the chat composer, the header flag and the active tab can be hidden (F113) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:118]; under `--ascii` the frame still draws non-ASCII separators, arrows, ellipsis and box borders (F114) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:119]; and the README's FLAGS section lists two of the five flags the binary parses (F041) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:46] [SOURCE: .skilled/crates/bots-tui/README.md:105].
7. Three deferred channel advisories are about who may act from a chat, which makes them more than polish: an actor removed from the roster keeps starting runs from a linked chat (F069) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:74]; a pending link code outlives unlink, so a chat can link to a channel just switched off (F082) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:87]; and the roster is read, changed and written with no lock (F080) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:85]. The Telegram inline keyboard is also unbounded in button count (F044) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:49]. F069 contradicts the link module's own rule that "only an actor it names may answer from a chat" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:7]: answers are gated, chat runs are not.
8. Two deferred advisories make status lie about a routine or a conversation: a grant install over a live schedule drops the job from its record and status reports the bot as not installed (F116) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:121], and a chat transcript loses an earlier unanswered message's no-reply marker as soon as any later bot reply lands (F028) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:33].
9. The 013 run itself recorded no screen friction: the activity and inbox scenarios BOT-040 and BOT-041 passed on all turns [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:2]. [INFERENCE: based on the scenarios asserting payload keys and exit codes, per the verdict text at verdicts-activity-screen.csv:2-3] The manual run checks contracts, not feel, so the review's P2 rows are the only recorded evidence of screen feel, and no scenario yet drives a long question, a small terminal or a mid-send bot switch.

## Questions Answered

- No new strategy question; this iteration adds recorded friction evidence under the three answered frontier questions.

## Questions Remaining

- Whether a failed run already notifies on failure one (iteration 2, finding 4).
- Whether the WhatsApp send path is live (iteration 3, finding 9).

## Ruled Out

- The Rust style advisories F125 to F136 as improvement opportunities: they change no operator outcome.
- Re-ranking advisories outside this lineage's share (CLI, approvals logic, memory, skills).

## Dead Ends

- The fix ledger carries no finding text, only the file and class; titles had to be read from the registry JSON.

## Edge Cases

- Ambiguous input: the next-focus slot read "All tracked questions are resolved"; the dispatcher's rule to run to the cap and broaden angles was followed, inside the dealt share.
- Contradictory evidence: F069 against the roster rule in `channel-link.ts`; recorded as finding 7, both sides cited.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md:1-140
- specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:33-121
- specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json
- specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:1-3
- .skilled/crates/bots-tui/src/cli.rs:78
- .skilled/crates/bots-tui/README.md:105
- .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:7

## Assessment

- New information ratio: 0.55
- Questions addressed: F-1-001, F-1-003, F-1-005 (deepening)
- Questions answered: none new

## Reflection

- What worked and why: filtering the fix ledger by file path. The ledger's one-row-per-finding shape made the share boundary a grep.
- What did not work and why: the ledger alone, because a deferred row holds no title.
- What I would do differently: start from the registry JSON and join the ledger line for the citation.

## Recommended Next Focus

Settle the two open inferences (first-failure notification path, WhatsApp send wiring) with narrow reads, then rank every opportunity from iterations 1 to 4 by value against cost for the synthesis.
