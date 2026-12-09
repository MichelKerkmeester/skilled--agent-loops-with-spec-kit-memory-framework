---
title: "BOT-186 -- Esc stops the chat's own send, draws it as stopped by you and leaves another bot's run alone"
description: "This scenario proves that Esc on a chat send that is out stops that send's run, that the working line says stopping and offers no second stop, that the turn then reads stopped by you behind the stopped mark rather than a red failure, that the sent line does not come back into the input, that the run record says stopped-by-operator and that a run of another bot keeps going."
version: 1.0.1.0
---

# BOT-186 -- Esc stops the chat's own send, draws it as stopped by you and leaves another bot's run alone

This document is the execution contract for `BOT-186`. It names the world, the keys and the rows the screen must draw, and it gives one bash block that drives the screen headless from a private tmux server.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with two chat bots, starts a long run of `pb-other` in the background and opens the screen at 100 columns by 30 rows in a private tmux server. They choose `pb-stop`, send `hello stop` and, while the run works, press Esc. The working line turns to `stopping…` and drops its key, a second Esc does nothing, and the turn then reads `stopped by you`. The input comes back empty with `Esc leave` on its status line, `bots status` names the run `stopped-by-operator`, and `pb-other`'s run is still alive.

The scenario runs twice, once per executor variant: the stub variant with the shipped stub executor, whose events each hold eight seconds, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash` asked for a long answer.

### Why This Matters

A chat send used to wait on its run with no way out, so a bot that went the wrong way held the input for minutes. Esc now ends that one run through the runtime's own stop path. A stop that reached another run, or a stop drawn as a red failure, would teach the operator not to use it.

---

## 2. SCENARIO CONTRACT

- Objective: Prove Esc stops the send that is out and nothing else, and that the stopped turn reads as the operator's stop.
- Real user request: `Stop the bot's answer while it is still working and show me it stopped only that run.`
- Prompt: `Stop the bot's answer while it is still working and show me it stopped only that run.`
- Expected execution process: build the binary, make the world, start `pb-other`'s run, open the screen, choose `pb-stop`, send one line, press Esc twice while it works, wait for the stopped turn and the returned input, then read `bots status`.
- Expected signals: before the stop the working line ends `· Esc to stop`. After the first Esc it reads `pb-stop · stopping…` with no `Esc to stop`. A row then reads `⊘ stopped by you`, and no row holds `failed: stopped-by-operator`. Once the send returns, the input row reads `Message pb-stop`, the status line holds `Enter send` and `Esc leave`, and the stopped turn is still drawn. `bots status` prints `stopped-by-operator` on the `pb-stop` row. In the stub variant `other run alive: yes`.
- Desired user-visible outcome: the operator ends a send with one key, sees it ended by them, and finds every other run going on as before.
- Pass/fail: PASS if every expected signal holds in both variants. FAIL if the run keeps going, the turn draws `failed`, the line comes back into the input, a second Esc leaves the input, or another bot's run ends.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Stop the bot's answer while it is still working and show me it stopped only that run.`

> **tmux, no window.** Every frame is read from a private tmux server started on no user config, so the run needs no display and an executor CLI can drive it. Run the block from a plain shell or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bots under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the stub executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access. A real model cannot be held open on purpose, so the external variant starts no `pb-other` run and prints no `other run alive` line.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and drives the stop, the second removes the world.

```bash
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q -b main && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
for bot in pb-stop pb-other; do
  mkdir -p "$W/checkout/bots/$bot"
  gap=8; [ "$bot" = pb-other ] && gap=40
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nYou are a test bot. Answer every message by writing the numbers from 1 to 2000 in words, one per line, and nothing else.\n' "$bot" > "$W/checkout/bots/$bot/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-claude-code}\nisolation: shared\nsandbox: read-only\ndelivery: local-only\n---\nAnswer the chat.\nSTUB:event-gap=%s\n' "$bot" "$gap" > "$W/checkout/bots/$bot/BOT.md"
  fi
done
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM=xterm-256color "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-stop >/dev/null 2>&1; echo "exit=$?"
"$W/pbots" enable pb-other >/dev/null 2>&1; echo "exit=$?"
# The stub variant's second bot runs for two minutes, so the stop has a run to leave alone.
OTHER=""
if [ "$VARIANT" = stub ]; then "$W/pbots" run pb-other > "$W/other.out" 2>&1 & OTHER=$!; fi

# Every tmux call names this run's own server, which starts on no user config.
T="tmux -L pb186 -f /dev/null"
# wait_for <text> <seconds>: polls the pane until the text shows, and prints found or missing.
wait_for() { i=0; while [ $i -lt $(( $2 * 5 )) ]; do $T capture-pane -p -t pb | grep -qF -- "$1" && { echo "found: $1"; return 0; }; sleep 0.2; i=$((i+1)); done; echo "missing: $1"; return 1; }
# shot <name>: saves the pane as text.
shot() { $T capture-pane -p -t pb > "$W/$1.txt"; echo "saved: $W/$1.txt"; }

# Turn 1: choose pb-stop and send. The chat opens on the first bot, so Esc leaves the input,
# b opens the picker, Down and Enter choose pb-stop, and Enter starts typing.
$T new-session -d -s pb -x 100 -y 30 "$W/pui"
wait_for "Message pb-other" 20
$T send-keys -t pb Escape && sleep 0.5 && $T send-keys -t pb -l b && sleep 1
$T send-keys -t pb Down && sleep 0.5 && $T send-keys -t pb Enter && sleep 1 && $T send-keys -t pb Enter
wait_for "Message pb-stop" 10
# A key that follows typed text at once reads as part of a paste, so Enter waits a moment.
$T send-keys -t pb -l "hello stop" && sleep 0.5 && $T send-keys -t pb Enter
wait_for "Esc to stop" 20 && sleep 3 && shot working
grep -n -F 'Esc to stop' "$W/working.txt"

# Turn 2: Esc stops, and a second Esc does nothing.
$T send-keys -t pb Escape && sleep 0.5 && shot stopping
grep -n -F 'stopping' "$W/stopping.txt"; echo "stop key left: $(grep -c -F 'Esc to stop' "$W/stopping.txt")"
$T send-keys -t pb Escape && sleep 0.3

# Turn 3: the stopped turn, then the input back.
wait_for "stopped by you" 60
wait_for "Enter send" 60 && sleep 1 && shot stopped
grep -n -F 'stopped by you' "$W/stopped.txt"; grep -n -F 'Message pb-stop' "$W/stopped.txt"; grep -n -F 'Esc leave' "$W/stopped.txt" | head -1
echo "raw failure rows: $(grep -c -F 'failed: stopped-by-operator' "$W/stopped.txt")"

# Turn 4: the record and the other run.
"$W/pbots" status 2>&1 | grep -F 'pb-stop'
[ -n "$OTHER" ] && echo "other run alive: $(kill -0 "$OTHER" 2>/dev/null && echo yes || echo no)"
$T kill-server
```

```bash
# Last. Stop the other run and remove the throwaway world.
tmux -L pb186 kill-server 2>/dev/null; [ -n "$OTHER" ] && kill "$OTHER" 2>/dev/null; rm -rf "$W" && unset -f wait_for shot
```

### Turn 1 -- the send works

- Action: the block chooses `pb-stop`, sends `hello stop` and reads the frame a few seconds in.
- Expected: `found: Esc to stop`, and the working row reads `pb-stop · <step>… <seconds> · Esc to stop`.

### Turn 2 -- Esc stops once

- Action: the block presses Esc, reads the frame, and presses Esc again.
- Expected: the working row reads `pb-stop · stopping…` and `stop key left: 0`.

### Turn 3 -- the stopped turn and the input

- Action: the block waits for the stopped turn and for the send to return.
- Expected: `found: stopped by you` and `found: Enter send`. A row reads `⊘ stopped by you`, the input row reads `Message pb-stop`, a status row holds `Esc leave`, and `raw failure rows: 0`.

### Turn 4 -- the record and the other run

- Action: the block reads `bots status` and checks the other run.
- Expected: the `pb-stop` row names `stopped-by-operator`. In the stub variant `other run alive: yes`.

### Expected

- Esc while a send is out stops that send's run, and a second Esc while it stops does nothing.
- The stopped turn reads `stopped by you` behind the stopped mark, never as a red failure.
- The sent line does not come back into the input.
- The run record says the operator stopped it, and another bot's run goes on.

### Evidence

Keep `working.txt`, `stopping.txt`, `stopped.txt` and every line the block printed. Name the variant, and for the external variant the model the bot names.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: the run is not stopped, the turn reads `failed`, the line comes back into the input, a second Esc leaves the input, `bots status` names another reason, or `other run alive: no` in the stub variant.
- **Skip**: no tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in, or the model answering before the Esc landed, naming the blocker

### Failure Triage

1. `missing: Message pb-stop`: the picker did not choose the bot. Read `$T capture-pane -p -t pb` and check both bots are listed in name order.
2. `missing: stopped by you` in the external variant: the model may have finished before the Esc. Read the transcript for a full reply and record a `SKIP` naming that.
3. The status line keeps `Esc stop` long after the stopped turn: the CLI did not exit. Check `ps` for a `bots.cjs chat` process; the screen kills its group ten seconds after the signal.
4. The status row names the run as failed: that row comes from the Activity read, which files an operator stop under failed. It is a known runtime finding and does not fail this scenario, which reads the turn and the record.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/chat-stop-send.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `watchSend` asks the send's own run to stop on SIGTERM and writes the stop line |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `requestStop` with a run id |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | `chat_send_watched` signals the child and kills its group after the grace |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | The `Esc stop` row while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The stop action and the stopped outcome |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The stopped turn |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-186
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/chat-stop-send.md`
