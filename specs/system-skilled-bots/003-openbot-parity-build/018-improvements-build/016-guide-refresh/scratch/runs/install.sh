#!/usr/bin/env bash
# Runs the install guide's bash blocks in throwaway worlds and leaves one transcript per block.
# Every world is a mktemp folder removed at the end, so a rerun starts from nothing and
# overwrites the transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The toolchain folders are resolved before any world moves HOME, because a world's
# account home holds no cargo registry, no rustup toolchain and no npm cache.
REAL_CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
REAL_RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
REAL_NPM_CACHE="${npm_config_cache:-$HOME/.npm}"
REAL_CARGO_BIN="$(dirname "$(command -v cargo)")"
export CARGO_NET_OFFLINE=true
export CARGO_HOME="$REAL_CARGO_HOME"
export RUSTUP_HOME="$REAL_RUSTUP_HOME"
export PATH="$REAL_CARGO_BIN:$PATH"

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# Runs a command in the clone, where the install guide's own checkout lives.
crun() { ( cd "$W/clone" && "$@" ); }

# Runs the definition checker over the clone, with the world's home and state root.
ccheck() { _benv "$NODE" "$W/clone/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs" "$W/clone"; }

# The installer derives a job's state home from the parent of the state root, so a
# root outside the state home plus the tool folder makes an install refuse
# state-home-changed. mkworld pins $W/state, which is not that shape, so the pin and
# the world's config are both moved to the XDG default and the world is rechecked.
align_state_root() {
  PINNED_STATE_ROOT="$W/xdg/system-skilled-bots"
  export PINNED_STATE_ROOT
  printf '{"identity": "local/bots-guide", "stateRoot": "%s"}\n' "$PINNED_STATE_ROOT" > "$W/checkout/bots/config.json"
  check_state_root
}

mkworld
align_state_root
mkclone

# ── 2. PREREQUISITES ────────────────────────────────────────────────
tx_begin "$TX/install-prereqs.txt"
tx "$TX/install-prereqs.txt" "node --version" "crun node --version"
tx "$TX/install-prereqs.txt" "git --version" "crun git --version"

# ── 3.1 INSTALL THE RUNTIME DEPENDENCIES ────────────────────────────
# The clone links the repository's installed node_modules, so this block gets a
# world of its own whose clone has neither link and installs from the npm cache.
W_FIRST="$W"
PIN_FIRST="$PINNED_STATE_ROOT"
mkworld
git clone --quiet --shared "$REPO_ROOT" "$W/clone"
tx_begin "$TX/install-npm.txt"
tx "$TX/install-npm.txt" "npm --prefix .skilled/skills/system-deep-loop/runtime ci" \
  "( cd \"$W/clone\" && env npm_config_offline=true npm_config_audit=false npm_config_fund=false npm_config_cache=\"$REAL_NPM_CACHE\" npm_config_logs_dir=\"$W/npm-logs\" HOME=\"$W/acct\" npm --prefix .skilled/skills/system-deep-loop/runtime ci )"
tx "$TX/install-npm.txt" "npm --prefix .skilled/skills/system-skilled-bots/runtime ci" \
  "( cd \"$W/clone\" && env npm_config_offline=true npm_config_audit=false npm_config_fund=false npm_config_cache=\"$REAL_NPM_CACHE\" npm_config_logs_dir=\"$W/npm-logs\" HOME=\"$W/acct\" npm --prefix .skilled/skills/system-skilled-bots/runtime ci )"
rmworld
W="$W_FIRST"
PINNED_STATE_ROOT="$PIN_FIRST"
export W PINNED_STATE_ROOT

# ── 3.2 CONFIRM THE CLI ANSWERS ─────────────────────────────────────
tx_begin "$TX/install-help.txt"
tx "$TX/install-help.txt" "alias bots='node .skilled/bin/bots.cjs'" "alias bots='node .skilled/bin/bots.cjs'"
tx "$TX/install-help.txt" "bots --help | head -n 1" "cbots --help | head -n 1"

# ── 3.3 CREATE YOUR FIRST BOT ───────────────────────────────────────
tx_begin "$TX/install-bot.txt"
tx "$TX/install-bot.txt" "mkdir -p bots/digest" "crun mkdir -p bots/digest"
tx "$TX/install-bot.txt" "cp .skilled/skills/system-skilled-bots/assets/bot-template.txt bots/digest/BOT.md" \
  "crun cp .skilled/skills/system-skilled-bots/assets/bot-template.txt bots/digest/BOT.md"

# ── 3.4 CHECK THE DEFINITION ────────────────────────────────────────
tx_begin "$TX/install-check.txt"
txs "$TX/install-check.txt" "the operator edits three lines of bots/digest/BOT.md by hand"
txo "$TX/install-check.txt" "crun node -e 'const f=require(\"fs\"),p=\"bots/digest/BOT.md\";let s=f.readFileSync(p,\"utf8\");s=s.replace(\"id: <your-bot-id>\",\"id: digest\").replace(\"isolation: worktree\",\"isolation: shared\").replace(\"Write the standing instructions for every run here. The body must not be empty.\",\"Summarize the commits merged since the last run.\");f.writeFileSync(p,s)'"
txo "$TX/install-check.txt" "crun cat bots/digest/BOT.md"
tx "$TX/install-check.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "ccheck"

# ── 3.5 RUN IT ONCE BY HAND ─────────────────────────────────────────
tx_begin "$TX/install-run.txt"
tx "$TX/install-run.txt" "bots run digest" "cbots run digest"

# ── 3.6 BUILD THE TERMINAL SCREEN ───────────────────────────────────
tx_begin "$TX/install-ui-build.txt"
tx "$TX/install-ui-build.txt" "cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml" \
  "( cd \"$W/clone\" && cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml )"
tx "$TX/install-ui-build.txt" ".skilled/crates/bots-tui/target/release/bots-ui --version" \
  "crun .skilled/crates/bots-tui/target/release/bots-ui --version"

# ── 4. VERIFICATION ─────────────────────────────────────────────────
tx_begin "$TX/install-verify.txt"
tx "$TX/install-verify.txt" "bots status" "cbots status"
tx "$TX/install-verify.txt" "bots activity" "cbots activity"
tx "$TX/install-verify.txt" "bots inbox" "cbots inbox"

# ── 5. CONFIGURATION ────────────────────────────────────────────────
tx_begin "$TX/install-config.txt"
txo "$TX/install-config.txt" "crun node -e 'require(\"fs\").writeFileSync(\"bots/config.json\", JSON.stringify({identity: \"example/bots-guide\", defaultIsolation: \"shared\"}, null, 2) + \"\\n\")'"
txo "$TX/install-config.txt" "crun cat bots/config.json"
tx "$TX/install-config.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "ccheck"

# ── 6. UPGRADE ──────────────────────────────────────────────────────
tx_begin "$TX/install-upgrade.txt"
tx "$TX/install-upgrade.txt" "cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml" \
  "( cd \"$W/clone\" && cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml )"

# ── 7. UNINSTALLATION ───────────────────────────────────────────────
# The block removes a schedule, so one has to be installed first. A cron trigger is
# what gives the bot a job file, and the config from section 5 names the identity.
tx_begin "$TX/install-uninstall.txt"
txs "$TX/install-uninstall.txt" "the operator gives bots/digest/BOT.md a cron trigger"
txo "$TX/install-uninstall.txt" "crun node -e 'const f=require(\"fs\"),p=\"bots/digest/BOT.md\",q=String.fromCharCode(34);let s=f.readFileSync(p,\"utf8\");s=s.replace(\"trigger: {kind: manual}\",\"trigger: {kind: cron, expression: \"+q+\"0 2 * * *\"+q+\"}\");f.writeFileSync(p,s)'"
txo "$TX/install-uninstall.txt" "crun cat bots/digest/BOT.md"
txo "$TX/install-uninstall.txt" "cbots schedule install digest"
tx "$TX/install-uninstall.txt" "bots schedule uninstall digest" "cbots schedule uninstall digest"
tx "$TX/install-uninstall.txt" "bots channel unlink telegram" "cbots channel unlink telegram"
tx "$TX/install-uninstall.txt" "bots secret forget telegram" "cbots secret forget telegram"

rmworld

echo "transcripts: $TX"
ls "$TX"/install-*.txt
