# Goal: review the dynamic loop mode build to zero P0 and P1

**Objective:** The loop runner, the /deep:loop command and the loop packet docs carry no open P0 or P1 finding.

### Decisions

| ID | Decision |
|----|----------|
| D1 | Loop: rotation. Round cap: at most 2 rotations. No-progress exit: a full rotation that fixes nothing stops and reports, and open findings are kept as follow-ups. |
