---
title: "BOT-148 -- A routine whose until check is not met continues at once, up to its count"
description: "This scenario validates run control and recovery for `BOT-148`. It focuses on `continue: <n>` in a routine block queuing one continuation after an unmet until check, keyed by the series, and stopping at the count."
version: 1.0.3.0
---

# BOT-148 -- A routine whose until check is not met continues at once, up to its count

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-148`.

---

## 1. OVERVIEW

A routine whose `until_check` exits non-zero after a completed run used to wait for its next slot. With `continue: <n>` in its routine block, from 1 to 10, the run queues one continuation with source `continue`, keyed `continue:<first run>:<count>:<this run>`, and the next drain runs it. The series stops when the check passes or the count is spent. A continuation that finds a newer run of the bot than the one it continues is refused as `continuation-superseded`, so it never repeats work a later run did; a last run older than the one it continues does not refuse it, and a resumed continuation keeps its series and count. `continue` without an `until_check` is refused by the checker.

### Why This Matters

A cleanup that needs three passes should finish this morning, not over three days of slots.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-148` and confirm the expected signals without contradictory evidence.

- Objective: Prove an unmet check queues continuations up to the count and then stops.
- Real user request: `Keep going until the notes are tidy, but no more than twice.`
- Prompt: `Keep going until the notes are tidy, but no more than twice.`
- Expected execution process: build one routine bot with `continue: 2` and a check that always fails, run it, drain twice, then read the inbox and the records.
- Expected signals: a `continue` request after each of the first two runs and none after the third, the first drain exiting 1 with the next continuation waiting, three `converged` records.
- Desired user-visible outcome: the operator sees the routine work through its passes in one sitting and stop at the cap.
- Pass/fail: PASS if exactly two continuations run and none is queued after the second. FAIL if the series stops early or runs past the count.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Keep going until the notes are tidy, but no more than twice.`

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
mkbot pb-tidy 'routine:
  what: the tidy notes
  starts:
    - {kind: manual}
  does: act
  until: the notes are tidy
  until_check: "false"
  continue: 2
isolation: shared' 'Tidy the notes folder.' 'Reply with the single word tidied. Do not run tools or edit files.'
commit
pbots enable pb-tidy >/dev/null 2>&1
pbots run pb-tidy; echo "exit=$?"
cat "$W"/state/*/requests/inbox/*.json | grep -E '"source"|"idempotencyKey"'
pbots drain; echo "exit=$?"
cat "$W"/state/*/requests/inbox/*.json 2>/dev/null | grep -E '"source"|"idempotencyKey"'
pbots drain; echo "exit=$?"
echo "inbox after the count: $(ls "$W"/state/*/requests/inbox | wc -l | tr -d ' ')"
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The run prints `bots: pb-tidy run <run id> completed` and `exit=0`.
- The inbox holds one request with `"source": "continue"` and a key `continue:<first run>:1:<first run>`.
- The first drain prints `<request id> ran`, then `bots: 1 request(s) remain in the watched folder for the next pass` and `exit=1`, because the run it made queued the next continuation; the inbox then holds one request keyed `continue:<first run>:2:<second run>`.
- The second drain prints `<request id> ran` with `exit=0`, and `inbox after the count: 0`.
- `records` prints three `pb-tidy` rows, all `converged`.

### Evidence

The run line, both inbox reads, both drains, the inbox count and the `records` rows.

### Pass / Fail

- **Pass**: two continuations run with the series keys shown and none is queued after the count.
- **Fail**: no continuation is queued, a third is queued, or a continuation is refused while no newer run exists.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. No continuation: read `continues` in `runtime/lib/routine.ts` and the continuation step after the until check in `runBot`.
2. A third continuation: read the count in `parseContinueKey` in `runtime/lib/runner.ts`.
3. A refused `continuation-superseded`: a run landed between, or the routine state's last run id is wrong.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/until-continues-to-its-count.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Reads `continue` and refuses it without an until check |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Queues the continuation and refuses a superseded one |
| `.skilled/skills/system-skilled-bots/runtime/tests/until-continue.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-148
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/until-continues-to-its-count.md`
