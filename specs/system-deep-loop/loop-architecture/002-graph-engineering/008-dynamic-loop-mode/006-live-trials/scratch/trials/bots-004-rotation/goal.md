# Goal

## Objective
Express the five-area bots 004 review and repair cycle as a bounded rotation and expose its first ready work.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full five-area rotation with no accepted fix stops and reports held findings as follow-ups. |
| D2 | The source states no rotation cap, so this contract uses the required default of 3. |
