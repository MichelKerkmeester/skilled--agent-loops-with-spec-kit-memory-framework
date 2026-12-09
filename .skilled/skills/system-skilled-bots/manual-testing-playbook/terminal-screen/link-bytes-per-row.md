---
title: "BOT-090 -- A long link costs one OSC 8 pair per row, not one per cell"
description: "This scenario proves that a chat reply holding six links of about 100 characters, drawn on a terminal that takes links, reaches the terminal with every OSC 8 open matched by a close, no pair wrapping a single character, and at most one open per link row per frame, so a redraw pays a link's target once per row instead of once per cell."
version: 1.0.2.0
---

# BOT-090 -- A long link costs one OSC 8 pair per row, not one per cell

This document is the execution contract for `BOT-090`. It names the reply, the bytes and the counts it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world holding one chat bot whose reply is six lines, each one `https` link of about 100 characters. The screen runs under `script`, which records every byte the screen writes to the terminal, with `TERM_PROGRAM=WezTerm` so the screen writes OSC 8 links. The operator sends `links please`, waits for the reply, scrolls once so the rows redraw, and leaves. A short `perl` count over the recorded bytes then says how the links went out.

Each link cell in the frame holds its own whole pair, so any cell a redraw repaints opens and closes on the right target. The screen draws through a backend wrapper that sends each run of neighbouring same-target cells as one open, the bare characters and one close. Before the wrapper a 100 character link cost 100 opens and 100 closes on every repaint, about 460 KB for a 120 by 40 frame of links. With it a link row costs one pair.

The scenario runs twice, once per executor variant. The stub variant writes a stand-in `codex` that prints the six links. The external variant makes the bot a `cli-pi` bot on llmgateway `glm-5.3-flash` whose prompt asks it to repeat the six links.

### Why This Matters

The cost is invisible on a fast local terminal and shows as lag over SSH and on slow terminals, because every scroll of a transcript with long links resends hundreds of kilobytes. A count over the real bytes is the only place the cost shows, since the frame itself draws the same either way.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that the bytes the screen sends for a reply of long links carry one OSC 8 pair per run of link cells, every open closed, and no pair around a single character.
- Real user request: `Show me that a chat reply full of long links does not flood my terminal with link escape bytes.`
- Prompt: `Show me that a chat reply full of long links does not flood my terminal with link escape bytes.`
- Expected execution process: build the binary, make the world with one chat bot, open the screen under `script` at 120 columns by 30 rows with `TERM_PROGRAM=WezTerm`, send `links please`, wait for the six links, press `PgUp` and `End`, leave with `Ctrl+D` twice, then count the recorded opens, closes and one-character pairs.
- Expected signals: the six link rows draw whole in the transcript; the count prints `opens=<n> closes=<n>` with both numbers equal and at least `6`, and `single=0`; `bytes=<b>` stays under `200000`.
- Desired user-visible outcome: the operator sees the links as links and learns the terminal received one pair per link row.
- Pass/fail: PASS if `opens` equals `closes`, `opens` is at least 6, `single` is `0` and `bytes` is under 200000. FAIL if any open has no close, `single` is above `0`, or `bytes` is 200000 or more.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me that a chat reply full of long links does not flood my terminal with link escape bytes.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry or environment names an executor.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the stand-in that prints the six links, or `VARIANT=external` for a real `pi` run on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A model that rewrites a link still passes when at least one long link row draws, because the counts read the bytes, not the words.

### Commands

Run from the repository root in a POSIX shell. One block, three turns. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-links" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
for n in 1 2 3 4 5 6; do printf 'https://example.com/report/%s/%s\n' "$n" "$(printf 'a%.0s' $(seq 1 70))"; done > "$W/reply.md"
if [ "$VARIANT" = external ]; then
  { printf -- '---\nid: pb-links\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nYou are a test chat bot. Whatever the message says, reply with exactly the six lines below, each on its own line, and nothing else. Do not run tools or edit files.\n\n'; cat "$W/reply.md"; } > "$W/checkout/bots/pb-links/BOT.md"
  penv() { env SKILLED_BOTS_STATE_ROOT="$W/state" "$@"; }
else
  printf -- '---\nid: pb-links\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-links/BOT.md"
  printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
  penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "links bot"
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pbots enable pb-links >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen under script, which records every byte it writes. Do the turns, then Ctrl+D twice.
penv TERM="${TERM:-xterm-256color}" TERM_PROGRAM=WezTerm script -q "$W/screen.bytes" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"
# 3. Count the link bytes the screen sent.
perl -0777 -ne '$o = () = /\e\]8;;https/g; $c = () = /\e\]8;;\e\\/g; $s = () = /\e\]8;;https[^\e]*\e\\[^\e]\e\]8;;\e\\/g; printf "opens=%d closes=%d single=%d bytes=%d\n", $o, $c, $s, length' "$W/screen.bytes"; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots
```

### Turn 1 -- the screen opens on the links bot

- Action: run step 2 and wait for the first reads to land.
- Expected: the pane's caption on its first row reads `pb-links · 0 messages`, and the composer row reads `❯   Message pb-links`.

### Turn 2 -- the reply of six links lands and the rows redraw

- Action: type `links please`, press `Enter` and wait for the reply. Then press `PgUp` and `End`, so the transcript rows redraw.
- Expected: the reply draws six rows, each one link starting `https://example.com/report/` and drawn whole on its row.

### Turn 3 -- the screen is left and the bytes are counted

- Action: press `Ctrl+D` twice, then run step 3.
- Expected: one line `opens=<n> closes=<n> single=0 bytes=<b>` and `exit=0`, where both `<n>` are equal and at least `6`, and `<b>` is under `200000`.

```text
opens=12 closes=12 single=0 bytes=48210
```

The numbers above are an example of the shape, not a value to match: each repaint of the reply adds one pair per link row.

### Expected

- Six whole link rows in the reply.
- `opens` equal to `closes`, at least `6`.
- `single=0`.
- `bytes` under `200000`.

### Evidence

Copy the frame with the six link rows. Copy the count line and its exit line. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: the count line prints equal `opens` and `closes` of at least 6, `single=0` and `bytes` under 200000.
- **Fail**: `opens` and `closes` differ, `single` is above `0`, which means a pair wraps one character as it did before the wrapper, or `bytes` is 200000 or more.
- **Skip**: no interactive terminal or tmux, `cargo` or `script` missing, the release build failing, or for the external variant `pi` missing or not logged in, or the model replying with no link at all, naming the blocker.

### Failure Triage

1. `opens=0`: the screen wrote no link. Check that `TERM_PROGRAM=WezTerm` reached the screen and that `--ascii` and `NO_COLOR` are not set.
2. `single` above `0` and `opens` near the link length times the rows: the screen drew through a backend that sends every cell's own pair. Read `pane_frame::LinkRuns` and the backend `lib.rs` builds the terminal with.
3. `opens` above `closes`: an open went out with no close, which leaves the terminal's link state open. Read `coalesce_links` in `pane_frame.rs`.
4. The send fails with `exited 1` and a failed reply that names `recursion-guard`: the recursion guard failed the run because the screen ran inside an AI session, and a chat send reports that as a failed run, never as exit 3. Start it from a plain terminal or a clean tmux session.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/link-bytes-per-row.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | `link_cells` writes each link cell's whole pair, and `LinkRuns` sends one pair per run of same-target cells |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | The terminal is built on `LinkRuns` around the crossterm backend |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs` | `web_links` names the `http` and `https` runs in a drawn row |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-090
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/link-bytes-per-row.md`
