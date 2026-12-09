---
title: "BOT-184 -- Channel setup prints its step sheet without inline code marks"
description: "This scenario proves that `bots channel setup telegram` at a terminal prints the Telegram sheet's manual steps with the BotFather address bare, `https://t.me/BotFather`, and no backtick on any printed sheet line, while the shipped sheet keeps the address in backticks for the markdown checks, and that the run changes nothing when the first prompt gets no answer."
version: 1.0.1.0
---

# BOT-184 -- Channel setup prints its step sheet without inline code marks

This document is the execution contract for `BOT-184`. It names the verb, the sheet and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator starts `bots channel setup telegram` at a terminal in a throwaway world. Before it asks for anything, setup prints the manual steps of the Telegram sheet. The sheet wraps the BotFather address in backticks so the markdown render check accepts it, and setup takes those marks off, so the terminal reads `https://t.me/BotFather` and no backtick. The first prompt, the bot token, gets no answer, so the run stops there and writes nothing.

### Why This Matters

The sheet is the one thing setup cannot do for the operator, so it has to read cleanly at the terminal. A backtick pair around an address reads as part of it, and a copy that takes the marks along opens nothing.

---

## 2. SCENARIO CONTRACT

- Objective: Prove setup prints each sheet line without its inline code marks, that the shipped sheet still holds them, and that a run stopped at the first prompt changes nothing.
- Real user request: `Set up Telegram for my bots and show me the steps I have to do myself.`
- Prompt: `Set up Telegram for my bots and show me the steps I have to do myself.`
- Expected execution process: build the world with one bot, read the shipped sheet, start the setup at a pseudo-terminal with no token typed, read what it printed, then check the state root holds no channel config.
- Expected signals: the shipped sheet holds `` `https://t.me/BotFather` ``, the printed first step reads `1. Open BotFather at https://t.me/BotFather and send /newbot.`, the printed output holds no backtick, the prompt `secret value for telegram:` follows the four steps, and no `$W/state/*/channels/config.json` exists.
- Desired user-visible outcome: the operator reads the steps as plain text and can copy the address as it stands.
- Pass/fail: PASS if the first step prints bare, no printed line holds a backtick and nothing is written. FAIL if a backtick reaches the terminal, a step is missing or a channel config appears.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Set up Telegram for my bots and show me the steps I have to do myself.`

> **Two executor variants.** Set `VARIANT=stub` for a bot on the shipped stand-in executor, or `VARIANT=external` for a bot on real `cli-pi` with llmgateway `glm-5.3-flash`. Setup starts no bot run, so both variants print the same lines; the variant only changes the bot the world defines.

> **A pseudo-terminal.** Setup prints the sheet only when it may ask for a token, which needs a terminal. The block runs it through macOS `script -q <file> <command>`, so stdin stays closed and the prompt reads end of input. On Linux the form is `script -q -c "<command>" <file>`.

> **A real terminal only.** Run this from a plain shell, never from inside an AI runtime session.

### Commands

Run from the repository root in a POSIX shell. One block, four turns.

```bash
# 1. Build a throwaway world with one bot.
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
SHEET="$REPO_ROOT/.skilled/skills/system-skilled-bots/assets/channels/telegram.md"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-sheet" "$W/state"
git -C "$W/checkout" init -q
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then RUNTIME='runtime: {kind: cli-pi, model: glm-5.3-flash}'; else RUNTIME='runtime: {kind: cli-codex}'; fi
printf -- "---\nid: pb-sheet\ntrigger: {kind: manual}\n$RUNTIME\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n" > "$W/checkout/bots/pb-sheet/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bot"
# 2. Turn 1: the shipped sheet keeps the address in backticks.
grep -c '`https://t.me/BotFather`' "$SHEET"
# 3. Turn 2: setup at a pseudo-terminal, with no token typed.
( cd "$W/checkout" && SKILLED_BOTS_STATE_ROOT="$W/state" script -q "$W/setup.txt" "$NODE" "$BOTS_CLI" channel setup telegram --repo "$W/checkout" < /dev/null > /dev/null 2>&1 ); echo "exit=$?"
tr -d '\r' < "$W/setup.txt" | sed -n '1,5p'
# 4. Turn 3: the printed lines hold the bare address and no backtick.
tr -d '\r' < "$W/setup.txt" | grep -c '1\. Open BotFather at https://t.me/BotFather and send /newbot\.$'
tr -d '\r' < "$W/setup.txt" | grep -c '`'
# 5. Turn 4: nothing was written.
ls "$W"/state/*/channels/config.json 2>/dev/null | wc -l
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W"
```

### Turn 1 -- the shipped sheet keeps its marks

- Expected: `1`.

### Turn 2 -- setup prints the sheet, then asks

- Expected: `exit=5`, because the token prompt read end of input, then five lines: the four numbered steps and `secret value for telegram:`. The pseudo-terminal echoes the end of input as `^D` ahead of the first step, which is why Turn 3 matches the step without anchoring it to the line start.

### Turn 3 -- the address is bare

- Expected: `1` for the first step's line, then `0` backticks.

### Turn 4 -- nothing was written

- Expected: `0`.

### Expected

- The shipped sheet holds the address in backticks.
- The four steps print before the token prompt.
- The first step reads `1. Open BotFather at https://t.me/BotFather and send /newbot.`
- No printed line holds a backtick.
- No channel config exists under the state root.

### Evidence

The sheet count, the setup exit and its first five lines, the bare line count, the backtick count and the config count.

### Pass / Fail

- **Pass**: the first step prints bare, no printed line holds a backtick and no channel config exists.
- **Fail**: a backtick reaches the terminal, a step is missing or a channel config appears.
- **Skip**: when `node`, `git` or `script` is unavailable, naming the missing tool as the blocker.

### Failure Triage

1. The printed lines still hold backticks: setup prints the sheet raw. Read `manualLines` in `channel-setup.ts` and confirm it takes the inline code marks off each line.
2. Nothing prints before the prompt: the run had no terminal, so it printed the plan and `bots: setup-needs-tty: nothing changed` instead. Confirm `script` gave it a pseudo-terminal.
3. The prompt never shows: every step already reads done, so setup prints no sheet. Use a fresh world.
4. A channel config exists: a step wrote before its prompt was answered. Read the step order in `channelSteps` and confirm `secret:telegram` comes first.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `channels/setup-sheet-prints-plain.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | `manualLines` reads the sheet's manual steps and takes the inline code marks off each line |
| `.skilled/skills/system-skilled-bots/assets/channels/telegram.md` | The sheet whose first step wraps the BotFather address in backticks |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | `prints a sheet link as the operator types it, without the inline code marks` owns the automated proof |

---

## 5. SOURCE METADATA

- Group: Channels
- Playbook ID: BOT-184
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `channels/setup-sheet-prints-plain.md`
