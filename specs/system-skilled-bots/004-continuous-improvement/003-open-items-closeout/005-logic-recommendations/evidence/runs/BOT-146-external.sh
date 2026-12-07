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
mkbot pb-slow 'trigger: {kind: manual}
isolation: shared
sandbox: read-only' $'Read the backlog.\nSTUB:sleep=15' 'Write every whole number from 1 to 300 in English words, one per line, and nothing else. Do not run tools or edit files.'
mkbot pb-quick 'trigger: {kind: manual}
isolation: shared
sandbox: read-only' 'Say hello.' 'Reply with the single word hello. Do not run tools or edit files.'
lanes() { printf '{"identity": "local/bots-playbook", "stateRoot": "%s"%s}\n' "$W/state" "$1" > "$W/checkout/bots/config.json"; commit "lanes $2"; pbots enable pb-slow >/dev/null 2>&1; pbots enable pb-quick >/dev/null 2>&1; }
gap() { records | tail -2 | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=s.trim().split("\n").map(l=>Date.parse(l.split(" | ")[2]));console.log("dispatch gap seconds: "+Math.abs(t[1]-t[0])/1000)})'; }
lanes ', "drainLanes": 2' on
pbots enqueue pb-slow --source webhook --event-id evt-slow-1 >/dev/null; pbots enqueue pb-quick --source webhook --event-id evt-quick-1 >/dev/null
pbots drain; echo "exit=$?"
gap
lanes '' off
pbots enqueue pb-slow --source webhook --event-id evt-slow-2 >/dev/null; pbots enqueue pb-quick --source webhook --event-id evt-quick-2 >/dev/null
pbots drain; echo "exit=$?"
gap
records
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
