# Iteration 1: F-1-003 chat-turn outcomes, CLI exit code to screen state

## Focus

Frontier node F-1-003: which chat-turn outcomes does the Rust screen show wrongly, not at all, or force to the shell? This iteration traced one chat send from the CLI's outcome handling (`.skilled/bin/bots.cjs` `sendMessage`) through the drain's `DrainOutcome` enum to the screen's reducer (`bots-tui/src/update/chat.rs` `on_chat_sent`) and the child-exit mapping (`bots-tui/src/cli/write.rs`). Deferred to later iterations: what the screen draws for each state (`screens/chat.rs`), version skew and failed reads (Q11), and the daily-task gaps (Q12).

## Findings

1. A drain `retry` outcome ends the chat send with exit 1, which is the code the screen reads as a failed run. The drain puts the claim back in the inbox so a later pass runs it, so the line is saved and will run, yet the screen marks the run finished-failed and puts the text back in the composer; pressing Enter then appends the same prompt a second time and both copies run. `sendMessage` handles `ran`, `deferred`, `lost-claim` and "not drained" explicitly and lets every other outcome, including `retry`, fall through to `runFailure` [SOURCE: .skilled/bin/bots.cjs:1586-1588], while the drain documents the put-back as "in the inbox again, where this pass or a later one runs it once its retry time has come" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:604-607] and emits `outcome: 'retry'` with `ORPHANED_CLAIM_REASON` or `RECOVERED_CLAIM_REASON` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:632] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:652]. On the screen, exit 1 becomes `RunState::Failed` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:956-960] and any code outside `0 | 5 | 6` restores the draft as an unsent line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-988].

2. The same fall-through sends `lost-claim` to a different message than the state deserves: the CLI prints `bots: <requestId> lost-claim` and exits 1 [SOURCE: .skilled/bin/bots.cjs:1571-1573], but a lost claim means another process owns the claim for a request that was already appended to the conversation, so the line still runs. The screen then restores the draft as if nothing was sent. The `deferred` branch already models the honest case: it exits `waiting` (6) and the screen routes that code to `Source::ChatWaiting` instead of a failure [SOURCE: .skilled/bin/bots.cjs:1576-1578] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:992-996].

3. A `quarantined` drain outcome reaches the screen as a bare exit code, with the quarantine reason dropped. The CLI prints the appended reply when one exists and then returns `runFailure` without writing a `bots:` line of its own [SOURCE: .skilled/bin/bots.cjs:1580-1588] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:665] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:698]. The screen composes its notice from the first stderr line, which the progress-line filter has already removed, so the operator reads `bots: chat --message exited 1` with no cause [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:145-154] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:446-464].

4. A chat turn that parks on a question tells the operator to leave the screen for the shell. The CLI writes `bots: answer it with: bots answer <itemId> <text>` [SOURCE: .skilled/bin/bots.cjs:1584] and the screen copies the CLI's line verbatim into its status row, because the warning text is the CLI's first `bots: ` line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:328-333]. The screen already carries an answer flow of its own: `Action::NextNeedsYou` opens the next item that waits on an answer from any tab [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs:317-318], and the overlay owns answer, deny and grant [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The shell sentence is pinned by a test, so the current shape is asserted rather than incidental [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:231].

## Ruled Out

- Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred.
- Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position.

## Dead Ends

- None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved.

## Edge Cases

- Ambiguous input: F-1-003 bundles three plan questions (Q4, Q11, Q12). This iteration took the narrowest reading that needs no Rust drawing code, the CLI-to-screen outcome contract, and carried Q11 and Q12 forward.
- Contradictory evidence: none. The `deferred` branch and the `retry` fall-through disagree about what "saved but not run here" means, and that disagreement is recorded as finding 1 rather than resolved by assumption.
- Missing dependencies: none.
- Partial success: none. Four findings rested on read evidence in this iteration; no source failed.

## Sources Consulted

- `.skilled/bin/bots.cjs:1500-1590` (`sendMessage` append, enqueue, drain line handling, exit codes)
- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-48` (`EXIT_CODES`)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:93` (`DrainOutcome`), `:604-665` (claim put back, retry, quarantine), `:621`, `:632`, `:652`, `:694`, `:698`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:296-464` (progress filter, `cli_line`, exit mapping)
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:145-154` (`exit_line`)
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:868-1050` (`on_chat_sent`, draft restore)
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/mod.rs:317-318`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:220-232`

## Assessment

- New information ratio: 0.88
- Questions addressed: the F-1-003 chat-turn outcome half (plan Q4)
- Questions answered: none completely; the outcome taxonomy is mapped and four concrete failures are recorded

## Reflection

- What worked and why: reading the CLI's drain-line handling beside the screen's exit-code map put the two contracts side by side, which is what exposed the `retry` and `lost-claim` conflation. The `deferred` branch was the control that proved the CLI already knows the difference.
- What did not work and why: nothing failed; `grep` on `keys/` for the answer flow needed a second pass because the action is named `NextNeedsYou`, not `answer`.
- What I would do differently: start from the `DrainOutcome` enum and walk each member through the CLI and the screen in one pass, instead of starting at the CLI's `sendMessage`.

## Recommended Next Focus

Continue F-1-003 on what the screen draws once an outcome is recorded: the transcript rows, the failed turn and the waiting notice in `bots-tui/src/screens/chat.rs` and `bots-tui/src/state*.rs`, and whether a test pins the failed-turn row. Do not re-derive the exit-code taxonomy.
