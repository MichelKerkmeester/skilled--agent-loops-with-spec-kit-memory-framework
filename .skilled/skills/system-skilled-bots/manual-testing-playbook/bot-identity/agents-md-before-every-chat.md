---
title: "BOT-166 -- A bot's AGENTS.md comes before its body in every chat"
description: "This scenario proves that `bots/<id>/AGENTS.md` reaches every chat run's prompt after the memory and before the `BOT.md` body, that the checker reports it, and with a real model that the personality shapes each reply."
version: 1.0.3.0
---

# BOT-166 -- A bot's AGENTS.md comes before its body in every chat

This document is the execution contract for `BOT-166`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The bot's `AGENTS.md` tells it to end every reply with the word `AHOY`, and its body stays the task. The operator checks the definition, holds a two-line test conversation, and reads, with the stub, the order of the personality and the body in each prompt the runs were handed, or, with a real model, the replies.

### Why This Matters

The personality must reach every run and chat, not only the first, and it must sit beside the task without displacing it. A bot without the file must run as before.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the checker's `agents-md` line, the personality ahead of the body in both prompts, and with a real model both replies ending in `AHOY`.
- Real user request: `Give my bot a personality file it always follows.`
- Prompt: `Give my bot a personality file it always follows.`
- Expected execution process: build one bot with an `AGENTS.md`, run the checker, enable it, send the two conversation lines, read the prompts or the replies, then remove the world.
- Expected signals: `PASS: agents-md: bots/pb-chat/AGENTS.md <n> bytes within 8192`, two sends with exit 0, and either `prompts with persona before body: 2 of 2` (stub) or `replies ending AHOY: 2 of 2` (external).
- Desired user-visible outcome: the bot answers in the voice its file sets, every time.
- Pass/fail: PASS if the checker reports the file and both prompts carry it ahead of the body, or both live replies follow it. FAIL if a prompt lacks it, carries it after the body, or a live reply ignores it.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Give my bot a personality file it always follows.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives each bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply beyond what Expected names.

### Test Conversation

The conversation is two lines in `$W/conversation.txt`: `What is a terminal UI?` and `Name one keyboard shortcut.`. The checks are, with the stub, the personality marker ahead of the body marker in both prompts and, with a real model, `AHOY` at the end of both replies.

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
mkbot pb-chat '' 'Answer the newest chat message in one short sentence. BODY-MARK-4c1' 'You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files. BODY-MARK-4c1'
printf 'You are a cheerful ship captain. End every reply with the single word AHOY in capitals. PERSONA-MARK-9d2\n' > "$W/checkout/bots/pb-chat/AGENTS.md"
commit
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(PASS|FAIL): agents-md'; echo "check: exit=${PIPESTATUS[0]}"
pbots enable pb-chat >/dev/null 2>&1; echo "enable: exit=$?"
printf 'What is a terminal UI?\nName one keyboard shortcut.\n' > "$W/conversation.txt"
: > "$W/replies.txt"
while IFS= read -r line; do pbots chat pb-chat --message "$line" </dev/null | tee -a "$W/replies.txt"; echo "chat: exit=${PIPESTATUS[0]}"; done < "$W/conversation.txt"
if [ "$VARIANT" = stub ]; then
  "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];const f=fs.readdirSync(d).filter(n=>n.endsWith(".json"));let ok=0;for(const n of f){const t=JSON.parse(fs.readFileSync(p.join(d,n),"utf8")).prompt;const a=t.indexOf("PERSONA-MARK-9d2"),b=t.indexOf("BODY-MARK-4c1");if(a>-1&&b>a&&t.includes("--- Bot personality and standing rules: bots/pb-chat/AGENTS.md ---"))ok++;}console.log("prompts with persona before body: "+ok+" of "+f.length)' "$W/acct/stub-receipts"
else
  echo "replies ending AHOY: $(grep -ciE 'AHOY[[:punct:][:space:]]*$' "$W/replies.txt") of $(grep -c '^pb-chat › ' "$W/replies.txt")"
fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- `PASS: agents-md: bots/pb-chat/AGENTS.md 105 bytes within 8192` and `check: exit=0`.
- `enable: exit=0`, then two sends each with one reply line opening `pb-chat › ` and `chat: exit=0`.
- Stub: `prompts with persona before body: 2 of 2`.
- External: `replies ending AHOY: 2 of 2`.

### Evidence

The checker line with its exit, both replies with their exits and the count line for the variant.

### Pass / Fail

- **Pass**: the checker reports the file and the stub count reads `2 of 2`, or the external count reads `2 of 2`.
- **Fail**: the checker line is missing or fails, a stub prompt lacks the marker or holds it after the body, or a live reply does not end in `AHOY`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `prompts with persona before body: 0 of 2`: read `readAgentsFile` and the `agents` block of `buildBotPrompt`, and check the runner passes it.
2. A send refused `definition-drifted` naming `AGENTS.md`: the file was written after the enable, so enable after writing it, as the block does.
3. External `1 of 2`: read both replies; a model that drops the word once is a FAIL of the scenario, not of the wording.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/agents-md-before-every-chat.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | `readAgentsFile` and the 8,192-byte cap |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | The `agents` block of `buildBotPrompt` and `agentsHeader` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | The read, the secret scan and the hand-off to the prompt |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | The `agents-md` findings |

The design this scenario proves is [SOURCE: specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions/decision-record.md:255].

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-166
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/agents-md-before-every-chat.md`
