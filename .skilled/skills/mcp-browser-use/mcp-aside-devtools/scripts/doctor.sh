#!/usr/bin/env bash
# WHY: read-only diagnostics for the Aside CLI and MCP surfaces. It changes
# nothing, installs nothing, never runs `aside update`, and never prints
# secrets. The MCP probe speaks a minimal JSON-RPC handshake over stdio and
# then closes the process — the only supported lifecycle control.

set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

_c_red=$'\033[31m'; _c_grn=$'\033[32m'; _c_ylw=$'\033[33m'; _c_dim=$'\033[2m'; _c_rst=$'\033[0m'
log()  { printf '%s\n' "$*"; }
info() { printf '%s%s%s\n' "$_c_dim" "$*" "$_c_rst"; }
ok()   { printf '%s✓ %s%s\n' "$_c_grn" "$*" "$_c_rst"; }
warn() { printf '%s! %s%s\n' "$_c_ylw" "$*" "$_c_rst" >&2; }
err()  { printf '%s✗ %s%s\n' "$_c_red" "$*" "$_c_rst" >&2; }

log "== mcp-aside-devtools doctor (read-only) =="

# Platform: the official installer supports macOS and Linux, arm64/x64. A
# Linux host has no local Aside app, so it drives one through a remote host.
case "$(uname -s)" in
  Darwin) ok "Platform: macOS $(uname -m)" ;;
  Linux)  ok "Platform: Linux $(uname -m) (drives a remote Aside host: aside login, then aside host use <device>)" ;;
  *)      warn "Platform: $(uname -s) (unsupported by the Aside CLI installer)" ;;
esac

# Primary CLI
log "-- aside CLI --"
if command -v aside >/dev/null 2>&1; then
  if version="$(aside --version 2>/dev/null)"; then
    ok "aside: $(command -v aside) ($version)"
    # The command surface changed between major builds, so a 1.x binary does
    # not match what this skill documents.
    case "$version" in
      1.*) warn "Aside CLI $version predates 2.x. This skill documents the 2.x surface. Update is operator-invoked: aside update" ;;
    esac
  else
    warn "aside: $(command -v aside) (version unavailable)"
  fi
else
  warn "aside not on PATH"
  [ -x "$HOME/.local/bin/aside" ] && info "Found ~/.local/bin/aside — add ~/.local/bin to PATH"
  info "Install (operator-invoked): bash scripts/install.sh, which verifies the pinned installer digest"
  log ""
  log "Doctor is read-only. For setup, see install.sh and INSTALL-GUIDE.md."
  exit 0
fi

# Account state (read-only). Built-in models fail closed when signed out;
# BYO API-key providers keep working.
log "-- Account state --"
if account_out="$(aside account status 2>&1)"; then
  ok "aside account status succeeded"
  printf '%s\n' "$account_out" | head -10
else
  warn "aside account status failed — possibly signed out (built-in models fail closed)"
  printf '%s\n' "$account_out" | head -5 >&2
fi

# MCP handshake probe: spawn `aside mcp`, send initialize + tools/list over
# stdio, then close stdin. A watchdog kills the child if it survives EOF, so
# the probe never hangs and never leaves a process behind.
log "-- MCP handshake (stdio probe) --"
probe_out="$(mktemp)"; probe_err="$(mktemp)"
cleanup() { rm -f "$probe_out" "$probe_err"; }
trap cleanup EXIT

REQ_INIT='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"mcp-aside-devtools-doctor","version":"2.0.0"}}}'
REQ_NOTE='{"jsonrpc":"2.0","method":"notifications/initialized"}'
REQ_LIST='{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}'

aside mcp >"$probe_out" 2>"$probe_err" \
  < <(printf '%s\n' "$REQ_INIT"; sleep 1; printf '%s\n' "$REQ_NOTE" "$REQ_LIST"; sleep 3) &
probe_pid=$!
waited=0
while kill -0 "$probe_pid" 2>/dev/null && [ "$waited" -lt 30 ]; do
  sleep 0.5
  waited=$((waited + 1))
done
# $! is `aside mcp` itself, so the signal reaches the server and not a wrapper.
# Its own children go first, because a killed parent would orphan them.
pkill -P "$probe_pid" 2>/dev/null || true
kill "$probe_pid" 2>/dev/null || true
wait "$probe_pid" 2>/dev/null || true

if grep -q '"protocolVersion"' "$probe_out" 2>/dev/null; then
  proto="$(grep -o '"protocolVersion"[^,}]*' "$probe_out" | head -1)"
  ok "MCP initialize responded (${proto:-protocol version present})"
else
  # A transport-dead child and an unavailable Aside daemon/browser are
  # different failures; stderr is the only way to tell them apart.
  warn "No initialize response from 'aside mcp'"
  if [ -s "$probe_err" ]; then
    info "stderr (first lines — distinguish dead child vs unavailable daemon/browser):"
    head -5 "$probe_err" >&2
  fi
fi

if grep -q '"tools"' "$probe_out" 2>/dev/null; then
  ok "tools/list responded"
  # The default server's recorded inventory. A missing name means the
  # installed build differs from the one the references describe.
  missing_tools=""
  for tool in browser_profiles repl memory_search exec; do
    if grep -Eq "\"name\"[[:space:]]*:[[:space:]]*\"$tool\"" "$probe_out" 2>/dev/null; then
      ok "Discovered tool: $tool"
    else
      missing_tools="$missing_tools $tool"
    fi
  done
  if [ -n "$missing_tools" ]; then
    warn "Tool inventory differs from the recorded one. Not found:$missing_tools. Save a fresh fixture"
  fi
  info "Inventory is runtime-discovered (listChanged: true) — never hardcode it."
else
  warn "No tools/list response captured"
fi

# Code Mode registration state. The `aside` manual is registered in
# .utcp_config.json, so its absence now indicates a regression and is an error.
log "-- Code Mode manual (registered) --"
UTCP="$HERE/../../../../../.utcp_config.json"
manual_missing=0
if [ -f "$UTCP" ]; then
  if grep -q '"name"[[:space:]]*:[[:space:]]*"aside"' "$UTCP" 2>/dev/null; then
    ok "Code Mode 'aside' manual registered in .utcp_config.json"
    info "Confirm callables via Code Mode discovery before invoking. Recorded tool inventory: references/discovery-fixture-2026-12-06.json"
  else
    err "No 'aside' manual in .utcp_config.json — expected registered; registration has regressed"
    info "Restore from the snapshot in assets/utcp-aside-manual.md (operator-invoked; doctor never writes)."
    manual_missing=1
  fi
else
  warn ".utcp_config.json not found at expected repo root — cannot verify the registered 'aside' manual"
fi

log ""
log "Doctor is read-only. For setup, see install.sh and INSTALL-GUIDE.md."
exit "$manual_missing"
