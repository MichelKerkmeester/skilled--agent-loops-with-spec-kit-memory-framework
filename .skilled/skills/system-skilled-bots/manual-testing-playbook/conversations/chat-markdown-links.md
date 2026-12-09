---
title: "BOT-105 -- A markdown link in a reply draws its text and then its target, and the target opens"
description: "This scenario proves, as a two-turn test conversation, that a reply holding a markdown link draws the link text followed by its target in brackets, never the raw brackets and parentheses, and that the target stays one run a Cmd-click or Ctrl-click opens."
version: 1.0.1.0
---

# BOT-105 -- A markdown link in a reply draws its text and then its target, and the target opens

This document is the execution contract for `BOT-105`. It names the world, the keys and what the screen must show, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one chat bot whose reply holds a markdown link, opens the screen at 140 columns by 40 rows and sends two lines. Each reply draws `the handbook (https://example.com/docs)` where the raw reply holds `[the handbook](https://example.com/docs)`. A closing transcript read shows the raw text the bot sent, so the change is in the drawing only.

The scenario runs twice, once per executor variant: the stub variant with the shipped stand-in executor, and the external variant with real `cli-pi` bots on llmgateway `glm-5.3-flash`.

### Why This Matters

A link used to draw as its raw markup, the text in square brackets and the target in parentheses, which is hard to read and cuts the target in the middle of the markup. Drawing the text and then the target keeps both readable and keeps the target whole for the click that opens it.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that a markdown link in a chat reply draws as its text then its target, across two turns of one conversation.
- Real user request: `Show links in a bot reply as readable text with the address beside it.`
- Prompt: `Show links in a bot reply as readable text with the address beside it.`
- Expected execution process: build the binary, make the world, open the screen, send `links please`, read the reply, send `and again`, read the reply, leave with `Ctrl+D` twice, then read the transcript.
- Expected signals: each reply draws a row holding `the handbook (https://example.com/docs)`; no transcript row holds `[the handbook]` or `](https://`; the closing transcript read holds the raw `[the handbook](https://example.com/docs)` in both bot turns.
- Desired user-visible outcome: the operator reads the link text and its address, and a click on the address opens it.
- Pass/fail: PASS if both replies draw the link as text then target and the raw read keeps the markdown. FAIL if a reply row holds the raw brackets.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show links in a bot reply as readable text with the address beside it.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the shipped stand-in executor, or `VARIANT=external` for real `cli-pi` bots on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that words its question or reply differently still passes when the behaviour under test holds, because the turns check what the screen does with it, not the words.

> **Keys from tmux.** A runner driving the screen through tmux sends `Alt+N` as `send-keys M-n`, `Alt+J` as `M-j` and `Alt+K` as `M-k`. A click is sent as the terminal's own mouse bytes with `send-keys -H`, as the turn that needs one spells out.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and opens the screen, the second removes the world.

```bash
# 1. Build the binary once, then a throwaway world. VARIANT=stub uses the shipped stand-in executor and VARIANT=external a cli-pi bot on llmgateway glm-5.3-flash.
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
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
bot pb-links "Answer the chat." "You are a test chat bot. Whatever the message says, reply with exactly this one line and nothing else: See [the handbook](https://example.com/docs) for details. Do not run tools or edit files."
mkdir -p "$W/bin"
if [ "$VARIANT" != external ]; then
  printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0-standin"; exit 0; fi\ncat >/dev/null\necho "See [the handbook](https://example.com/docs) for details."\n' > "$W/bin/codex" && chmod +x "$W/bin/codex"
  STUB_DIR="$W/bin:$STUB_DIR"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
# Two launchers a second shell can call too: "$W/pbots" runs the bots CLI and "$W/pui" opens the screen, both in this world.
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-links >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen at 140 columns by 40 rows. Do the turns below, then press Ctrl+D twice.
"$W/pui"
# 3. Read the raw transcript the two turns left.
"$W/pbots" chat pb-links --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f bot
```

### Turn 1 -- the first reply draws the link as text then target

- Action: type `links please`, press `Enter` and wait for the reply.
- Expected: the reply row reads `See the handbook (https://example.com/docs) for details.` and no row holds `[the handbook]`.

### Turn 2 -- the follow-up draws the same way

- Action: type `and again`, press `Enter` and wait for the reply.
- Expected: the second reply draws the same row, so two rows hold `the handbook (https://example.com/docs)`.

### Turn 3 -- the raw transcript keeps the markdown

- Action: press `Ctrl+D` twice and let step 3 run.
- Expected: the transcript JSON holds `[the handbook](https://example.com/docs)` in both bot turns and prints `exit=0`.

### Expected

- Two reply rows holding `the handbook (https://example.com/docs)`.
- No row holding `[the handbook]` or `](https://`.
- The raw transcript holding the markdown link twice.

### Evidence

Copy the frame after each reply and the transcript read with its exit. Name the variant, and for the external variant the model the dispatch receipt names. Optionally Cmd-click the target and name the page that opened.

### Pass / Fail

- **Pass**: every expected line above holds.
- **Fail**: a reply row holds the raw brackets or the target is cut from its text.
- **Skip**: no interactive terminal or tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never asking, naming the blocker, or for the external variant the model replying with no link at all

### Failure Triage

1. The reply draws raw brackets: the binary is older than this change. Rebuild with step 1.
2. The external reply holds no link: the model rewrote the line. Rerun the turn, the pass needs one link row.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-markdown-links.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` | `inline` reads a link and draws its text then its target, and `link_at` finds the target |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/conversations.rs` | `markdown_link_draws_its_text_then_its_target` draws the seeded fixture conversation |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-105
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-markdown-links.md`
