#!/bin/bash
# Takes one real-window shot: writes a launcher that titles its Terminal window with the
# shot's socket name and attaches to the shot's tmux session, starts that launcher in a new
# Terminal window with HISTFILE unset, finds the window by its title, sizes it to the shot,
# checks the client size tmux reports, shoots the window and closes only the window it
# opened.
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
TITLE="$SOCK"
CMDFILE="$ROOT/window-$SOCK.command"
WID=""

# Detaches the client and closes only the window this run opened, so a failed shot leaves no
# window behind and never reaches a window it did not open. The recorded id is cleared only
# once Terminal reports the window gone, so a window that outlives the run stays recorded for
# the caller's own cleanup.
teardown() {
  tmux -L "$SOCK" detach-client -s "$SESSION" 2>/dev/null || true
  if [ -n "$WID" ]; then
    osascript >/dev/null 2>&1 <<APPLESCRIPT || true
with timeout of 10 seconds
  tell application "Terminal"
    close (every window whose id is $WID)
  end tell
end timeout
APPLESCRIPT
    left=""
    n=0
    while [ "$n" -lt 15 ]; do
      left="$(osascript 2>/dev/null <<APPLESCRIPT
with timeout of 10 seconds
  tell application "Terminal"
    return count (every window whose id is $WID)
  end tell
end timeout
APPLESCRIPT
)"
      left="$(printf '%s' "$left" | tr -d '[:space:]')"
      [ "$left" = "0" ] && break
      sleep 0.2
      n=$((n + 1))
    done
    if [ "$left" = "0" ]; then
      : > "$ROOT/window.id" 2>/dev/null || true
    else
      printf 'window: the window is still open\n' >&2
    fi
  else
    osascript >/dev/null 2>&1 <<APPLESCRIPT || true
with timeout of 10 seconds
  tell application "Terminal"
    close (every window whose name contains "$TITLE")
  end tell
end timeout
APPLESCRIPT
  fi
}

# The attach command runs inside the new window, where this run's PATH is absent, so it needs
# the absolute tmux path.
TMUX_BIN="$(command -v tmux 2>/dev/null || true)"
if [ -z "$TMUX_BIN" ]; then
  printf 'window: tmux is not on PATH, so no client can attach\n' >&2
  printf 'fail-size unknown\n'
  exit 0
fi

mkdir -p "$(dirname "$OUT")" 2>/dev/null || true

# The launcher titles its own window with the socket name, which is unique per shot, so the
# window can be found again by that title.
cat > "$CMDFILE" <<EOF
#!/bin/sh
printf '\\033]0;$TITLE\\007'
exec $TMUX_BIN -L $SOCK attach -t $SESSION
EOF
chmod 700 "$CMDFILE" 2>/dev/null || true
if [ ! -s "$CMDFILE" ]; then
  printf 'window: the launcher file could not be written\n' >&2
  printf 'fail-size unknown\n'
  exit 0
fi

# Terminal types this line into a new login shell. With HISTFILE unset that shell can write
# the line into no history file, and exec hands the window to the launcher, so nothing of the
# shot reaches the operator's shell history.
opened="$(osascript 2>&1 <<APPLESCRIPT
with timeout of 10 seconds
  tell application "Terminal"
    do script "unset HISTFILE; exec $CMDFILE"
  end tell
end timeout
APPLESCRIPT
)"
rc=$?
if [ "$rc" -ne 0 ]; then
  printf 'window: the launcher could not be started: %s\n' "$(printf '%s' "$opened" | tr '\n' ' ')" >&2
  teardown
  printf 'no-automation\n'
  exit 0
fi

# Terminal needs a moment to start the shell and run the launcher, so the title is polled.
# A refused Apple event (-1743) is a permission outcome and is never retried.
i=0
while [ "$i" -lt 25 ]; do
  found="$(osascript 2>&1 <<APPLESCRIPT
with timeout of 10 seconds
  tell application "Terminal"
    try
      return id of (first window whose name contains "$TITLE")
    on error
      return ""
    end try
  end tell
end timeout
APPLESCRIPT
)"
  case "$found" in
    *-1743*)
      printf 'window: Automation is refused: %s\n' "$(printf '%s' "$found" | tr '\n' ' ')" >&2
      teardown
      printf 'no-automation\n'
      exit 0
      ;;
  esac
  WID="$(printf '%s' "$found" | tr -d '[:space:]')"
  case "$WID" in
    ''|*[!0-9]*) WID="" ;;
  esac
  [ -n "$WID" ] && break
  sleep 0.2
  i=$((i + 1))
done

if [ -z "$WID" ]; then
  printf 'window: no window titled %s appeared\n' "$TITLE" >&2
  teardown
  printf 'fail-size unknown\n'
  exit 0
fi

printf '%s\n' "$WID" > "$ROOT/window.id" 2>/dev/null || \
  printf 'window: the window id could not be recorded in %s\n' "$ROOT/window.id" >&2

sized="$(osascript 2>&1 <<APPLESCRIPT
with timeout of 10 seconds
  tell application "Terminal"
    set number of columns of selected tab of (first window whose id is $WID) to $COLS
    set number of rows of selected tab of (first window whose id is $WID) to $ROWS
  end tell
end timeout
APPLESCRIPT
)"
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
