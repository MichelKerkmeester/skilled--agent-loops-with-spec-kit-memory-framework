---
title: "BOT-126 -- A chat reply draws quotes, task items, tables and rules as structure"
description: "This scenario proves that a chat reply draws a block quote behind a bar, task items with a done or idle mark, a table aligned under a bold header with a rule and no pipes, and a thematic break as a rule."
version: 1.0.1.0
---

# BOT-126 -- A chat reply draws quotes, task items, tables and rules as structure

This document is the execution contract for `BOT-126`. It names the world, the sizes and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one chat bot whose reply is a fixed markdown text: a table, a block quote, two task items and a `---` line. The operator opens the screen at 132 columns by 30 rows, sends `report`, waits for the reply and reads it. The table draws `Percentile  Legacy worker  Queue v2` over a rule of `─` with aligned rows and no `|`. The quote draws `▎ Fewer handoffs, smaller diffs.`. The task items draw `✓ Shadow mode enabled` and `○ Canary tenants selected`. The `---` draws as a rule. Under `--ascii` the bar is `|`, the marks `+` and `.` and the rules `-`.

The scenario runs twice, once per executor variant: the stub variant with a stand-in executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A reply with a table or a quote used to draw the pipes, the `>` and the brackets the bot typed, so a status table read as punctuation.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the four block kinds draw as structure in colour and under ASCII.
- Real user request: `Send my bot a question and show me its table and checklist laid out properly.`
- Prompt: `Send my bot a question and show me its table and checklist laid out properly.`
- Expected execution process: build the binary, make the world, open the screen at 132x30, send `report`, wait for the reply, read it, leave, open under --ascii, read the reply again, leave.
- Expected signals: the reply draws `Percentile  Legacy worker  Queue v2`, a line of `─` under it, `p50         120 ms         96 ms` and `p99         980 ms         890 ms`, with no `|` on those rows; `▎ Fewer handoffs, smaller diffs.`; `✓ Shadow mode enabled` and `○ Canary tenants selected`; a `---` line draws as a rule across the reply; under `--ascii` the quote reads `| Fewer handoffs, smaller diffs.` and the task marks are `+` and `.`.
- Desired user-visible outcome: the operator reads a bot's table, quote and checklist as laid out text.
- Pass/fail: PASS if every expected signal holds. FAIL if a `|` cell border, a `>`, a `[x]` or a literal `---` draws in the reply.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a question and show me its table and checklist laid out properly.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for a stand-in executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **The sizes matter.** Open the terminal at 132 columns by 30 rows: a terminal window resize, or under tmux `tmux resize-window -x 132 -y 30`. A table wider than the reply keeps its rows as typed, so the width matters. On the external variant a model that rewords the reply passes only if it kept the four blocks; a model that drops them is SKIP with that note.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
# 1. Build the binary once, then a throwaway world. VARIANT=stub uses a stand-in executor and VARIANT=external a cli-pi bot on llmgateway glm-5.3-flash.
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
# bot <id> <stub body> <external body> [timeout seconds]
bot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: %s}\n---\n%b\n' "$1" "${4:-180}" "$3" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n' "$1" "$2" > "$W/checkout/bots/$1/BOT.md"
  fi
}
# The reply the bot gives, word for word.
printf '%s\n' '| Percentile | Legacy worker | Queue v2 |' '| --- | --- | --- |' '| p50 | 120 ms | 96 ms |' '| p99 | 980 ms | 890 ms |' '' '> Fewer handoffs, smaller diffs.' '' '- [x] Shadow mode enabled' '- [ ] Canary tenants selected' '' '---' '' 'Treat the p99 gap as noise.' > "$W/reply.md"
bot pb-chat "Answer the chat." "You are a test bot. Do not run tools or edit files. Reply with exactly the following text and nothing else:\n\n$(cat "$W/reply.md")"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# The stub variant answers through a stand-in that prints the reply file.
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 2. Open the screen at 132 columns by 30 rows. Do turn 1, then press Ctrl+D twice.
"$W/pui"
# 3. Turn 2: the same reply under --ascii.
"$W/pui" --ascii
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the four blocks draw as structure

- Action: wait for the composer to read `Message pb-chat`, type `report`, wait one second, press `Enter`, wait up to 120 seconds for the reply, and read the chat pane. Press `Up` to scroll if the reply is taller than the pane.
- Expected: `Percentile  Legacy worker  Queue v2`, then a line of `─` exactly as wide, then `p50         120 ms         96 ms` and `p99         980 ms         890 ms`, none with a `|`.
- Expected: `▎ Fewer handoffs, smaller diffs.` with no `>`.
- Expected: `✓ Shadow mode enabled` and `○ Canary tenants selected`, with no `[x]` or `[ ]`.
- Expected: the `---` line draws as a rule of `─` across the reply, and `Treat the p99 gap as noise.` follows it.

### Turn 2 -- ASCII stand-ins

- Action: open the screen under `--ascii`, wait for the conversation to land and read the reply, then press `Ctrl+D` twice.
- Expected: the quote reads `| Fewer handoffs, smaller diffs.`, the task marks are `+` and `.`, and the rules draw `-`.


### Expected

- The table aligns under its header and a rule, with no pipes.
- The quote draws behind a bar, the task items with their marks and `---` as a rule.
- ASCII draws `|`, `+`, `.` and `-`.

### Evidence

Copy the reply rows from both turns. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a `|` cell border, `>`, `[x]`, `[ ]` or a literal `---` draws in the reply.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. The reply draws the pipes: the binary is older than this change. Rebuild with step 1.
2. The table draws as typed: the pane is narrower than the table. Read `tput cols`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/markdown-structure.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` | `quote_body`, `task_parts`, `is_rule` and `table_lines` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | The bar, the task marks and the rule cells |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/conversations.rs` | `markdown_quotes_tables_and_rules_draw_as_structure`, `markdown_task_items_draw_a_mark_for_their_state` |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-126
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/markdown-structure.md`
