---
title: "BOT-154 -- A bot that opts in runs an interrupted request again as a recovery that checks what already happened"
description: "This scenario validates run control and recovery for `BOT-154`. It focuses on `recovery: true` turning an orphan that had started into a re-queued recovery run whose prompt names the interrupted run, at most twice a day."
version: 1.0.5.0
---

# BOT-154 -- A bot that opts in runs an interrupted request again as a recovery that checks what already happened

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-154`.

---

## 1. OVERVIEW

An orphaned claim that had started dispatching goes to quarantine, because running it again could repeat work. A bot whose BOT.md says `recovery: true` gets such an orphan run again instead: the drain line reads `<request id> retry` (its `claim-recovered` reason stays on the drain result and is not printed), the request goes back with `recovery: {runId, at}` naming the interrupted run, and the run that follows carries a prompt line `This run recovers run <run id>` that tells it to check what that run already did before it acts. Its record keeps `request.recoveryOf`. A `cli-pi` or `cli-claude-code` recovery reopens the interrupted run's harness session when the harness still holds it. A recovery does not spend one of the request's attempts, so the cap is two recoveries per request within 24 hours, and the third orphan in that window is quarantined with `recovered twice in the last day`. A run writes its executor child's pid, start token, process group and deadline into its lease side file, and while that group still works no drain recovers, retries or quarantines the request and no new run takes the bot's lease; past the deadline the dead run would have enforced, the group is ended the way a timeout ends it. Without the key the old quarantine holds.

### Why This Matters

A nightly report bot whose drain died mid-run left its request quarantined until someone looked, even when re-running it with a check would have been safe.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-154` and confirm the expected signals without contradictory evidence.

- Objective: Prove an opted-in orphan with dispatch evidence is re-queued as a recovery and the recovery run is told what it recovers, while a bot without the key still quarantines.
- Real user request: `My report bot was interrupted. Run it again, but have it check what it already sent first.`
- Prompt: `My report bot was interrupted. Run it again, but have it check what it already sent first.`
- Expected execution process: build two bots, one with `recovery: true` and one without, queue one request each, move both into `claimed/` with a dead owner and plant a lease side file naming each with an interrupted run id, drain, bring the recovery forward, drain again, then read the folders, the record and the prompt the run got.
- Expected signals: `<a> retry` for the opted-in bot and `<b> quarantined: claim-orphaned` for the other, the request with `"recovery": {"runId": "r-interrupted", ...}`, then a run whose record names `recoveryOf r-interrupted` and whose prompt carries the recovery line.
- Desired user-visible outcome: the operator sees an interrupted request recovered safely without opening the quarantine by hand.
- Pass/fail: PASS if the opted-in request is re-queued naming the interrupted run and its run carries the recovery line, the other request is quarantined, and the request whose child still works is held in its claim until the child is gone. FAIL if the opted-in request is quarantined, the run has no recovery line, the other request is re-run, or the held request is retried or run while its child works.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My report bot was interrupted. Run it again, but have it check what it already sent first.`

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
mkbot pb-recover 'trigger: {kind: manual}
isolation: shared
recovery: true' 'Send the weekly report.' 'If your prompt says this run recovers another run, reply with exactly: RECOVERY CHECKED. Otherwise reply with exactly: FIRST RUN. Do not run tools or edit files.'
mkbot pb-plain 'trigger: {kind: manual}
isolation: shared' 'Send the weekly report.' 'Reply with the single word ready. Do not run tools or edit files.'
commit
pbots enable pb-recover >/dev/null 2>&1; pbots enable pb-plain >/dev/null 2>&1
A="$(pbots enqueue pb-recover --source webhook --event-id evt-rec | sed -n 's/^bots: enqueued //p')"; echo "a: $A"
B="$(pbots enqueue pb-plain --source webhook --event-id evt-plain | sed -n 's/^bots: enqueued //p')"; echo "b: $B"
Q="$(echo "$W"/state/*/requests)"
sh -c 'exit 0' & DEAD=$!; wait "$DEAD"
NOW="$(date -u +%Y-%m-%dT%H:%M:%S.000Z)"
for id in "$A" "$B"; do mv "$Q/inbox/$id.json" "$Q/claimed/$id.json"; printf '{"pid": %s, "claimedAt": "%s"}\n' "$DEAD" "$NOW" > "$Q/claimed/$id.json.owner.json"; done
L="$(echo "$W"/state/*/leases)"; mkdir -p "$L"
printf '{"ownerPid": %s, "acquireNonce": "x", "seed": {"requestId": "%s", "botId": "pb-recover", "runId": "r-interrupted"}}\n' "$DEAD" "$A" > "$L/pb-recover.lock.run.json"
printf '{"ownerPid": %s, "acquireNonce": "x", "seed": {"requestId": "%s", "botId": "pb-plain", "runId": "r-plain"}}\n' "$DEAD" "$B" > "$L/pb-plain.lock.run.json"
pbots drain; echo "exit=$?"
ls "$Q/inbox" "$Q/quarantine"
"$NODE" -e 'const r=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));console.log("recovery: "+JSON.stringify(r.recovery))' "$Q/inbox/$A.json"
# Bring the retry forward so the next pass runs it now rather than in 30 seconds.
"$NODE" -e 'const fs=require("fs");const r=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));r.notBefore=null;fs.writeFileSync(process.argv[1],JSON.stringify(r))' "$Q/inbox/$A.json"
pbots drain; echo "exit=$?"
"$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log(r.identity.botId+" | "+r.exit.reason+" | recoveryOf "+String(r.request.recoveryOf??null))}' "$W"/state/*/records
if [ "$VARIANT" = external ]; then RUN="$(ls "$W"/state/*/records | head -1 | sed 's/\.json$//')"; pbots runs show "$RUN" | sed -n '/^answer:/,$p'; else grep -ho 'This run recovers run [^,]*' "$W"/acct/stub-receipts/*.json | head -1; fi
# A third request whose dead run left its executor child working in a group of its own.
C="$(pbots enqueue pb-recover --source webhook --event-id evt-live | sed -n 's/^bots: enqueued //p')"; echo "c: $C"
KID="$("$NODE" -e 'const c=require("child_process").spawn(process.execPath,["-e","setTimeout(()=>{},120000)"],{detached:true,stdio:"ignore"});c.unref();console.log(c.pid)')"
# The start token is read the way the runtime reads it: ps lstart in the C locale and UTC.
TOKEN="$(env -i PATH=/bin:/usr/bin LC_ALL=C TZ=UTC ps -o lstart= -p "$KID" | tr -s ' ' | sed 's/^ //;s/ $//')"
LATER="$("$NODE" -e 'console.log(new Date(Date.now()+3600000).toISOString())')"
mv "$Q/inbox/$C.json" "$Q/claimed/$C.json"; printf '{"pid": %s, "claimedAt": "%s"}\n' "$DEAD" "$NOW" > "$Q/claimed/$C.json.owner.json"
printf '{"ownerPid": %s, "acquireNonce": "x", "seed": {"requestId": "%s", "botId": "pb-recover", "runId": "r-live"}, "child": {"pid": %s, "pgid": %s, "startToken": "%s", "deadline": "%s"}}\n' "$DEAD" "$C" "$KID" "$KID" "$TOKEN" "$LATER" > "$L/pb-live.lock.run.json"
pbots drain; echo "exit=$?"
ls "$Q/claimed" | grep -c "^$C.json$"; kill -0 -- -"$KID" && echo "child group alive"
kill -TERM -- -"$KID"; sleep 1
pbots drain; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Both enqueues print a request id.
- The first drain prints `<a> retry` and `<b> quarantined: claim-orphaned`, then the remain notice, and `exit=1`.
- The inbox holds `<a>.json` and the quarantine folder holds `<b>.json`.
- The recovery line prints `recovery: {"runId":"r-interrupted","at":["<time>"]}`.
- The second drain prints `<a> ran` and `exit=0`.
- The record line prints `pb-recover | converged | recoveryOf r-interrupted`.
- Stub: the receipt line prints `This run recovers run r-interrupted`.
- External: the answer block reads `RECOVERY CHECKED` or close to it, because the prompt told the model it recovers a run.
- The live-child step prints `c: <c>`, then a drain line `<c> deferred` with nothing run, the count `1` for `<c>.json` still in `claimed/` and `child group alive`.
- After the child group is ended, the last drain prints `<c> retry`, the recovery the live child had held back.

### Evidence

The two ids, both drain lines with exits, the folder listings, the recovery field, the record line and the receipt or answer line.

### Pass / Fail

- **Pass**: the opted-in request comes back naming the interrupted run, its run is told it recovers it, the plain bot's request is quarantined, and the request whose child works stays claimed until the child is gone.
- **Fail**: the opted-in request is quarantined, the record has no `recoveryOf`, the prompt has no recovery line, the plain request is re-run, or the held request leaves `claimed/` while its child works.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. External: an answer of `FIRST RUN` is model compliance, a SKIP naming it, when the record still names `recoveryOf r-interrupted`.

### Failure Triage

1. Both quarantined: the opt-in was not read. Read `botRecovers` and the orphan loop in `runtime/lib/request-drain.ts`.
2. No recovery line: the drain did not hand `recoveryOf` to the run. Read the queued request the drain builds and `buildBotPrompt` in `runtime/lib/dispatch.ts`.
3. The second drain prints nothing: the retry still waits. Check the not-before edit ran.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/opt-in-orphan-recovery.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Reads `recovery` |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | `dispatchEvidence`, `botRecovers` and the recovery branch of the orphan loop |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | The `recovery` field on a request |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | `recoveredHarnessSession` and `recoveryOf` on the record |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | `recoveryLine` in `buildBotPrompt` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `settleRunChild` holds or ends a dead run's child |
| `.skilled/skills/system-skilled-bots/runtime/tests/orphan-recovery.vitest.ts` | Automated coverage |
| `.skilled/skills/system-skilled-bots/runtime/tests/orphan-live-child.vitest.ts` | A live child holds the claim and the lease |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-154
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/opt-in-orphan-recovery.md`
