| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| t001 | | Fable 5.2 medium planner | yes | The research plan contains 20 question headings. | rg -c '^### Q[0-9]+' $P/scratch/research-plan.md prints 20. |
| t002 | t001 | fanout-run.cjs | no | Preview status is preview and names three lineages. | fanout-run.cjs --preview prints "status":"preview" with three lineages. |
| t003 | t002 | frontier-admit.cjs | yes | Six frontier ids, F-1-001 through F-1-006, are admitted. | frontier-admit.cjs seed prints six admitted ids, F-1-001 to F-1-006. |
| t004 | t003 | fanout-run.cjs with the three /deep:research lineages | yes | Exactly 30 iteration files exist across the lineages. | ls $R/lineages/*/iterations/iteration-*.md \| wc -l prints 30. |
| t005 | t004 | fanout-merge.cjs | yes | The research lineage registries merge successfully. | fanout-merge.cjs --loop-type research exits 0. |
| t006 | t005 | Orchestrator | yes | The synthesis has its expected section headings. | rg -n '^## ' $R/research.md lists the synthesis sections. |
| t007 | t006 | Orchestrator | no | Every top-tier recommendation names the file the orchestrator opened. | Each top-tier item names the file the orchestrator opened. |
| t008 | t007 | Orchestrator | no | Strict packet validation prints RESULT: PASSED. | validate.sh $P --strict prints RESULT: PASSED. |
