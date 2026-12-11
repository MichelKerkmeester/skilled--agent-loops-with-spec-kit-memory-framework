#!/usr/bin/env bash
# ───────────────────────────────────────────────────────────────
# COMPONENT: OPENSCALE SLOT LOCK
# ───────────────────────────────────────────────────────────────
# Runs a command while holding one of the two machine-wide OpenScale slots.
# The plan allows 2 concurrent requests across every session on this machine,
# so every OpenScale dispatch goes through here. Locks are mkdir directories
# holding the owner pid. A lock whose owner is gone is reclaimed.
#
# Usage: openscale-slot.sh <command...>
#
# Environment:
#   OPENSCALE_SLOT_WAIT  seconds to wait for a slot (default 3600)
#   OPENSCALE_SLOT_ROOT  lock folder (default /private/tmp/openscale-slot/locks)
#   OPENSCALE_SLOTS      slot count (default 2)
#
# Exit Codes:
#   the command's own exit code when it ran
#   64  - Usage error
#   75  - No slot freed within OPENSCALE_SLOT_WAIT
#   130 - Interrupted
#   143 - Terminated

set -u
ROOT="${OPENSCALE_SLOT_ROOT:-/private/tmp/openscale-slot/locks}"
WAIT="${OPENSCALE_SLOT_WAIT:-3600}"
SLOTS="${OPENSCALE_SLOTS:-2}"
[ "$#" -gt 0 ] || { echo "usage: openscale-slot.sh <command...>" >&2; exit 64; }
mkdir -p "$ROOT"
held=""
release() { [ -n "$held" ] && rm -rf "$held"; held=""; }
trap release EXIT
trap 'release; exit 130' INT
trap 'release; exit 143' TERM
deadline=$(( $(date +%s) + WAIT ))
while [ -z "$held" ]; do
  for n in $(seq 1 "$SLOTS"); do
    d="$ROOT/slot$n"
    if mkdir "$d" 2>/dev/null; then
      echo "$$" > "$d/pid"; held="$d"; break
    fi
    owner=$(cat "$d/pid" 2>/dev/null)
    # A lock with no live owner is stale: the owner died or the pid file was never written.
    if [ -n "$owner" ] && ! kill -0 "$owner" 2>/dev/null; then
      rm -rf "$d"
    elif [ -z "$owner" ] && [ -n "$(find "$d" -maxdepth 0 -mmin +1 2>/dev/null)" ]; then
      rm -rf "$d"
    fi
  done
  [ -n "$held" ] && break
  [ "$(date +%s)" -ge "$deadline" ] && { echo "openscale-slot: no slot free after ${WAIT}s" >&2; exit 75; }
  sleep 3
done
"$@"
rc=$?
release
exit $rc
