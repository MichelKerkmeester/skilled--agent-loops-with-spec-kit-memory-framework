# Iteration 3: Frontier node F-1-005 — clock-dependent tests and live paths without a stand-in

## Focus

Frontier node F-1-005 at depth 1, same scope. This visit takes the test half (plan Q19 and Q20): which tests lean on the clock or machine load, whether an injected clock already exists nearby, and which playbook classes have no automated or recorded stand-in. It closes the node together with iteration 2's documentation half.

The iteration searched `runtime/tests` for real-time assertions and sleeps, read the four load-sensitive ones, checked the Vitest project configuration for retries, and compared the playbook's automated stand-in table with the TUI integration targets.

## Findings

1. **`race.vitest.ts` fails the suite when the scheduler is slow, not when the product is wrong.** The test runs 50 rounds of two drains released by a barrier and asserts that the losing drain reports a lost claim in more than half of them [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts:112-120], with `ROUNDS = 50` [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts:25]. The comment in the test itself says the barrier makes both drains list the request "in most rounds" and that without it the loser usually finds an empty folder [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts:116-117], so an empty folder is a legitimate outcome, not a defect. The concrete failure: on a loaded host where the first drain claims before the second lists, every per-round assertion passes (one `ran` line, one joined record, an empty inbox) and the final `lostClaims > 25` still fails, turning a green product into a red suite. Why the current design is not enough: the suite has no retry to absorb it [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49], and the lost-claim path is already covered deterministically by the orphaned-claim tests that plant a claimed request and a sidecar [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts:123-140]. Smallest change: delete the single aggregate assertion at line 120 and keep the per-round checks and the log line; the planted-claim tests keep the lost-claim branch covered. History check: the known-limitations list names this test as one that "can flake on a loaded host" and records that cycle 05 held it for a later tests cycle [SOURCE: specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:185], so this is the promised follow-up, not a reopened decision.

2. **The answer lock-wait test spends two real seconds to assert a wall-clock floor the refusal already proves.** `answer.vitest.ts` writes a fresh lock held by the test process, calls `answerItem`, and asserts both the `item-busy` refusal and `elapsed >= 1,900` [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:550-557]. The 2,000 ms wait and the 50 ms poll are real time in `needs-you.ts` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:681-684], and the known-limitations list already records this lower bound as flaky on a loaded host [SOURCE: specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:185]. The concrete failure: the test costs two seconds every run and can still fail on a clock or scheduling anomaly, while the `item-busy` refusal, the `held by pid … since …` detail and the still-held lock already prove the wait happened. Why the current design is not enough: the module takes an injected `now` for the item's timestamps [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:334] but its lock wait reads `Date.now()` directly, so the test cannot shorten the wait without a runtime parameter. Smallest change: drop the `elapsed >= 1,900` assertion and keep the refusal assertions; the test still waits, but a clock anomaly can no longer fail it, and no runtime surface changes. A sleep injection in `needs-you.ts` would remove the two seconds too, but that trades a runtime parameter for test time and is not the smallest first step. History check: same record entry as finding 1; this is the answer lock-wait item named there.

3. **A Rust timeout test asserts a 900 ms scheduling margin, so a loaded host fails a kill that did happen.** `child_past_timeout_is_killed` injects a 1 second read timeout and asserts the worker replies with `FailKind::Timeout` and that the whole call took under 1,900 ms [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs:924-954]. The production bound is 10 seconds and the test already injects the shorter one [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42-50], so the `FailKind::Timeout` assertion is the proof the kill happened; the 1,900 ms ceiling only measures how quickly the test host scheduled the kill. The concrete failure: on a loaded machine the child is killed at the deadline but the test fails on the margin. Why the current design is not enough: the injected timeout makes the deadline deterministic, but the elapsed ceiling reintroduces wall-clock dependence in the assertion, and there is no retry. Smallest change: drop the `elapsed < 1900 ms` assertion, or replace it with `elapsed >= read_timeout`; the error kind already fails the test when the deadline does not fire. History check: the known-limitations list names the clock-dependent tests as held [SOURCE: specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:185] but does not name this Rust one; this is new evidence for the same held item.

4. **The playbook's automated stand-in table omits `pty_smoke.rs`, so the whole screen wave is recorded SKIP on a runner that has no display even though a real pseudo-terminal target covers part of it.** The playbook says BOT-059 to BOT-090, BOT-094, BOT-095, BOT-100 to BOT-105 and BOT-120 to BOT-130 "need an interactive terminal, because an operator presses the keys and reads the screen" [SOURCE: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:37], and its stand-in table maps `answer_flow.rs`, `render_keys.rs`, `panes.rs`, `cli_client.rs` and `end_to_end.rs` to named scenarios [SOURCE: .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:2462-2469]. `pty_smoke.rs` is absent from that table, although it builds the screen binary and drives it through a real pseudo-terminal, covering a pasted run that sends nothing, mouse capture under `--no-mouse`, `print` on exit, a held send and the editor round trip [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:2690-3013]. The concrete failure: a release run without a display records the screen class SKIP and reports no coverage, even though `cargo test --test pty_smoke` would exercise the same keys through a PTY and catch a regression. Why the current design is not enough: the stand-in table is hand-maintained and nothing compares the test targets on disk with the table's rows, so a target can exist and still not count. Smallest change: add one `pty_smoke.rs` row to the table naming the scenarios its tests cover, and add the file to the wave note at line 37 as a target an agent runner may run. Leave the operator-only window turns (BOT-094, BOT-095) as they are. History check: not in a decision record; cycle 05 held the channel setup manual sheet, the handshake check gates and the timings, not this mapping.

## Ruled Out

- Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49].
- Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names.
- Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns.

## Dead Ends

- `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding.
- `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding.
- `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation.

## Edge Cases

- Ambiguous input: none; the node's test half names the two test trees and the playbook.
- Contradictory evidence: none. The four assertions are read verbatim and their margins computed from the injected values, and the answer lock-wait item is taken as the record states it.
- Missing dependencies: none.
- Partial success: none. The node is answered with this pass.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts` (lines 25, 112-140)
- `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:550-557`
- `.skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:548-590`
- `.skilled/skills/system-skilled-bots/runtime/tests/action-kind.vitest.ts:120-150`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:674-844`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:334`
- `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs:924-954`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42-50`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:2690-3013`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` (lines 37, 2462-2469)
- `specs/system-skilled-bots/004-continuous-improvement/cycles.md:24`
- `specs/system-skilled-bots/004-continuous-improvement/implementation-summary.md:185`

## Assessment

- New information ratio: 1.0
- Questions addressed: F-1-005 test half (plan Q19, Q20)
- Questions answered: F-1-005 in full, together with iteration 2's documentation half

## Reflection

- What worked and why: reading each real-time assertion together with the value it injects separated the deterministic deadlines (the Rust test injects 1 s) from the load-sensitive margins (the 1.9 s ceiling), which is what makes the test findings specific instead of "these tests use time". The record's own list of held flaky tests anchored two of the four in prior knowledge rather than discovery.
- What did not work and why: a raw grep for `Date.now` and `setTimeout` produced 40 hits and most were fixture timestamps; the findings came from opening the assertions, not from counting them.
- What I would do differently: for any timing assertion, compute the margin from the code under test before deciding it is flaky; a 10x margin is not a finding, a 0.9x margin on a process kill is.

## Recommended Next Focus

Frontier node F-2-006 (depth 2): whether the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or whether one mode's route can run another mode's mutating verb with no refusal. F-2-007 (the create → check → first-run path) follows.
