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

## Review round 1 runs

After the round 1 fixes, BOT-092 ran again because its dispatch now keeps the process open through the kill grace, and BOT-096 is the new scripted chat conversation to a busy bot. Each was run the same way, by a DeepSeek V4.1 Flash worker through `pi-worker.sh` (workers `r1-bot092-stub`, `r1-bot092-ext`, `r1-bot096-stub`, `r1-bot096-ext`), in a detached `tmux -L b3scen` session under `env -i`. The orchestrator read each `out.log` and confirmed the lines below.

| Scenario | Executor | Verdict | Evidence |
|----------|----------|---------|----------|
| BOT-092 | stub (`cli-codex` test executor) | PASS | `/tmp/b3scen.H2WDmS/out.log`: line 41 `exit=1 seconds=11` after `failed: timeout (class environment)` at a bound of 5 plus the 5 second grace, line 47 `grandchild gone` |
| BOT-092 | `cli-pi` llmgateway/glm-5.3-flash | PASS | `/tmp/b3scen.KgrHO0/out.log`: line 94 `exit=1 seconds=13` at a bound of 8 plus the grace, the group listing a `pi` process, line 107 `left in group: 0` |
| BOT-096 | stub (`cli-codex` test executor) | PASS | `/tmp/b3scen.UHosfX/out.log`: line 51 `exit=1` after the working line with no reply, the request `"attempts": 0`, `"deferrals": 1`, line 81 `roles: human`, line 98 `<request id> ran`, line 108 `roles: human,bot`, line 118 `pb-chatwait › stub done`, line 128 `roles: human,bot,human,bot`, quarantine empty |
| BOT-096 | `cli-pi` llmgateway/glm-5.3-flash | PASS | `/tmp/b3scen.0E6txu/out.log`: line 65 `exit=1` with `holder still running`, `"attempts": 0`, `"deferrals": 1`, line 99 `roles: human`, line 115 `<request id> ran`, line 126 `roles: human,bot`, line 138 a live one sentence reply, line 149 `roles: human,bot,human,bot`, quarantine empty |

## Review round 2: the aged lease is not driven from the CLI

The round 2 fix keeps a run's lease when its heartbeat comes back more than a TTL late, as after a laptop sleep, and prints one `lost its lease` line when a refresh fails. No playbook scenario drives the aged-lease case, for two reasons. The fault it closes is a race: a second acquirer had to call `acquireLoopLock` inside the sub-millisecond gap while the claim-path refresh had the lease moved aside, and a shell step cannot place a drain inside that gap on demand. And making a live run's lease old needs the run's own heartbeats to stop for more than ten minutes, while a backdated lease file is overwritten by the next heartbeat within 15 seconds. The vitest `runtime/tests/lease-refresh-window.vitest.ts` drives it instead, with a holder that refreshes in a tight loop with every record twelve minutes old against a second process acquiring thousands of times: it failed `{ wins: 134, refreshFailures: 1023575 }` before the fix and passes after (`evidence/r2/aged-lease-red.txt`, `evidence/r2/aged-lease-green.txt`). The lost-lease line is covered by `runtime/tests/lease-heartbeat.vitest.ts` (`evidence/r2/lost-lease-log-red.txt`, `evidence/r2/lost-lease-log-green.txt`).

## Earlier external attempts

The first external runs exposed defects in the scenarios' live variants, not in the runtime. Each was fixed in the scenario and run again.

- BOT-091 and BOT-092, SKIP (`/tmp/b3scen.02RERE`, `/tmp/b3scen.nYSDgQ`): the live bots declared `sandbox: workspace-write`, which the posture matrix refuses for `cli-pi` (`posture-refused`, `posture-unhonorable`). cli-pi's read-only surface is a tool allowlist without a shell, so the live variants now keep the run busy with a long written answer instead of a `sleep` call.
- BOT-093, FAIL (`/tmp/b3scen.5ntVib`): the body "Answer with one short sentence" gave the model nothing to answer, it printed a `[NEEDS-DECISION]` line, and the later runs were refused `awaiting-decision-hold`. The body now asks for a fixed reply.
- BOT-092, SKIP (`/tmp/b3scen.Zz8Ean`): the timeout held (`exit=1 seconds=9`), but the watcher looked for a runner child naming the model and found none. It now takes the runner child that leads its own process group, which only the detached executor does.
