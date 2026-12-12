# Loop: verify the dynamic loop mode build

| id | after | executor | mutates | evidence bar | verify |
|----|-------|----------|---------|--------------|--------|
| runner-tests |  | orchestrator shell | no | node:test reports fail 0 | node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ |
| lint-tests |  | orchestrator shell | no | node:test reports fail 0 | node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/ |
| hub-check |  | orchestrator shell | no | OK line with 0 warnings | node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop |
| mirrors |  | orchestrator shell | no | PASS line, all trees in sync | node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-runtime-mirrors.cjs --check |
| route |  | orchestrator shell | no | freshness prints fresh true | node .skilled/bin/compiled-route-manifest.cjs freshness --hub system-deep-loop --skill-root .skilled/skills/system-deep-loop |
