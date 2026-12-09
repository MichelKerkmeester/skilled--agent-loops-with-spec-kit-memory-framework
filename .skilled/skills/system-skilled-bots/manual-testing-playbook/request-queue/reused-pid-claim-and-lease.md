---
title: "BOT-093 -- A reused pid leaves an orphaned claim and a stale lease recoverable"
description: "This scenario validates the request queue for `BOT-093`. It focuses on a claim and a lease whose pid now belongs to a later process reading as orphaned and reclaimable instead of live."
version: 1.0.5.0
---

# BOT-093 -- A reused pid leaves an orphaned claim and a stale lease recoverable

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-093`.

---

## 1. OVERVIEW

A drain that claims a request writes an owner sidecar beside it in `requests/claimed/` as `<request>.json.owner.json`, and a run holds a lease file under `<state root>/<identity>/leases/<digest>.lock`. Both records name a pid and the start time of the process behind it. A pid that a later process now holds fails the start token comparison, so an orphaned claim whose dispatched run left its side file is quarantined and a stale lease is reclaimed. A record with no token keeps the pid rule, so a live pid still reads as the owner. Before this change only the pid was compared, so after a reboot a reused pid kept an orphaned claim live and a dead run's lease held its bot.

### Why This Matters

Pids are reused after a reboot. A check that reads only the pid trusts a stranger's process to own a claim or a lease, so the request behind the claim waits for a drain that is gone and the bot behind the lease refuses every later run with no run in sight to explain it.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-093` and confirm the expected signals without contradictory evidence.

- Objective: Prove a claim whose pid belongs to a later process is quarantined as `claim-orphaned` and a lease in that same state is reclaimed by the next run.
- Real user request: `My request is stuck in the claimed folder and my bot says its lease is held. Show me a reused pid is recovered.`
- Prompt: `My request is stuck in the claimed folder and my bot says its lease is held. Show me a reused pid is recovered.`
- Expected execution process: build the world, approve the bot, claim a request by hand beside a live stand-in process and write the lease side file its dead run left, drain once, read the quarantine folder, copy a real lease, forge its pid and its token, run, forge the same lease again with no token, run, then remove the world.
- Expected signals: the drain prints stderr `bots: <request id>.json was already claimed when this pass began; it is not redispatched` and stdout `<request id> quarantined: claim-orphaned`, with `exit=0`. The forged-token run prints `bots: pb-reuse run <run id> completed` with `exit=0`. The control run prints `bots: pb-reuse refused before dispatch (lease-held): held by pid <pid>` with `exit=4`.
- Desired user-visible outcome: the operator sees both records whose pid moved on come back to life with no manual cleanup.
- Pass/fail: PASS if the claim is quarantined as `claim-orphaned`, the forged-token run completes with exit 0 and the no-token control is refused `lease-held` naming the live pid. FAIL if the claim stays in the claimed folder or goes back to the inbox, the forged-token run is refused `lease-held` or the control run is not refused.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My request is stuck in the claimed folder and my bot says its lease is held. Show me a reused pid is recovered.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. The drain dispatches the queued run, so this applies to both verbs here. Keep those words out of bot ids, temp paths, event ids and prompts, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that reads the `STUB:` lines in the bot body and never calls a model. `STUB:sleep=4` makes it sleep for 4 seconds, which leaves the run holding its lease long enough to copy it.

> **Claim owner sidecar.** A drain that claims a request writes `<request>.json.owner.json` beside it in `requests/claimed/`, as `{"pid": <pid>, "claimedAt": <iso>, "startToken": <start time>}`. The start token is the process start time as `ps -o lstart= -p <pid>` prints it, read with `LC_ALL=C` and `TZ=UTC`, so the same process gives the same token in any shell.

> **Lease record.** A run's lease file under `<state root>/<identity>/leases/<digest>.lock` holds `owner_pid`, `owner_start_token`, `ttl_ms` and `last_heartbeat_iso` beside the keys that name the bot. `ttl_ms` is the fixed lease lifetime the runner sets from its heartbeat, ten minutes (600,000), which the run refreshes every 15 seconds while it works, so it does not depend on the bot's bound. The copy in step 6 keeps that value when it is written back.

> **Dispatch evidence.** A claim whose owner pid moved on is quarantined only when the drain also finds evidence that a run of it started: a side file `leases/<bot>.lock.run.json` whose `seed.requestId` names the request, or a run record of it. With none the request goes back to the inbox with one more attempt instead. A run that reached its lease left just such a side file, so step 4 writes the one its claiming drain would have left.

### Commands

Run from the repository root in a POSIX shell.

```bash
# 1. Build a throwaway world: a checkout, a home, a state root and a run tree, all under one temp folder.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-reuse" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-reuse\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the backlog.\nSTUB:sleep=4\n' > "$W/checkout/bots/pb-reuse/BOT.md"
# 2. Commit the world (the run binds its result to HEAD) and define the helper.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# 3. Approve the bot, then start a live process that stands in for the later process.
pbots enable pb-reuse; echo "exit=$?"
sleep 600 & LIVE=$!
# 4. Enqueue one request and claim it by hand, with a sidecar naming that live pid and a token from another start.
pbots enqueue pb-reuse --source webhook --event-id evt-reuse; echo "exit=$?"
Q=$(ls -d "$W"/state/*/requests); N=$(ls "$Q/inbox"); mv "$Q/inbox/$N" "$Q/claimed/$N"
printf '{"pid": %s, "claimedAt": "%s", "startToken": "Thu Jan 1 00:00:00 1970"}\n' "$LIVE" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$Q/claimed/$N.owner.json"
# The claiming drain had dispatched its run before it died, so a lease side file names the request.
LD=$(ls -d "$W"/state/*/leases); mkdir -p "$LD"
printf '{"acquireNonce": "pb-reuse", "seed": {"requestId": "%s", "botId": "pb-reuse", "runId": "r-reuse"}}\n' "${N%.json}" > "$LD/pb-reuse.lock.run.json"
# 5. Drain once. The claim reads as orphaned, so it leaves for quarantine instead of running.
pbots drain; echo "exit=$?"
ls "$Q/quarantine"
cat "$Q/quarantine/$N.reason.json"
# 6. Run once and copy the lease while the run holds it.
pbots run pb-reuse > "$W/run1.log" 2>&1 & RUN=$!
sleep 2
L=$(ls "$W"/state/*/leases/*.lock); cp "$L" "$W/lease.json"
wait "$RUN"
# 7. Forge the lease from that copy: a live pid, a token from another start and a fresh heartbeat. The next run reclaims it.
"$NODE" -e 'const fs=require("fs");const l=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));l.owner_pid=Number(process.argv[3]);l.owner_start_token="Thu Jan 1 00:00:00 1970";l.last_heartbeat_iso=new Date().toISOString();delete l.acquire_nonce;fs.writeFileSync(process.argv[2],JSON.stringify(l))' "$W/lease.json" "$L" "$LIVE"
pbots run pb-reuse; echo "exit=$?"
# 8. Forge the same lease again with no token. A live pid now reads as the owner, so the run is refused.
"$NODE" -e 'const fs=require("fs");const l=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));l.owner_pid=Number(process.argv[3]);delete l.owner_start_token;l.last_heartbeat_iso=new Date().toISOString();delete l.acquire_nonce;fs.writeFileSync(process.argv[2],JSON.stringify(l))' "$W/lease.json" "$L" "$LIVE"
pbots run pb-reuse; echo "exit=$?"
# Last. Stop the stand-in process and remove the throwaway world.
kill "$LIVE"; rm -rf "$W" && unset -f pbots
```

### External Executor Variant

The same eight steps with `pb-reuse` on `cli-pi`, so each completed run is one real model call. The three `pi` preconditions come first, and the lease is polled for rather than copied after a fixed wait, because a model call may take longer than 2 seconds to reach its lease.

```bash
# 1. Build the world with the external executor bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-reuse" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-reuse\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with exactly these words and nothing else: lease check done. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-reuse/BOT.md"
# 2. Run the three pi preconditions and record each.
command -v pi
pi auth check --provider llmgateway; echo "exit=$?"
pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'
# 3. Commit the world and define the helper.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# 4. Approve the bot and start the stand-in process.
pbots enable pb-reuse; echo "exit=$?"
sleep 600 & LIVE=$!
# 5. Enqueue one request and claim it by hand, with a sidecar naming that live pid and a token from another start.
pbots enqueue pb-reuse --source webhook --event-id evt-reuse; echo "exit=$?"
Q=$(ls -d "$W"/state/*/requests); N=$(ls "$Q/inbox"); mv "$Q/inbox/$N" "$Q/claimed/$N"
printf '{"pid": %s, "claimedAt": "%s", "startToken": "Thu Jan 1 00:00:00 1970"}\n' "$LIVE" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$Q/claimed/$N.owner.json"
# The claiming drain had dispatched its run before it died, so a lease side file names the request.
LD=$(ls -d "$W"/state/*/leases); mkdir -p "$LD"
printf '{"acquireNonce": "pb-reuse", "seed": {"requestId": "%s", "botId": "pb-reuse", "runId": "r-reuse"}}\n' "${N%.json}" > "$LD/pb-reuse.lock.run.json"
# 6. Drain once and read the quarantine folder.
pbots drain; echo "exit=$?"
ls "$Q/quarantine"
cat "$Q/quarantine/$N.reason.json"
# 7. Start a run, poll for its lease for up to 30 seconds, then copy it.
pbots run pb-reuse > "$W/run1.log" 2>&1 & RUN=$!
L=""; for _ in $(seq 1 60); do L=$(ls "$W"/state/*/leases/*.lock 2>/dev/null); [ -n "$L" ] && break; sleep 0.5; done
[ -n "$L" ] && cp "$L" "$W/lease.json"
wait "$RUN"
# 8. Forge the lease with a live pid and a token from another start, run, then forge it again with no token and run.
"$NODE" -e 'const fs=require("fs");const l=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));l.owner_pid=Number(process.argv[3]);l.owner_start_token="Thu Jan 1 00:00:00 1970";l.last_heartbeat_iso=new Date().toISOString();delete l.acquire_nonce;fs.writeFileSync(process.argv[2],JSON.stringify(l))' "$W/lease.json" "$L" "$LIVE"
pbots run pb-reuse; echo "exit=$?"
"$NODE" -e 'const fs=require("fs");const l=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));l.owner_pid=Number(process.argv[3]);delete l.owner_start_token;l.last_heartbeat_iso=new Date().toISOString();delete l.acquire_nonce;fs.writeFileSync(process.argv[2],JSON.stringify(l))' "$W/lease.json" "$L" "$LIVE"
pbots run pb-reuse; echo "exit=$?"
# Last. Stop the stand-in process and remove the throwaway world.
kill "$LIVE"; rm -rf "$W" && unset -f pbots
```

### Expected

- Enable: a line starting `bots: warning: no installed schedule found for pb-reuse`, then `bots: pb-reuse no longer disabled` and `exit=0`. The bot has no schedule, so the warning is expected.
- Enqueue: `bots: enqueued <request id>` with `exit=0`. The request is moved into the claimed folder by hand, which is what a drain that died after claiming would leave behind.
- The drain prints stderr `bots: <request id>.json was already claimed when this pass began; it is not redispatched`, then stdout `<request id> quarantined: claim-orphaned`, with `exit=0`. The inbox is empty, so no request is left for the next pass.
- `ls "$Q/quarantine"` lists `<request id>.json` and `<request id>.json.reason.json`. The reason record holds `"reason": "claim-orphaned"` and `"detail": "pid <live pid>; lease side file pb-reuse.lock.run.json"`. The owner sidecar left with the quarantine step.
- `run1.log` holds a completed line, and the copy at `$W/lease.json` holds an `owner_start_token` from the run that made it.
- The forged-token run prints `bots: pb-reuse run <run id> completed` with `exit=0`, because the lease reads as stale and the run reclaims it.
- The no-token control prints `bots: pb-reuse refused before dispatch (lease-held): held by pid <live pid>` with `exit=4`, because a record with no token keeps the pid rule and that pid is alive.
- External executor variant: the same drain, quarantine and lease signals, with each completed run answering `lease check done`. A run parked on a `[NEEDS-DECISION]` line means the model did not take the fixed answer: record SKIP naming it. Grade the run by its line and its answer text, never by an exit code alone, because an unauthenticated cli-pi dispatch has exited `0` on one run and `1` on another.

### Evidence

The enable lines, the enqueue line, the drain stderr and stdout lines with their `exit=` values, both quarantine listings and the reason record, the first run log, the forged-token run line with `exit=0` and the control refusal line with `exit=4`. In the external variant, add the three precondition outputs.

### Pass / Fail

- **Pass**: the drain quarantines the claim as `claim-orphaned`, the forged-token run completes with exit 0 and the control run is refused `lease-held` naming the live pid.
- **Fail**: the claim stays in `claimed/` or goes back to the inbox, the forged-token run is refused `lease-held` or the control run is not refused.
- **Skip**: only when node or git is unavailable, the repository path itself contains an executor word, or in the external variant when `pi` is not on `PATH`, when `pi auth check --provider llmgateway` does not print `ready` or when `pi --list-models glm-5.3-flash` lists no `llmgateway` row, naming the blocker. A run refused with exit 3 hit the recursion guard, which is a skip with the guard named as the blocker.

### Failure Triage

1. A claim that stays in `claimed/`: read `ownerAlive` and `processStartToken` in `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts`. A sidecar with no `startToken` keeps the pid rule, so read the sidecar the `printf` wrote and confirm it holds one.
2. A claim quarantined under another reason: read `orphanedClaimDetail` in `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`. A sidecar that does not parse reads as no owner, and then only the age of the claimed file decides.
3. The forged-token run refused `lease-held`: the lease kept a token that matches the live process, or its heartbeat is too fresh to expire. Read `isStaleLoopLock` and the lease write in `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`, which records the owner start token at acquire time.
4. The control run completing instead of refusing: the stand-in was not alive when the control ran, so the pid rule read its owner as gone. Check `kill -0 "$LIVE"` before the control step.
5. Exit 3: the recursion guard fired. Check the shell ancestry and the temp path.
6. A claim put back as `retry` with `exit=1` instead of quarantined: `dispatchEvidence` in `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` found no evidence that a run of it started. Check the side file's name ends `.lock.run.json`, its `seed.requestId` is the request id, and it sits in the leases folder of the identity the drain read.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `request-queue/reused-pid-claim-and-lease.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/loop-lock.ts` | Reads the start token and decides whether a recorded owner still holds its pid |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Writes the claim sidecar and reads an orphaned claim |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Writes the start token into the lease and refuses `lease-held` |
| `.skilled/skills/system-skilled-bots/runtime/tests/pid-reuse.vitest.ts` | Automated claim owner pid reuse coverage |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/loop-lock-start-token.vitest.ts` | Automated lease start token coverage |

---

## 5. SOURCE METADATA

- Group: Request Queue
- Playbook ID: BOT-093
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `request-queue/reused-pid-claim-and-lease.md`
