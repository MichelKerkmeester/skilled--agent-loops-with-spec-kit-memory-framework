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
sidefield() { "$NODE" -e 'const s=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));const v=process.argv[2].split(".").reduce((o,k)=>o==null?o:o[k],s);console.log(v??"")' "$1" "$2"; }
mkbot pb-held 'trigger: {kind: manual}
isolation: shared' $'Work through the backlog.\nSTUB:sleep=90' 'Write every whole number from 1 to 3000 in English words, one per line, and nothing else. Do not run tools or edit files.'
commit
pbots enable pb-held >/dev/null 2>&1
pbots run pb-held > "$W/run.log" 2>&1 &
SIDE=""
for _ in $(seq 1 60); do SIDE="$(ls "$W"/state/*/leases/*.lock.run.json 2>/dev/null | head -1)"; [ -n "$SIDE" ] && [ -n "$(sidefield "$SIDE" child.pid)" ] && break; sleep 0.5; done
OWNER="$(sidefield "$SIDE" ownerPid)"; CHILD="$(sidefield "$SIDE" child.pid)"; RUNID="$(sidefield "$SIDE" seed.runId)"
echo "owner pid: $OWNER child pid: $CHILD run: $RUNID"
sleep 2
# The run process dies the way a crash or an OOM kill ends it, with no chance to end its child.
kill -9 "$OWNER"; wait 2>/dev/null; sleep 1
kill -0 -- "-$CHILD" 2>/dev/null && echo "child group alive: yes" || echo "child group alive: no"
pbots activity | grep -A1 '^working'
pbots activity --explain pb-held; echo "explain: exit=$?"
pbots run pb-held; echo "run again: exit=$?"
pbots stop pb-held; echo "stop: exit=$?"
kill -0 -- "-$CHILD" 2>/dev/null && echo "child group alive after stop: yes" || echo "child group alive after stop: no"
pbots stop pb-held; echo "second stop: exit=$?"
# Last. End anything left and remove the throwaway world.
kill -9 -- "-$CHILD" 2>/dev/null
rm -rf "$W" && unset -f pbots mkbot commit sidefield
