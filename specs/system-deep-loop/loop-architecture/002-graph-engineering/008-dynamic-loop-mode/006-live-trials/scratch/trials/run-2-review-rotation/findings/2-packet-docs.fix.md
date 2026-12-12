# Packet Docs Finding Outcomes

Scope: `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` only. No runner code changed.

## P0 Findings

- **Optional finding counts drop open work: fixed.** Reproduced before the change: a rotation with `repeat: review, repair over source files` accepted `record review verified --area "source files" --verify-cmd "node review.cjs" --exit 0` and the same for `repair` with no finding counts; `status` then printed `{"stop":"done","reason":"the last completed round has no open findings"}` and `next` printed `ready:[]` while the review had an open P1. In `loop.cjs`, `roundFindings` passes a null `findings` object through `countValue`, so omitted counts read as zero. The contract now requires `--p0`, `--p1` and `--fixed` on every rotation record (line 94), states that the state field is an object on rotation rows and `null` only on list and graph rows (line 78), and names the dropped-findings failure mode.

## P1 Findings

- **`blocked` described item-wide, implemented per area: fixed.** Reproduced: `repeat: inspect, fix over a, b` with `inspect/a` verified, `fix/a` failed, `inspect/b` verified and `fix/b` verified returned `{"stop":"blocked","reason":"latest row for fix is failed"}` even though `fix`'s latest row is `fix/b`. `getStatus` checks the latest row for each `(item, area)` pair. The contract's stop order now says a non-repeat item blocks on its latest row and a repeat item blocks on the latest row for any area (line 106).
- **Cap taken from the first number and round unit, not the `Cap:` phrase: fixed as documented behavior.** Reproduced: `Loop: rotation. No-progress exit: stop after one rotation with no fix. Cap: at most 3 rotations.` parsed as `"cap":1` because `CAP_PATTERN` has no `Cap:` anchor. The contract now states the cap is the first number-and-unit pair anywhere in the row and directs writers to put the `Cap:` phrase before any other mention of a round unit (line 20).
- **Duplicate repeat ids and areas create phantom units: fixed as a contract rule.** Reproduced: `repeat: inspect over a, a` accepted by `check`; one verified record for area `a` produced `{"stop":"done","items_done":2,"items_total":2}`. `isRoundComplete` uses `areas.every`, so one row satisfies both copies. The contract now requires each item id and each area name on the repeat line to appear once and states the consequence of a duplicate (line 30).

## P2 Findings

Ignored per the task instruction: validation ordering, completed-round definition, unverified non-repeat dependents, no-progress exit content, header-only table, cross-shape `next` details, and the run-sequence wording in `SKILL.md`.

## Verification

- Each P1 and the P0 were reproduced against the current runner with temporary packets before the edits; the probes are recorded above.
- No regression test was added. All four fixes are documentation corrections and the runner behavior is unchanged; existing tests already cover the behaviors the contract now describes (`tracks failed repeat items by area regardless of record order`, `counts findings from non-repeat rows in the completed rotation`, `reports every stop value from status and leaves ready empty after a stop`).
- Final `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/`: 47 tests passed, 0 failed, exit 0.
- Scoped diff: only `references/loop-contract.md` was edited; `SKILL.md` has no P0 or P1 finding and was not changed.
