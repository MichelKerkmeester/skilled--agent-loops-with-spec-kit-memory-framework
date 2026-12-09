---
title: "BOT-140 -- A run refused by its model provider waits for the provider instead of failing"
description: "This scenario validates run control and recovery for `BOT-140`. It focuses on a usage-limit or outage refusal being recorded as `provider-unavailable`, the request waiting at least ten minutes with no attempt counted, and a chat sender being told the message waits."
version: 1.0.4.0
---

# BOT-140 -- A run refused by its model provider waits for the provider instead of failing

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-140`.

---

## 1. OVERVIEW

A run whose executor reports a usage limit, a rate limit or an outage is recorded with exit `provider-unavailable`, class `environment`, and the marker the executor printed as its detail. A queued request that met it is put back with `"waitCause": "provider-unavailable"`, no attempt counted and a not-before time at least ten minutes later, so the drain does not spend its retries on a provider that is down. Because the queue runs it again, such a queued run counts toward no failure streak and tells nobody; a scheduled fire or a `bots run` has no retry behind it, so there the refusal counts and tells the failure targets like any failure. A chat message that meets it tells its sender the message waits until the provider is back. The stub variant makes the provider refuse with `STUB:stderr=usage limit reached for this account` and `STUB:exit=1`; the external variant is the control, where a healthy live call must not be read as an outage.

### Why This Matters

Before this a usage limit counted as a crash: three drains quarantined the request and the failure streak could pause a healthy bot while the provider was down for an hour.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-140` and confirm the expected signals without contradictory evidence.

- Objective: Prove a provider refusal makes the request wait at least ten minutes with no attempt counted, that the record names the cause, and that a chat sender is told the message waits.
- Real user request: `My bot hit its usage limit overnight. Do not throw the work away, wait for the provider and tell me.`
- Prompt: `My bot hit its usage limit overnight. Do not throw the work away, wait for the provider and tell me.`
- Expected execution process: build the world, queue one event and drain, read the request file, the records and the bot's activity, then send one chat line and read its notice.
- Expected signals: stub: `<request id> deferred`, the request with `"waitCause": "provider-unavailable"`, `"attempts": 0` and a not-before time ten minutes on, a record `provider-unavailable | environment | usage limit`, and the chat notice; external: `<request id> ran` and a `converged` record.
- Desired user-visible outcome: the operator sees the request wait for the provider and the chat sender is told why.
- Pass/fail: PASS if the stub request waits ten minutes with no attempt and the chat notice prints, and the external control converges. FAIL if the stub request is quarantined or counts an attempt, or the external run is recorded as `provider-unavailable`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `My bot hit its usage limit overnight. Do not throw the work away, wait for the provider and tell me.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

### Test Conversation

The conversation is one line, `Are you up?`, written to `$W/conversation.txt` and sent with `bots chat`. The check is the notice on stderr and exit 6 with the stub, and a one-word reply with the external executor.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, one key per line> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    SB='sandbox: read-only'; case "$2" in *sandbox:*) SB='';; esac
    { printf -- '---\nid: %s\nruntime: {kind: cli-pi, model: glm-5.3-flash}\n%s\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s\n---\n%s\n' "$1" "$SB" "$2" "$4"; } > "$W/checkout/bots/$1/BOT.md"
  else
    { printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3"; } > "$W/checkout/bots/$1/BOT.md"
  fi
}
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-outage 'trigger: {kind: manual}
isolation: shared' $'Summarize the notes.\nSTUB:stderr=usage limit reached for this account\nSTUB:exit=1' 'Reply with the single word ready. Do not run tools or edit files.'
commit
pbots enable pb-outage; echo "exit=$?"
pbots enqueue pb-outage --source webhook --event-id evt-outage; echo "exit=$?"
date -u +%Y-%m-%dT%H:%M:%SZ
pbots drain; echo "exit=$?"
cat "$W"/state/*/requests/inbox/*.json 2>/dev/null
ls "$W"/state/*/requests/quarantine
records
pbots activity --explain pb-outage; echo "exit=$?"
# The test conversation: one chat line to the same bot.
printf 'Are you up?\n' > "$W/conversation.txt"
while IFS= read -r line; do pbots chat pb-outage --message "$line"; echo "chat: exit=$?"; done < "$W/conversation.txt"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Enable prints `bots: pb-outage no longer disabled` with `exit=0`, and the enqueue prints `bots: enqueued <request id>` with `exit=0`.
- Stub: the drain prints `<request id> deferred`, then `bots: 1 request(s) remain in the watched folder for the next pass`, with `exit=1`.
- Stub: the request file holds `"attempts": 0`, `"deferrals": 1`, `"waitCause": "provider-unavailable"` and a `"notBefore"` at least ten minutes after the printed time. The quarantine folder lists nothing.
- Stub: `records` prints a row `pb-outage | <time> | provider-unavailable | environment | usage limit | noUpdate=false | session=null`.
- Stub: the explain lines name `provider-unavailable (usage limit)` for the failed run and `provider-unavailable` with `waits until <time>` for the queued request.
- Stub: the chat prints `bots: pb-outage's model provider is not answering; your message waits and runs when it is back` and `chat: exit=6`, the code of a message that waits.
- External: the drain prints `<request id> ran` with `exit=0`, `records` shows a `converged` row, and the chat line prints a one-word reply with `chat: exit=0`.

### Evidence

The enqueue and drain lines with exits, the request file, the quarantine listing, the `records` rows, the explain lines and the chat line with its exit.

### Pass / Fail

- **Pass**: the stub request waits with `"attempts": 0`, `"waitCause": "provider-unavailable"` and a not-before at least ten minutes on, the record names the cause and marker, the chat names the wait, and the external control converges.
- **Fail**: a stub `quarantined` line, an `attempts` value above 0, a not-before under ten minutes, no chat notice, or an external run recorded `provider-unavailable`.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. Stub record reads `crash` instead of `provider-unavailable`: the marker was not read. Read `readFailureRows` in `runtime/lib/dispatch.ts` and the marker list in the deep-loop `executor-audit.ts`.
2. A not-before only 30 seconds on: the provider minimum was not passed. Read the `defer` route and `PROVIDER_WAIT_MIN_MS` in `runtime/lib/request-drain.ts` and `runtime/lib/request-queue.ts`.
3. No chat notice: read `deferredNotice` in `.skilled/bin/bots.cjs`.
4. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/provider-outage-waits.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Classifies a marked executor failure as `provider-unavailable` with the marker as detail |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Defers a provider failure with a ten-minute minimum |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | `deferRequest` writes `waitCause` and the longer wait |
| `.skilled/bin/bots.cjs` | The chat notice for a deferred message |
| `.skilled/skills/system-skilled-bots/runtime/tests/provider-wait.vitest.ts` | Automated coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-140
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/provider-outage-waits.md`
