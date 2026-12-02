#!/bin/bash
# Takes one real-window shot: opens a Terminal window attached to the shot's tmux session,
# sizes it to the shot, checks the client size tmux reports, shoots the window and closes
# only the window it opened.
#
# The caller reads one line from stdout and ignores the exit status, so every shot outcome
# is a line here and a window failure never reaches the caller's exit code. Diagnostics go
# to stderr, which keeps stdout to that one line.

set -u

usage() {
  printf 'usage: bash window.sh <socket> <session> <out.png> <cols> <rows> <root>\n' >&2
  exit 2
}

[ "$#" -eq 6 ] || usage

SOCK="$1"
SESSION="$2"
OUT="$3"
COLS="$4"
ROWS="$5"
ROOT="$6"

WANT="${COLS}x${ROWS}"
WID=""

# Detaches the client and closes only the window this run opened, so a failed shot leaves
# no window behind and never reaches a window it did not open.
teardown() {
  tmux -L "$SOCK" detach-client -s "$SESSION" 2>/dev/null || true
  if [ -n "$WID" ]; then
    osascript \
      -e 'with timeout of 10 seconds' \
      -e "tell application \"Terminal\" to close (every window whose id is $WID)" \
      -e 'end timeout' >/dev/null 2>&1 || true
  fi
  : > "$ROOT/window.id" 2>/dev/null || true
}

# The attach command runs inside the new tab, where this run's PATH is absent, so it needs
# the absolute tmux path.
TMUX_BIN="$(command -v tmux 2>/dev/null || true)"
if [ -z "$TMUX_BIN" ]; then
  printf 'window: tmux is not on PATH, so no client can attach\n' >&2
  printf 'fail-size unknown\n'
  exit 0
fi

mkdir -p "$(dirname "$OUT")" 2>/dev/null || true

ATTACH="exec $TMUX_BIN -L $SOCK attach -t $SESSION"
ESCAPED="$(printf '%s' "$ATTACH" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')"

out="$(osascript \
  -e 'with timeout of 10 seconds' \
  -e 'tell application "Terminal"' \
  -e "set newTab to do script \"$ESCAPED\"" \
  -e 'set w to first window whose selected tab is newTab' \
  -e 'return id of w' \
  -e 'end tell' \
  -e 'end timeout' 2>&1)"
rc=$?
if [ "$rc" -ne 0 ]; then
  # A refused Apple event (-1743) and a timed-out one both arrive as a non-zero exit.
  printf 'window: the window could not be opened: %s\n' "$(printf '%s' "$out" | tr '\n' ' ')" >&2
  printf 'no-automation\n'
  exit 0
fi

WID="$(printf '%s' "$out" | tr -d '[:space:]')"
case "$WID" in
  ''|*[!0-9]*)
    printf 'window: the window id could not be read: %s\n' "$out" >&2
    printf 'no-automation\n'
    exit 0
    ;;
esac

printf '%s\n' "$WID" > "$ROOT/window.id" 2>/dev/null || \
  printf 'window: the window id could not be recorded in %s\n' "$ROOT/window.id" >&2

sized="$(osascript \
  -e 'with timeout of 10 seconds' \
  -e 'tell application "Terminal"' \
  -e "set number of columns of selected tab of (first window whose id is $WID) to $COLS" \
  -e "set number of rows of selected tab of (first window whose id is $WID) to $ROWS" \
  -e 'end tell' \
  -e 'end timeout' 2>&1)"
rc=$?
if [ "$rc" -ne 0 ]; then
  # The size check below decides the outcome, so this only explains a mismatch.
  printf 'window: the window could not be sized: %s\n' "$(printf '%s' "$sized" | tr '\n' ' ')" >&2
fi

seen=""
i=0
while [ "$i" -lt 25 ]; do
  seen="$(tmux -L "$SOCK" display -p -t "$SESSION" '#{client_width}x#{client_height}' 2>/dev/null || true)"
  [ "$seen" = "$WANT" ] && break
  sleep 0.2
  i=$((i + 1))
done

if [ "$seen" != "$WANT" ]; then
  case "$seen" in
    [0-9]*x[0-9]*) : ;;
    *) seen=unknown ;;
  esac
  teardown
  printf 'fail-size %s\n' "$seen"
  exit 0
fi

sleep 0.5
screencapture -l "$WID" -o -x "$OUT" 2>/dev/null
rc=$?
if [ "$rc" -ne 0 ] || [ ! -s "$OUT" ]; then
  printf 'window: no frame was written (exit %s)\n' "$rc" >&2
  teardown
  printf 'no-screen-recording\n'
  exit 0
fi

# A frame of one colour means the window server handed back nothing, which is what a
# missing Screen Recording permission looks like from here.
if ! /usr/bin/python3 -c '
import sys
from PIL import Image
colors = Image.open(sys.argv[1]).convert("RGB").getcolors(maxcolors=2)
sys.exit(0 if colors is None or len(colors) > 1 else 1)
' "$OUT"; then
  printf 'window: the frame holds one colour only\n' >&2
  teardown
  printf 'no-screen-recording\n'
  exit 0
fi

teardown
printf 'ok %s\n' "$WANT"
exit 0
