---
title: "BOT-091 -- A request for a busy bot waits for the bot instead of going to quarantine"
description: "This scenario validates the request queue for `BOT-091`. It focuses on a request queued while the bot is inside another run being deferred with no attempt counted until the bot is free, then run by a later drain."
version: 1.0.3.0
---

# BOT-091 -- A request for a busy bot waits for the bot instead of going to quarantine

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-091`.

---

## 1. OVERVIEW

A run of `pb-busy` is already under way when a webhook event queues a second. The drain claims that request, finds the bot's lease held and puts the request back into the watched folder with `"attempts": 0`, `"deferrals": 1` and a not-before time 30 seconds after the pass. Each later deferral doubles that wait, capped at 15 minutes. A pass prints one line per request it touched, as `<request id> ran`, `<request id> retry`, `<request id> deferred`, `<request id> quarantined: <reason>` or `<request id> lost-claim`, and a request it skips because its not-before time has not come prints no line. A drain run straight after it therefore prints nothing for this request and exits 1 with the remain notice. Once the first run ends and the wait passes, the next drain runs the request and moves it to `done/`. The request is never quarantined for being busy. Only a request still waiting six hours after it was enqueued is quarantined, as `wait-bound`. A chat request waits the same way.

### Why This Matters

A queue agent started every minute would otherwise spend a request's attempts on a bot that is simply working. Before this change a busy bot counted an attempt, so a request was quarantined `retry-bound` after three drains, and the event was lost while the bot was healthy. A deferral keeps the request alive and counts no attempt, so the queue waits for the bot rather than blaming it.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-091` and confirm the expected signals without contradictory evidence.

- Objective: Prove a request queued for a bot inside another run waits for the bot and is never quarantined for being busy.
- Real user request: `An event came in while my bot was still working. Make sure it runs when the bot is free and is not set aside for being busy.`
- Prompt: `An event came in while my bot was still working. Make sure it runs when the bot is free and is not set aside for being busy.`
- Expected execution process: build the world, approve the bot, start one run in the background so it holds the lease, queue an event, drain three times around the end of that run, read the request file and the queue folders, then remove the world.
- Expected signals: `bots: pb-busy no longer disabled` with `exit=0`. `bots: enqueued <request id>` with `exit=0`. The first drain prints `<request id> deferred`, then `bots: 1 request(s) remain in the watched folder for the next pass`, with `exit=1`. The queued request holds `"attempts": 0` and `"deferrals": 1` with a `"notBefore"` about 30 seconds after that pass. The second drain, run at once, prints no line for the request and exits 1. The third drain prints `<request id> ran` and exits 0.
- Desired user-visible outcome: the operator sees the request wait out one busy bot, then run, with no quarantine line anywhere.
- Pass/fail: PASS if the first drain names `deferred` with `"attempts": 0` and `"deferrals": 1`, the second drain prints no line for the request, the third names `ran`, the request ends in `done/` and the quarantine folder is empty. FAIL if any line names `quarantined`, `attempts` is above 0 or the request runs while the first run still holds the lease.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `An event came in while my bot was still working. Make sure it runs when the bot is free and is not set aside for being busy.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. The drain dispatches the queued run, so this applies to it. Keep those words out of bot ids, temp paths, sources and event ids, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that reads the `STUB:` lines in the bot body and never calls a model. `STUB:sleep=20` keeps the first run inside the body for 20 seconds, which is what holds the lease while the event is queued.

> **Two drains are expected to exit 1.** A request put back into the watched folder is still there when the pass ends, so the drain prints the remain notice on stderr and exits 1. That exit is the queue saying it has work left, not a refusal.

### Commands

Run from the repository root in a POSIX shell.

```bash
# 1. Build a throwaway world: a checkout, a home, a state root and a run tree, all under one temp folder.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-busy" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-busy\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nWork through the backlog.\nSTUB:sleep=20\n' > "$W/checkout/bots/pb-busy/BOT.md"
# 2. Commit the world (the run binds its result to HEAD) and define two helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d)){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class),JSON.stringify(r.delivery),String(r.evidence.worktreePath),JSON.stringify(r.evidence.worktree??null)].join(" | "))}' "$W"/state/*/records; }
# 3. Approve the bot, then start one run in the background and let it take the lease.
pbots enable pb-busy; echo "exit=$?"
pbots run pb-busy > "$W/run.log" 2>&1 &
RUN=$!
sleep 3
# 4. Queue one event while the bot is busy, then drain once.
pbots enqueue pb-busy --source webhook --event-id evt-busy; echo "exit=$?"
pbots drain; echo "exit=$?"
cat "$W"/state/*/requests/inbox/*.json
# 5. Drain again at once: the request waits for its not-before time.
pbots drain; echo "exit=$?"
# 6. Wait for the first run, let the wait pass, then drain a third time.
wait "$RUN"
sleep 35
pbots drain; echo "exit=$?"
ls "$W"/state/*/requests/inbox "$W"/state/*/requests/done "$W"/state/*/requests/quarantine
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records
```

#### External executor

The same steps with the bot on a real executor, so the busy bot is a live model call rather than a stub. One run makes one real model call, and the body asks for a long written answer, which keeps the run busy and its lease held. The bot declares `sandbox: read-only`, the only posture the posture matrix admits for `cli-pi`, whose read-only surface is a tool allowlist with no shell, so a live model cannot hold the lease with a shell call.

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry names an executor.

> **A live model.** `pb-busy` declares `runtime: {kind: cli-pi, model: glm-5.3-flash}`, and the cli-pi command builder maps that id to the provider `llmgateway` and composes the two segment selector `llmgateway/glm-5.3-flash`, so each run is one short model call to that route. The call needs network access, and the whole run sits well inside `timeoutSeconds: 120`. What the model answers is not graded beyond `done`.

> **The operator's own login.** In this variant the world helper keeps `HOME` as it is, because the child authenticates from the operator's own Pi config directory, which the runtime's env filter passes through. So a real login is used and `pi` may write its own session files where it keeps them, while the queue state and the run folders land under `$W`.

> **Preconditions.** Run these in the shell that will run the steps, and record each. `command -v pi` prints a path. `pi auth check --provider llmgateway` prints `ready`. `pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'` prints `1`, so that provider's catalog carries the model this bot names. Judge the run itself by its output text and never by an exit code alone, because an unauthenticated cli-pi dispatch has exited `0` on one run and `1` on another, and a run that prints `No API key found for the selected model` never reached a model.

```bash
# 1. Build a throwaway world with the same bot on a real executor.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-busy" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-busy\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nWrite every whole number from 1 to 400 in English words, one per line, and nothing else. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-busy/BOT.md"
# 2. Commit the world, run the three preconditions and define two helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "busy bot world"
command -v pi; echo "exit=$?"
pi auth check --provider llmgateway; echo "exit=$?"
pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d)){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class),JSON.stringify(r.delivery),String(r.evidence.worktreePath),JSON.stringify(r.evidence.worktree??null)].join(" | "))}' "$W"/state/*/records; }
# 3. Approve the bot, then start one run in the background and let it take the lease.
pbots enable pb-busy; echo "exit=$?"
pbots run pb-busy > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
ls "$W"/state/*/leases/*.lock
# 4. Queue one event while the bot is busy, then drain once.
pbots enqueue pb-busy --source webhook --event-id evt-busy; echo "exit=$?"
pbots drain; echo "exit=$?"
kill -0 "$RUN" && echo "holder still running"
cat "$W"/state/*/requests/inbox/*.json
# 5. Drain again at once: the request waits for its not-before time.
pbots drain; echo "exit=$?"
# 6. Wait for the first run, let the wait pass, then drain a third time.
wait "$RUN"
sleep 35
pbots drain; echo "exit=$?"
ls "$W"/state/*/requests/inbox "$W"/state/*/requests/done "$W"/state/*/requests/quarantine
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records
```

Both variants report the same queue signals, so the lists below hold for either. With the external executor each run is a live model call, so `$W/run.log` holds a real reply and the run takes as long as the model and its shell call take.

### Expected

- Enable: a line starting `bots: warning: no installed schedule found for pb-busy`, then `bots: pb-busy no longer disabled` and `exit=0`. The bot has no schedule, so the warning is expected.
- The background run prints nothing in the shell, because its output goes to `$W/run.log`, and its job pid is in `RUN`.
- `bots: enqueued <request id>` and `exit=0`.
- The first drain prints `<request id> deferred`, then `bots: 1 request(s) remain in the watched folder for the next pass`, with `exit=1`.
- The queued file holds the same `<request id>` with `"attempts": 0`, `"deferrals": 1` and a `"notBefore"` about 30 seconds after that pass.
- The second drain, run straight after, prints no line for the request, prints the same remain notice and exits 1.
- `wait "$RUN"` returns after the first run finishes, and `$W/run.log` holds `bots: pb-busy run <run id> completed`.
- After `sleep 35` the third drain prints `<request id> ran` and exits 0, because the first run is over and the waiting request now completes.
- The watched folder is empty, the done folder holds `<request id>.json` and the quarantine folder lists nothing.
- `records` prints one row per run record under `$W/state`, each as `<run id> | pb-busy | <reason> | <class> | ...`: a `converged` row for each completed run and a `lease-held` row with class `null` for the dispatch the first drain refused. That refusal is the busy bot, and the request counted no attempt for it.

### Evidence

The enable lines, the line in `$W/run.log`, the enqueue line, all three drains with their exits and the remain notices, the request file with its `attempts`, `deferrals` and `notBefore` values, the three folder listings and the `records` rows.

### Pass / Fail

- **Pass**: the first drain names `deferred` with the request at `"attempts": 0` and `"deferrals": 1`, the second drain prints no line for the request, the third names `ran`, the request ends in `done/` and the quarantine folder is empty.
- **Fail**: any `quarantined` line, an `attempts` value above 0 or the request run while the first run still held the lease.
- **Skip**: only when node or git is unavailable or when the external executor's `pi` is missing or unauthenticated. Also skip when the recursion guard refused the command with exit 3, naming that blocker.

### Failure Triage

1. A `quarantined: retry-bound` line: the drain still counts a busy bot as a failure. Read `routeOutcome` in `runtime/lib/request-drain.ts`.
2. The request run while the first run still held the lease: the due check was skipped before the claim. Read `notDueYet` in `runtime/lib/request-queue.ts`.
3. A second `deferred` line from the second drain: the wait did not hold. Read `deferRequest` and `retryDelayMs` in `runtime/lib/request-queue.ts` and compare `"notBefore"` with the clock.
4. `quarantined: wait-bound`: the request's own age passed the six hour bound, which means `"enqueuedAt"` in the file is old. Read `waitedPastBound` in `runtime/lib/request-queue.ts`.
5. `quarantined: definition-unapproved`: the enable step did not run or resolved another state root. Check that `$W/checkout/bots/config.json` names `$W/state`.
6. The third drain still prints nothing and exits 1: the not-before time had not come. Compare `"notBefore"` with the time of that drain and raise the `sleep 35`.
7. Exit 3: the recursion guard fired. Check the shell ancestry and the temp path.
8. External executor, first drain prints `ran`: the first run had already finished, so the bot was never busy. Read `$W/run.log`, then raise the count in the body. Without the `holder still running` line the external run is a SKIP for timing, never a FAIL.
9. External executor, `$W/run.log` holds `No API key found for the selected model`: the child reached pi and pi had no credential for `llmgateway`. Read the run's own output text, never the exit code, then run `pi auth check --provider llmgateway` and log in again.
10. External executor, a failed run naming `cli-pi model ... is not in the enforced allowlist`, `executor-kind-not-allowed`, `posture-unhonorable` or `executor-config-invalid`: the bot's runtime or sandbox is refused before any model call. Read `$W/checkout/bots/pb-busy/BOT.md` against the roster and the sandbox values the runtime accepts.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `request-queue/busy-bot-request-waits.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Routes a busy bot to a deferral and skips a request that is not due |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | `deferRequest`, `retryDelayMs`, `notDueYet` and `waitedPastBound` |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | The `notBefore` and `deferrals` fields of a request |
| `.skilled/bin/bots.cjs` | Prints one drain line per request and the remain notice with exit 1 |
| `.skilled/skills/system-skilled-bots/runtime/tests/busy-wait.vitest.ts` | Automated coverage of the busy wait and its age bound |
| `.skilled/skills/system-skilled-bots/runtime/tests/queue-property.vitest.ts` | Automated queue property coverage across the drain routes |

---

## 5. SOURCE METADATA

- Group: Request Queue
- Playbook ID: BOT-091
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `request-queue/busy-bot-request-waits.md`
