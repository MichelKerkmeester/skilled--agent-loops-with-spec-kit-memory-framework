#!/usr/bin/env bash
# Runs the user guide's memory recipe and its refusal lines in throwaway worlds and leaves one
# transcript per block. Every world is a mktemp folder removed at the end, so a rerun starts from
# nothing and overwrites the transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# Prints the id of the first open needs-you item.
first_item() { pbots inbox | head -n 1 | cut -f2; }

# Writes one BOT.md through the transcript, so the file the block reads is in the record.
write_bot() {
  local t="$1" id="$2" text="$3"
  txo "$t" "mkdir -p bots/$id"
  txo "$t" "cat > bots/$id/BOT.md <<'BOT'
$text
BOT"
}

# ── RECIPE 4: A CONVERSATION THAT LEARNS ────────────────────────────
read -r -d '' WRITER_MEMORY_BOT <<'BOT' || true
---
id: writer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
memory: true
---
Draft the text you are asked for. When you learn a lasting fact about the team, print it on one line as [REMEMBER] <type> <fact>, where the type is user, general, feedback or reference.
BOT

mkworld
T="$TX/recipe-4.txt"
tx_begin "$T"
txs "$T" "a three-line stand-in executor prints one [REMEMBER] line, because the shipped stub prints none"
txo "$T" "cat > \"$W/fakebin/codex\" <<'SH'
#!/bin/sh
cat > /dev/null
printf \"[REMEMBER] reference The release notes ship on Friday.\\n\"
SH"
txo "$T" "chmod 755 \"$W/fakebin/codex\""
write_bot "$T" writer "$WRITER_MEMORY_BOT"
tx "$T" "bots enable writer" "pbots enable writer"
tx "$T" 'bots chat writer --message "Draft the Friday update."' 'pbots chat writer --message "Draft the Friday update."'
tx "$T" 'bots chat writer --message "Make it shorter."' 'pbots chat writer --message "Make it shorter."'
tx "$T" 'bots remember "The Friday update goes to the whole team." --bot writer' \
  'pbots remember "The Friday update goes to the whole team." --bot writer'
tx "$T" "bots remember --list --bot writer" "pbots remember --list --bot writer"
tx "$T" "bots inbox" "pbots inbox"
ITEM="$(first_item)"
tx "$T" "bots answer <item-id> confirm" "pbots answer ${ITEM:-<item-id>} confirm"
rmworld

# ── RECIPE 4, THE SAME MESSAGE WITH NO APPROVAL ─────────────────────
mkworld
T="$TX/recipe-4-unapproved.txt"
tx_begin "$T"
txs "$T" "a three-line stand-in executor prints one [REMEMBER] line, because the shipped stub prints none"
txo "$T" "cat > \"$W/fakebin/codex\" <<'SH'
#!/bin/sh
cat > /dev/null
printf \"[REMEMBER] reference The release notes ship on Friday.\\n\"
SH"
txo "$T" "chmod 755 \"$W/fakebin/codex\""
write_bot "$T" writer "$WRITER_MEMORY_BOT"
txs "$T" "the definition is never approved, because a chat message queues a run and a queued run uses only an approved definition"
tx "$T" 'bots chat writer --message "Draft the Friday update."' 'pbots chat writer --message "Draft the Friday update."'
rmworld

# ── THE REFUSALS THE MEMORY, ENABLE AND CHANNEL VERBS PRINT ─────────
read -r -d '' NOTES_DISABLED_BOT <<'BOT' || true
---
id: notes
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
enabled: false
---
Sort the open issues into notes/sorted.md.
BOT

read -r -d '' DIGEST_ENABLED_BOT <<'BOT' || true
---
id: digest
trigger: {kind: cron, expression: "0 2 * * *"}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
enabled: true
---
Summarize the commits merged since the last run.
BOT

read -r -d '' DIGEST_DISABLED_BOT <<'BOT' || true
---
id: digest
trigger: {kind: cron, expression: "0 2 * * *"}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
enabled: false
---
Summarize the commits merged since the last run.
BOT

mkworld
T="$TX/user-refusals.txt"
tx_begin "$T"
tx "$T" 'bots remember "A fact." --type wrong' 'pbots remember "A fact." --type wrong'
tx "$T" "bots remember --forget nothex" "pbots remember --forget nothex"
tx "$T" "bots remember --forget 0123abcd" "pbots remember --forget 0123abcd"
tx "$T" 'bots remember "A fact." --as "bad name!"' 'pbots remember "A fact." --as "bad name!"'
write_bot "$T" notes "$NOTES_DISABLED_BOT"
tx "$T" "bots enable notes" "pbots enable notes"
write_bot "$T" digest "$DIGEST_ENABLED_BOT"
txs "$T" "the schedule is installed while the definition still says enabled: true"
txo "$T" "sbots schedule install digest"
write_bot "$T" digest "$DIGEST_DISABLED_BOT"
tx "$T" "bots enable digest" "pbots enable digest"
tx "$T" 'bots channel setup whatsapp --hostname "bad/host" --check' 'pbots channel setup whatsapp --hostname "bad/host" --check'
tx "$T" 'bots channel setup whatsapp --hostname "bad/host"' 'ttybots channel setup whatsapp --hostname "bad/host"'
rmworld

echo "transcripts: $TX"
ls "$TX"/recipe-4.txt "$TX"/recipe-4-unapproved.txt "$TX"/user-refusals.txt
