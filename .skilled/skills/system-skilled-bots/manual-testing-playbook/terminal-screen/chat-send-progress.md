---
title: "BOT-187 -- The chat's working line names the step its run reached beside the seconds"
description: "This scenario proves that while a chat send is out the working line reads the bot, the step its run reached, the seconds since the send and the stop key, that the step moves from working through starting, writing and finishing as the run's events arrive, that a run whose log carries no event word stays on working, and that no progress line reaches a notice or the transcript."
version: 1.0.1.0
---

# BOT-187 -- The chat's working line names the step its run reached beside the seconds

This document is the execution contract for `BOT-187`. It names the world, the rows the screen must draw and when, and it gives one bash block that reads the frames headless from a private tmux server.

---

## 1. OVERVIEW

The operator builds the release binary and a throwaway world with one chat bot, opens the screen at 100 columns by 30 rows in a private tmux server and sends `hello steps`. While the run works they read the working line every two seconds. With the stub executor, whose three events each hold four seconds, the line moves through `starting`, `writing` and `finishing` beside rising seconds. With a real `cli-pi` bot, whose log is plain text, it stays on `working`. Once the reply lands no row holds a `· pb-step ·` progress line.

The scenario runs twice, once per executor variant: the stub variant with the shipped stub executor, and the external variant with a real `cli-pi` bot on llmgateway `glm-5.3-flash`.

### Why This Matters

A run can take minutes, and seconds alone do not say whether the bot is still getting somewhere. The step comes from the type of the run's last event through a fixed map, never from its output text, so the line says what the run is doing without showing anything the run wrote.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the working line follows the run's step beside the seconds, and that the progress lines stay out of every notice.
- Real user request: `Show me what the bot is doing while it works on my message.`
- Prompt: `Show me what the bot is doing while it works on my message.`
- Expected execution process: build the binary, make the world, open the screen, send one line, read the working line every two seconds until the reply lands, then read the final frame.
- Expected signals: every working row read matches `pb-step · <step>… <n>s · Esc to stop`, and the seconds never go down. In the stub variant the steps read include `starting`, `writing` and `finishing`, in that order. In the external variant every step read is `working`. In the final frame a row holds the reply, and `progress rows: 0`.
- Desired user-visible outcome: the operator sees which step the bot is at and for how long, and the reply lands with nothing left of the progress.
- Pass/fail: PASS if every expected signal holds in both variants. FAIL if the line shows run output, the steps run out of order, the stub variant shows fewer than two different steps, or a progress line reaches a notice or the transcript.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me what the bot is doing while it works on my message.`

> **tmux, no window.** Every frame is read from a private tmux server started on no user config, so the run needs no display and an executor CLI can drive it. Run the block from a plain shell or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry or environment names an executor.

> **No live state.** The world holds its own bot under a throwaway folder, with its own state root, and the identity `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the stub executor, or `VARIANT=external` for a real `cli-pi` bot on llmgateway `glm-5.3-flash`. The external variant needs the `pi` CLI logged in to llmgateway and network access.

### Commands

Run from the repository root in a POSIX shell. The first block builds the world and reads the frames, the second removes the world.

```bash
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-step" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q -b main && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-step\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nYou are a test bot. Reply to every message with exactly one line and nothing else: step answer\n' > "$W/checkout/bots/pb-step/BOT.md"
else
  printf -- '---\nid: pb-step\ntrigger: {kind: manual}\nruntime: {kind: cli-claude-code}\nisolation: shared\nsandbox: read-only\ndelivery: local-only\n---\nAnswer the chat.\nSTUB:event-gap=4\n' > "$W/checkout/bots/pb-step/BOT.md"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bot"
if [ "$VARIANT" = external ]; then WENV="SKILLED_BOTS_STATE_ROOT=$W/state"; else WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; fi
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM=xterm-256color "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
"$W/pbots" enable pb-step >/dev/null 2>&1; echo "exit=$?"

# Every tmux call names this run's own server, which starts on no user config.
T="tmux -L pb187 -f /dev/null"
# wait_for <text> <seconds>: polls the pane until the text shows, and prints found or missing.
wait_for() { i=0; while [ $i -lt $(( $2 * 5 )) ]; do $T capture-pane -p -t pb | grep -qF -- "$1" && { echo "found: $1"; return 0; }; sleep 0.2; i=$((i+1)); done; echo "missing: $1"; return 1; }

# Turn 1: send, then read the working row every two seconds until it is gone.
$T new-session -d -s pb -x 100 -y 30 "$W/pui"
wait_for "Message pb-step" 20
# A key that follows typed text at once reads as part of a paste, so Enter waits a moment.
$T send-keys -t pb -l "hello steps" && sleep 0.5 && $T send-keys -t pb Enter
wait_for "Esc to stop" 20
: > "$W/steps.txt"
while $T capture-pane -p -t pb | grep -qF 'Esc to stop'; do
  $T capture-pane -p -t pb | grep -F 'Esc to stop' | sed 's/^ *[^ ]* //' >> "$W/steps.txt"
  sleep 2
done
cat "$W/steps.txt"
echo "steps seen: $(sed -E 's/^pb-step · ([a-z ]+)… .*/\1/' "$W/steps.txt" | uniq | tr '\n' ',')"

# Turn 2: the reply and no progress left behind.
sleep 2 && $T capture-pane -p -t pb > "$W/final.txt"
grep -n -E 'step answer|Answer the chat|Looked at the task' "$W/final.txt" | head -3
echo "progress rows: $(grep -c -F '· pb-step ·' "$W/final.txt")"
$T kill-server
```

```bash
# Last. Remove the throwaway world.
tmux -L pb187 kill-server 2>/dev/null; rm -rf "$W" && unset -f wait_for
```

### Turn 1 -- the working line follows the run

- Action: the block sends `hello steps` and reads the working row every two seconds until it goes.
- Expected: every line in `steps.txt` reads `pb-step · <step>… <n>s · Esc to stop` with the seconds never going down. In the stub variant `steps seen:` holds `starting`, `writing` and `finishing` in that order, after an optional first `working`. In the external variant it reads `working,`.

### Turn 2 -- nothing of the progress stays

- Action: the block reads the frame after the reply lands.
- Expected: a row holds the reply text and `progress rows: 0`.

### Expected

- The working line names the bot, the step, the seconds and the stop key.
- The step follows the run's event types in the stub variant and stays on `working` for a plain-text log.
- No progress line reaches a notice or the transcript.

### Evidence

Keep `steps.txt`, `final.txt` and every line the block printed. Name the variant, and for the external variant the model the bot names.

### Pass / Fail

- **Pass**: every expected line above holds in the variant run.
- **Fail**: a working row shows run output, the seconds go down, the steps run out of order, the stub variant shows fewer than two different steps, or `progress rows` is above 0.
- **Skip**: no tmux, `cargo` missing or the release build failing, the CLI refusing with `child-write-refused` or exit 3 because the run sits inside an AI session, or for the external variant `pi` missing, not logged in or the model never answering, naming the blocker

### Failure Triage

1. `missing: Esc to stop`: the send did not go out, or the reply landed in under a second. Read `$T capture-pane -p -t pb` for a refusal.
2. The stub variant shows only `working`: the stub's events landed before the first read. Check the BOT.md body still carries `STUB:event-gap=4`.
3. `progress rows` above 0: the screen's filter let a step line through. `without_progress` in `cli/write.rs` drops every `· <bot> · <step>…` line.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/chat-send-progress.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `SEND_STEPS` and `watchSend` write one step line per new event type, at most once a second |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | `readRunProgress` reads the type of the run's last event |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | `chat_send_watched` reads the step lines while the send runs, `without_progress` drops them |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line with the step, the seconds and the stop key |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-187
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/chat-send-progress.md`
