#!/usr/bin/env bash
# Runs the named tunnel remedy block in a throwaway world and leaves its transcript.
# Every world is a mktemp folder removed at the end, so a rerun starts from nothing and
# overwrites the transcript it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# The world's state is written by this checkout's own runtime modules, so the installer call
# below imports them from here and the world holds no copy of them.
RUNTIME="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"

# The throwaway values the four secrets are stored from. No transcript holds one, because a setup
# line names the variable and the store answers with the name and never the value.
WHATSAPP_TOKEN='guide-whatsapp-token'
WHATSAPP_APP_SECRET='guide-whatsapp-app-secret'
WHATSAPP_VERIFY_TOKEN='guide-whatsapp-verify-token'
WHATSAPP_PHONE_NUMBER_ID='guide-whatsapp-phone-number-id'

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

# Starts the WhatsApp listener as one process, so the pid the script keeps is the listener's own
# and kill ends it. pbots would leave the node child behind, still holding the port.
listen_bg() {
  local -a drop=(-u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY)
  local name
  for name in $(compgen -e); do
    case "$name" in
      *_API_KEY) drop+=(-u "$name") ;;
    esac
  done
  exec env "${drop[@]}" \
    HOME="$W/acct" BOTS_GUIDE_HOME="$W/acct" XDG_STATE_HOME="$W/xdg" \
    SKILLED_BOTS_STATE_ROOT="$PINNED_STATE_ROOT" NODE_OPTIONS="--require=$HOST_FAKES" \
    PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" \
    "$NODE" "$BOTS_CLI" channel listen whatsapp --repo "$W/checkout" --skilled-tree "$W/skilled"
}

# Waits for the listener to accept a connection, so the setup check never reads a lease whose bind
# has not happened yet. The lease is written before the bind, so the port is the only ready signal.
wait_port() {
  "$NODE" -e 'const net=require("node:net");let tries=0;const probe=()=>{const socket=net.connect(8787,"127.0.0.1");socket.on("connect",()=>{socket.destroy();process.exit(0)});socket.on("error",()=>{socket.destroy();tries+=1;if(tries>200)process.exit(1);setTimeout(probe,100)})};probe()'
}

mkworld
align_state_root

T="$TX/tunnel-named.txt"
tx_begin "$T"

# ── SETUP: WHAT A RUN THAT BUILT A QUICK TUNNEL LEAVES BEHIND ───────
txs "$T" "the WhatsApp listener and the quick tunnel a setup run leaves are built first, so the block below starts where that operator is"

txs "$T" "the world gets a two-line cloudflared stub, never started for real, so setup finds the tool the way a host with it installed does"
txo "$T" "printf '#!/bin/sh\necho \"cloudflared: the world stub, which never dials out\" >&2\n' > \"$W/fakebin/cloudflared\""
txo "$T" "chmod 755 \"$W/fakebin/cloudflared\""
txo "$T" "cat \"$W/fakebin/cloudflared\""

txs "$T" "the four values a WhatsApp setup stores are stored from a piped throwaway value, so no transcript holds one"
txo "$T" "printf '%s\n' \"\$WHATSAPP_TOKEN\" | pbots secret set whatsapp --store file"
txo "$T" "printf '%s\n' \"\$WHATSAPP_APP_SECRET\" | pbots secret set whatsapp-app-secret --store file"
txo "$T" "printf '%s\n' \"\$WHATSAPP_VERIFY_TOKEN\" | pbots secret set whatsapp-verify-token --store file"
txo "$T" "printf '%s\n' \"\$WHATSAPP_PHONE_NUMBER_ID\" | pbots secret set whatsapp-phone-number-id --store file"

txs "$T" "the channel config entry is written by the module that owns it, pointing at the secret name setup stores under"
txo "$T" "_benv \"$NODE\" -e '(async()=>{const rt=process.argv[1];const {register}=require(require.resolve(\"tsx/esm/api\",{paths:[rt]}));register();const {pathToFileURL}=require(\"node:url\");const ch=await import(pathToFileURL(rt+\"/lib/channel.ts\").href);ch.writeChannelConfig(process.env.SKILLED_BOTS_STATE_ROOT,\"local/bots-guide\",{schemaVersion:1,channels:{whatsapp:{secret:\"whatsapp\",enabled:true}}});const read=ch.readChannelConfig(process.env.SKILLED_BOTS_STATE_ROOT,\"local/bots-guide\");console.log(JSON.stringify(read.value));})().catch((error)=>{console.error(error.message);process.exit(1)})' \"$RUNTIME\""

txs "$T" "the roster holds the owner a setup run admits"
txo "$T" "pbots channel roster add guide --role owner"
txo "$T" "pbots channel roster list"

txs "$T" "the listener job is installed and enabled, as setup's listen step leaves it"
txo "$T" "pbots schedule install listen:whatsapp"
txo "$T" "pbots enable listen:whatsapp"

txs "$T" "bots channel listen whatsapp on 127.0.0.1:8787 & (the listener runs in the background and its pid is kept)"
if [ -n "$(lsof -nP -iTCP:8787 -sTCP:LISTEN 2>/dev/null | tail -n +2 | awk 'NR==1 {print $1}')" ]; then
  txs "$T" "port 8787 is held on this host by $(lsof -nP -iTCP:8787 -sTCP:LISTEN 2>/dev/null | tail -n +2 | awk 'NR==1 {print $1}'), so no listener runs in this world and the probe step below reads missing"
  LPID=""
else
  listen_bg > "$W/listen.log" 2>&1 &
  LPID=$!
  if wait_port; then
    txs "$T" "the listener answered on 127.0.0.1:8787"
  else
    txs "$T" "the listener did not answer on 127.0.0.1:8787, so no listener runs in this world"
    kill "$LPID" 2>/dev/null
    wait "$LPID" 2>/dev/null
    LPID=""
  fi
fi

txs "$T" "the quick tunnel job is installed and enabled by the installer's own install function, with the world's stub cloudflared and a quick tunnel, which is the state a quick setup leaves"
txo "$T" "_benv \"$NODE\" -e '(async()=>{const rt=process.argv[1];const {register}=require(require.resolve(\"tsx/esm/api\",{paths:[rt]}));register();const {pathToFileURL}=require(\"node:url\");const cs=await import(pathToFileURL(rt+\"/lib/channel-setup.ts\").href);const jobs=cs.installerJobs({checkoutRoot:process.argv[2],skilledTree:process.argv[3],stateRoot:process.env.SKILLED_BOTS_STATE_ROOT,identity:\"local/bots-guide\",env:process.env});const installed=jobs.install(\"tunnel:whatsapp\",{toolPath:process.argv[4],tunnel:{kind:\"quick\"}});if(!installed.ok)throw new Error(installed.reason+(installed.detail===undefined?\"\":\": \"+installed.detail));const enabled=jobs.enable(\"tunnel:whatsapp\");if(!enabled.ok)throw new Error(enabled.reason+(enabled.detail===undefined?\"\":\": \"+enabled.detail));console.log(\"job labels: \"+enabled.value.labels.join(\", \"))})().catch((error)=>{console.error(error.message);process.exit(1)})' \"$RUNTIME\" \"$W/checkout\" \"$W/skilled\" \"$W/fakebin/cloudflared\""

# ── THE BLOCK: THE NAMED TUNNEL REMEDY ──────────────────────────────
tx "$T" "bots channel setup whatsapp --tunnel named --hostname bots.example.com --check" \
  "pbots channel setup whatsapp --tunnel named --hostname bots.example.com --check"

tx "$T" "bots schedule uninstall tunnel:whatsapp" \
  "pbots schedule uninstall tunnel:whatsapp"

tx "$T" "bots channel setup whatsapp --tunnel named --hostname bots.example.com --check" \
  "pbots channel setup whatsapp --tunnel named --hostname bots.example.com --check"

txs "$T" "the last command runs through a pty, and every question is answered no"
tx "$T" "bots channel setup whatsapp --tunnel named --hostname bots.example.com" \
  "ttybots channel setup whatsapp --tunnel named --hostname bots.example.com"

if [ -n "$LPID" ]; then
  txs "$T" "the listener is stopped by the pid the script kept"
  kill "$LPID"
  wait "$LPID"
  txs "$T" "the listener's own lines"
  txo "$T" "cat \"$W/listen.log\""
fi

rmworld

echo "transcripts: $TX"
ls "$TX"/tunnel-named.txt
