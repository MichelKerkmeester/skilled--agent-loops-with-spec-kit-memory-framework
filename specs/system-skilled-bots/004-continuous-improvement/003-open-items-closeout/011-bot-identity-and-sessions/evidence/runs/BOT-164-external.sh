REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
CHECKER="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, each line ending in a line feed> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s---\n%s\n' "$1" "$2" "$4" > "$W/checkout/bots/$1/BOT.md"
  else
    printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n%s---\n%s\n' "$1" "$2" "$3" > "$W/checkout/bots/$1/BOT.md"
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
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.exit.reason,String(r.exit.class)].join(" | "))}' "$W"/state/*/records; }
mkbot pb-one $'alias: ada\n' 'Answer in one line.' 'Answer in one short line. Do not run tools or edit files.'
mkbot pb-two $'alias: ada\n' 'Answer in one line.' 'Answer in one short line. Do not run tools or edit files.'
commit
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
mkbot pb-one $'alias: pb-two\n' 'Answer in one line.' 'Answer in one short line. Do not run tools or edit files.'
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
mkbot pb-one '' 'Answer in one line.' 'Answer in one short line. Do not run tools or edit files.'
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(FAIL|PASS): (duplicate-alias|alias-id-clash|alias)'; echo "check: exit=${PIPESTATUS[0]}"
commit "unique alias"
pbots run pb-two; echo "run: exit=$?"
pbots status --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const r=j.rows.find(x=>x.botId==="pb-two");console.log("status: row="+(r?r.alias:"missing")+" scope="+JSON.stringify(j.checkout&&j.checkout.aliases))})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
