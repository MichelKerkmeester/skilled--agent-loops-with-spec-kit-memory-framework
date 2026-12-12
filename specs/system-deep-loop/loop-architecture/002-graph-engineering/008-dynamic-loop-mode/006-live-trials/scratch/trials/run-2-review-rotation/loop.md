# Loop: review rotation over the loop mode build

| id | after | executor | mutates | evidence bar | verify |
|----|-------|----------|---------|--------------|--------|
| review |  | cli-opencode opencode-go/deepseek-v4.1-flash#max, read-only | no | findings file ends with a COUNTS line | tail -1 findings/<round>-<area>.md matches ^COUNTS p0=[0-9]+ p1=[0-9]+$ |
| fix | review | cli-opencode opencode-go/deepseek-v4.1-flash#max (cli-codex Luna until its usage limit, see the repaired rows) | yes | every P0 and P1 in the round's findings file is fixed or rejected with a reason | node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ exits 0 and the diff was read |

repeat: review, fix over runner, command, packet-docs
