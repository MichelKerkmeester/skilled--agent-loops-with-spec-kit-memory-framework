#!/usr/bin/env bash
# Runs the user guide's terminal app, messaging and memory blocks in throwaway worlds
# and leaves one transcript per block. Every world is a mktemp folder removed at the end,
# so a rerun starts from nothing and overwrites the transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"

# Prints the id of the newest needs-you item still waiting for an answer, so a block
# can name the item the run before it parked.
item_id() {
  "$NODE" -e '
    const fs = require("node:fs");
    const path = require("node:path");
    const root = process.argv[1];
    const found = [];
    for (const key of fs.readdirSync(root)) {
      const folder = path.join(root, key, "needs-you");
      if (!fs.existsSync(folder)) continue;
      for (const name of fs.readdirSync(folder)) {
        const item = JSON.parse(fs.readFileSync(path.join(folder, name), "utf8"));
        if (item.answer === null || item.answer === undefined) found.push([item.createdAt, item.id]);
      }
    }
    found.sort();
    if (found.length === 0) process.exit(1);
    process.stdout.write(found[found.length - 1][1]);
  ' "$W/state"
}

# Prints the id of the newest run record under the world's state root.
newest_run() {
  "$NODE" -e '
    const fs = require("node:fs");
    const path = require("node:path");
    const root = process.argv[1];
    const found = [];
    for (const key of fs.readdirSync(root)) {
      const folder = path.join(root, key, "records");
      if (!fs.existsSync(folder)) continue;
      for (const name of fs.readdirSync(folder)) {
        const file = path.join(folder, name);
        const record = JSON.parse(fs.readFileSync(file, "utf8"));
        found.push([record.identity.runId, fs.statSync(file).mtimeMs]);
      }
    }
    found.sort((left, right) => left[1] - right[1]);
    if (found.length === 0) process.exit(1);
    process.stdout.write(found[found.length - 1][0]);
  ' "$W/state"
}

# Writes one BOT.md through the transcript, so the file the block reads is in the record.
write_bot() {
  local t="$1" id="$2" text="$3"
  txo "$t" "mkdir -p bots/$id"
  txo "$t" "cat > bots/$id/BOT.md <<'BOT'
$text
BOT"
}

# Runs the guide's screen command under a pseudo-terminal at the size the crate's own
# pty test sets, sends Ctrl+D twice and reports the exit and the high bytes it drew.
# The frame itself is escape sequences, so the record keeps the two facts the block
# claims: how many bytes the screen drew and whether any of them was at or above 0x80.
pty_ui() {
  local t="$1" guide="$2" ran="$3"
  printf '$ %s\n' "$guide" >> "$t"
  printf '# ran: %s\n' "$ran" >> "$t"
  _benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" \
    /usr/bin/python3 - "$NODE" "$BOTS_CLI" "$W/checkout" "$W/clone" >> "$t" 2>&1 <<'PY'
import fcntl, os, pty, select, struct, sys, termios, time

node, cli, repo, tree = sys.argv[1:5]
pid, fd = pty.fork()
if pid == 0:
    # The crate's pty test sets the same size, because a screen that reads a zero size draws nothing.
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    os.execvp(node, [node, cli, 'ui', '--ascii', '--repo', repo, '--skilled-tree', tree])

chunks = []

def drain(seconds):
    end = time.time() + seconds
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if not ready:
            continue
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            return False
        if not chunk:
            return False
        chunks.append(chunk)
    return True

drain(3.0)
# The first Ctrl+D draws the exit hint and the second leaves, as the key table says.
os.write(fd, b'\x04')
time.sleep(0.3)
os.write(fd, b'\x04')

status = None
end = time.time() + 10
while time.time() < end:
    drain(0.1)
    done, st = os.waitpid(pid, os.WNOHANG)
    if done == pid:
        status = st
        break
if status is None:
    os.kill(pid, 9)
    _, status = os.waitpid(pid, 0)

data = b''.join(chunks)
high = sum(1 for byte in data if byte >= 0x80)
verdict = 'none' if high == 0 else str(high)
sys.stdout.write('high-bytes: %s (%d bytes drawn)\n' % (verdict, len(data)))
sys.exit(os.waitstatus_to_exitcode(status))
PY
  printf 'exit=%s\n' "$?" >> "$t"
}

# ── 6.1 THE SCREEN BEFORE ITS BUILD ─────────────────────────────────
# The clone carries the crate but no build folder, so the verb finds the crate and
# refuses on the missing binary rather than on a missing crate.
mkworld
mkclone
T="$TX/screen-refusal.txt"
tx_begin "$T"
txs "$T" "the clone's build folder is moved aside, so the screen has no binary to find"
txo "$T" "mv \"\$W/clone/.skilled/crates/bots-tui/target\" \"\$W/target-aside\""
tx "$T" "bots ui" '_benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" ui --repo "$W/checkout" --skilled-tree "$W/clone"'
rmworld

# ── 6.6 THE SCREEN IN ASCII ─────────────────────────────────────────
# The binary draws only into a terminal, so the real command runs under a pty.
mkworld
mkclone
T="$TX/screen-ascii.txt"
tx_begin "$T"
pty_ui "$T" "bots ui --ascii" '_benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" /usr/bin/python3 - "$NODE" "$BOTS_CLI" "$W/checkout" "$W/clone"  # pty 80x24, 3s, Ctrl+D twice'
rmworld

# ── 7.1 WHO MAY ANSWER ──────────────────────────────────────────────
mkworld
T="$TX/channel-roster.txt"
tx_begin "$T"
tx "$T" 'bots channel roster add "$(id -un)" --role owner' 'pbots channel roster add "$(id -un)" --role owner'
tx "$T" "bots channel roster add ben" "pbots channel roster add ben"
tx "$T" "bots channel roster list" "pbots channel roster list"
rmworld

# ── 7.2 LINK AND UNLINK ─────────────────────────────────────────────
# The link verb refuses without a roster, so the world holds an owner before the block runs.
mkworld
T="$TX/channel-link.txt"
tx_begin "$T"
txo "$T" "printf '%s\n' 'example-token' | pbots secret set signal --store file"
txo "$T" 'pbots channel roster add "$(id -un)" --role owner'
tx "$T" "bots channel link signal" "pbots channel link signal"
tx "$T" "bots channel list" "pbots channel list"
tx "$T" "bots channel unlink signal" "pbots channel unlink signal"
tx "$T" "bots channel list" "pbots channel list"
rmworld

# ── 7.7 THE TERMINAL TRANSPORT ──────────────────────────────────────
read -r -d '' REVIEWER_BOT <<'BOT' || true
---
id: reviewer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Check the release notes in notes/release.md.
Before you send them, ask me with a [NEEDS-DECISION] line and wait for my answer.
STUB:decide=Publish the release notes?
BOT

mkworld
T="$TX/channel-terminal.txt"
tx_begin "$T"
txo "$T" 'pbots channel roster add "$(id -un)" --role owner'
write_bot "$T" reviewer "$REVIEWER_BOT"
txo "$T" "pbots run reviewer"
tx "$T" "printf '1\\n' | bots channel listen terminal" "printf '1\\n' | pbots channel listen terminal"
rmworld

# ── 7.8 WHEN A SEND FAILS ───────────────────────────────────────────
# The link verb only mints a code, so the chat is linked by writing the file the
# verb would have written once the chat sent the code back.
LINKS='{"schemaVersion": 1, "links": {"signal:+15550001": {"channel": "signal", "chatId": "+15550001", "senderId": "+15550001", "actor": "%s", "linkedAt": "%s"}}, "codes": {}, "lockouts": {}}'

mkworld
T="$TX/channel-failed-send.txt"
tx_begin "$T"
txo "$T" "printf 'pb-signal-token-7f3a\n' | pbots secret set signal --store file"
txo "$T" 'pbots channel roster add "$(id -un)" --role owner'
txo "$T" "pbots channel link signal"
txo "$T" "printf '$LINKS\n' \"\$(id -un)\" \"\$(date -u +%Y-%m-%dT%H:%M:%SZ)\" > \"\$W\"/state/*/channels/links.json"
txs "$T" "a stand-in signal daemon accepts the send and drops the socket, so the transport cannot tell whether the message landed"
"$NODE" -e 'const h=require("node:http"),f=require("node:fs");h.createServer((q,s)=>{f.appendFileSync(process.argv[1],q.method+" "+q.url+"\n");q.socket.destroy()}).listen(Number(process.argv[2]),"127.0.0.1")' "$W/requests.log" 8080 &
DAEMON=$!
tx "$T" 'bots channel send signal +15550001 "The release notes are done."' 'pbots channel send signal +15550001 "The release notes are done."'
tx "$T" "bots channel drain" "pbots channel drain"
tx "$T" "bots channel list" "pbots channel list"
kill "$DAEMON" 2>/dev/null
wait "$DAEMON" 2>/dev/null
rmworld

# ── 9.1 MEMORY ──────────────────────────────────────────────────────
mkworld
T="$TX/user-memory.txt"
tx_begin "$T"
tx "$T" 'bots remember "The weekly report goes out on Friday."' 'pbots remember "The weekly report goes out on Friday."'
tx "$T" "bots remember --list" "pbots remember --list"
rmworld

# ── 9.2 SECRETS ─────────────────────────────────────────────────────
mkworld
T="$TX/user-secret.txt"
tx_begin "$T"
tx "$T" "printf '%s\\n' \"\$VALUE\" | bots secret set demo --store file" "VALUE=not-a-real-secret; printf '%s\\n' \"\$VALUE\" | pbots secret set demo --store file"
tx "$T" "bots secret list" "pbots secret list"
rmworld

# ── 9.3 SKILLS ──────────────────────────────────────────────────────
read -r -d '' DIGEST_BOT <<'BOT' || true
---
id: digest
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Summarize the commits merged since the last run.
BOT

mkworld
T="$TX/user-skill.txt"
tx_begin "$T"
write_bot "$T" digest "$DIGEST_BOT"
txo "$T" "pbots run digest"
RUN="$(newest_run)"
tx "$T" "bots skill propose <run-id>" "pbots skill propose $RUN"
tx "$T" "bots answer <item-id> confirm" "pbots answer $RUN confirm"
txo "$T" "ls -1 \"\$W/skilled/.skilled/skills\""
txo "$T" "ls -1 \"\$W/skilled/.skilled/skills/digest\""
rmworld

# ── THE SETUP CHECK ─────────────────────────────────────────────────
mkworld
T="$TX/channel-setup-check.txt"
tx_begin "$T"
tx "$T" "bots channel setup telegram --check" "pbots channel setup telegram --check"
tx "$T" "bots channel setup telegram --check --json" "pbots channel setup telegram --check --json"
rmworld

# ── THE SETUP PLAN WITHOUT A TERMINAL ───────────────────────────────
mkworld
T="$TX/channel-setup-notty.txt"
tx_begin "$T"
tx "$T" "bots channel setup telegram" "pbots channel setup telegram"
rmworld

# ── THE REMOVE WITH NOTHING SET UP ──────────────────────────────────
# A remove asks before it undoes a step, so it needs a terminal even when the
# setup record holds nothing for the channel.
mkworld
T="$TX/channel-setup-remove.txt"
tx_begin "$T"
tx "$T" "bots channel setup telegram --remove" "ttybots channel setup telegram --remove"
rmworld

echo "transcripts: $TX"
ls "$TX"/screen-*.txt "$TX"/channel-*.txt "$TX"/user-memory.txt "$TX"/user-secret.txt "$TX"/user-skill.txt
