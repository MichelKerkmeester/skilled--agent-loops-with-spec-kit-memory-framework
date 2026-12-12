# Runner Finding Outcomes

P0: None reported.

## P1 Findings

- **Extra `Loop:` mention rejects a valid goal: fixed.** `findDecisionLoopRows` now counts only unquoted rows where `Loop:` is followed by `list`, `rotation` or `graph`, matching the contract and the goal lint. Quoted text is masked before the test. The reproduced input (a valid `Loop: list` row plus a row containing a backticked `Loop:`) returned exit 1 with "must contain only one Loop row"; it now returns `ok: true`.
- **Cross-type dependency deadlock: fixed.** A non-repeat item that depends on a repeat item is now evaluated in the active area of the current round, the same rule repeat items use, instead of waiting for a whole completed round. The reproduced input (`inspect` repeat, `report` after `inspect`, `repair` after `report` and `inspect`) returned `ready: []` with `stop: continue` after the first record; it now advances through `report`, `repair`/first area, `inspect`/second area and `repair`/second area to `done`.
- **Append after a state file without a final newline: fixed.** `record` now adds a newline when the existing state file does not end with one, so the new row stays on its own line. The reproduced input returned exit 1 with "invalid JSON on line 1" after the second record; it now has two parseable rows, and `status` reports the latest row.

Earlier review pass in the same file: the trailing-comma, non-repeat-findings and failed-repeat-unit P1s were already fixed before this pass. Current code and the existing `accepts a trailing comma in the repeat area list`, `counts findings from non-repeat rows in the completed rotation` and `tracks failed repeat items by area regardless of record order` tests confirm them, so no further change was made.

## Verification

- Each P1 was reproduced against the pre-fix code with a temporary packet before the change.
- New regression tests: `ignores Decisions rows that mention Loop: without declaring a shape`, `a non-repeat item between repeat items does not deadlock the rotation`, `record appends a separate row when the state file lacks a final newline`.
- All real trial packets (`bots-004-rotation`, `bots-005-011-list`, `bots-005-graph`, `run-1-verify-build`, `run-2-review-rotation`) still report `ok: true`.
- Final `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/`: 46 tests passed, 0 failed, exit 0.
