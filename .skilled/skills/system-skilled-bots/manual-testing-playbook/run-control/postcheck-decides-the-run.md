---
title: "BOT-141 -- A bot's postcheck turns a clean run into a failed one when the check fails"
description: "This scenario validates run control and recovery for `BOT-141`. It focuses on the `postcheck` command running after a clean run and failing the run with class `author` when it exits non-zero."
version: 1.0.2.0
---

# BOT-141 -- A bot's postcheck turns a clean run into a failed one when the check fails

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-141`.

---

## 1. OVERVIEW

A bot may declare `postcheck: <command>`. After a run completes cleanly, the runner runs that command in the run's working folder. A zero exit keeps the run completed. A non-zero exit records the run as failed with reason `postcheck-failed`, class `author`, and the check's output as detail, and the drain does not retry it. Two bots show both sides: one whose check always fails and one whose check passes.

### Why This Matters

An executor that says it finished is not proof the work is right. A cheap check, such as a test command, catches a run that claims success over a broken result.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-141` and confirm the expected signals without contradictory evidence.

- Objective: Prove a failing postcheck fails a clean run with `postcheck-failed` and class `author`, and a passing one leaves it completed.
- Real user request: `Only call my bot's run done when its check passes.`
- Prompt: `Only call my bot's run done when its check passes.`
- Expected execution process: build two bots, one with `postcheck: false` and one with `postcheck: true`, run each, then read the records and one run's detail.
- Expected signals: `failed: postcheck-failed (class author)` with exit 1 for the first, `completed` with exit 0 for the second, and the records to match.
- Desired user-visible outcome: the operator sees a run whose check failed reported as failed, with the check named.
- Pass/fail: PASS if the failing check gives `postcheck-failed` class `author` and the passing check gives `completed`. FAIL if the failing check leaves the run completed.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Only call my bot's run done when its check passes.`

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
mkbot pb-check-bad 'trigger: {kind: manual}
isolation: shared
postcheck: "false"' 'Summarize the notes.' 'Reply with the single word ready. Do not run tools or edit files.'
mkbot pb-check-ok 'trigger: {kind: manual}
isolation: shared
postcheck: "true"' 'Summarize the notes.' 'Reply with the single word ready. Do not run tools or edit files.'
commit
pbots enable pb-check-bad >/dev/null 2>&1; pbots enable pb-check-ok >/dev/null 2>&1
pbots run pb-check-bad; echo "exit=$?"
pbots run pb-check-ok; echo "exit=$?"
records
RUN="$(records | grep pb-check-bad | cut -d' ' -f1)"
pbots runs show "$RUN"; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The first run prints `bots: pb-check-bad run <run id> failed: postcheck-failed (class author)` and `exit=1`.
- The second run prints `bots: pb-check-ok run <run id> completed` and `exit=0`.
- `records` prints `pb-check-bad | <time> | postcheck-failed | author | ...` and `pb-check-ok | <time> | converged | null | ...`.
- `runs show` prints `exit postcheck-failed class author` followed by the check's detail, and `exit=0`.

### Evidence

Both run lines with exits, the `records` rows and the `runs show` lines.

### Pass / Fail

- **Pass**: the failing check gives `postcheck-failed` with class `author` and the passing check gives `completed`.
- **Fail**: the failing check leaves its run completed, or the passing check fails its run.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. Both runs completed: the key was not read. Read `postcheck` in `runtime/lib/definition.ts`.
2. Both failed: read the postcheck step in `runBot` in `runtime/lib/runner.ts` and the folder it runs in.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/postcheck-decides-the-run.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Reads the `postcheck` key |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Runs the check after a clean run and records `postcheck-failed` |
| `.skilled/skills/system-skilled-bots/runtime/tests/postcheck.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-141
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/postcheck-decides-the-run.md`
