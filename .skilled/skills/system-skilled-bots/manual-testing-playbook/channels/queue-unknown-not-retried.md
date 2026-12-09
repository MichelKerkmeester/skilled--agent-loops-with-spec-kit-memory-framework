---
title: "BOT-058 -- A queued send is written before the I/O and an unknown send is never retried"
description: "This scenario proves that every outbound message reaches the durable send queue before the I/O, that a send whose result is uncertain is recorded `unknown` and never retried, that `bots channel list` reports one linked chat, a queue depth of `0` and a listener that is down, that the entry holds no token value, and that `delivery.ts` names the four channel names beside `desktop`."
version: 1.0.5.0
---

# BOT-058 -- A queued send is written before the I/O and an unknown send is never retried

This document is the execution contract for `BOT-058`. It names the verbs, the records and the requirement it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator puts the OS user on the roster, links a Signal channel and seeds the link record for one chat. A stand-in daemon then accepts the JSON-RPC request and closes the socket without answering, and the operator sends one message. The send is written to the queue before the request leaves, the result is uncertain, and the entry reads `unknown`. A second drain pass sends nothing. `bots channel list` reports one linked chat and a queue depth of `0`, because an `unknown` entry is not pending. The entry holds the secret's name and never its value. The delivery constant names the four channels beside `desktop`.

### Why This Matters

A send that is retried after an uncertain result is a message the recipient may receive twice, and a send that is never queued is a message lost with no record. The `unknown` state is the only honest answer when the transport cannot say whether the message arrived, and it has to be visible in `bots status` rather than only in a folder. The token rule matters because a queue entry outlives the call that wrote it, so a token in an entry is a credential on disk.

---

## 2. SCENARIO CONTRACT

- Objective: Prove enqueue before the I/O, the `unknown` state and its no-retry rule, the list's linked-chat count and its queue depth of `0`, the token rule and the four delivery names.
- Real user request: `Show me a send that lands in the queue first, show me an uncertain send is never retried, and show me the queue depth in the channel list.`
- Prompt: `Show me a send that lands in the queue first, show me an uncertain send is never retried, and show me the queue depth in the channel list.`
- Expected execution process: build the world, store the token as a secret, put the OS user on the roster, link the channel, seed the link record for one chat, start a stand-in daemon that drops the RPC request, send one message, drain again, list the channels, read the entry and read the delivery constant.
- Expected signals: one file in `queue/`, the entry holding `unknown`, the stand-in's request log holding one line after two drain passes, the `signal` line of `channel list` reading `linked 1 queued 0`, so the `1` is the linked-chat count and the queue depth is `0`, a `listener signal down` line after that row because no listener holds this channel's lease, no token value anywhere under `queue/` and `DELIVERY_CHANNELS` holding five names.
- Desired user-visible outcome: the operator sees the message queued before it was sent, sees it marked `unknown` and left alone, and sees one linked chat with a queue depth of `0` in the list.
- Pass/fail: PASS if the entry exists before the request, reads `unknown`, survives a second drain with no new request, the list shows one linked chat and a queue depth of `0`, no token value is on disk and the constant holds five names. FAIL if the entry is written after the request, if a second drain re-sends, if the entry holds the token value or if the constant holds fewer than five names.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me a send that lands in the queue first, show me an uncertain send is never retried, and show me the queue depth in the channel list.`

> **Recursion guard.** The command line of `bots run` and `bots drain` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Keep those words out of bot ids, temp paths and arguments, and start the commands from a plain terminal, not from inside an AI runtime session.

> **No account needed.** The Signal transport talks to a local daemon over HTTP, so the stand-in below is the whole transport prerequisite. No phone number and no registered account is involved, and the stand-in never reaches a network. The roster and the seeded link record stand in for the two steps a real chat performs, the pairing code and the code sent back.

### Commands

Run from the repository root in a POSIX shell. One block, seven turns.

```bash
# 1. Build a throwaway world, store the token as a secret and link one chat.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state"
git -C "$W/checkout" init -q
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "config"
pbots() { HOME="$W/acct" PATH="$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
printf 'pb-signal-token-7f3a\n' | pbots secret set signal --store file; echo "exit=$?"
pbots channel roster add "$(id -un)" --role owner; echo "exit=$?"
pbots channel link signal; echo "exit=$?"
# The chat that sends the pairing code back is the one step no verb performs, so the link record is written here.
printf '{"schemaVersion": 1, "links": {"signal:+15550001": {"channel": "signal", "chatId": "+15550001", "senderId": "+15550001", "actor": "%s", "linkedAt": "%s"}}, "codes": {}, "lockouts": {}}\n' "$(id -un)" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$W"/state/*/channels/links.json
# 2. Turn 1: start a stand-in daemon that drops the RPC request without answering.
PORT="$(grep -oE '(127\.0\.0\.1|localhost):[0-9]+' "$RT/lib/channel-signal.ts" | head -1 | cut -d: -f2)"
printf 'port=%s\n' "${PORT:-none}"
"$NODE" -e 'const h=require("node:http"),f=require("node:fs");h.createServer((q,s)=>{if(q.url==="/api/v1/events"){s.writeHead(200,{"content-type":"text/event-stream"});return}f.appendFileSync(process.argv[1],q.method+" "+q.url+"\n");q.socket.destroy()}).listen(Number(process.argv[2]),"127.0.0.1")' "$W/requests.log" "$PORT" &
sleep 1
# 3. Turn 2: one send is queued first and its result is uncertain.
pbots channel send signal "+15550001" "the release notes are done"; echo "exit=$?"
ls "$W"/state/*/channels/queue/ | wc -l
grep -c 'unknown' "$W"/state/*/channels/queue/*
wc -l < "$W/requests.log"
# 4. Turn 3: a second drain pass sends nothing.
pbots channel drain; echo "exit=$?"
wc -l < "$W/requests.log"
# 5. Turn 4: the list reports the channel, its linked chats and its queue depth.
pbots channel list; echo "exit=$?"
pbots channel list | grep 'signal' | grep -c 'linked 1 queued 0'
# 6. Turn 5: the entry holds the secret's name and never its value.
grep -rc 'pb-signal-token-7f3a' "$W"/state/*/channels/queue/ | grep -c ':0$'
# 7. Turn 6: delivery names the four channels beside desktop.
"$NODE" -e 'const s=require("node:fs").readFileSync(process.argv[1],"utf8");const m=s.match(/DELIVERY_CHANNELS\s*=\s*\[([^\]]*)\]/);const n=(m?m[1]:"").split(",").map(x=>x.trim().replace(/["\x27]/g,"")).filter(Boolean);console.log(n.join(" "));console.log("count="+n.length)' "$RT/lib/delivery.ts"
# Last. Stop the stand-in and remove the throwaway world.
kill %1 2>/dev/null; wait 2>/dev/null
rm -rf "$W" && unset -f pbots
```

### Turn 1 -- the channel is linked

- Expected: `exit=0` on the secret write, `exit=0` on the roster add and `exit=0` on the link, then `port=<a number>`. A `port=none` means the transport names no port in its source, so the send turns record `SKIP` with that as the blocker.

### Turn 2 -- the send is queued first and reads unknown

- Expected: `exit=1`, which is the exit `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` section 3.10 gives a send that did not reach `delivered`. Then one line from `ls | wc -l` reading `1`, one `grep -c 'unknown'` line reading `1` and one `wc -l` line reading `1`.

### Turn 3 -- a second drain sends nothing

- Expected: `wc -l` still reading `1`, so no second request left the process. The entry is never retried.

### Turn 4 -- the list reports the channel, its linked chats and its queue depth

- Expected: one `signal` line whose `linked` field reads `1` and whose `queued` field reads `0`, so the `1` is the linked-chat count and the queue depth is `0`. A `listener signal down` line follows that row because no listener holds this channel's lease. `exit=0`.

### Turn 5 -- no token value on disk

- Expected: `1`, meaning every file under `queue/` holds zero occurrences of the token value.

### Turn 6 -- delivery names five channels

- Expected: one line reading `desktop telegram slack signal whatsapp` and one line reading `count=5`.

### Expected

- `exit=0` on the secret write, the roster add, the link and the list.
- One queue entry, holding `unknown`.
- One request in the stand-in's log after two drain passes.
- The `signal` line of the list reading `linked 1 queued 0`.
- A `listener signal down` line after that row.
- Zero occurrences of the token value under `queue/`.
- `DELIVERY_CHANNELS` holding five names.

### Evidence

The secret, roster and link exits, the port line, the queue file count, the `unknown` count, the request log count before and after the second drain, the list output with its linked and queued counts and its listener line, the token count and the delivery constant with its count.

### Pass / Fail

- **Pass**: the entry exists before the request, reads `unknown`, survives a second drain with no new request, the list shows one linked chat and a queue depth of `0`, no token value is on disk and the constant holds five names.
- **Fail**: the entry is written after the request, a second drain re-sends, the entry holds the token value or the constant holds fewer than five names.
- **Skip**: when `node` or `git` is unavailable, when the `channel` verb is missing, when the OS user name fails the actor pattern so no roster can name it or when the transport names no port in its source, naming the missing piece and phase 011 as the blocker.

### Failure Triage

1. `channel link signal` is refused `channel-roster-missing`: the roster was never written. Read `startLink` and confirm it checks the roster before the first write.
2. `channel link signal` is refused `answer-not-approver`: the roster names another actor than the OS user. Read `isApprover` and confirm the roster carries `$(id -un)`.
3. `channel send` is refused `channel-unlinked`: the seeded link record names another chat id than the one the send passes. Read `linkKey` and confirm the key is `<channel>:<chatId>`.
4. `port=none`: the transport reads its port from somewhere other than a literal. Read the transport and record the blocker rather than guessing a port.
5. The queue folder holds no file after the send: the entry is written after the I/O. Read the send path and move the write before the request.
6. The entry reads `attempted` or `failed` instead of `unknown`: the transport maps a dropped socket to a retryable failure. Read the result mapping and treat a closed socket with no response as uncertain.
7. The request log reads `2` after the second drain: the `unknown` state is retried. Read the drain and skip every entry in that state.
8. The request log reads `0` after the first send: the stand-in never received the request, so the port is wrong or the transport refused before the I/O. Read the send's stderr.
9. The list prints no `signal` line: the channel is not in `$W/state/*/channels/config.json`. Read the link and confirm it writes the entry with `enabled: true`.
10. The `queued` field reads `1` instead of `0`: the `unknown` entry is counted as pending. Read the depth filter and confirm it counts only `queued` and `sending`.
11. The token count reads `0` instead of `1`: a file under `queue/` holds the value. Read the entry writer and store the secret's name only.
12. `count=1`: the constant still holds `desktop` alone. Read `delivery.ts` and add the four channel names.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `channels/queue-unknown-not-retried.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts` | Writes the entry before the I/O and records `unknown` |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts` | Sends through the local daemon and maps a dropped socket to uncertain |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/lib/channel.ts` | Reads `$W/state/*/channels/config.json` and resolves the secret name |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | Holds `DELIVERY_CHANNELS` |
| `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts` | Owns the automated proof of the same three rules |

The durable queue, the `unknown` state and the backoff table are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md:130]. The four delivery names are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md:137]. The list and its depth are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md:138]. The uncertain-send acceptance case is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/acceptance-criteria.md:58]. The token rule for a queue entry is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md:148]. The exit and layer for each channel refusal are `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` section 3.10.

---

## 5. SOURCE METADATA

- Group: Channels
- Playbook ID: BOT-058
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `channels/queue-unknown-not-retried.md`
