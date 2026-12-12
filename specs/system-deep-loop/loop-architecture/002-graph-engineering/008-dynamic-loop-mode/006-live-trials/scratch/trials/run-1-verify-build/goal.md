# Goal: verify the dynamic loop mode build

**Objective:** Every gate that covers the loop mode build passes from the current worktree state.

### Decisions

| ID | Decision |
|----|----------|
| D1 | Loop: list. Round cap: at most 1 rounds. No-progress exit: a failed gate stops and reports, and the failure is kept as a follow-up. |
