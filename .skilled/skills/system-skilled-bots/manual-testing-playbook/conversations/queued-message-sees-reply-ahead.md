---
title: "BOT-117 -- A chat message queued behind a running one sees that run's reply"
description: "This scenario validates the conversations for `BOT-117`. It sends a second Telegram line through the local stand-in while the first line's run still holds the bot, then proves the second run is handed the first line, the first reply and its own line last, because the drain renders the conversation at dispatch, on the stub executor and on pi GLM 5.3 Flash."
version: 1.0.5.0
---

# BOT-117 -- A chat message queued behind a running one sees that run's reply

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-117`.

---

## 1. OVERVIEW

A person sends one line, and while its run works sends a follow-up that depends on the answer. The follow-up is stored and queued at once, but its run starts only after the first run ends. The drain renders the conversation block from the file just before that run, so the second run is handed `line 1, reply 1, line 2`, in that order, and never a block frozen before the first reply existed. The stub run holds the bot with a flag file, and the live run holds it for the length of one model call.

### Why This Matters

A block rendered when the message arrived would miss the reply that came after it, so a quick follow-up would be answered as if the first answer had never been given. Rendering at dispatch is what makes a fast typist's second message make sense to the bot.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-117` and confirm the expected signals without contradictory evidence.

- Objective: Prove a line queued behind a running one is answered with that run's reply in view, and that its own line is the last in its block.
- Real user request: `I asked my bot something and sent a follow-up before it answered. The follow-up should be answered knowing the first answer.`
- Prompt: `I asked my bot something and sent a follow-up before it answered. The follow-up should be answered knowing the first answer.`
- Expected execution process: build the world and the two-line fixture, start the first line's run in the background, send the second line while it works, let the first run finish, drain again, then read the roles, the transcript and the stub prompt order or the live reply.
- Expected signals: `first run still working`, `roles: human,human,bot` after the first run, `roles: human,human,bot,bot` after the second, with the stub `second prompt order ok: true`, and with the external executor a second reply naming the fruit of the first; then two lines sent before any run drain in send order, with the stub `send order ok: true` or a live fourth reply naming the colour of the third.
- Desired user-visible outcome: the operator sees a quick follow-up answered with the first answer in mind.
- Pass/fail: PASS if the second line arrived while the first run worked, both runs ran once and the second run saw the first reply before its own line. FAIL if the second run lacks the first reply, sees its line out of place, runs twice or is quarantined.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `I asked my bot something and sent a follow-up before it answered. The follow-up should be answered knowing the first answer.`

> **Recursion guard.** The command line of `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **The transport's local stand-in.** `standin` runs `runtime/tests/fixtures/chat-standin.ts`, which links one chat and feeds each typed line through the transport's own inbound path with the platform replaced in process, so no call leaves loopback and no chat account is needed. It prints `conversation=<id>`, `requests=<n>` and one `chat-hears=<text>` line per reply queued for the chat. The run itself is the real `bots drain`.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and every run answers `stub done`, and once with `VARIANT=external`, where the bot declares `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each drain is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there; the two checks before the first send must print a path and `1`, or the external run is a SKIP naming the missing login.

### Commands

Run from the repository root in a POSIX shell, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nYou are a test chat bot. Answer the newest chat message in one short sentence, using the earlier lines of the conversation when the message refers back to them. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-chat/BOT.md"
else
  printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the newest chat message in one short sentence.\n' > "$W/checkout/bots/pb-chat/BOT.md"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat world"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
standin() { (cd "$RT" && STANDIN_CHECKOUT="$W/checkout" STANDIN_SKILLED_TREE="$W/skilled" "$NODE" --import tsx tests/fixtures/chat-standin.ts "$@"); }
roles() { pbots chat pb-chat --transcript --json --conversation "$1" | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'; }
pbots enable pb-chat; echo "exit=$?"
# The stub run sleeps until the flag exists, so the first run holds the bot while the second line arrives.
if [ "$VARIANT" = stub ]; then printf 'STUB:sleep-unless-flag=60\n' >> "$W/checkout/bots/pb-chat/BOT.md"; git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -qam "hold"; pbots enable pb-chat >/dev/null 2>&1; fi
printf '@pb-chat Pick one fruit at random and name it in one word.\n@pb-chat Which fruit did you just name? Answer with the fruit only.\n@pb-chat Now pick one colour at random and name it in one word.\n@pb-chat Which colour did you just name? Answer with the colour only.\n@pb-chat Count from one to five in words.\n@pb-chat Name one planet in one word.\n@pb-chat Which planet did you just name? Answer with the planet only.\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
# 2. Turn 1: the first line starts a run that holds the bot.
standin setup telegram; echo "exit=$?"
CONV="$(standin send telegram "$(line 1)" | sed -n 's/^conversation=//p')"; echo "conversation: $CONV"
pbots drain > "$W/drain1.log" 2>&1 &
DRAIN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
# 3. Turn 2: the second line arrives while the first run works.
standin send telegram "$(line 2)"; echo "exit=$?"
kill -0 "$DRAIN" 2>/dev/null && echo "first run still working"
touch "$W/acct/fast-flag"
wait "$DRAIN"; cat "$W/drain1.log"
roles "$CONV"
# 4. Turn 3: the second run is handed the first reply.
pbots drain; echo "exit=$?"
roles "$CONV"
pbots chat pb-chat --transcript --conversation "$CONV"
if [ "$VARIANT" = stub ]; then "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];for(const n of fs.readdirSync(d)){const t=JSON.parse(fs.readFileSync(p.join(d,n),"utf8")).prompt;if(!t.includes("Which fruit"))continue;const a=t.indexOf("Pick one fruit"),b=t.indexOf("<bot> stub done"),c=t.indexOf("Which fruit");console.log("second prompt order ok: "+(a>=0&&b>a&&c>b))}' "$W/acct/stub-receipts"; fi
# 5. Turn 4: two lines sent before any run starts are answered in the order they were sent.
standin send telegram "$(line 3)"; echo "exit=$?"
standin send telegram "$(line 4)"; echo "exit=$?"
pbots drain; echo "exit=$?"
roles "$CONV"
pbots chat pb-chat --transcript --conversation "$CONV" | tail -4
if [ "$VARIANT" = stub ]; then "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];let first=false,second=false;for(const n of fs.readdirSync(d)){const t=JSON.parse(fs.readFileSync(p.join(d,n),"utf8")).prompt;const a=t.indexOf("Now pick one colour"),c=t.indexOf("Which colour");if(a>=0&&c<0)first=true;if(c>=0){const b=t.lastIndexOf("<bot> stub done",c);second=a>=0&&b>a&&c>b}}console.log("send order ok: "+(first&&second))' "$W/acct/stub-receipts"; fi
# 6. Turn 5: a line sent while the bot is busy is never overtaken by a later line of the same chat.
rm -f "$W/acct/fast-flag"
standin send telegram "$(line 5)"; echo "exit=$?"
pbots drain > "$W/drain5.log" 2>&1 &
DRAIN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock >/dev/null 2>&1 && break; sleep 0.5; done
standin send telegram "$(line 6)"; echo "exit=$?"
pbots drain; echo "exit=$?"
kill -0 "$DRAIN" 2>/dev/null && echo "bot still busy at the planet line"
touch "$W/acct/fast-flag"
wait "$DRAIN"; cat "$W/drain5.log"
standin send telegram "$(line 7)"; echo "exit=$?"
pbots drain; echo "exit=$?"
echo "waiting in the inbox: $(ls "$W"/state/*/requests/inbox | wc -l | tr -d ' ')"
roles "$CONV"
pbots chat pb-chat --transcript --conversation "$CONV" | tail -4
if [ "$VARIANT" = stub ]; then "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];for(const n of fs.readdirSync(d)){const t=JSON.parse(fs.readFileSync(p.join(d,n),"utf8")).prompt;const a=t.indexOf("Name one planet"),c=t.indexOf("Which planet");if(a<0||c<0)continue;console.log("bot lines between the planet line and its follow-up: "+(t.slice(a,c).match(/<bot> /g)||[]).length)}' "$W/acct/stub-receipts"; fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots standin roles
```

### Turn 1 -- the first run holds the bot

- Expected: the setup and the send print `exit=0`, and the lease listing loop finds one `.lock` file.

### Turn 2 -- the second line waits behind it

- Expected: the send prints `requests=` with at least `1` and the receipt line, and `first run still working` prints, which proves the line arrived while the first run held the bot.
- Expected: the background drain log names one request `ran`.
- Expected: `roles: human,human,bot`: the second line was stored before the first reply landed.
- External: without `first run still working`, the timing did not hold, so the external run is a SKIP for timing, never a FAIL.

### Turn 3 -- the reply ahead of it is in view

- Expected: the drain prints `ran` with `exit=0`, and `roles: human,human,bot,bot`.
- Stub: `second prompt order ok: true`: the second run was handed the first line, then the first reply, then its own line last.
- External: the second reply names the fruit the first reply named.

### Turn 4 -- two lines sent before any run are answered in send order

- Expected: both sends print `exit=0`, the drain names two requests `ran` with `exit=0`, and `roles: human,human,bot,bot,human,human,bot,bot`.
- Stub: `send order ok: true`: the run of the colour line was handed no later line, and the run of the follow-up was handed the colour line, then its reply, then its own line last.
- External: the fourth reply names the colour the third reply named.


### Turn 5 -- a line sent while the bot is busy is never overtaken

- Expected: the planet line's drain runs nothing: it names the counting request `already claimed when this pass began`, prints `1 request(s) remain in the watched folder for the next pass` and `exit=1`, because a conversation with a running request holds its later lines in the inbox. `bot still busy at the planet line` prints.
- Expected: the follow-up's drain names two requests `ran` with `exit=0`, the planet line first, then `waiting in the inbox: 0`, and the roles end `human,human,bot,human,bot,bot`.
- Stub: `bot lines between the planet line and its follow-up: 2`, the counting reply and the planet reply, so the follow-up was handed the planet answer.
- External: the last reply names the planet the reply before it named. Without `bot still busy at the planet line`, the model finished before the planet line arrived, so this turn is a SKIP for timing, never a FAIL.

### Expected

- `first run still working` before the flag is set.
- The roles `human,human,bot`, then `human,human,bot,bot`.
- Stub: `second prompt order ok: true`.
- External: the second reply names the first reply's fruit.
- A line sent while the bot is busy waits in the inbox and runs before the later line of its chat.
- Two lines sent before any run drained in send order: the roles `human,human,bot,bot,human,human,bot,bot`, with the stub `send order ok: true`, or a live fourth reply naming the third reply's colour.

### Evidence

The setup and both send lines, the holder line, the background drain log, both `roles:` lines, the second drain with its exit, the transcript and the stub order line or the two live replies.

### Pass / Fail

- **Pass**: the second line was stored while the first run worked and its run saw the first reply before its own line, two lines sent before any run were answered in send order, and a line sent while the bot was busy was answered before the later line of its chat.
- **Fail**: the second run lacks the first reply, its own line is not last, a request runs twice or is quarantined.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard failed a run, which a drain or a chat send reports as a failed run and never as exit 3, when the external holder had already finished before the second send, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. `second prompt order ok: false`: the run was handed the send-time block. Read `promptAtDispatch` in `runtime/lib/request-drain.ts` and `renderDispatchBlock` in `runtime/lib/conversation.ts`.
2. No `first run still working`: the first run ended before the second send. For the stub, check the flag line in the bot body.
3. The background drain names nothing: the lease loop timed out. Read `$W/drain1.log`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/queued-message-sees-reply-ahead.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Renders the block from the conversation file just before the run |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | The dispatch render: earlier lines, later replies, the run's own line last |
| `.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts` | Automated coverage of the order `h1, b1, h2` and the cleared-message fallback |

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-117
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/queued-message-sees-reply-ahead.md`
