---
title: "BOT-089 -- A failed send's line returns only to the conversation it was sent from"
description: "This scenario proves that a chat line whose run fails after the operator moved to another conversation of the same bot goes into no draft there, the resend key stays with the originating conversation, `Up` still recalls the line from the bot's history and both conversation files keep what each send appended."
version: 1.0.4.0
---

# BOT-089 -- A failed send's line returns only to the conversation it was sent from

This document is the execution contract for `BOT-089`. It names the send, the keys and the rows it proves, and it gives one bash block an operator runs from a plain terminal. It is also a scripted test conversation: the block seeds conversation `side` with one line, and the screen sends one more line from the bot's own conversation.

---

## 1. OVERVIEW

The operator builds the release binary and makes a throwaway world holding one chat bot, `pb-chat`, with a second named conversation, `side`, seeded by one CLI send before the screen opens. The screen opens on the Chat tab on `pb-chat`'s own conversation. The operator types `run the report` and presses `Enter`, waits for the run to fail, then moves to conversation `side` through the picker. The line was written for `pb-chat`'s own conversation, so it must not land in the composer on `side`, where the next `Enter` would send it to a conversation it was never written for. The notice row still names the failure, and `Up` still recalls the line, because the composer history belongs to the bot.

The scenario runs twice, once per executor variant. The stub variant writes a stand-in `codex` that sleeps four seconds and exits 1. The external variant makes `pb-chat` a `cli-pi` bot on `glm-5.3-flash` with a four second budget and a prompt that asks for a long answer, so the real run is stopped by its own timeout and fails.

### Why This Matters

Before this fix the send's reply named only its bot, so a failed line came back into whatever conversation of that bot the operator was reading. One `Enter` later the line went out to the wrong conversation, with nothing on screen to say it had moved. A line belongs to the conversation it was typed in, and the failure must say so by staying out of every other draft.

---

## 2. SCENARIO CONTRACT

- Objective: Prove that a failed send's line goes back only into the conversation it was sent from, that the failure is still named, and that the line is still recallable from the bot's history.
- Real user request: `Send my bot a line, switch to another of its conversations while it runs, and show me the failed line does not end up in that other conversation's draft.`
- Prompt: `Send my bot a line, switch to another of its conversations while it runs, and show me the failed line does not end up in that other conversation's draft.`
- Expected execution process: build the binary, make the world with one chat bot, seed conversation `side` with one CLI send, open the screen at 120 columns by 30 rows, type `run the report` and press `Enter`, wait for the notice row, then press `Esc`, `b`, `Down` and `Enter` to choose `side`, read the composer and the notice row, press `Up`, leave with `Ctrl+D` twice, then read both conversations as JSON.
- Expected signals: after the switch the caption on the pane's first row reads `pb-chat · hello side · 2 messages` over the seeded line `hello side`. After the failure the composer row on `side` reads `❯ Enter to type` at rest or `❯   Message pb-chat` once `Enter` focuses it, never `❯ run the report`. The notice row above the composer names `bots: chat --message exited 1`. `Up` draws `❯ run the report`. `exit=0` for both reads, `pb-chat`'s own conversation holding `run the report` and a bot message whose text starts `failed: `, and `side` holding only its seeded messages.
- Desired user-visible outcome: the operator sees the failure named while reading `side`, finds no stray line in `side`'s draft, and can still pull the line back on purpose with `Up`.
- Pass/fail: PASS if the composer on `side` stays empty after the failure, the notice row names the failure, `Up` recalls the line and the two files hold what this contract names. FAIL if `run the report` appears in the composer on `side` without `Up`, or either file holds another count or text.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Send my bot a line, switch to another of its conversations while it runs, and show me the failed line does not end up in that other conversation's draft.`

> **A real terminal only.** Run this from a real interactive terminal or a detached tmux session started with a clean environment, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry or environment names an executor.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, with its own state root, so nothing here touches the operator's own bots or conversations. The identity is `local/bots-playbook`.

> **Two executor variants.** Set `VARIANT=stub` for the stand-in that sleeps and exits 1, or `VARIANT=external` for a real `pi` run on llmgateway `glm-5.3-flash`, which its four second budget stops. The external variant needs the `pi` CLI logged in to llmgateway and network access.

> **Wait for the failure, then switch.** The send keeps the composer's keys, where `Esc` is `Esc stop`, so press `Esc` only once the notice row draws, about four seconds after the send. Then `b`, `Down` and `Enter` choose `side`.

### Commands

Run from the repository root in a POSIX shell. One block, five turns: the block builds the binary and the world once, opens the screen, reads both conversations once the screen has exited and runs the focused resend-key test with the throwaway state root. The second block removes the world.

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
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 4}\n---\nYou are a test chat bot. Answer every message with an essay of at least 800 words. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-chat/BOT.md"
  penv() { env SKILLED_BOTS_STATE_ROOT="$W/state" "$@"; }
else
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
  # The stand-in sleeps four seconds, prints one line to stderr and exits 1, so the run fails late.
  printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0-standin"; exit 0; fi\ncat >/dev/null\nsleep 4\necho "partial output" >&2\nexit 1\n' > "$W/bin/codex" && chmod +x "$W/bin/codex"
  penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Seed conversation side with one line. Its run fails too, which is fine: the file now exists.
pbots chat pb-chat --conversation side --message "hello side" >/dev/null 2>&1; echo "seed exit=$?"
# 3. Open the screen at 120 by 30. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 4. Read what the scenario changed: the bot's own conversation and conversation side.
pbots chat pb-chat --transcript --json; echo "exit=$?"
pbots chat pb-chat --conversation side --transcript --json; echo "exit=$?"
SKILLED_BOTS_STATE_ROOT="$W/state" cargo test --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" tx_06_a_failed_send_draws_no_resend_key_on_another_conversation
echo "resend scope test exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the bot's own conversation

- Action: in the shell where step 1 defined `pui`, run `pui` and wait for the first reads to land.
- Expected: the caption on the pane's first row reads `pb-chat · 0 messages`, and the composer row reads `❯   Message pb-chat`.

### Turn 2 -- the line goes out and the operator moves to conversation side

- Action: type `run the report`, wait a quarter second and press `Enter`. Wait for the notice row, about four seconds, then press `Esc`, `b`, wait half a second for the conversation list, press `Down` until the row `side` under `pb-chat` is highlighted and press `Enter`.
- Expected: while the send is out the transcript of the bot's own conversation shows the working line `pb-chat · working…`.
- Expected: after `Enter` on `side` the transcript shows the seeded line `hello side` and its bot reply under the pane's title `pb-chat · hello side · 2 messages`, so the pane reads `side`, not the bot's own conversation, which holds only the line out.

### Turn 3 -- the failure is named while side is on screen

- Action: read the notice row above the composer's top rule, still drawn on `side` after the switch.
- Expected: the notice row above the composer's top rule names `bots: chat --message exited 1: <request-id> quarantined: <cause>`.
- Expected: the composer row reads `❯ Enter to type` at rest. Press `Enter` once to focus it: it reads `❯   Message pb-chat`. The line `run the report` is not in the draft on `side`.

```text
bots: chat --message exited 1: <request-id> quarantined: <cause>
❯   Message pb-chat
```

The block above is one run's notice after `Enter`. The request id and the cause after the colon differ by run and by variant. The CLI prints that quarantine line in place of the stand-in's stderr text. A focused composer with an empty draft draws only its prompt row, `❯   Message pb-chat`, with no key label on it, and at rest that row reads `❯ Enter to type`.

### Turn 4 -- the line is still recallable on purpose

- Action: press `Up` once.
- Expected: the composer row reads `❯ run the report`, because the history belongs to the bot. Press `Ctrl+U` to clear it without sending.

### Turn 5 -- the screen is left and both conversations are read

- Action: press `Ctrl+D` twice, then run the reads of step 4.
- Expected: the first read prints `exit=0` and an object with `"conversationId": "pb-chat"` whose messages are `run the report` from `"role": "human"` and one `"role": "bot"` message whose text starts `failed: `.
- Expected: the second read prints `exit=0` and an object with `"conversationId": "side"` whose messages are the seeded `hello side` and its own bot reply, and no `run the report`.

### Expected

- The seeded line `hello side` under the pane's title `pb-chat · hello side · 2 messages` after the switch.
- The notice row naming `bots: chat --message exited 1` without the resend key and an empty composer on `side` after the failure: `❯ Enter to type` at rest, `❯   Message pb-chat` once focused.
- `❯ run the report` after one `Up`.
- Two reads with `exit=0`: the own conversation holds the line and a failed bot message, and `side` holds no `run the report`.
- The focused test reports `tx_06_a_failed_send_draws_no_resend_key_on_another_conversation ... ok`, one passed and `resend scope test exit=0`, proving the key is absent on `side` and present on the originating conversation with its draft.

### Evidence

Copy the frame right after the switch with the pane's title and the seeded line. Copy the frame after the failure with the notice row and the composer row whole. Copy the frame after `Up`. Copy both transcript objects with their exit lines. Name the variant, and for the external variant the model the dispatch receipt names.

### Pass / Fail

- **Pass**: after the failure the composer on `side` holds no draft (`❯ Enter to type` or `❯   Message pb-chat`), the notice row names the failure without the resend key, the focused test confirms the key is on the originating conversation only, `Up` recalls `❯ run the report` and both reads print `exit=0` with the messages named above.
- **Fail**: `❯ run the report` stands in the composer on `side` before `Up` is pressed, the notice row shows the resend key on `side`, the focused test fails, `Up` recalls nothing or a file holds another count or text.
- **Skip**: no interactive terminal or tmux, `cargo` missing, the release build failing or the external variant's `pi` missing or not logged in, naming the blocker.

### Failure Triage

1. `run the report` appears in the composer on `side`: the send's reply did not carry its conversation, so the line returned to the conversation on screen. Read `on_chat_sent` and `restore_failed_text` in `update/chat.rs`.
2. The picker shows no `side` row: the conversation list had not landed. Close the picker with `Esc`, press `b` again and wait for the row.
3. The notice row reads `exited 1`: the recursion guard failed the chat send because the screen ran inside an AI session or with an executor word in its environment, and a chat send reports the guard as a failed run, never as exit 3. Start it from a plain terminal or a clean tmux session.
4. The external run answers instead of failing: the model wrote its answer inside the four second budget. Lower `timeoutSeconds` to 2 and run again.
5. `Enter` right after the typed line sends nothing: a driver that types faster than a person can have its `Enter` taken as part of a paste burst. A driver such as `tmux send-keys` waits a quarter second between the text and `Enter`.
6. After the switch `Up` scrolls instead of recalling: choosing from the picker leaves the composer at rest, `❯ Enter to type`. Press `Enter` once to focus it, as Turn 3 says.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-failed-line-stays-with-its-conversation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | `on_chat_sent` and `restore_failed_text` put a failed line back only on its own bot and conversation |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/messages.rs` | `Msg::ChatSent` carries the conversation the send was written in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs` | The chat worker names the job's conversation on its reply |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` |
| `.skilled/bin/bots.cjs` | `chat --conversation` seeds and reads the named conversation |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-089
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-failed-line-stays-with-its-conversation.md`
