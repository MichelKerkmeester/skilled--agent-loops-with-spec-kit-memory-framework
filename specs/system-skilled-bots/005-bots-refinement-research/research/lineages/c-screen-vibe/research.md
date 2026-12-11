# Deep Research Synthesis: Lineage C (screen, chat and architecture)

Run facts: 9 iterations, 25 findings, 4 of 4 key questions answered, 0 open questions,
0 corruption events, stop reason `maxIterationsReached`. Evidence is repository-only, and every
recommendation below names a failure, its path and line, why today's design does not cover it, and
the smallest change that closes it. Decisions in the 001, 003 and 004 records were not reopened,
and the reason each candidate does not reopen one is stated where it matters.

## Ranked recommendations

### R1. Esc throws away an answer the operator already typed
- Failure: typing an answer, pressing Esc and opening the item again loses the text, so a long answer has to be retyped.
- Evidence: the close action clears the overlay and its buffer [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:82-87]. `answer_drafts` is written in one place only, the next-waiting walk [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:333-341], and the restore path that would bring the text back already exists [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:57-63]. The one close test closes while the answer is in flight, not while typing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:979-1015].
- Why not enough: the retention exists for the walk and was never applied to the close, so the same buffer that survives one flow dies in the other, and no test pins the typing case.
- Smallest change: in the close action, push a non-empty typing buffer into `answer_drafts` for that item, exactly as the walk does, and add one reducer test that closes while typing and reopens.
- Severity: P2.

### R2. A queued or lost send is drawn as a failed run, and can be sent twice
- Failure: the CLI exits 1 for the `retry` and `lost-claim` drain outcomes, which is the code the screen reads as failure, so the screen restores the draft of a line that is already queued and the next Enter sends it again.
- Evidence: the drain outcome map treats `deferred` as its own success branch, which proves the CLI already knows the difference [SOURCE: .skilled/bin/bots.cjs], while `retry` and `lost-claim` fall through to exit 1 and the screen keys failure on that code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs].
- Why not enough: a non-zero exit carries one meaning on the screen and several in the CLI, and the conflation is only visible where the two meet.
- Smallest change: give the two outcomes distinct failure classes in the CLI result the screen already parses, and map "queued, retrying" to a waiting state rather than to a failure notice.
- Severity: P2.

### R3. A quarantined send drops its reason
- Failure: the CLI prints the quarantine reply and then exits 1 without a `bots:` line, so the screen composes only `bots: chat --message exited 1` and the operator never sees why the message was quarantined.
- Evidence: the outcome branch prints and exits 1 [SOURCE: .skilled/bin/bots.cjs], and the screen builds the notice from the exit code alone when the reason line is absent [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs].
- Why not enough: the reason is the only actionable part of the outcome, and it is printed to a stream the screen does not keep.
- Smallest change: print the `bots:` reason line on the quarantine branch, as the other branches do.
- Severity: P2.

### R4. The parked notice names a shell verb and offers an inert key
- Failure: after a chat turn parks, the drawn notice copies `bots: answer it with: bots answer <itemId> <text>` and offers `NoticeKey::Resend`, a synthetic Enter that does nothing on an empty draft, while the screen's own key, `Alt+N`, appears only on the help line.
- Evidence: the notice is composed from the CLI sentence [SOURCE: .skilled/bin/bots.cjs], the resend key is drawn on the notice [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs], and `Alt+N` is bound to `Action::NextNeedsYou` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:526-534] and dispatched to `open_next_waiting` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029].
- Why not enough: the one surface that knows an answer is wanted points at a shell command, and the key that works is drawn where the parked operator is not looking. The decision records carry no row about this notice, and the `bots answer` sentence is 001 ADR-001's own design [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:72-75], so the fix is screen text, not CLI wording.
- Smallest change: name `Alt+N` in the parked notice and drop the resend affordance from that state.
- Severity: P2.
- Caveat from iteration 9: the landing the key opens is on the Inbox tab by design, and its own doc comment calls it the shared landing for every answer entry [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/lists.rs:331-333]. The cost of leaving the conversation is not a defect to fix here.

### R5. The payload version gate is one-sided
- Failure: a screen older than the CLI is refused with both numbers, but a screen newer than its CLI passes the gate and then fails somewhere inside the parse with a less useful message.
- Evidence: the check refuses only a payload newer than the build [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57].
- Why not enough: the asymmetry is deliberate for the too-new case and unstated for the too-old one, so one direction of skew carries a diagnosis and the other does not.
- Smallest change: refuse a payload version below the minimum the build supports with the same two-number message. Note the recorded negative: a version handshake does exist, so this is one branch, not a new mechanism.
- Severity: P2.

### R6. A read that passes its bound gets no second attempt
- Failure: a slow host draws a read failure on every read, and every read pays interpreter start-up inside a single 10 s constant.
- Evidence: the bound is one constant and the failure has one outcome [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli].
- Why not enough: the constant has to cover node plus tsx boot on a loaded machine, and there is no retry to absorb the tail.
- Smallest change: one retry on the same read before the failure is drawn. Tuning the constant is not the fix, because it moves the failure rather than absorbing it.
- Severity: P2.

### R7. The progress line is a cross-language protocol with no shared fixture
- Failure: a change to the CLI's step vocabulary silently turns the progress line into the drawn warning, because the two copies must be edited together and nothing checks them.
- Evidence: the CLI's `SEND_STEPS` and the screen's `progress_step` are separate lists with no shared fixture under the runtime test tree.
- Why not enough: the contract is real, it crosses the language seam, and its only enforcement is a human editing both sides.
- Smallest change: one fixture file listing the steps, read by the screen's test and the CLI's test.
- Severity: P3.

### R8. The send outcome map exists twice with no owner
- Failure: a new outcome, or a renumbered code, is applied in one copy and not the other, and nothing fails.
- Evidence: the map is inline in the CLI's `sendMessage` and a separate `match` in the screen's writer.
- Why not enough: neither copy is the source of truth and no test pins the pairing.
- Smallest change: a test table that runs every outcome code through the screen reducer, which is also the cheapest fix for R9.
- Severity: P3.

### R9. No test layer draws a real non-1 chat-send outcome
- Failure: the states an operator sees after a queued, lost, quarantined or parked send are unpinned, and the four layers that could pin them each stop short.
- Evidence: the reducer tests drive codes 0 and 1 only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1714], the drawing tests build `Err` only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608], the failed golden frame hand-builds its state and pastes the CLI sentence as a literal [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:203-210], and all three pty shims hard-code `--fixture-scenario ok` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:221,249,2898].
- Why not enough: the layer that draws real frames cannot produce a failure, so the drawn failure states are asserted nowhere, and the one frame that shows a failed send would stay green through a CLI wording change.
- Smallest change: the reducer test table in R8. Leave the pty plumbing alone, because it costs more than it proves here.
- Severity: P3.

### R10. A path-shaped leading token is refused where the screen teaches it as a file sigil
- Failure: a message that begins with `@some/path` is refused as `bot-unknown` before it is appended, while the screen's `@` picker teaches `@` as the file sigil and consumes its own `@`.
- Evidence: the address parse refuses a token that matches no bot id [SOURCE: .skilled/bin/bots.cjs], the picker consumes the sigil, and no test covers a path-shaped token.
- Why not enough: the two surfaces assign different meanings to the same sigil, and only one of them is tested.
- Smallest change: one test that pins the refusal message, and wording that names the rule, so the next reader sees the collision without reading both implementations.
- Severity: P3.

## Direction checks that found no defect
- Transport drift on retry, dedupe and failed-send classification: none. All four transports attach `retryable` and `retryAfterMs`, and `channel-queue` is the only retry policy. Do not propose a per-transport retry.
- The skew handshake exists. A payload newer than the build is refused with both numbers on every JSON surface.
- Slash-starting lines are correct as built: the screen always sends `--message`, which is the behaviour the CLI's help documents.
- The `deferredNotice` sentences are not load-bearing: the screen keys its waiting state on exit code 6, not on the sentence.
- The failed-turn row is pinned twice, in the reducer and in the drawing tests.
- The help footer is not an adequate notice: it is drawn on the help line, not the standing footer.
- The shared Inbox landing for answers is intended design, documented in code (see R4's caveat).

## What was not verified
- Whether a pty case can override a shim's hard-coded scenario depends on the fixture's argument parser, which no iteration read. If it can, one pty case could pin a drawn failure cheaply, which would change R9's smallest change.
- Signal's prose-based rate-limit classification has no test and no 429 case exists anywhere in the conformance suite. This is recorded as a gap, not as a defect, because no evidence shows the classification failing.
- No recommendation here was executed or benchmarked. Every "smallest change" is a proposal from reading, not a patch.

## Sources
Iteration files `iterations/iteration-001.md` through `iteration-009.md` hold the per-iteration
citations, and `findings-registry.json` holds the 25 findings with their source lists. The run's
state log `deep-research-state.jsonl` holds the append-gateway receipts, and
`deep-research-dashboard.md` holds the coverage view.
