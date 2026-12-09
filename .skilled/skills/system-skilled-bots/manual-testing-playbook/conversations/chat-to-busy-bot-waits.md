---
title: "BOT-096 -- A chat message to a busy bot waits and is answered once the bot is free"
description: "This scenario validates the conversations for `BOT-096`. It sends a two-line fixture conversation to a bot that is inside another run: the first line is saved and waits with no reply, no quarantine and exit 6, is answered once by the drain after the run ends, and the second line is answered at once."
version: 1.0.3.0
---

# BOT-096 -- A chat message to a busy bot waits and is answered once the bot is free

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-096`.

---

## 1. OVERVIEW

A run of `pb-chatwait` is under way when the operator sends it a chat message. The send appends the human message, queues a chat request and drains it at once. The drain finds the bot's lease held, so the request is deferred: it goes back to the watched folder with `"attempts": 0`, `"deferrals": 1` and a not-before time about 30 seconds later, and no bot message is appended. The send prints its working line, then the notice that the bot is busy, no reply, and exits 6, the `waiting` code. Once the first run ends and the wait passes, a drain runs the waiting request and appends exactly one bot message under the waiting human message. A second line sent while the bot is free is answered at once. The conversation then holds four messages, human, bot, human, bot, and nothing is quarantined.

The two lines are a fixture conversation: the block writes them to `$W/conversation.txt` and sends each line as it stands in that file, so the stub run and the live run send the same text.

### Why This Matters

A chat request is never dispatched twice, because a second dispatch would answer a conversation the person has already moved on in. Before the busy wait, that rule quarantined a chat message on its first `lease-held` refusal, so a person who wrote to a working bot lost the message with a failure reply. Now the message waits for the bot and gets one answer. The send says so instead of ending with no reply: it prints its working line, then `bots: pb-chatwait is busy with another run; your message waits and runs when it is free`, and exits 6, the `waiting` code. A refusal that saved nothing still exits 4, so a waiting message and a refusal never read alike. The answer arrives with the next drain.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-096` and confirm the expected signals without contradictory evidence.

- Objective: Prove a chat message to a bot inside another run waits for the bot, is answered exactly once after the run ends and is never quarantined, and that the next message to the free bot is answered at once.
- Real user request: `I wrote to my bot while it was still busy with a job. Make sure my message gets one answer when it is free, and nothing is thrown away.`
- Prompt: `I wrote to my bot while it was still busy with a job. Make sure my message gets one answer when it is free, and nothing is thrown away.`
- Expected execution process: build the world and the fixture conversation, approve the bot, start one run in the background so it holds the lease, send the first line, read the queued request and the transcript, let the first run end and the wait pass, drain, read the transcript, send the second line, read the transcript and the queue folders, then remove the world.
- Expected signals: the first send prints `· pb-chatwait · working…` and `bots: pb-chatwait is busy with another run; your message waits and runs when it is free`, no `pb-chatwait ›` line and `exit=6`. The watched folder holds one request with `"attempts": 0`, `"deferrals": 1` and a `"notBefore"`. The transcript then holds one message, `human`. The drain after the run prints `<request id> ran` with `exit=0`, and the transcript holds `human,bot`. The second send prints `pb-chatwait › <reply>` and `exit=0`, and the transcript holds `human,bot,human,bot`. The quarantine folder lists nothing.
- Desired user-visible outcome: the operator sees the first message wait without a failure reply, get one answer after the busy run, and the next message answered straight away.
- Pass/fail: PASS if the first send prints the busy notice, no reply and `exit=6`, the request waits with `"attempts": 0` and `"deferrals": 1`, the drain names `ran`, the final roles read `human,bot,human,bot` and the quarantine folder is empty. FAIL if any line names `quarantined`, the first send ends without the busy notice or with a reply, a bot message appears while the first run still holds the lease, a human message gets two bot messages or `attempts` is above 0.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `I wrote to my bot while it was still busy with a job. Make sure my message gets one answer when it is free, and nothing is thrown away.`

> **Recursion guard.** The command line of `bots run`, `bots chat` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Keep those words out of bot ids, temp paths and messages, and start the commands from a plain terminal, not from inside an AI runtime session.

> **Executor stand-in.** `pbots` puts the shipped test executor first on PATH, so `runtime: {kind: cli-codex}` resolves to a stub that reads the `STUB:` lines in the bot body and never calls a model. `STUB:sleep-unless-flag=60` keeps a run inside the body until the file `$W/acct/fast-flag` exists, so the first run holds the lease until the block creates that file, and every later run answers at once.

> **The first send exits 6.** The chat send appends the human message, queues the request and drains it once. A deferred request is still in the watched folder when that pass ends, so the send has no reply to print. It prints `bots: <bot> is busy with another run; your message waits and runs when it is free` and exits 6, the `waiting` code. That exit is the message saved and waiting, not a lost message, and a refusal that saved nothing still exits 4.

### Commands

Run from the repository root in a POSIX shell. One block, four turns.

```bash
# 1. Build a throwaway world and the two-line fixture conversation.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chatwait" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chatwait\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat message in one short sentence.\nSTUB:sleep-unless-flag=60\n' > "$W/checkout/bots/pb-chatwait/BOT.md"
printf 'Are you still on the nightly job?\nThanks, what is next on your list?\n' > "$W/conversation.txt"
# 2. Commit the world and define three helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat wait world"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
line() { sed -n "${1}p" "$W/conversation.txt"; }
roles() { pbots chat pb-chatwait --transcript --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'; }
# 3. Approve the bot, then start one run in the background and let it take the lease.
pbots enable pb-chatwait; echo "exit=$?"
pbots run pb-chatwait > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
ls "$W"/state/*/leases/*.lock
# 4. Turn 1: send the first line while the bot is busy, then read the queue and the transcript.
pbots chat pb-chatwait --message "$(line 1)"; echo "exit=$?"
cat "$W"/state/*/requests/inbox/*.json
roles
# 5. Turn 2: let the first run end, wait out the not-before time, then drain.
touch "$W/acct/fast-flag"
wait "$RUN"; cat "$W/run.log"
sleep 35
pbots drain; echo "exit=$?"
roles
# 6. Turn 3: send the second line to the free bot.
pbots chat pb-chatwait --message "$(line 2)"; echo "exit=$?"
# 7. Turn 4: read the whole conversation and the queue folders.
roles
pbots chat pb-chatwait --transcript
ls "$W"/state/*/requests/inbox "$W"/state/*/requests/done "$W"/state/*/requests/quarantine
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots line roles
```

#### External executor

The same turns with the bot on a real executor. The background run is held busy by a long written answer, and a chat message gets a one sentence answer, so the body tells the model which to give. The bot declares `sandbox: read-only`, the only posture the posture matrix admits for `cli-pi`.

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a run whose ancestry names an executor.

> **A live model.** `pb-chatwait` declares `runtime: {kind: cli-pi, model: glm-5.3-flash}`, which the cli-pi command builder composes to `llmgateway/glm-5.3-flash`. Each run is one model call and needs network access. What the model answers is not graded beyond being non-empty.

> **The operator's own login.** The world helper keeps `HOME` as it is, because the child authenticates from the operator's own Pi config directory. The queue state, the conversation and the run folders land under `$W`.

> **Preconditions.** Run these in the shell that will run the steps, and record each. `command -v pi` prints a path. `pi auth check --provider llmgateway` prints `ready`. `pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'` prints `1`. Judge each send by its output text and never by an exit code alone, and a run that prints `No API key found for the selected model` never reached a model.

```bash
# 1. Build a throwaway world with the same bot on a real executor, and the fixture conversation.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chatwait" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chatwait\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nIf the prompt holds a chat message, answer it in one short sentence and nothing else. Otherwise write every whole number from 1 to 400 in English words, one per line, and nothing else. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-chatwait/BOT.md"
printf 'Are you still on the nightly job?\nThanks, what is next on your list?\n' > "$W/conversation.txt"
# 2. Commit the world, run the three preconditions and define three helpers.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat wait world"
command -v pi; echo "exit=$?"
pi auth check --provider llmgateway; echo "exit=$?"
pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
line() { sed -n "${1}p" "$W/conversation.txt"; }
roles() { pbots chat pb-chatwait --transcript --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'; }
# 3. Approve the bot, then start one run in the background and let it take the lease.
pbots enable pb-chatwait; echo "exit=$?"
pbots run pb-chatwait > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
ls "$W"/state/*/leases/*.lock
# 4. Turn 1: send the first line while the bot is busy, then read the queue and the transcript.
pbots chat pb-chatwait --message "$(line 1)"; echo "exit=$?"
kill -0 "$RUN" && echo "holder still running"
cat "$W"/state/*/requests/inbox/*.json
roles
# 5. Turn 2: let the first run end, wait out the not-before time, then drain.
wait "$RUN"; cat "$W/run.log" | tail -n 3
sleep 35
pbots drain; echo "exit=$?"
roles
# 6. Turn 3: send the second line to the free bot.
pbots chat pb-chatwait --message "$(line 2)"; echo "exit=$?"
# 7. Turn 4: read the whole conversation and the queue folders.
roles
pbots chat pb-chatwait --transcript
ls "$W"/state/*/requests/inbox "$W"/state/*/requests/done "$W"/state/*/requests/quarantine
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots line roles
```

Both variants report the same queue and conversation signals, so the turns below hold for either. With the external executor the replies are the model's own words.

### Turn 1 -- the first line waits

- Expected: the enable step prints `bots: pb-chatwait no longer disabled` with `exit=0`, after a warning that no schedule is installed. The lease listing names one `.lock` file.
- Expected: the send prints `· pb-chatwait · working…` and then `bots: pb-chatwait is busy with another run; your message waits and runs when it is free` on stderr, no line starting `pb-chatwait ›`, no `failed` text and `exit=6`.
- Expected: the watched folder holds one request whose `"source"` is the chat source, with `"attempts": 0`, `"deferrals": 1`, a `"notBefore"` about 30 seconds after the send and a `"conversationId"` of `pb-chatwait`.
- Expected: `roles: human`. The waiting message has no bot message under it.
- External executor: `holder still running` prints, which proves the bot was busy when the line was sent. Without it the external run is a SKIP for timing, never a FAIL.

### Turn 2 -- the drain answers the waiting line once

- Expected: `$W/run.log` holds `bots: pb-chatwait run <run id> completed`.
- Expected: the drain prints `<request id> ran` with the same request id and `exit=0`.
- Expected: `roles: human,bot`.

### Turn 3 -- the second line is answered at once

- Expected: `pb-chatwait › <reply>` on stdout and `exit=0`. The stub replies `stub done`.

### Turn 4 -- the conversation holds two answered lines

- Expected: `roles: human,bot,human,bot`.
- Expected: the readable transcript shows the two fixture lines as the human messages, each followed by one bot message.
- Expected: the watched folder is empty, the done folder holds two request files and the quarantine folder lists nothing.

### Expected

- The first send: working line, the busy notice, no reply, `exit=6`.
- The request waits with `"attempts": 0` and `"deferrals": 1`.
- `roles: human`, then `roles: human,bot` after the drain, then `roles: human,bot,human,bot` after the second send.
- The drain names `ran` and exits 0, the second send prints one reply and exits 0, and nothing is quarantined.

### Evidence

The enable line, the first send with its notice and exit, the request file, each `roles:` line, the run log line, the drain line with its exit, the second send with its exit, the readable transcript and the three folder listings.

### Pass / Fail

- **Pass**: the first send prints the busy notice, no reply and `exit=6`, the request waits with `"attempts": 0` and `"deferrals": 1`, the drain names `ran`, the final roles read `human,bot,human,bot` and the quarantine folder is empty.
- **Fail**: any `quarantined` line, no busy notice on the first send, a bot message under the first line before the busy run ends, two bot messages under one human message or an `attempts` value above 0.
- **Skip**: only when node or git is unavailable, when the external executor's `pi` is missing or unauthenticated, when the external holder had already finished before the first send or when the recursion guard refused a command with exit 3, naming that blocker.

### Failure Triage

1. `quarantined: chat-retry` or a failure bot message on the first send: a busy bot still ends a chat request. Read `routeOutcome` and the chat rule in `runtime/lib/request-drain.ts`.
2. The first send printed a reply: the background run did not hold the lease. Check the lease listing and `$W/run.log`.
3. The first send printed no busy notice: the deferred branch of `sendMessage` in `.skilled/bin/bots.cjs` did not run, so the drain reported another outcome. Read the drain's outcome line. An exit of 1 there is a failure after the line was appended, and an exit of 4 is a refusal that saved nothing, so neither of them is the wait.
4. The drain printed nothing and exited 1: the not-before time had not come. Compare `"notBefore"` with the clock and raise the `sleep 35`.
5. Two bot messages under the first line: the request was dispatched twice. Read `appendReply` in `runtime/lib/request-drain.ts`.
6. Exit 3: the recursion guard fired. Check the shell ancestry and the temp path.
7. External executor, `No API key found for the selected model`: run `pi auth check --provider llmgateway` and log in again.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-to-busy-bot-waits.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Defers a chat request on a busy bot and appends one reply when it runs |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | `deferRequest`, `retryDelayMs` and `notDueYet` |
| `.skilled/bin/bots.cjs` | The chat send drains its own request and prints the reply it finds |
| `.skilled/skills/system-skilled-bots/runtime/tests/busy-wait.vitest.ts` | Automated coverage of a chat request that waits on its first `lease-held` |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-096
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-to-busy-bot-waits.md`
