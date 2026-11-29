# Builds throwaway worlds for the guide examples. Source it, then call mkworld.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"

# Builds a throwaway world with a checkout, a home, a state root, a run tree and a fake keychain.
mkworld() {
  W="$(cd "$(mktemp -d)" && pwd -P)"
  export W
  mkdir -p "$W/checkout/bots" "$W/checkout/.skilled/bin" "$W/acct" "$W/state" "$W/xdg" "$W/fakebin" "$W/skilled/.skilled/skills/.state"
  git -C "$W/checkout" init -q
  git -C "$W/skilled" init -q
  printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
  ln -s "$BOTS_CLI" "$W/checkout/.skilled/bin/bots.cjs"
  printf '{"identity": "local/bots-guide", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
  printf '%s\n' '#!/bin/sh' "echo 'security: SecKeychainSearchCopyNext: The specified item could not be found in the keychain.' >&2; exit 44" > "$W/fakebin/security"
  chmod 755 "$W/fakebin/security"
  echo "world: $W"
}

# Runs a command with the dispatch markers and the model key taken out of its environment.
_benv() { env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY "$@"; }

# Runs the bots CLI against the world with a throwaway home, state root and the stub executor first.
pbots() { _benv HOME="$W/acct" XDG_STATE_HOME="$W/xdg" PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }

# Runs the schedule verbs, which need the real home for launchd, against the world.
sbots() { _benv XDG_STATE_HOME="$W/xdg" PATH="$W/fakebin:$STUB_DIR:$PATH" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }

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
  rm -rf "$W"
  unset W
}
