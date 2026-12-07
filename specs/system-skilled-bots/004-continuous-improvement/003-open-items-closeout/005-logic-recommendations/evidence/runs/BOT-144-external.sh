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
if [ "$VARIANT" = external ]; then
  mkbot pb-ask 'trigger: {kind: manual}
isolation: shared' '' 'If the prompt carries no answer yet, reply with exactly one line: [NEEDS-DECISION] Which colour should the report use? If the prompt carries an answer, reply with that colour in one word. Do not run tools or edit files.'
else
  mkdir -p "$W/checkout/bots/pb-ask"
  printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-claude-code}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\n---\nPick the colour.\nSTUB:decide=Which colour should the report use?\n' > "$W/checkout/bots/pb-ask/BOT.md"
fi
commit
pbots enable pb-ask >/dev/null 2>&1
pbots run pb-ask; echo "exit=$?"
ITEM="$(pbots inbox --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const it=(j.items||j.rows||j)[0];console.log(it.id||it.itemId)})')"; echo "item: $ITEM"
records
if [ "$VARIANT" = stub ]; then
  SID="$("$NODE" -e 'const fs=require("fs");const d=process.argv[1];const f=fs.readdirSync(d)[0];const a=JSON.parse(fs.readFileSync(d+"/"+f,"utf8")).argv;console.log(a[a.indexOf("--session-id")+1])' "$W/acct/stub-receipts")"; echo "session: $SID"
  mkdir -p "$W/acct/.claude/projects/pb" && : > "$W/acct/.claude/projects/pb/$SID.jsonl"
fi
pbots answer "$ITEM" blue; echo "exit=$?"
pbots drain; echo "exit=$?"
records
if [ "$VARIANT" = stub ]; then for f in "$W"/acct/stub-receipts/*.json; do "$NODE" -e 'const a=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).argv;console.log("argv: "+a.filter((x,i)=>x.startsWith("--session")||x==="--resume"||a[i-1]==="--session-id"||a[i-1]==="--resume").join(" "))' "$f"; done; fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
