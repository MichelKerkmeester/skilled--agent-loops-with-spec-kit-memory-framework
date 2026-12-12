# Goal

## Objective
Express the bots 005 research work as a bounded graph in source phase order and expose its first ready node.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: graph. Round cap: at most 3 rounds. No-progress exit: a full graph pass with no verified node stops and reports the remaining nodes. |
| D2 | The sources give no graph-round cap; the 30 iterations cap the inner fan-out item, so this graph uses the required default of 3 rounds. |
