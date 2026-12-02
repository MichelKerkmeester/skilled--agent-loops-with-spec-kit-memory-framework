#!/usr/bin/env bash
# Runs the install guide's setup blocks in throwaway worlds and leaves one transcript per block.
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

# Runs a command in the clone, where the install guide's own checkout lives.
crun() { ( cd "$W/clone" && "$@" ); }

# A verb resolves the state root a fired job would use, and that env derives its state home from
# the parent of the root. mkworld pins $W/state, whose parent is not a state home, so a run would
# write to one root while a later verb reads another. The pin and the world's config both move to
# the XDG default, which is the shape a real account has, and the world is rechecked.
align_state_root() {
  PINNED_STATE_ROOT="$W/xdg/system-skilled-bots"
  export PINNED_STATE_ROOT
  printf '{"identity": "local/bots-guide", "stateRoot": "%s"}\n' "$PINNED_STATE_ROOT" > "$W/checkout/bots/config.json"
  check_state_root
}

# A source checkout ships the crate but not the build folder, so the clone reads as one
# whose screen was never built. The link to the repository's own build is dropped, because
# a clone that shares it would report a built screen and a ready cargo tool.
unbuild_screen() {
  if [ -L "$W/clone/.skilled/crates/bots-tui/target" ]; then
    unlink "$W/clone/.skilled/crates/bots-tui/target"
  fi
}

# Fails the run when the clone already holds what setup exists to write, because an
# inherited config or bot would make the check below report someone else's work.
expect_unset_clone() {
  local found=0
  local path
  if [ -e "$W/clone/bots/config.json" ]; then
    echo "clone: bots/config.json is present" >&2
    found=1
  fi
  for path in "$W"/clone/bots/*/BOT.md; do
    if [ -e "$path" ]; then
      echo "clone: $path is present" >&2
      found=1
    fi
  done
  if [ "$found" = 0 ]; then
    echo "clone: no bots/config.json and no bots/<id>/BOT.md"
  fi
  return "$found"
}

# ── WORLD A: A FRESH CLONE, THE CHECK AND THE GUIDED RUN ────────────
mkworld
align_state_root
mkclone
unbuild_screen
if ! expect_unset_clone; then
  rmworld
  exit 1
fi

T="$TX/install-setup-check.txt"
tx_begin "$T"
tx "$T" "node .skilled/bin/bots.cjs setup --check" "cbots setup --check"

# ttybots answers every question no and runs against the repository path, so the clone
# takes that path for the length of the run.
T="$TX/install-setup-run.txt"
tx_begin "$T"
mv "$W/checkout" "$W/checkout-unused"
ln -s "$W/clone" "$W/checkout"
txs "$T" "the run is driven through a pty, and every question is answered no"
tx "$T" "node .skilled/bin/bots.cjs setup" "BOTS_CLI=\"$W/clone/.skilled/bin/bots.cjs\" ttybots setup --skilled-tree \"$W/clone\""

rmworld

# ── WORLD B: THE BY-HAND PATH, THEN THE CHECK ───────────────────────
mkworld
align_state_root
mkclone
unbuild_screen

T="$TX/install-setup-verify.txt"
tx_begin "$T"
txs "$T" "the operator writes bots/digest from the shipped template and edits the three lines by hand"
txo "$T" "crun mkdir -p bots/digest"
txo "$T" "crun cp .skilled/skills/system-skilled-bots/assets/bot-template.txt bots/digest/BOT.md"
txo "$T" "crun node -e 'const f=require(\"fs\"),p=\"bots/digest/BOT.md\";let s=f.readFileSync(p,\"utf8\");s=s.replace(\"id: <your-bot-id>\",\"id: digest\").replace(\"isolation: worktree\",\"isolation: shared\").replace(\"Write the standing instructions for every run here. The body must not be empty.\",\"Summarize the commits merged since the last run.\");f.writeFileSync(p,s)'"
txs "$T" "the operator runs the bot once by hand, as the run section shows"
txo "$T" "cbots run digest"
tx "$T" "bots setup --check" "cbots setup --check"
tx "$T" "bots setup --check --json" "cbots setup --check --json"

rmworld

echo "transcripts: $TX"
ls "$TX"/install-setup-*.txt
