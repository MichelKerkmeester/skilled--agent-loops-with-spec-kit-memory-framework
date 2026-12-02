# Builds throwaway worlds for the guide examples. Source it, then call mkworld.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"
HOST_FAKES="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)/host-fakes.cjs"
CLEAN_PATH="/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/clean-path.sh"

# Builds a throwaway world with a checkout, a home, a state root, a run tree and a fake keychain.
mkworld() {
  W="$(cd "$(mktemp -d)" && pwd -P)"
  export W
  mkdir -p "$W/checkout/bots" "$W/checkout/.skilled/bin" "$W/acct/Library/LaunchAgents" "$W/state" "$W/xdg" "$W/fakebin" "$W/skilled/.skilled/skills/.state"
  git -C "$W/checkout" init -q
  git -C "$W/skilled" init -q
  printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
  ln -s "$BOTS_CLI" "$W/checkout/.skilled/bin/bots.cjs"
  printf '{"identity": "local/bots-guide", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
  # A run binds its result ledger to the checkout's HEAD, so a world with no commit
  # refuses every run before dispatch. A real checkout always has one.
  git -C "$W/checkout" -c user.email=guide@example.invalid -c user.name=guide add -A
  git -C "$W/checkout" -c user.email=guide@example.invalid -c user.name=guide commit -q -m "world: first commit"
  printf '%s\n' '#!/bin/sh' "echo 'security: SecKeychainSearchCopyNext: The specified item could not be found in the keychain.' >&2; exit 44" > "$W/fakebin/security"
  chmod 755 "$W/fakebin/security"
  PINNED_STATE_ROOT="$W/state"
  export PINNED_STATE_ROOT
  echo "world: $W"
  check_state_root
}

# The pinned root wins over the config, so a disagreement sends the verbs and the
# installed job to two folders. Both are written from one value; this reads the
# config back so a drift shows at world build rather than mid-transcript.
check_state_root() {
  local configured
  configured="$("$NODE" -e 'process.stdout.write(String(require(process.argv[1]).stateRoot))' "$W/checkout/bots/config.json")"
  if [ "$configured" != "$PINNED_STATE_ROOT" ]; then
    echo "world: state root mismatch: config=$configured pinned=$PINNED_STATE_ROOT" >&2
    return 1
  fi
  echo "world: state root $PINNED_STATE_ROOT (config and SKILLED_BOTS_STATE_ROOT agree)"
}

# Runs a command with the dispatch markers, the model keys and the real home taken out of its environment.
_benv() {
  local -a drop=(-u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY)
  local name
  for name in $(compgen -e); do
    case "$name" in
      *_API_KEY) drop+=(-u "$name") ;;
    esac
  done
  env "${drop[@]}" \
    HOME="$W/acct" \
    BOTS_GUIDE_HOME="$W/acct" \
    XDG_STATE_HOME="$W/xdg" \
    SKILLED_BOTS_STATE_ROOT="$PINNED_STATE_ROOT" \
    NODE_OPTIONS="--require=$HOST_FAKES" \
    "$@"
}

# Runs the bots CLI against the world with a throwaway home, state root and the stub executor first.
pbots() {
  local -a args=("$@")
  case " $* " in
    *" --skilled-tree "*) ;;
    *) args+=(--skilled-tree "$W/skilled") ;;
  esac
  _benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "${args[@]}" --repo "$W/checkout"
}

# The schedule verbs answer through the fake scheduler now, so they run the same way as every other verb.
sbots() { pbots "$@"; }

# Runs the bots CLI under a pty with every answer "no", so the interactive setup path runs.
ttybots() {
  local -a argv=("$NODE" "$BOTS_CLI" "$@")
  case " $* " in
    *" --skilled-tree "*) ;;
    *) argv+=(--skilled-tree "$W/skilled") ;;
  esac
  argv+=(--repo "$W/checkout")
  _benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" /usr/bin/python3 - "${argv[@]}" <<'PY'
import os, pty, select, sys, time

pid, fd = pty.fork()
if pid == 0:
    os.execvp(sys.argv[1], sys.argv[1:])

chunks, tail, answers = [], '', 0
deadline = time.time() + 120
while True:
    left = deadline - time.time()
    if left <= 0:
        os.kill(pid, 9)
        break
    ready, _, _ = select.select([fd], [], [], min(0.5, left))
    if not ready:
        continue
    try:
        chunk = os.read(fd, 4096)
    except OSError:
        break
    if not chunk:
        break
    text = chunk.decode('utf-8', 'replace')
    chunks.append(text)
    tail = (tail + text)[-4:]
    # Every prompt the setup path prints ends with a colon and a space.
    if tail.endswith(': ') and answers < 40:
        os.write(fd, b'no\n')
        answers += 1
        tail = ''

_, status = os.waitpid(pid, 0)
sys.stdout.write(''.join(chunks).replace('\r\n', '\n').replace('\r', ''))
sys.exit(os.waitstatus_to_exitcode(status))
PY
}

# Clones the repository into the world, so the install guide's own CLI runs from a fresh checkout.
mkclone() {
  git clone --quiet --shared "$REPO_ROOT" "$W/clone"
  git -C "$W/clone" remote set-url origin https://github.com/example/bots-guide.git
  ln -s "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/node_modules" "$W/clone/.skilled/skills/system-skilled-bots/runtime/node_modules"
  ln -s "$REPO_ROOT/.skilled/skills/system-deep-loop/runtime/node_modules" "$W/clone/.skilled/skills/system-deep-loop/runtime/node_modules"
  if [ -d "$REPO_ROOT/.skilled/crates/bots-tui/target" ]; then
    ln -s "$REPO_ROOT/.skilled/crates/bots-tui/target" "$W/clone/.skilled/crates/bots-tui/target"
  fi
  echo "clone: $W/clone"
}

# Runs the clone's own CLI from the clone, with no flag added, as the install guide shows.
cbots() {
  ( cd "$W/clone" && _benv PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$W/clone/.skilled/bin/bots.cjs" "$@" )
}

# Runs the definition checker over the world's checkout.
check() { _benv "$NODE" "$CHECKER" "$W/checkout"; }

# Prints one line per run record under the world's state root.
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d)){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class),String(r.dispatch&&r.dispatch.dispatchedAt||null)].join(" | "))}' "$W"/state/*/records; }

# Runs git in the world's checkout under a fixed identity.
gitc() { git -C "$W/checkout" -c user.email=guide@example.invalid -c user.name=guide "$@"; }

# Starts a transcript for one guide block, creating its folder.
tx_begin() {
  mkdir -p "$(dirname "$1")"
  : > "$1"
}

# Records one guide command, runs it in the checkout and appends its output and its exit.
tx() {
  printf '$ %s\n' "$2" >> "$1"
  printf '# ran: %s\n' "$3" >> "$1"
  ( cd "$W/checkout" && eval "$3" ) >> "$1" 2>&1
  printf 'exit=%s\n' "$?" >> "$1"
  return 0
}

# Records a world step that is not a guide command.
txs() { printf '# setup: %s\n' "$2" >> "$1"; }

# Records a setup command's output in the checkout, with no exit line.
txo() {
  printf '# setup: %s\n' "$2" >> "$1"
  ( cd "$W/checkout" && eval "$2" ) >> "$1" 2>&1
  return 0
}

# Deletes the world and forgets its path.
rmworld() {
  bash "$CLEAN_PATH" "$W"
  unset W
}
