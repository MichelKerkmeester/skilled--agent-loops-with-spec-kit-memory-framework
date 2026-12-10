# Iteration 8: Does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin?

## Focus
Frontier node F-2-007, second visit. Iteration 6 established that the screen reducer tests drive
only exit codes 0 and 1. This iteration audits the whole coverage ladder, all four layers that
could pin a chat-send drawn state, and checks which layer, if any, carries a non-1 outcome from a
real CLI result through the reducer to an asserted drawn notice. The node's third scope entry,
`tests/cli-chat.vitest.ts`, was read as the fourth layer.

## Findings
1. Four layers can pin a chat-send drawn state, and none of them feeds a non-1 failure outcome into the reducer and asserts the drawn notice. The reducer unit tests drive bodies 0 and 1 only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1714]. The integration drawing tests build only `Err(ChatError…)`, never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608]. The golden frame for a failed send hand-builds the state and pastes the notice text as a literal, so it never runs the reducer [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:203-210]. The pty layer, the only one that draws real terminal frames, hard-codes its scenario to success in all three shims [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:221,249,2898].
2. Correction to iteration 1's parked finding, scope narrowed. The parked reply row is not undrawn: `chat-parked.json` lands through `land_chat` into a golden frame named `Chat, parked with its item id` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:197-201]. What is uncovered is the send-outcome state, a parked outcome that also sets a `Source::ChatSend` notice. The parked frame has no `last_error` and the failed frame has exit 1, so the combined state has no frame at all [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:197-210].
3. The failed frame duplicates the CLI's sentence verbatim, so the two can drift while the frame stays green. The frame sets `text: "bots: chat --message exited 1: executor exited 1"` as a string literal rather than composing it from the CLI line, and nothing ties that literal to the CLI that prints it [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:206]. A wording change in the CLI leaves this frame passing while the real screen shows a different sentence, the same cross-language duplication shape iteration 2 found in the progress-step protocol, here with no shared fixture at all.
4. The pty shims append caller argv after their hard-coded scenario, so the ladder has a candidate path to a drawn failure that no case has taken [INFERENCE: based on .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:221 and 2898, where `'--fixture-scenario', 'ok'` precedes `...args`]. Whether a later flag wins depends on the fixture's parser, which this iteration did not read, so the override is recorded as unverified. No existing case passes a scenario, and no case asserts a drawn notice after a send exits.

## Ruled Out
- Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608].
- Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35].

## Dead Ends
- The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item.
- Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal.

## Edge Cases
- Ambiguous input: none. The node's scope named three files; the pty shims and golden frames are outside that list, so they were read as supporting evidence for the ladder question and are cited as such rather than as node scope.
- Contradictory evidence: resolved against iteration 1. Iteration 1 recorded parked as drawn only through a send-failure notice; the golden frames show the parked row is drawn from a payload. The corrected claim is in finding 2, and the iteration 1 file stands as written.
- Missing dependencies: none.
- Partial success: none. All four layers were read.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:221,249,2875-2905,2898
- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/support.rs:170-235
- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1714
- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35
- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/chat-parked.json
- .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts (searched for exit-code coverage, no code-literal hits)
- specs/system-skilled-bots/005-bots-refinement-research/research/lineages/c-screen-vibe/steer.md (absent; no ruling to apply)

## Assessment
- New information ratio: 0.63
- Questions addressed: does each drain outcome reach exactly one drawn screen state, and which states are pinned
- Questions answered: which of the four layers pins a chat-send drawn state, and that no layer carries a non-1 failure outcome through the reducer into a drawn assertion

## Reflection
- What worked and why: asking which layer *draws real frames from a real exit code* collapsed four test files into one question, and the pty shim's hard-coded `'ok'` answered it in one read. Fetching the fixture list first showed the parked row is covered, which corrected iteration 1 instead of repeating it.
- What did not work and why: grepping the CLI vitest file for numeric exit-code literals returned nothing, because the codes are not written as literals anywhere in that file. The search was the wrong shape for the question, and the layer descriptions in finding 1 are what carry the coverage claim instead.
- What I would do differently: read the pty shim's fixture parser in the same pass, so the override question in finding 4 closes as verified rather than unverified.

## Recommended Next Focus
Read the fixture parser behind `--fixture-scenario` to settle whether a case can override the shim's hard-coded `ok`, then draft the reducer test table over every chat-send outcome as the smallest change that closes finding 1. When the run reaches synthesis, cross-check the parked-notice and progress-protocol candidates against the 001, 003 and 004 decision records before any of them is proposed as work.
