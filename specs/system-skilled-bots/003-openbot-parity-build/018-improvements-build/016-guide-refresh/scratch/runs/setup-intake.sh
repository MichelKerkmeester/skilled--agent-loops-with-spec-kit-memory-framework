#!/usr/bin/env bash
# Runs the setup, intake and tunnel blocks in throwaway worlds and leaves one transcript per block.
# Every world is a mktemp folder removed at the end, so a rerun starts from nothing and
# overwrites the transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# The throwaway value the fixture posts are signed with. No transcript holds it: the
# setup line names the variable and a post carries only the digest.
WEBHOOK_SECRET='guide-fixture'

# The tunnel precheck exactly as the guide prints it.
PRECHECK='curl -fsS -o /dev/null "$BOTS_INTAKE_URL/healthz" || exit 1'

# Takes a free high port by binding 0 and reading the port back, so a rerun never collides.
free_port() {
  "$NODE" -e 'const s=require("node:net").createServer();s.listen(0,"127.0.0.1",()=>{process.stdout.write(String(s.address().port));s.close()})'
}

# Waits for the listener to answer, so the first post never races the bind.
wait_health() {
  local i
  for i in $(seq 1 100); do
    curl -fsS -o /dev/null "http://127.0.0.1:$1/healthz" 2>/dev/null && return 0
    sleep 0.1
  done
  return 1
}

# Signs one body with the throwaway secret, so the value never reaches a transcript.
sign_body() {
  WEBHOOK_SECRET="$WEBHOOK_SECRET" "$NODE" -e 'const c=require("node:crypto"),f=require("node:fs");process.stdout.write(c.createHmac("sha256",process.env.WEBHOOK_SECRET).update(f.readFileSync(process.argv[1])).digest("hex"))' "$1"
}

# Starts the listener as one process, so the pid the script keeps is the listener's own
# and kill ends it. pbots would leave the node child behind, still holding the port.
listen_bg() {
  local -a drop=(-u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY)
  local name
  for name in $(compgen -e); do
    case "$name" in
      *_API_KEY) drop+=(-u "$name") ;;
    esac
  done
  exec env "${drop[@]}" \
    HOME="$W/acct" BOTS_GUIDE_HOME="$W/acct" XDG_STATE_HOME="$W/xdg" \
    SKILLED_BOTS_STATE_ROOT="$PINNED_STATE_ROOT" NODE_OPTIONS="--require=$HOST_FAKES" \
    PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" \
    "$NODE" "$BOTS_CLI" intake listen clickup --port "$1" --repo "$W/checkout" --skilled-tree "$W/skilled"
}

# ── SETUP: THE CHECK FORM ───────────────────────────────────────────
mkworld
T="$TX/setup-check.txt"
tx_begin "$T"
tx "$T" "bots setup --check" "pbots setup --check"
tx "$T" "bots setup --check --json" "pbots setup --check --json"
rmworld

# ── SETUP: THE GUIDED RUN, EVERY ANSWER NO ──────────────────────────
mkworld
T="$TX/setup-run.txt"
tx_begin "$T"
txs "$T" "the run is driven through a pty, and every question is answered no"
tx "$T" "bots setup" "ttybots setup"
rmworld

# ── SETUP: NO TTY ───────────────────────────────────────────────────
mkworld
T="$TX/setup-notty.txt"
tx_begin "$T"
tx "$T" "bots setup" "pbots setup < /dev/null"
rmworld

# ── SETUP: REMOVE WITH NOTHING SET UP ───────────────────────────────
mkworld
T="$TX/setup-remove.txt"
tx_begin "$T"
tx "$T" "bots setup --remove" "pbots setup --remove < /dev/null"
txs "$T" "the same command under a pty, where the removal runs"
tx "$T" "bots setup --remove" "ttybots setup --remove"
rmworld

# ── INTAKE: THE LISTENER, THE POSTS AND THE DRAIN ───────────────────
read -r -d '' REVIEW_BOT <<'BOT' || true
---
id: review-bot
trigger: {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}
runtime: {kind: cli-codex}
budget: {maxIterations: 2, timeoutSeconds: 60}
isolation: shared
delivery: local-only
version: 1.0.0.0
---
Review the task the event names and write nothing outside reviews/.
BOT

read -r -d '' CLICKUP_BODY <<'JSON' || true
{
  "event": "taskStatusUpdated",
  "history_items": [
    {
      "id": "2800763136717140857",
      "type": 1,
      "date": "1642734631523",
      "field": "status",
      "before": {
        "status": "in progress",
        "type": "custom"
      },
      "after": {
        "status": "code review",
        "type": "custom"
      }
    }
  ],
  "task_id": "1vj37mc",
  "webhook_id": "7fa3ec74-69a8-4530-a251-8a13730bd204"
}
JSON

mkworld
T="$TX/intake-listen.txt"
tx_begin "$T"
txs "$T" "the world gets a bot whose event start takes a ClickUp status change"
txo "$T" "mkdir -p bots/review-bot"
txo "$T" "cat > bots/review-bot/BOT.md <<'BOT'
$REVIEW_BOT
BOT"
txo "$T" "cat bots/review-bot/BOT.md"
txs "$T" "the bot is enabled first, because a queued run uses only an approved definition"
txo "$T" "pbots enable review-bot"
txs "$T" "the world gets the ClickUp body the post sends"
txo "$T" "cat > clickup-task-status.json <<'JSON'
$CLICKUP_BODY
JSON"
txo "$T" "cat clickup-task-status.json"
tx "$T" "bots secret set clickup-webhook --store file" "printf '%s\n' \"\$WEBHOOK_SECRET\" | pbots secret set clickup-webhook --store file"

PORT="$(free_port)"
txs "$T" "bots intake listen clickup --port $PORT & (the listener runs in the background and its pid is kept)"
listen_bg "$PORT" > "$W/listen.log" 2>&1 &
LPID=$!
txs "$T" "the script waits for the listener to answer before the first post"
if ! wait_health "$PORT"; then
  echo "listener did not answer on port $PORT" >&2
  kill "$LPID" 2>/dev/null
  wait "$LPID" 2>/dev/null
  rmworld
  exit 1
fi

SIG="$(sign_body "$W/checkout/clickup-task-status.json")"
WRONG_SIG="$(printf '%064d' 0)"
tx "$T" "curl -sS -w '%{http_code}\n' -X POST \"http://127.0.0.1:$PORT/\" -H \"x-signature: \$SIGNATURE\" --data-binary @clickup-task-status.json" \
  "curl -sS -w '%{http_code}\n' -X POST \"http://127.0.0.1:$PORT/\" -H \"x-signature: $SIG\" --data-binary @clickup-task-status.json"
tx "$T" "curl -sS -w '%{http_code}\n' -X POST \"http://127.0.0.1:$PORT/\" -H \"x-signature: $WRONG_SIG\" --data-binary @clickup-task-status.json" \
  "curl -sS -w '%{http_code}\n' -X POST \"http://127.0.0.1:$PORT/\" -H \"x-signature: $WRONG_SIG\" --data-binary @clickup-task-status.json"
tx "$T" "curl -sS -w '%{http_code}\n' \"http://127.0.0.1:$PORT/healthz\"" "curl -sS -w '%{http_code}\n' \"http://127.0.0.1:$PORT/healthz\""
tx "$T" "bots inbox" "pbots inbox"
txs "$T" "the queue holds the one request the listener enqueued"
txo "$T" "ls -1 \"$PINNED_STATE_ROOT\"/*/requests/inbox"

# ── TUNNEL: THE PRECHECK WITH THE LISTENER UP ───────────────────────
T="$TX/tunnel-up.txt"
tx_begin "$T"
tx "$T" "$PRECHECK" "BOTS_INTAKE_URL=http://127.0.0.1:$PORT bash -c '$PRECHECK'"

T="$TX/intake-listen.txt"
txs "$T" "the listener is stopped by the pid the script kept"
kill "$LPID"
wait "$LPID"
txs "$T" "the listener's own lines, one per answer"
txo "$T" "cat \"$W/listen.log\""

# ── INTAKE: THE DRAIN RUNS THE REQUEST ──────────────────────────────
T="$TX/intake-drain.txt"
tx_begin "$T"
tx "$T" "bots drain" "pbots drain"
tx "$T" "bots runs" "pbots runs"

# ── TUNNEL: THE PRECHECK WITH NO LISTENER ───────────────────────────
T="$TX/tunnel-down.txt"
tx_begin "$T"
tx "$T" "$PRECHECK" "BOTS_INTAKE_URL=http://127.0.0.1:$PORT bash -c '$PRECHECK'"

rmworld

echo "transcripts: $TX"
ls "$TX"/setup-*.txt "$TX"/intake-*.txt "$TX"/tunnel-*.txt
