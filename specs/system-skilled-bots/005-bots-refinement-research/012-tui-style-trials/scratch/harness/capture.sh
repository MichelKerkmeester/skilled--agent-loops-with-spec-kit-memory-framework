#!/bin/bash
# Drives one capture set: builds a temp world, runs each shot in its own private tmux
# session, saves the frame, renders it and records the run for the sheet writer.
#
# The temp environment is set on the screen command alone, so nothing here reaches the
# caller's shell or the real state root. Every tmux call names the shot's own socket.

set -u

H="$(cd "$(dirname "$0")" && pwd)"
F="$(cd "$H/../.." && pwd)"

SET=""
ONLY=""
NOWINDOW=0
ROOT=""
SOCK=""
NODEDIR=""
WINDOW_OUTCOME="skipped"
WINDOW_BLOCKED=0
FAILED_SHOTS=0

usage() {
  printf 'usage: bash capture.sh --set desktop|phone [--only <nn>] [--no-window]\n' >&2
  exit 2
}

fatal() {
  printf 'capture: %s\n' "$1" >&2
  exit 2
}

# Ends only the server this run started and closes only the window it recorded, so a
# crash never reaches another session or another window.
cleanup() {
  local wid
  if [ -n "$SOCK" ]; then
    tmux -L "$SOCK" kill-server 2>/dev/null || true
  fi
  if [ -n "$ROOT" ] && [ -s "$ROOT/window.id" ]; then
    wid="$(cat "$ROOT/window.id" 2>/dev/null || true)"
    if [ -n "$wid" ]; then
      osascript \
        -e 'with timeout of 10 seconds' \
        -e "tell application \"Terminal\" to close (every window whose id is $wid)" \
        -e 'end timeout' >/dev/null 2>&1 || true
    fi
  fi
  if [ -n "$ROOT" ]; then
    printf 'temp root: %s\n' "$ROOT"
  fi
}

# The screen runs one fixed program path, so the shim is the only way its calls reach the
# fake CLI. Both folders are baked in because the screen's environment carries neither.
write_shim() {
  local path="$1"
  cat > "$path" <<SHIM
// Hands every bots call to the crate's fake CLI, so the screen never reaches the real runtime.
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const CRATE = "$CR";
const HARNESS = "$H";

const argv = process.argv.slice(2);
const verb = argv.length > 0 ? argv[0] : '';

// The screen names a surface, not a verb, so the map key comes from the argv it sent.
function mapKey(name, args) {
  // A refresh is an inbox call that names other surfaces, so a shot can serve it apart from the
  // plain inbox read.
  if (name === 'inbox' && args.indexOf('--with') !== -1) return 'refresh';
  if (name === 'chat') {
    if (args.indexOf('--message') !== -1) return 'chat-message';
    if (args.indexOf('--list') !== -1) return 'chat-list';
    return 'chat-transcript';
  }
  if (name === 'run' || name === 'pause' || name === 'resume' || name === 'enable' || name === 'disable') {
    return 'verb';
  }
  return name;
}

function readMap(dir) {
  const map = {};
  let text = '';
  try {
    text = fs.readFileSync(path.join(dir, 'scenario'), 'utf8');
  } catch (err) {
    return map;
  }
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i].trim();
    if (line === '') continue;
    const at = line.indexOf('=');
    if (at <= 0) continue;
    map[line.slice(0, at)] = line.slice(at + 1);
  }
  return map;
}

const dir = process.env.BC_SHOT_DIR || '';
if (dir === '') {
  process.stderr.write('shim: BC_SHOT_DIR is not set\n');
  process.exit(1);
}

const key = mapKey(verb, argv);
const map = readMap(dir);
const value = Object.prototype.hasOwnProperty.call(map, key) ? map[key] : 'ok';

if (value.indexOf('file:') === 0) {
  const name = value.slice('file:'.length);
  const own = path.join(HARNESS, 'payloads', name);
  const crate = path.join(CRATE, 'tests', 'fixtures', 'payloads', name);
  const chosen = fs.existsSync(own) ? own : crate;
  if (!fs.existsSync(chosen)) {
    process.stderr.write('shim: no payload named ' + name + '\n');
    process.exit(1);
  }
  process.stdout.write(fs.readFileSync(chosen));
  process.exit(0);
}

if (value === 'hang') {
  // The screen's own timeout ends this call, so the shim only has to outlast it.
  setTimeout(() => process.exit(1), 60000);
} else {
  // One refresh is one inbox call that names the other surfaces after --with, so a surface set to
  // fail fails its own part of that call, which is the only call that ever reads it.
  let scenario = value === 'fail' ? 'fail-' + verb : value;
  const withAt = argv.indexOf('--with');
  if (verb === 'inbox' && withAt !== -1 && withAt + 1 < argv.length && (value === 'ok' || value === 'fail')) {
    const parts = ['inbox'].concat(argv[withAt + 1].split(','));
    for (let i = 0; i < parts.length; i += 1) {
      if (map[parts[i]] === 'fail') {
        scenario = 'fail-' + parts[i];
        break;
      }
    }
  }
  const result = spawnSync(
    'bash',
    [path.join(CRATE, 'tests', 'fixtures', 'bots'), '--fixture-log', path.join(dir, 'log'), '--fixture-scenario', scenario].concat(argv),
    { stdio: 'inherit' }
  );
  process.exit(result.status === null ? 1 : result.status);
}
SHIM
}

# The screen asks the keychain for a secret on some paths. A not-found answer keeps it on
# the path the shots expect without touching the real keychain.
write_fake_security() {
  local path="$1"
  cat > "$path" <<'FAKE'
#!/bin/sh
echo 'security: SecKeychainSearchCopyNext: The specified item could not be found in the keychain.' >&2
exit 44
FAKE
  chmod 755 "$path"
}

# A row names only the verbs it changes, so an unnamed key stays at its default of ok.
write_scenario() {
  local dir="$1" pairs="$2" pair
  : > "$dir/scenario"
  if [ "$pairs" = "-" ]; then
    return 0
  fi
  for pair in $pairs; do
    printf '%s\n' "$pair" >> "$dir/scenario"
  done
}

# A mid-shot switch names the keys it changes and leaves the rest of the map alone, so a
# row that starts from a payload keeps that payload after the switch.
merge_scenario() {
  local dir="$1" pairs="$2" pair key value line found
  for pair in $pairs; do
    key="${pair%%=*}"
    value="${pair#*=}"
    if [ "$key" = "$pair" ]; then
      printf 'capture: a scenario step needs key=value, got: %s\n' "$pair" >&2
      return 1
    fi
    found=0
    : > "$dir/scenario.next"
    while IFS= read -r line; do
      case "$line" in
        "$key"=*)
          printf '%s=%s\n' "$key" "$value" >> "$dir/scenario.next"
          found=1
          ;;
        *)
          printf '%s\n' "$line" >> "$dir/scenario.next"
          ;;
      esac
    done < "$dir/scenario"
    if [ "$found" -eq 0 ]; then
      printf '%s=%s\n' "$key" "$value" >> "$dir/scenario.next"
    fi
    mv "$dir/scenario.next" "$dir/scenario"
  done
}

pane_text() {
  tmux -L "$SOCK" capture-pane -p -t shot 2>/dev/null || true
}

# The text is matched as a fixed string, so a row may name punctuation the screen draws.
wait_for_text() {
  local text="$1" limit="$2" tries i pane
  tries=$((limit * 5))
  i=0
  while [ "$i" -lt "$tries" ]; do
    pane="$(pane_text)"
    case "$pane" in
      *"$text"*) return 0 ;;
    esac
    i=$((i + 1))
    sleep 0.2
  done
  pane="$(pane_text)"
  case "$pane" in
    *"$text"*) return 0 ;;
  esac
  return 1
}

# Two equal reads 0.2 s apart mean the frame stopped moving, which is what a still shot needs.
wait_settle() {
  local prev cur i
  prev="$(pane_text)"
  i=0
  while [ "$i" -lt 50 ]; do
    sleep 0.2
    cur="$(pane_text)"
    if [ "$cur" = "$prev" ]; then
      return 0
    fi
    prev="$cur"
    i=$((i + 1))
  done
  return 1
}

run_shot() {
  local nn="$1" state="$2" cols="$3" rows="$4" scen="$5" envf="$6" argsf="$7"
  local win="$8" expect="$9" steps="${10}"
  local shotdir cmd base cursor settle failed nosettle rest step keyarg typearg
  local waitarg last limit wline size window_cell

  SOCK="bots-cap-$$-$RANDOM-$nn"
  shotdir="$ROOT/shots/$nn"
  mkdir -p "$shotdir" || fatal "shot $nn: the shot folder could not be made"
  write_scenario "$shotdir" "$scen"
  : > "$shotdir/log"

  cmd="env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID"
  cmd="$cmd HOME=$ROOT/home XDG_STATE_HOME=$ROOT/xdg SKILLED_BOTS_STATE_ROOT=$ROOT/state"
  cmd="$cmd TMPDIR=$ROOT/tmp PATH=$ROOT/fakebin:$NODEDIR:/usr/bin:/bin"
  cmd="$cmd TERM=xterm-256color BC_SHOT_DIR=$shotdir"
  # A style trial draws at the truecolor tier, so the exact page and ink values show.
  if [ "${BC_TRUECOLOR:-0}" = "1" ]; then
    cmd="$cmd COLORTERM=truecolor"
  fi
  if [ "$envf" != "-" ]; then
    cmd="$cmd $envf"
  fi
  # Every shot turns the Nerd Font icons on, because the set is drawn in a Nerd Font face.
  cmd="$cmd $BIN --nerd-font"
  if [ "$argsf" != "-" ]; then
    cmd="$cmd $argsf"
  fi
  cmd="$cmd --repo $ROOT/repo --skilled-tree $ROOT/tree"

  # A shot whose steps open with "ground <colour>" sets the pane background tmux reports to the
  # background query, so the screen's start-up query is answered. The screen waits half a second
  # so the colour is set before it asks.
  local ground=""
  case "$steps" in
    'ground '*)
      ground="${steps#ground }"
      case "$ground" in
        *' ; '*) steps="${ground#* ; }"; ground="${ground%% ; *}" ;;
        *) steps="-" ;;
      esac
      cmd="sleep 0.5; exec $cmd"
      ;;
  esac

  if ! tmux -L "$SOCK" -f /dev/null new-session -d -s shot -x "$cols" -y "$rows" "$cmd"; then
    fatal "shot $nn: tmux could not start the session"
  fi
  if [ -n "$ground" ]; then
    tmux -L "$SOCK" set-option -p -t shot window-style "bg=$ground" || fatal "shot $nn: tmux could not set the background"
  fi
  tmux -L "$SOCK" set-option -t shot status off || fatal "shot $nn: tmux could not turn the status line off"
  tmux -L "$SOCK" set-option -t shot default-terminal xterm-256color || fatal "shot $nn: tmux could not set the terminal name"
  tmux -L "$SOCK" set-option -t shot window-size manual || fatal "shot $nn: tmux could not fix the window size"
  tmux -L "$SOCK" set-option -t shot remain-on-exit on || fatal "shot $nn: tmux could not keep the pane after exit"
  tmux -L "$SOCK" resize-window -t shot -x "$cols" -y "$rows" || fatal "shot $nn: tmux could not resize the window"

  failed=0
  nosettle=0
  if [ "$steps" = "-" ]; then
    rest=""
  else
    rest="$steps"
  fi
  while [ -n "$rest" ] && [ "$failed" -eq 0 ]; do
    case "$rest" in
      *' ; '*) step="${rest%% ; *}"; rest="${rest#* ; }" ;;
      *) step="$rest"; rest="" ;;
    esac
    case "$step" in
      'key '*)
        keyarg="${step#key }"
        tmux -L "$SOCK" send-keys -t shot "$keyarg" || failed=1
        ;;
      'type '*)
        typearg="${step#type }"
        tmux -L "$SOCK" send-keys -t shot -l "$typearg" || failed=1
        ;;
      'scenario '*)
        merge_scenario "$shotdir" "${step#scenario }" || failed=1
        ;;
      'wait '*)
        waitarg="${step#wait }"
        limit=10
        case "$waitarg" in
          *' '*)
            last="${waitarg##* }"
            case "$last" in
              ''|*[!0-9]*) ;;
              *)
                if [ "$last" -ge 1 ] && [ "$last" -le 45 ]; then
                  limit="$last"
                  waitarg="${waitarg% *}"
                else
                  printf 'capture: shot %s: wait limit %s is outside 1..45\n' "$nn" "$last" >&2
                  failed=1
                fi
                ;;
            esac
            ;;
        esac
        if [ "$failed" -eq 0 ] && ! wait_for_text "$waitarg" "$limit"; then
          printf 'capture: shot %s: the text never showed: %s\n' "$nn" "$waitarg" >&2
          failed=1
        fi
        ;;
      'nosettle')
        nosettle=1
        ;;
      'background '*)
        tmux -L "$SOCK" set-option -p -t shot window-style "bg=${step#background }" || failed=1
        ;;
      # A mode-2031 colour-scheme report, written to the screen as a terminal sends it.
      'report light')
        tmux -L "$SOCK" send-keys -t shot -H 1b 5b 3f 39 39 37 3b 32 6e || failed=1
        ;;
      'report dark')
        tmux -L "$SOCK" send-keys -t shot -H 1b 5b 3f 39 39 37 3b 31 6e || failed=1
        ;;
      'pause '*)
        sleep "${step#pause }" || failed=1
        ;;
      'paste '*)
        tmux -L "$SOCK" set-buffer -- "${step#paste }" && tmux -L "$SOCK" paste-buffer -p -t shot || failed=1
        ;;
      *)
        printf 'capture: shot %s: unknown step: %s\n' "$nn" "$step" >&2
        failed=1
        ;;
    esac
  done

  if [ "$failed" -eq 0 ] && ! wait_for_text "$expect" 10; then
    printf 'capture: shot %s: the expected text never showed: %s\n' "$nn" "$expect" >&2
    failed=1
  fi
  if [ "$failed" -eq 0 ] && [ "$nosettle" -eq 0 ] && ! wait_settle; then
    printf 'capture: shot %s: the frame never settled\n' "$nn" >&2
    failed=1
  fi

  base="$OUT/emulated/$nn-$state"
  tmux -L "$SOCK" capture-pane -e -p -t shot > "$base.ans" 2>/dev/null || true
  tmux -L "$SOCK" capture-pane -p -t shot > "$base.txt" 2>/dev/null || true
  cursor="$(tmux -L "$SOCK" display -p -t shot '#{cursor_x} #{cursor_y} #{cursor_flag}' 2>/dev/null || true)"
  if [ -z "$cursor" ]; then
    printf 'capture: shot %s: the caret could not be read\n' "$nn" >&2
    cursor="0 0 0"
    failed=1
  fi
  printf 'cursor %s\n' "$cursor" >> "$base.txt"

  if ! /usr/bin/python3 "$RENDER" "$base.ans" "$base.png"; then
    printf 'capture: shot %s: the renderer failed\n' "$nn" >&2
    failed=1
  fi

  if [ "$failed" -eq 1 ]; then
    settle=failed
  elif [ "$nosettle" -eq 1 ]; then
    settle=nosettle
  else
    settle=settled
  fi

  window_cell="-"
  if [ "$win" = "yes" ] && [ "$NOWINDOW" -eq 0 ] && [ "$WINDOW_BLOCKED" -eq 0 ]; then
    wline="$(bash "$H/window.sh" "$SOCK" shot "$OUT/window/$nn-$state.png" "$cols" "$rows" "$ROOT")"
    case "$wline" in
      'ok '*)
        size="${wline#ok }"
        window_cell="window/$nn-$state.png ($size)"
        WINDOW_OUTCOME="ok"
        ;;
      'fail-size '*)
        window_cell="failed: client ${wline#fail-size }"
        ;;
      'no-screen-recording')
        WINDOW_OUTCOME="no Screen Recording permission"
        WINDOW_BLOCKED=1
        ;;
      'no-automation')
        WINDOW_OUTCOME="no Automation permission, and one Terminal window titled $SOCK may be left open"
        WINDOW_BLOCKED=1
        ;;
      *)
        printf 'capture: shot %s: window.sh printed: %s\n' "$nn" "$wline" >&2
        ;;
    esac
  fi

  tmux -L "$SOCK" kill-server 2>/dev/null || true
  SOCK=""

  printf '%s\t%s\t%s\t%s\t%s\t%dx%d\t%s\t%s\t%s\n' \
    "$nn" "$state" "$argsf" "$envf" "$steps" "$cols" "$rows" "$settle" \
    "emulated/$nn-$state.png" "$window_cell" >> "$ROOT/run.new"

  if [ "$failed" -eq 1 ]; then
    FAILED_SHOTS=$((FAILED_SHOTS + 1))
  fi
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --set)
      shift
      [ "$#" -gt 0 ] || usage
      SET="$1"
      ;;
    --only)
      shift
      [ "$#" -gt 0 ] || usage
      ONLY="$1"
      ;;
    --no-window)
      NOWINDOW=1
      ;;
    *)
      printf 'capture: unknown argument: %s\n' "$1" >&2
      usage
      ;;
  esac
  shift
done

case "$SET" in
  desktop|phone) ;;
  *) printf 'capture: --set desktop or --set phone is required\n' >&2; usage ;;
esac

if [ -n "$ONLY" ]; then
  case "$ONLY" in
    [0-9][0-9]|[0-9][0-9][0-9]) ;;
    *) printf 'capture: --only takes a two or three digit shot number, got: %s\n' "$ONLY" >&2; exit 2 ;;
  esac
fi

R="$(git -C "$(dirname "$0")" rev-parse --show-toplevel 2>/dev/null)" || {
  printf 'capture: the script is not inside a git work tree\n' >&2
  exit 2
}
CR="$R/.skilled/skills/system-skilled-bots/runtime/bots-tui"
# A build kept outside the crate, such as one with its own CARGO_TARGET_DIR, is named by BC_BIN.
BIN="${BC_BIN:-$CR/target/release/bots-ui}"
# A run may name its own shot list and output folder, so one harness serves the published set.
SHOTS="${BC_SHOTS:-$H/shots-$SET.tsv}"
OUT="${BC_OUT:-$F/evidence/screens/$SET}"
# The set is drawn in JetBrainsMono Nerd Font at 15 points, the face that holds the icons the
# screen draws under --nerd-font. The wide renderer draws every frame, so the CJK and Arabic of the
# fixture conversations draw in the same pass as the rest.
RENDER="${BC_RENDER:-$H/render_wide.py}"

# Only the files the binary is built from, its markdown left out, decide whether the set matches a sha, so an edit to a
# design document beside the crate does not stop a capture.
CRATE_SRC=".skilled/skills/system-skilled-bots/runtime/bots-tui"
# BC_ALLOW_DIRTY=1 takes a set from a working tree that is about to be committed, and the run
# record says so in place of claiming the head's sha alone.
TREE_STATE="clean"
if [ -n "$(git -C "$R" status --porcelain -- "$CRATE_SRC/src" "$CRATE_SRC/Cargo.toml" "$CRATE_SRC/Cargo.lock" ':(exclude)*.md')" ]; then
  if [ "${BC_ALLOW_DIRTY:-0}" != "1" ]; then
    printf 'capture: the crate has uncommitted changes, so the set would not match a sha\n' >&2
    exit 2
  fi
  TREE_STATE="working tree with uncommitted crate changes"
fi
if [ ! -x "$BIN" ]; then
  printf 'capture: the release binary is missing: %s\n' "$BIN" >&2
  exit 2
fi
if [ ! -f "$SHOTS" ]; then
  printf 'capture: the shot list is missing: %s\n' "$SHOTS" >&2
  exit 2
fi
if [ ! -f "$RENDER" ]; then
  printf 'capture: the renderer is missing: %s\n' "$RENDER" >&2
  exit 2
fi
if [ ! -f "$H/window.sh" ]; then
  printf 'capture: the window driver is missing: %s\n' "$H/window.sh" >&2
  exit 2
fi

ROOT="$(mktemp -d /tmp/bc.XXXXXX)" || {
  printf 'capture: mktemp could not make a temp root\n' >&2
  exit 2
}
mkdir -p "$ROOT/home" "$ROOT/xdg" "$ROOT/state" "$ROOT/tmp" "$ROOT/repo" \
  "$ROOT/tree/.skilled/bin" "$ROOT/fakebin" "$ROOT/shots" || {
  printf 'capture: the temp root could not be filled out: %s\n' "$ROOT" >&2
  exit 2
}

write_shim "$ROOT/tree/.skilled/bin/bots.cjs" || fatal "the shim could not be written"
write_fake_security "$ROOT/fakebin/security" || fatal "the fake security could not be written"

NODEDIR="$(dirname "$(command -v node 2>/dev/null || true)")"
if [ ! -x "$NODEDIR/node" ]; then
  printf 'capture: node is not on the PATH\n' >&2
  exit 2
fi

mkdir -p "$OUT/emulated" "$OUT/window" || {
  printf 'capture: the output folder could not be made: %s\n' "$OUT" >&2
  exit 2
}

trap cleanup EXIT

: > "$ROOT/run.new"

while IFS=$'\t' read -r nn state cols rows scen envf argsf win expect steps <&3; do
  case "$nn" in
    '') continue ;;
  esac
  if [ -z "$state" ] || [ -z "$cols" ] || [ -z "$rows" ] || [ -z "$scen" ] || [ -z "$envf" ] \
    || [ -z "$argsf" ] || [ -z "$win" ] || [ -z "$expect" ] || [ -z "$steps" ]; then
    printf 'capture: the shot list has a row with fewer than ten fields: %s\n' "$nn" >&2
    exit 2
  fi
  if [ -n "$ONLY" ] && [ "$nn" != "$ONLY" ]; then
    continue
  fi
  run_shot "$nn" "$state" "$cols" "$rows" "$scen" "$envf" "$argsf" "$win" "$expect" "$steps"
done 3< "$SHOTS"

if [ -n "$ONLY" ] && [ -f "$OUT/run.tsv" ]; then
  : > "$ROOT/run.merged"
  replaced=0
  while IFS= read -r line <&3; do
    first="${line%%$'\t'*}"
    if [ "$first" = "$ONLY" ]; then
      cat "$ROOT/run.new" >> "$ROOT/run.merged"
      replaced=1
    else
      printf '%s\n' "$line" >> "$ROOT/run.merged"
    fi
  done 3< "$OUT/run.tsv"
  if [ "$replaced" -eq 0 ]; then
    cat "$ROOT/run.new" >> "$ROOT/run.merged"
  fi
  cp "$ROOT/run.merged" "$OUT/run.tsv"
else
  cp "$ROOT/run.new" "$OUT/run.tsv"
fi

head_sha="$(git -C "$R" rev-parse HEAD)"
version="$(env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID \
  HOME="$ROOT/home" XDG_STATE_HOME="$ROOT/xdg" SKILLED_BOTS_STATE_ROOT="$ROOT/state" \
  TMPDIR="$ROOT/tmp" PATH="$ROOT/fakebin:$NODEDIR:/usr/bin:/bin" TERM=xterm-256color \
  BC_SHOT_DIR="$ROOT/shots" "$BIN" --version 2>/dev/null | head -1)"
if [ -z "$version" ]; then
  printf 'capture: bots-ui --version printed nothing\n' >&2
  version="unknown"
fi
printf 'Head: %s\ntree: %s\nbots-ui: %s\nwindow: %s\n' "$head_sha" "$TREE_STATE" "$version" "$WINDOW_OUTCOME" > "$OUT/run-meta.txt"

if [ "$FAILED_SHOTS" -gt 0 ]; then
  exit 1
fi
exit 0
