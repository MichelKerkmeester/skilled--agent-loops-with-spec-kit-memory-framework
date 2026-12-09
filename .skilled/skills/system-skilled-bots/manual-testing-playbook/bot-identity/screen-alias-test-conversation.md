---
title: "BOT-178 -- A scripted conversation addresses bots by alias and id from the screen"
description: "This scenario proves through a scripted three-line conversation typed into the screen that `@<alias>` and `@<id>` in a message reach the addressed bot, that the turns name that bot by its alias, and that an unknown address is refused with the line returned to the draft."
version: 1.0.2.0
---

# BOT-178 -- A scripted conversation addresses bots by alias and id from the screen

This document is the execution contract for `BOT-178`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator opens the screen on `pb-chat` and types the three scripted lines below, one at a time, waiting for each reply.

### Why This Matters

An alias is only worth having if a message addressed to it reaches the right bot and the reply shows who answered. A typed alias the screen re-coloured or rewrote would change what the bot reads.

---

## 2. SCENARIO CONTRACT

- Objective: Prove turns 1 and 2 draw `→ hal` on the human line and `hal ·` on the reply, the draft is sent as typed, and turn 3 shows `bots: bot-unknown: nobody` with the line back in the draft.
- Real user request: `Let me talk to another bot by its nickname from the chat screen.`
- Prompt: `Let me talk to another bot by its nickname from the chat screen.`
- Expected execution process: build the world, send one CLI message, open the screen, type the three scripted lines, read the turns, read the records, exit, remove the world.
- Expected signals: two operator facts lines reading `<account> → hal · <age>` (whole at 140 columns, so the age stays at the end), two replies starting `hal ·`, `bots: bot-unknown: nobody` on the notice row, and two records naming `pb-hal`.
- Desired user-visible outcome: the operator addresses a bot by nickname and sees it answer by that name.
- Pass/fail: PASS if both addressed lines reach `pb-hal` under its alias and the unknown address is refused. FAIL if a line reaches `pb-chat`, a turn names `pb-hal`, or the unknown address appends a line.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Let me talk to another bot by its nickname from the chat screen.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, which replies `stub done`, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access, and the wording of a real reply is not graded.

> **The world.** Three bots: `pb-chat` carries `alias: helper`, `pb-hal` carries `alias: hal` and `pb-plain` carries no alias.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
# bot <id> <alias, or - for none> <stub body> <external body>
bot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$2" = - ]; then A=''; else A="alias: $2\n"; fi
  if [ "$VARIANT" = external ]; then
    printf -- "---\nid: %s\n${A}trigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\n%b\n" "$1" "$4" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- "---\nid: %s\n${A}trigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n" "$1" "$3" > "$W/checkout/bots/$1/BOT.md"
  fi
}
bot pb-chat helper "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
bot pb-hal hal "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
bot pb-plain - "Answer the newest chat message." "You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files."
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in $(ls "$W/checkout/bots" | grep -v config.json); do "$W/pbots" enable "$b" >/dev/null 2>&1; echo "enable $b: exit=$?"; done
"$W/pbots" chat pb-chat --message "Hello" </dev/null; echo "chat: exit=$?"
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Test Conversation

The scripted lines below are typed into the screen's message line in order, one per turn, exactly as written. They are the conversation the scenario grades.

| Turn | Line typed | What it proves |
|---|---|---|
| 1 | `@hal Reply with one short sentence: what is an alias?` | An alias address reaches `pb-hal` and its reply names `hal` |
| 2 | `@pb-hal Reply with one short sentence: what is an id?` | An id address shows the same alias |
| 3 | `@nobody hello` | An address nobody carries is refused and the line comes back |

### Turn 1 -- an alias address

- Action: open the screen at 140 columns by 30 rows on `pb-chat`, press `Enter`, type line 1 of the test conversation exactly and press `Enter`. Wait for the reply and copy the two newest turns.
- Expected: the human line reads the text as typed, `@hal` included, with its facts line reading `<account> → hal · <age>`, the bot named by its alias after the arrow and the age at the end because the line fits whole at 140 columns, and the reply's facts line starts `hal ·`.

### Turn 2 -- an id address

- Action: type line 2 and press `Enter`, wait for the reply and copy the two newest turns.
- Expected: the operator's facts line reads `<account> → hal · <age>`, naming the bot by its alias after the arrow (the line fits whole at 140 columns, so its age stays at the end), and the reply's starts `hal ·`. Neither reads `pb-hal`.

### Turn 3 -- an unknown address

- Action: type line 3 and press `Enter`, then copy the notice row and the draft.
- Expected: the notice row reads `bots: bot-unknown: nobody`, the draft holds `@nobody hello` again, and no new turn lands.

### Turn 4 -- the records keep the id

- Action: press `Esc`, then `Ctrl+D` twice, and run `"$W/pbots" chat pb-chat --transcript --json | grep -oE '"botId": ?"pb-hal"' | wc -l`.
- Expected: a count of at least 2, so the replies are stored under the id.

### Expected

- Lines 1 and 2 reach `pb-hal` and draw `→ hal` and `hal ·`.
- Line 3 shows `bots: bot-unknown: nobody` and comes back to the draft.
- The stored replies carry `pb-hal`.

### Evidence

Copy the turns after each line, the notice row at turn 3 and the count. Name the variant.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: a line reaches `pb-chat`, a turn names `pb-hal`, the unknown address appends a line, or the count is under 2.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. Turn 3 lands a turn: the address resolved. Run `"$W/pbots" status --json` and check no bot carries `nobody`.
2. A reply names `pb-hal`: the status read carries no alias for it.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-alias-test-conversation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title` and `shown_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The facts line names the alias |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-178
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-alias-test-conversation.md`
