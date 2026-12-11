---
title: "BOT-145 -- bots stop ends a live run and records it as stopped by the operator"
description: "This scenario validates run control and recovery for `BOT-145`. It focuses on `bots stop <bot>` ending the bot's run in flight, the run recording `stopped-by-operator`, and a second stop finding nothing to stop."
version: 1.0.4.0
---

# BOT-145 -- bots stop ends a live run and records it as stopped by the operator

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-145`.

---

## 1. OVERVIEW

`bots stop <bot>` writes a stop request beside each live run's lease. The run reads it within a second, ends its child's process group, SIGTERM first and SIGKILL after a grace, and records exit `stopped-by-operator`, class `operator`, with `by <name>` as detail. The verb waits up to 20 seconds and, once the run has closed, reads its record: it prints `bots: <bot> run <run id> stopped` only when the record names `stopped-by-operator`, and `bots: <bot> run <run id> ended <reason> before the stop` for a run that ended on its own first. A stop with no live run exits 4 with `no-live-run`. A stopped run counts toward no failure streak and a stopped request is not retried.

### Why This Matters

Before this the only way to end a run that went wrong was to find and kill its process by hand, which left no record of why it ended.

A stop with no run in flight prints `bots: no-live-run: <bot> has no run in flight` and exits 4. The `/bots:run stop <bot>` auto workflow treats this case as a successful no-op, ends with `STATUS=OK` and quotes the exact CLI line.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-145` and confirm the expected signals without contradictory evidence.

- Objective: Prove `bots stop` ends a live run, the record names the stop, and a stop with nothing running exits 4.
- Real user request: `My bot is stuck on a long run. Stop it now.`
- Prompt: `My bot is stuck on a long run. Stop it now.`
- Expected execution process: build one bot with a long run, start it in the background, wait for its lease, stop it, wait for the run, then stop again.
- Expected signals: `bots: pb-long run <run id> stopped` with exit 0, the run line `failed: stopped-by-operator (class operator)`, and a second stop with exit 4.
- Workflow signal: when `/bots:run stop pb-long` finds no live run, `bots-run-auto.yaml` requires `STATUS=OK` and quotes `bots: no-live-run: pb-long has no run in flight`.
- Desired user-visible outcome: the operator ends a stuck run with one command and sees why it ended.
- Pass/fail: PASS if the stop ends the run within 20 seconds and the record names `stopped-by-operator`. FAIL if the run keeps going or records another reason.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My bot is stuck on a long run. Stop it now.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, one key per line> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    SB='sandbox: read-only'; case "$2" in *sandbox:*) SB='';; esac
    { printf -- '---\nid: %s\nruntime: {kind: cli-pi, model: glm-5.3-flash}\n%s\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s\n---\n%s\n' "$1" "$SB" "$2" "$4"; } > "$W/checkout/bots/$1/BOT.md"
  else
    { printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3"; } > "$W/checkout/bots/$1/BOT.md"
  fi
}
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-long 'trigger: {kind: manual}
isolation: shared' $'Work through the backlog.\nSTUB:sleep=90' 'Write every whole number from 1 to 2000 in English words, one per line, and nothing else. Do not run tools or edit files.'
commit
pbots enable pb-long >/dev/null 2>&1
pbots run pb-long > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock.run.json >/dev/null 2>&1 && break; sleep 0.5; done
sleep 2
START=$(date +%s)
pbots stop pb-long; echo "exit=$?"
wait "$RUN"; echo "run exit=$?"; echo "seconds: $(( $(date +%s) - START ))"
cat "$W/run.log"
records
pbots stop pb-long; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The stop prints `bots: pb-long run <run id> stopped` and `exit=0`.
- The background run exits 1 within about 20 seconds of the stop, and `$W/run.log` holds `bots: pb-long run <run id> failed: stopped-by-operator (class operator)`.
- `records` prints `pb-long | <time> | stopped-by-operator | operator | by <name> | ...`.
- The second stop prints `bots: no-live-run: pb-long has no run in flight` and `exit=4`.
- The `/bots:run stop pb-long` no-live-run outcome is `STATUS=OK` and quotes the same line, as declared by `.skilled/commands/bots/assets/bots-run-auto.yaml`.

### Evidence

The stop line and exit, the run exit and seconds, `$W/run.log`, the `records` row and the second stop.

### Pass / Fail

- **Pass**: the stop ends the run, the record names `stopped-by-operator` with class `operator`, and the second stop exits 4.
- **Fail**: the run continues past the stop, the record names another reason, or the second stop exits 0.
- **Workflow pass**: the no-live-run exception ends `/bots:run` with `STATUS=OK` and quotes the exact CLI line.
- **Workflow fail**: the exception returns `STATUS=FAIL`, changes the quoted line or omits it.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. External: when the model finished before the stop, the stop exits 4 or prints `ended converged before the stop`, and the run is a SKIP for timing, never a FAIL.

### Failure Triage

1. The stop prints `still ending`: the run did not read the request. Read the control timer in `runBot` in `runtime/lib/runner.ts` and `readStopRequest` in `runtime/lib/run-control.ts`.
2. The run record names `crash`: the abort reached the child but the override did not. Read the stopped outcome override in `runBot`.
3. The stop exits 4 while the run works: the lease side file was not found. List `$W/state/*/leases`.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/stop-ends-a-live-run.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `stopVerb` writes the request and waits for the run to close |
| `.skilled/commands/bots/assets/bots-run-auto.yaml` | Maps an exit 4 no-live-run stop to `STATUS=OK` and quotes the CLI line |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `requestStop`, `readStopRequest` and `liveRunFiles` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | The control timer that ends the child and records the stop |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | `abortSignal` ends the child's process group |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-control.vitest.ts` | Automated coverage |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | CLI coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-145
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/stop-ends-a-live-run.md`
