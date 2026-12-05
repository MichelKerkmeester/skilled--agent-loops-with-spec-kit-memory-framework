---
title: "Scenario Runs: Phase 3: runtime faults"
description: "Each new playbook scenario run for real, once with the stub executor and once with cli-pi on GLM 5.3 Flash, by a DeepSeek worker in a clean detached tmux session."
trigger_phrases:
  - "runtime faults scenario runs"
importance_tier: "normal"
contextType: "implementation"
---
# Scenario Runs: Phase 3: runtime faults

Each run was driven by a DeepSeek V4.1 Flash worker through `pi-worker.sh`. The worker wrote the scenario's command block to a run folder and started it with `tmux -L b3scen new-session -d`, under `env -i` passing only `HOME`, `PATH`, `TERM` and `LLMGATEWAY_API_KEY`. The state root is a throwaway world under the scenario's own temp folder, with the identity `local/bots-playbook`. The orchestrator read each `out.log` and confirmed the lines below.

| Scenario | Executor | Verdict | Evidence |
|----------|----------|---------|----------|
| BOT-091 | stub (`cli-codex` test executor) | PASS | `/tmp/b3scen.odkMl7/out.log`: first drain `rq-becf3290... deferred`, file `"attempts": 0`, `"deferrals": 1`, second drain no line, third drain `... ran`, `exit=0`, quarantine empty |
| BOT-092 | stub (`cli-codex` test executor) | PASS | `/tmp/b3scen.xVOnhK/out.log`: `failed: timeout (class environment)`, `exit=1 seconds=6`, grandchild pid 54813 read, `grandchild gone`, record `timeout | environment` |
| BOT-093 | stub (`cli-codex` test executor) | PASS | `/tmp/b3scen.cEE7Gg/out.log`: `quarantined: claim-orphaned`, forged-token run `completed` `exit=0`, no-token control `refused before dispatch (lease-held): held by pid 53000` `exit=4` |
| BOT-091 | `cli-pi` llmgateway/glm-5.3-flash | PASS | `/tmp/b3scen.Z2mwYD/out.log`: first drain `deferred` with `holder still running`, `"attempts": 0`, `"deferrals": 1`, second drain no line, third drain `ran` `exit=0` after a live run |
| BOT-092 | `cli-pi` llmgateway/glm-5.3-flash | PASS | `/tmp/b3scen.QN93XA/out.log`: `failed: timeout (class environment)`, `exit=1 seconds=9` at a bound of 8, `group 77379` listing `pi`, `left in group: 0` |
| BOT-093 | `cli-pi` llmgateway/glm-5.3-flash | PASS | `/tmp/b3scen.SRf8W9/out.log`: `quarantined`, forged-token run `completed` `exit=0` answering `lease check done.`, no-token control `refused before dispatch (lease-held): held by pid 30286` `exit=4` |

## Earlier external attempts

The first external runs exposed defects in the scenarios' live variants, not in the runtime. Each was fixed in the scenario and run again.

- BOT-091 and BOT-092, SKIP (`/tmp/b3scen.02RERE`, `/tmp/b3scen.nYSDgQ`): the live bots declared `sandbox: workspace-write`, which the posture matrix refuses for `cli-pi` (`posture-refused`, `posture-unhonorable`). cli-pi's read-only surface is a tool allowlist without a shell, so the live variants now keep the run busy with a long written answer instead of a `sleep` call.
- BOT-093, FAIL (`/tmp/b3scen.5ntVib`): the body "Answer with one short sentence" gave the model nothing to answer, it printed a `[NEEDS-DECISION]` line, and the later runs were refused `awaiting-decision-hold`. The body now asks for a fixed reply.
- BOT-092, SKIP (`/tmp/b3scen.Zz8Ean`): the timeout held (`exit=1 seconds=9`), but the watcher looked for a runner child naming the model and found none. It now takes the runner child that leads its own process group, which only the detached executor does.
