#!/usr/bin/env bash
# Runs the two guide blocks that hold two commands each in throwaway worlds, so one
# transcript holds both commands of a block in block order. Every world is a mktemp
# folder removed at the end, so a rerun starts from nothing and overwrites the
# transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# ── SETUP: THE CHECK AND THE GUIDED RUN IN ONE WORLD ────────────────
# The check changes nothing, so the guided run that follows it reads the same fresh
# world the check reported on.
mkworld
T="$TX/setup-pair.txt"
tx_begin "$T"
tx "$T" "bots setup --check" "pbots setup --check"
txs "$T" "the run is driven through a pty, and every question is answered no"
tx "$T" "bots setup" "ttybots setup"
rmworld

# ── UNINSTALL: THE CHANNEL REMOVE AND THE SETUP REMOVE IN ONE WORLD ─
# A fresh world holds neither record, so both removals take the nothing-to-remove
# path and neither asks a yes.
mkworld
T="$TX/remove-pair.txt"
tx_begin "$T"
tx "$T" "bots channel setup telegram --remove" "ttybots channel setup telegram --remove"
tx "$T" "bots setup --remove" "ttybots setup --remove"
rmworld

echo "transcripts: $TX"
ls "$TX"/setup-pair.txt "$TX"/remove-pair.txt
