# Goal

## Objective
Express the pending bots 005-011 task rows as a bounded list and expose its first ready work.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Round cap: at most 3 rounds. No-progress exit: one full six-area rotation with no evidence-bar fix, or two consecutive cycles with no P0 or P1, stops and reports open findings as follow-ups. |
| D2 | The task source gives a convergence rule but no hard round cap, so this contract uses the required default of 3. |
| D3 | Task rows use the executor roles from the worked example where they map; the remaining rows use the orchestrator because tasks.md does not assign individual executors. |
