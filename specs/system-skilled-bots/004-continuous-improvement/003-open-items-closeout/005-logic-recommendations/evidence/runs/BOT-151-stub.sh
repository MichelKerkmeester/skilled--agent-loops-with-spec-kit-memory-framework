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
mkbot pb-here 'trigger: {kind: manual}
isolation: shared' 'Say hello.' 'Reply with the single word hello. Do not run tools or edit files.'
commit
mkdir -p "$W/other/bots/pb-there"
git -C "$W/other" init -q
printf '{"identity": "local/bots-other", "stateRoot": "%s"}\n' "$W/state" > "$W/other/bots/config.json"
if [ "$VARIANT" = external ]; then
  printf -- '---\nid: pb-there\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with exactly one line: [NEEDS-DECISION] Publish the private roadmap? Do not run tools or edit files.\n' > "$W/other/bots/pb-there/BOT.md"
else
  printf -- '---\nid: pb-there\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk first.\nSTUB:decide=Publish the private roadmap?\n' > "$W/other/bots/pb-there/BOT.md"
fi
git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/other" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m other
pother() { if [ "$VARIANT" = external ]; then PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/other" --skilled-tree "$W/skilled"; else HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/other" --skilled-tree "$W/skilled"; fi; }
pother enable pb-there >/dev/null 2>&1
pother run pb-there; echo "exit=$?"
pbots status --json > "$W/status.json"; echo "exit=$?"
"$NODE" -e 'const j=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));console.log("identity: "+j.checkout.identity);console.log("waitingElsewhere: "+JSON.stringify(j.checkout.waitingElsewhere));console.log("roadmap in checkout: "+JSON.stringify(j.checkout).includes("roadmap"))' "$W/status.json"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
