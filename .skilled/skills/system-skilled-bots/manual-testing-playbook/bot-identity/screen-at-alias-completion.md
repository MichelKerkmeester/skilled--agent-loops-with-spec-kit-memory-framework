---
title: "BOT-177 -- The at-sign list offers bot aliases and ids before the files"
description: "This scenario proves that typing `@` and a letter in the composer lists the matching bots' aliases first and then their ids as `@<name>` rows ahead of the files, that `Enter` puts the chosen name in the draft, and that a bare `@` still lists files only."
version: 1.0.2.0
---

# BOT-177 -- The at-sign list offers bot aliases and ids before the files

This document is the execution contract for `BOT-177`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator opens the screen on `pb-chat`, starts typing and opens the at-sign list several times with different letters.

### Why This Matters

Addressing another bot from the composer is a typing task the screen can finish. If the list offered only files, the operator would have to remember every alias, and a misspelt alias is refused by the CLI.

---

## 2. SCENARIO CONTRACT

- Objective: Prove `@h` lists `@helper` and `@hal` first, `@he` lists `@helper`, `@pb` lists `@pb-chat`, `@pb-hal` and `@pb-plain`, `Enter` inserts `@helper`, and a bare `@` lists files with no `@` row.
- Real user request: `Help me address another bot by its nickname while I type.`
- Prompt: `Help me address another bot by its nickname while I type.`
- Expected execution process: build the world, open the screen, type at-sign prefixes and read the list each time, exit, remove the world.
- Expected signals: list rows `@helper` and `@hal` for `@h`, `@helper` for `@he`, three `@pb-` rows for `@pb`, a draft holding `@helper`, and file rows with no `@` row for a bare `@`.
- Desired user-visible outcome: the operator completes a bot name like a file name.
- Pass/fail: PASS if each list and the insert read as above. FAIL if an alias row is missing, an id row comes before an alias row, or a bare `@` lists a bot.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Help me address another bot by its nickname while I type.`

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
printf "notes\n" > "$W/checkout/hello.txt" && git -C "$W/checkout" add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m notes
"$W/pbots" chat pb-chat --message "Hello" </dev/null; echo "chat: exit=$?"
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 1 -- aliases first

- Action: open the screen at 140 columns by 30 rows on `pb-chat`, press `Enter` to type, type `@h` and copy the list above the composer.
- Expected: the first two rows read `@helper` and `@hal`, the aliases in the order of their bots' ids, and the file `hello.txt` follows them.

### Turn 2 -- the list narrows and inserts

- Action: type `e`, copy the list, press `Enter` and copy the draft.
- Expected: the list's bot rows narrow to `@helper`, and after `Enter` the draft reads `@helper` with the list closed and nothing sent.

### Turn 3 -- ids are offered too

- Action: press `Ctrl+U`, type `@pb` and copy the list.
- Expected: rows `@pb-chat`, `@pb-hal` and `@pb-plain`.

### Turn 4 -- a bare at-sign lists files only

- Action: press `Esc` to close the list, `Ctrl+U`, type `@` and copy the list.
- Expected: the list holds `hello.txt` and the bot files, and no row starts with `@`.

### Expected

- `@h` lists `@helper` then `@hal` ahead of `hello.txt`.
- `@he` narrows to `@helper`, and `Enter` inserts it.
- `@pb` lists the three ids.
- A bare `@` lists no bot.

### Evidence

Copy the list at each turn and the draft at turn 2. Name the variant, and for the external variant say no message was sent.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: an alias row is missing, an id row precedes an alias row, `Enter` sends, or a bare `@` lists a bot.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. No `@` rows show: the status read carries no alias. Run `"$W/pbots" status --json`.
2. `@` opens nothing: the caret was not at a word start. Press `Ctrl+U` first.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-at-alias-completion.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | `bot_addresses` and `file_list_matches` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-177
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-at-alias-completion.md`
