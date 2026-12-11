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
#   64  - Usage error, or a wait or slot count that is not a whole number
#   75  - No slot freed within OPENSCALE_SLOT_WAIT
#   130 - Interrupted
#   143 - Terminated

set -euo pipefail

# ───────────────────────────────────────────────────────────────
# 1. CONFIGURATION
# ───────────────────────────────────────────────────────────────

readonly ROOT="${OPENSCALE_SLOT_ROOT:-/private/tmp/openscale-slot/locks}"
readonly WAIT="${OPENSCALE_SLOT_WAIT:-3600}"
readonly SLOTS="${OPENSCALE_SLOTS:-2}"
readonly POLL_SECONDS=3

# The slot directory this process holds, empty while it holds none.
HELD=""

# ───────────────────────────────────────────────────────────────
# 2. LOCK FUNCTIONS
# ───────────────────────────────────────────────────────────────

usage_error() {
    printf 'openscale-slot: %s\n' "$1" >&2
    exit 64
}

release() {
    if [[ -n "$HELD" ]]; then
        rm -rf "$HELD"
    fi
    HELD=""
}

# Remove a slot whose owner is gone. A slot with no pid file is stale only after
# a minute, because its owner may be between mkdir and writing the pid.
reclaim_stale() {
    local slot_dir="$1"
    local owner=""

    owner=$(cat "$slot_dir/pid" 2>/dev/null || true)
    if [[ -n "$owner" ]] && ! kill -0 "$owner" 2>/dev/null; then
        rm -rf "$slot_dir"
    elif [[ -z "$owner" && -n "$(find "$slot_dir" -maxdepth 0 -mmin +1 2>/dev/null)" ]]; then
        rm -rf "$slot_dir"
    fi
}

try_acquire() {
    local n=""
    local slot_dir=""

    for (( n = 1; n <= SLOTS; n++ )); do
        slot_dir="$ROOT/slot$n"
        if mkdir "$slot_dir" 2>/dev/null; then
            printf '%s\n' "$$" > "$slot_dir/pid"
            HELD="$slot_dir"
            return 0
        fi
        reclaim_stale "$slot_dir"
    done
    return 1
}

# ───────────────────────────────────────────────────────────────
# 3. MAIN
# ───────────────────────────────────────────────────────────────

main() {
    local deadline=""
    local rc=0

    [[ "$#" -gt 0 ]] || usage_error "usage: openscale-slot.sh <command...>"
    [[ "$WAIT" =~ ^[0-9]+$ ]] || usage_error "OPENSCALE_SLOT_WAIT must be a whole number of seconds"
    [[ "$SLOTS" =~ ^[1-9][0-9]*$ ]] || usage_error "OPENSCALE_SLOTS must be a whole number of 1 or more"

    mkdir -p "$ROOT"
    trap release EXIT
    trap 'release; exit 130' INT
    trap 'release; exit 143' TERM

    deadline=$(( $(date +%s) + WAIT ))
    until try_acquire; do
        if [[ "$(date +%s)" -ge "$deadline" ]]; then
            printf 'openscale-slot: no slot free after %ss\n' "$WAIT" >&2
            exit 75
        fi
        sleep "$POLL_SECONDS"
    done

    # The command's status is the script's, so strict mode must not end the run first.
    "$@" || rc=$?
    release
    exit "$rc"
}

main "$@"
