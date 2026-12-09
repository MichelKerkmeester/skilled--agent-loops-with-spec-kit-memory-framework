---
title: "BOT-143 -- A claim whose drain died is retried when it never dispatched and set aside when it may have"
description: "This scenario validates run control and recovery for `BOT-143`. It focuses on an orphaned claim with no dispatch evidence going back to the inbox, and one whose run left a lease side file going to quarantine."
version: 1.0.4.0
---

# BOT-143 -- A claim whose drain died is retried when it never dispatched and set aside when it may have

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-143`.

---

## 1. OVERVIEW

A drain that dies after claiming a request leaves the request in `claimed/` with an owner sidecar naming a pid that is gone. The next drain looks for evidence that the request was dispatched: a lease side file that names the request, or a run record of the request started after the claim. With none, the request goes back to the inbox as a retry with one attempt counted, because nothing ran. With evidence, it goes to quarantine as `claim-orphaned` with the evidence in its detail, because running it again could repeat work that already happened.

### Why This Matters

Quarantining every orphan loses work that never started, and retrying every orphan can send an email twice. The evidence decides which one it is.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-143` and confirm the expected signals without contradictory evidence.

- Objective: Prove an orphan with no dispatch evidence is retried and one with a lease side file naming it is quarantined.
- Real user request: `My drain crashed mid-pass. Rerun what never started, and set aside what may already have run.`
- Prompt: `My drain crashed mid-pass. Rerun what never started, and set aside what may already have run.`
- Expected execution process: build the world, queue two events, move both into `claimed/` with a dead owner, plant a lease side file naming the second, drain, then read the folders and the quarantine reason file.
- Expected signals: `<first id> retry` and `<second id> quarantined: claim-orphaned`, the first back in the inbox with `"attempts": 1`, the second in quarantine with a reason file naming the lease side file, and one stderr line naming only the second as already claimed and not redispatched.
- Desired user-visible outcome: the operator sees the never-started request come back and the possibly-run one set aside with its reason.
- Pass/fail: PASS if the first is retried and the second quarantined with the side file named. FAIL if either goes the other way, or if the stderr names the first request as not redispatched.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My drain crashed mid-pass. Rerun what never started, and set aside what may already have run.`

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
mkbot pb-orphan 'trigger: {kind: manual}
isolation: shared' 'Summarize the notes.' 'Reply with the single word ready. Do not run tools or edit files.'
commit
pbots enable pb-orphan >/dev/null 2>&1
A="$(pbots enqueue pb-orphan --source webhook --event-id evt-a | sed -n 's/^bots: enqueued //p')"; echo "a: $A"
B="$(pbots enqueue pb-orphan --source webhook --event-id evt-b | sed -n 's/^bots: enqueued //p')"; echo "b: $B"
Q="$(echo "$W"/state/*/requests)"
sh -c 'exit 0' & DEAD=$!; wait "$DEAD"
NOW="$(date -u +%Y-%m-%dT%H:%M:%S.000Z)"
for id in "$A" "$B"; do mv "$Q/inbox/$id.json" "$Q/claimed/$id.json"; printf '{"pid": %s, "claimedAt": "%s"}\n' "$DEAD" "$NOW" > "$Q/claimed/$id.json.owner.json"; done
L="$(echo "$W"/state/*/leases)"; mkdir -p "$L"
printf '{"ownerPid": %s, "acquireNonce": "x", "seed": {"requestId": "%s", "botId": "pb-orphan", "runId": "r-orphan"}}\n' "$DEAD" "$B" > "$L/pb-orphan.lock.run.json"
pbots drain; echo "exit=$?"
ls "$Q/inbox" "$Q/claimed" "$Q/quarantine"
cat "$Q/inbox/$A.json"
cat "$Q/quarantine/$B.json.reason.json"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Both enqueues print a request id.
- The drain prints `<first id> retry` and `<second id> quarantined: claim-orphaned`, then the remain notice, and `exit=1`.
- The drain's stderr holds `bots: <second id>.json was already claimed when this pass began; it is not redispatched` exactly once and holds no such line for `<first id>.json`, because the pass puts that claim back in the inbox with a retry time, so it no longer stays in flight.
- The inbox holds `<first id>.json`, the claimed folder is empty, and the quarantine folder holds `<second id>.json`.
- The first request holds `"attempts": 1` and a `"notBefore"`.
- The quarantine reason file `<second id>.json.reason.json` names `claim-orphaned` and a detail naming `pid <dead pid>` and `lease side file pb-orphan.lock.run.json`.
- External: the same lines, because no run is dispatched in this pass; the executor variant only changes the bot.

### Evidence

The two ids, the drain lines with the exit, the three folder listings and both request files.

### Pass / Fail

- **Pass**: the first orphan is retried with one attempt and the second is quarantined naming the lease side file.
- **Fail**: the first is quarantined, the second is retried, or either is left in `claimed/`.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. Both quarantined: the evidence check matched too much. Read `dispatchEvidence` in `runtime/lib/request-drain.ts`.
2. Both retried: the side file was not read. Check its name ends `.lock.run.json` and its seed names the second id.
3. Neither touched: the owner pid is alive. Check `$DEAD` is a pid that exited.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/orphaned-claim-triage.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | `dispatchEvidence` and the orphan loop |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | `orphanedClaimDetail`, `retryRequest` and `claimOwnerTime` |
| `.skilled/skills/system-skilled-bots/runtime/tests/orphan-triage.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-143
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/orphaned-claim-triage.md`
