---
title: "BOT-164 -- The checker refuses a shared alias and an alias that is an id, and status carries the alias"
description: "This scenario proves that the definition checker fails `duplicate-alias` and `alias-id-clash`, passes a unique alias, and that `bots status --json` carries the alias on the bot row and in `checkout.aliases` after a run."
version: 1.0.3.0
---

# BOT-164 -- The checker refuses a shared alias and an alias that is an id, and status carries the alias

This document is the execution contract for `BOT-164`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator writes two bots with one alias and runs the checker, fixes it, gives one bot an alias equal to the other's id and runs it again, then fixes that. One hand run later, the status payload names the alias.

### Why This Matters

Two bots on one nickname, or a nickname equal to another bot's id, would send messages to the wrong bot. The checker catches both before anything installs, and the screen reads the alias from the status payload.

---

## 2. SCENARIO CONTRACT

- Objective: Prove both checker refusals and the pass, and the alias in both places of the status payload.
- Real user request: `Stop me from giving two bots the same nickname.`
- Prompt: `Stop me from giving two bots the same nickname.`
- Expected execution process: build two bots, check three times with an edit between, run one bot by hand, read the status payload, then remove the world.
- Expected signals: `FAIL: duplicate-alias` with `check: exit=1`, `FAIL: alias-id-clash` with `check: exit=1`, `PASS: alias` with `check: exit=0`, a completed run, and `status: row=ada scope={"pb-two":"ada"}`.
- Desired user-visible outcome: a clash is caught by name before it misroutes a message, and the screen can show the nickname.
- Pass/fail: PASS if the two refusals and the pass print as named and the status payload carries the alias. FAIL if a clash passes, the pass fails or the payload lacks the alias.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Stop me from giving two bots the same nickname.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names. Each external body gives the model one word to reply with and tells it not to ask a question, because every run prompt carries the bot's own `[NEEDS-DECISION]` instructions, so a body that asks for nothing leaves a model free to ask instead of answer and the run parks at exit 5 rather than completing.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, each line ending in a line feed> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s---\n%s\n' "$1" "$2" "$4" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n%s---\n%s\n' "$1" "$2" "$3" > "$W/checkout/bots/$1/BOT.md"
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
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-one $'alias: ada\n' 'Answer in one line.' 'Reply with the single word ready and nothing else. Do not ask a question, run tools or edit files.'
mkbot pb-two $'alias: ada\n' 'Answer in one line.' 'Reply with the single word ready and nothing else. Do not ask a question, run tools or edit files.'
commit
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
mkbot pb-one $'alias: pb-two\n' 'Answer in one line.' 'Reply with the single word ready and nothing else. Do not ask a question, run tools or edit files.'
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
mkbot pb-one '' 'Answer in one line.' 'Reply with the single word ready and nothing else. Do not ask a question, run tools or edit files.'
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
commit "unique alias"
pbots run pb-two; echo "run: exit=$?"
pbots status --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const r=j.rows.find(x=>x.botId==="pb-two");console.log("status: row="+(r?r.alias:"missing")+" scope="+JSON.stringify(j.checkout&&j.checkout.aliases))})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The first check prints `FAIL: duplicate-alias: bots/pb-two/BOT.md reuses alias ada from bots/pb-one/BOT.md` and `check: exit=1`.
- The second check prints `FAIL: alias-id-clash: bots/pb-one/BOT.md: alias pb-two is the id of another bot` and `check: exit=1`.
- The third check prints `PASS: alias: bots/pb-two/BOT.md: ada` and `check: exit=0`.
- The run prints `bots: pb-two run <run id> completed` and `run: exit=0`.
- `status: row=ada scope={"pb-two":"ada"}`.

### Evidence

The three checker lines with their exits, the run line with its exit and the status line.

### Pass / Fail

- **Pass**: both clashes fail by name with exit 1, the unique alias passes with exit 0 and the payload carries the alias twice.
- **Fail**: a clash passes, the unique alias fails, or the status line reads `row=null` or `scope=undefined`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `FAIL: definition.unknown-key ... (alias)`: the definition parser does not know the key.
2. No `duplicate-alias` line: the checker must compare aliases across every parsed definition after the loop.
3. `row=null`: the status row reads the alias from `bots/<id>/BOT.md` under its present path.
4. `run: exit=5` with a line reading `is waiting on a decision`: the model asked a question instead of answering one, so the run parked as designed and `bots answer` would resume it. The body must carry a task the model can answer in one line.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/alias-uniqueness-and-status.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | `duplicate-alias`, `alias-id-clash` and the `alias` pass |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | `alias` on the bot row and `aliases` on the checkout scope |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:150].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-164
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/alias-uniqueness-and-status.md`
