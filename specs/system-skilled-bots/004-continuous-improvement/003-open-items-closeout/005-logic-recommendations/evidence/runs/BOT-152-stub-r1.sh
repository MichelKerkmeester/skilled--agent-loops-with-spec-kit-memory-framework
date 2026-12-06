REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, one key per line> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    SB='sandbox: read-only'; case "$2" in *sandbox:*) SB='';; esac
    { printf -- '---\nid: %s\nruntime: {kind: cli-pi, model: glm-5.3-flash}\n%s\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s\n---\n%s\n' "$1" "$SB" "$2" "$4"; } > "$W/checkout/bots/$1/BOT.md"
  else
    { printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3"; } > "$W/checkout/bots/$1/BOT.md"
  fi
}
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
CONTRACT="$(cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime" && "$NODE" --import tsx -e 'import("./lib/contract.ts").then(m=>console.log(m.PAYLOAD_CONTRACT))')"; echo "contract: $CONTRACT"
printf '#!/bin/sh\nif [ "$1" = --version ]; then echo "bots-ui 0.0.0 contract %s"; exit 0; fi\necho "argv: $*" >> "%s/ui-argv.log"\nexit 0\n' "$CONTRACT" "$W" > "$W/bots-ui-standin"; chmod +x "$W/bots-ui-standin"
if [ "$VARIANT" = external ]; then
  BIN="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
  test -x "$BIN" && "$BIN" --help 2>&1 | grep -c -- '--bell-failed'
else
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --bell --bell-failed --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --bell --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --no-motion --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  cat "$W/ui-argv.log"
fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
