---
title: "BOT-151 -- bots status --json counts the questions waiting in other repositories without naming them"
description: "This scenario validates run control and recovery for `BOT-151`. It focuses on `checkout.waitingElsewhere` in the status payload counting open items per other identity of the same state root."
version: 1.0.2.0
---

# BOT-151 -- bots status --json counts the questions waiting in other repositories without naming them

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-151`.

---

## 1. OVERVIEW

Two checkouts with different identities can share one state root. `bots status --json` run from one of them now carries `checkout.waitingElsewhere`: one `{identity, waiting}` entry per other identity with open needs-you items, sorted by identity, counting only items that have not expired. No question text of another repository is in it, so the screen can say "2 waiting in other/repo" without showing that repository's questions. The field is for the screen to draw.

### Why This Matters

A question parked in another repository is invisible from this one, so it can wait days for an answer.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-151` and confirm the expected signals without contradictory evidence.

- Objective: Prove the status payload counts the other identity's open item and carries none of its text.
- Real user request: `Does any of my other repositories have a bot waiting on me?`
- Prompt: `Does any of my other repositories have a bot waiting on me?`
- Expected execution process: build two checkouts sharing a state root, park one question in the second, then read `status --json` from the first.
- Expected signals: `waitingElsewhere: [{"identity":"local/bots-other","waiting":1}]` and no question text.
- Desired user-visible outcome: the operator learns that another repository waits on them.
- Pass/fail: PASS if the count is 1 for the other identity and the question text is absent. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Does any of my other repositories have a bot waiting on me?`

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
mkbot pb-here 'trigger: {kind: manual}
isolation: shared' 'Say hello.' 'Reply with the single word hello. Do not run tools or edit files.'
commit
mkdir -p "$W/other/bots/pb-there"
git -C "$W/other" init -q
printf '{"identity": "local/bots-other", "stateRoot": "%s"}\n' "$W/state" > "$W/other/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-there\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with exactly one line: [NEEDS-DECISION] Publish the private roadmap? Do not run tools or edit files.\n' > "$W/other/bots/pb-there/BOT.md"
else
  printf -- '---\nid: pb-there\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk first.\nSTUB:decide=Publish the private roadmap?\n' > "$W/other/bots/pb-there/BOT.md"
fi
git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m other
pother() { if [ "$VARIANT" = external ]; then PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/other" --skilled-tree "$W/skilled"; else HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/other" --skilled-tree "$W/skilled"; fi; }
pother enable pb-there >/dev/null 2>&1
pother run pb-there; echo "exit=$?"
pbots status --json > "$W/status.json"; echo "exit=$?"
"$NODE" -e 'const j=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));console.log("identity: "+j.checkout.identity);console.log("waitingElsewhere: "+JSON.stringify(j.checkout.waitingElsewhere));console.log("roadmap in checkout: "+JSON.stringify(j.checkout).includes("roadmap"))' "$W/status.json"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The run in the other checkout prints its question and `exit=5`.
- The status read prints `exit=0`.
- The check prints `identity: local/bots-playbook`, `waitingElsewhere: [{"identity":"local/bots-other","waiting":1}]` and `roadmap in checkout: false`.

### Evidence

The other run line with exit, the status exit and the three check lines.

### Pass / Fail

- **Pass**: the other identity counts one waiting item and the question text is absent from the checkout scope.
- **Fail**: the count is missing or wrong, or the question text appears in the checkout scope.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. External: a model that does not ask the question gives exit 0 and no item; that is a SKIP for model compliance, naming its answer.

### Failure Triage

1. No `waitingElsewhere`: read `waitingElsewhere` in `runtime/lib/status.ts` and the status branch in `.skilled/bin/bots.cjs`.
2. The count is 0: the item is in another state root. Check both configs name `$W/state`.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/status-counts-items-elsewhere.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | `waitingElsewhere` counts open items per other identity |
| `.skilled/bin/bots.cjs` | Adds the count to the checkout scope |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | CLI coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-151
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/status-counts-items-elsewhere.md`
