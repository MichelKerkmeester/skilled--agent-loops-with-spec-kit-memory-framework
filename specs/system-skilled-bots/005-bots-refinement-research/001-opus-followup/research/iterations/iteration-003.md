# Iteration 3: pty scenario override (open question 4) and where a fatigue item is told (open question 5)

## Focus

Focus area 3 from the strategy. Open question 4 asks whether a pty case can override the `--fixture-scenario ok` a shim hard-codes. Open question 5 asks whether a fatigue needs-you item reaches a configured channel or only the local inbox. Interpretation taken for question 4: "override" means from inside one pty test case without editing the shared shim writer, by argument, environment or file. Interpretation for question 5: "configured channel" means a bot's `delivery.targets` or `delivery.onFailure`.

## Actions Taken

1. Read the three pty shim writers and the screen launcher in `pty_smoke.rs`, and the fixture's flag loop and scenario list in `tests/fixtures/bots`.
2. Read `evaluateFatigue` in `routine-state.ts` and its one call site in `runner.ts`.
3. Read `resolveDeliveryEntries` in `delivery.ts`, which decides the sends for a failed run.
4. Searched the runtime for any reader of needs-you items that sends to a channel (`listNeedsYouItems` callers, `itemId` in `channel-queue.ts`).
5. History check: REQ-006 of `003-openbot-parity-build/002-routine-layer/spec.md`, the 003 decision record, and the fatigue test `IO-21` in `delivery.vitest.ts`.

## Findings

1. **A pty case cannot override the scenario by argument or environment.** Every shim bakes `'--fixture-scenario', 'ok'` ahead of the screen's own argv [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:219-222] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:248-250] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:2896-2898]. The fixture reads fixture flags only before the verb and stops at the first other argument [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots:73-90] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/README.md:40]. The screen's argv starts with its verb, so a later flag reaches the verb as an argument. The fixture reads no scenario from the environment. Its only path derived outside the flags is `PAYLOADS` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots:118].
2. **The one override seam is a new shim writer per scenario, because the launcher takes a plain function pointer.** `spawn_screen_env` takes `shim: fn(&Path, &Path)` and calls it with the bots.cjs path and the log [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:786-798]. A `fn` pointer cannot capture a scenario, which is why the held and holding cases each wrote a whole new writer (`write_held_shim` and `write_holding_shim`) [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:238] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:2878]. The held shim already reads a marker file beside the log [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:238-262]. So the cheapest seam has precedent: the shim reads a scenario from a file beside its log and falls back to `ok`. The fixture already carries the failure scenarios a pinned frame would need, among them `fail-VERB`, `refuse-REASON`, `chat-fail` and `chat-park` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots:21-49]. Answer to open question 4: no as the shims stand, yes with one small test-only change. That change is the cheap path to the O9 gap the prior run named, where screen failure states are unpinned.
3. **A fatigue item reaches only the local inbox. No code path sends it to a channel.** `evaluateFatigue` writes the item with `writeNeedsYouItem`, writes the routine state and sets the `disabled` switch, and sends nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:492-549]. The runner calls it only after `writeTerminal` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2137-2163]. The terminal record's sends were already resolved in `buildRecord` from `seed.failureStreak` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:484]. No sender reads needs-you items. `listNeedsYouItems` is called only from `needs-you.ts`, `routine-state.ts` and `status-index.ts` [INFERENCE: grep over runtime/lib for listNeedsYouItems callers, excluding tests]. The channel queue knows an item only as a field on a run's own notice [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:61].
4. **The stopping run itself is quiet on the channel.** A failed run tells its declared targets only when the streak is 1, and any streak above 1 resolves to no target with `QUIET_FAILURE_EVIDENCE` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:179-189]. The streak passed in is the real count once the first failure was told [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:2127-2130]. With the default threshold of 10 [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:107], a bot with `onFailure: [slack:#oncall]` therefore tells the channel on failure 1, is silent on failures 2 to 10, and is switched off at 10 with an item in the local inbox only. Every later fire is refused `routine-fatigued` with a null class [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:59]. A classless refusal tells nobody [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:172]. An operator who watches only the channel never learns the bot stopped. This partly challenges the prior synthesis line "Neither stop is silent" (prior `research.md` section 6): the stop is visible locally but silent on the channel.
5. **The delivery comment and the code disagree on reading, and the spec sides with the code.** The doc comment says "a streak above one sends nothing until the fatigue stop raises its own item" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:156-158]. That reads as if the item is told. REQ-006 asks only that the item be raised "so `bots inbox` lists it under that bot and `bots enable <bot>` finds it" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:176]. The code matches REQ-006. The comment is ambiguous rather than wrong, because "raises its own item" can mean the local item. Recorded as a contradiction to settle, not as a bug.
6. **Nothing pins either behavior.** Test `IO-21` declares `onFailure: [desktop:oncall]`, runs two failures at threshold 2, and asserts the switch and one open item. It never asserts what the stub senders received [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts:231-245]. A change that started or stopped telling the channel at the stop would pass that test either way.

### Recommendation candidate (five-part bar)

**R-F1: tell the failure targets on the run that trips fatigue.**
- **Concrete failure:** a bot with `onFailure` set fails ten times. The channel hears failure 1 only, and the bot is off with no channel word (findings 3 and 4).
- **Evidence:** `delivery.ts:179-189`, `runner.ts:2127-2130`, `runner.ts:2137-2163`, `routine-state.ts:492-549`.
- **Why the existing guard misses it:** the quiet-streak rule exists so the channel is not flooded on failures 2 to N. It treats the stopping failure like any other repeat, and the fatigue item is written after the record's sends are fixed.
- **Smallest change:** at `runner.ts:2130`, treat a count that reaches `context.config.fatigueThreshold` as untold (`seed.failureStreak = told && failureCount < threshold ? failureCount : 1`), so the tenth failure sends its normal failure notice. Add one assertion to `IO-21` on the stub senders. The notice will not say "switched off" unless the message builder learns it, which is a further, optional step.
- **History check:** REQ-006 settles that the item is listed in the inbox. It says nothing against a channel send. The 003 decision record's fatigue entry (Q010, `decision-record.md:46`) is about which records the streak counts, not where the stop is told. No 001 or 004 decision record on fatigue delivery was found [INFERENCE: grep for fatigue together with channel, notice or deliver over the 001, 003 and 004 packet docs returned only the 003 routine-layer spec lines and Q010]. The history check is partial: it relies on that grep, and a decision recorded under other wording would not show.

**R-F2 (test-only): let a pty shim take a scenario from a file beside its log.** The concrete failure is O9 from the prior run: no pty case pins a drawn failure state, and finding 2 shows why it is costly today. The smallest change is to have `write_shim` emit a shim that reads `scenario` beside the log when that file exists. Nothing in the 001, 003 or 004 records was checked for pty-harness decisions, so the history check for this one is UNKNOWN.

## Ruled Out

- A scenario passed by environment. The fixture reads none, and the shim reads none either.
- An argument-level override after the verb. The fixture loop stops at the verb by design (`fixtures/README.md:40`).
- A background sweeper that tells open needs-you items. None exists among the `listNeedsYouItems` callers.

## Dead Ends

- Looking for a decision-record entry that chose inbox-only for fatigue. None was found under fatigue wording. A search under other words such as "streak" or "switch off" would be the next narrow check.

## Edge Cases

- Ambiguous input: "override" in question 4 was read as from one test case, without editing the shared writer. Editing `write_shim` itself is the recommendation, not the answer.
- Contradictory evidence: the `delivery.ts:156-158` comment against REQ-006 and the code (finding 5). Better supported: the code and REQ-006 agree on inbox-only. Left open whether the comment meant a channel send.
- Missing dependencies: none.
- Partial success: the history check for R-F2 was not run.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:211-262,786-798,2878-2903`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots:19-90,118`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/README.md:37-66`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:95-115`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:470-549`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:484,2120-2180`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:150-198`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:107`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:59`
- `.skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts:231-245`
- `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:176`
- `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:46`

## Assessment

- New information ratio: 0.83
- Questions addressed: Can a pty test case override a shim's hard-coded --fixture-scenario ok, and does a fatigue needs-you item reach a configured channel or only the local inbox?
- Questions answered: the same question, both halves.

## Questions Answered

- Open question 4: no as written. The scenario is baked before the screen's argv and no environment path exists. A file beside the log, read by the shim, is the smallest seam.
- Open question 5: the local inbox only. The run that trips the stop is also quiet on the channel.

## Questions Remaining

- O1 and O2 in code (focus area 4).
- O6, O7 and the R1 to R5 refutation pass (focus area 5).

## Reflection

- What worked and why: following the fatigue item from writer to every reader settled the question by elimination. Reading the quiet-streak rule next to the call order showed the stopping run is quiet too, which the question did not ask but the operator would feel.
- What did not work and why: a direct search for a fatigue-delivery decision returned nothing, and absence under one vocabulary is weak evidence.
- What I would do differently: run the decision-record search under "streak" and "quiet" before writing the history check.

## Recommended Next Focus

Focus area 4: check observation O1 (no intake health row in `bots status`) and O2 (the inbox omits the notice delivery state) in code. Carry R-F1 into the focus 5 refutation pass. It sits beside O2, because both concern what the operator sees of a notice.
