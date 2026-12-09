---
title: "BOT-170 -- The bots column and its compact tiles name a bot by its alias"
description: "This scenario proves that the terminal screen's full bots column draws each bot by its alias, that the compact column's tiles are the shortest unique part of the alias, and that a bot with no alias keeps its id."
version: 1.0.2.0
---

# BOT-170 -- The bots column and its compact tiles name a bot by its alias

This document is the execution contract for `BOT-170`. It names the screen, the files and the behaviour it proves, and it gives the bash blocks an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The world holds three bots, two with an alias. The operator opens the screen wide enough for the full bots column, reads it, then narrows the window to the compact band and reads the tiles.

### Why This Matters

The bots column is where an operator finds a bot at a glance. If it drew the id beside a chat that names the alias, the operator would hold two names for one bot, and a tile built from the id would show letters the name beside it does not have.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the full column reads `helper`, `hal` and `pb-plain`, and the compact tiles read `HE`, `HA` and `P`.
- Real user request: `Show my bots by the nicknames I gave them in the bots column.`
- Prompt: `Show my bots by the nicknames I gave them in the bots column.`
- Expected execution process: build the world, open the screen at 140 columns, read the column, resize to 120 columns, read the tiles, exit, remove the world.
- Expected signals: a welcome block reading `helper · 3 bots ready` and `send to helper`, full column lines naming `helper`, `hal` and `pb-plain`, and compact tiles `HE`, `HA` and `P`.
- Desired user-visible outcome: the operator reads each bot by the name they chose, in both column forms.
- Pass/fail: PASS if both column forms name the aliases and the bot with none by its id. FAIL if any line or tile is built from `pb-chat` or `pb-hal`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show my bots by the nicknames I gave them in the bots column.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, which replies `stub done`, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access, and the wording of a real reply is not graded.

> **The world.** Three bots: `pb-chat` carries `alias: helper`, `pb-hal` carries `alias: hal` and `pb-plain` carries no alias.

> **The sizes matter.** Open at 140 columns by 30 rows for the full column, then resize to 120 columns by 30 rows, inside the 107 to 131 band where the compact column draws.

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
# Open the screen at 140 columns by 30 rows, follow the turns below, then press Ctrl+D twice.
cd "$W/checkout" && "$W/pui"
```

```bash
# Last. Remove the throwaway world.
cd / && rm -rf "$W" && unset -f bot
```

### Turn 0 -- the welcome block names the alias

- Action: open the screen at 140 columns by 30 rows. It opens on the Chat tab on `pb-chat`, whose conversation is empty, so a welcome block stands in the transcript space. Copy it.
- Expected: its heading reads `helper · 3 bots ready` and its first key line reads `type + Enter   send to helper`; neither names `pb-chat`.

### Turn 1 -- the full column names the aliases

- Action: press `Alt+1`, wait for the first read and copy the bots column at the left of the body.
- Expected: three bot lines whose names read `helper`, `hal` and `pb-plain`; no line reads `pb-chat` or `pb-hal`.

### Turn 2 -- the compact tiles come from the aliases

- Action: resize the window to 120 columns by 30 rows (`tmux resize-window -x 120 -y 30`), wait one second and copy the six columns at the left of the body.
- Expected: three bot lines whose tiles read `HE`, `HA` and `P`, each followed by its glyph inside the column. No tile reads `PC`, `PH` or `PP`, the tiles the ids would give.

### Expected

- The welcome block reads `helper · 3 bots ready` and `send to helper`.
- The full column names `helper`, `hal` and `pb-plain`.
- The compact tiles read `HE`, `HA` and `P`.

### Evidence

Copy the welcome block and the column at both widths. Name the variant, and for the external variant say that no run was dispatched, since the bots never run.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: the welcome block, a line or a tile is built from an id that has an alias, two tiles read the same, or a glyph falls outside the column.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. Every line reads its id: the status read carries no `alias`. Run `"$W/pbots" status --json` and look for `"alias": "helper"` on the `pb-chat` row.
2. The tiles read `PC`, `PH` and `PP`: the tiles are built from the ids. Read `compact_lines` in `src/components/sidebar.rs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `bot-identity/screen-alias-bots-column.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title` and `shown_title` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The welcome block's heading and send line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | `first_line` and `compact_lines` draw the shown name and its tile |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/identity.rs` | The crate tests for the alias, the title and the rename |

---

## 5. SOURCE METADATA

- Group: Bot Identity
- Playbook ID: BOT-170
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `bot-identity/screen-alias-bots-column.md`
