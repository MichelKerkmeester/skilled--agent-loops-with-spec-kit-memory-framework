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
mkbot pb-chat '' 'Answer the newest chat message in one short sentence.' 'You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files.'
commit
pbots enable pb-chat >/dev/null 2>&1; echo "enable: exit=$?"
printf 'Please draft the release checklist for the Friday launch covering docs, changelog, tags, the announcement and the rollback plan\nuse zq-planted-7781abc for the login\n' > "$W/conversation.txt"
line() { sed -n "${1}p" "$W/conversation.txt"; }
pbots chat pb-chat --message "$(line 1)" </dev/null; echo "chat: exit=$?"
pbots chat pb-chat --message "$(line 2)" --conversation pb-secret </dev/null; echo "chat: exit=$?"
printf 'zq-planted-7781abc\n' | pbots secret set pb-token --store file; echo "secret: exit=$?"
pbots chat pb-chat --list > "$W/list.txt"; echo "list: exit=$?"; cat "$W/list.txt"
"$NODE" -e 'for(const l of require("fs").readFileSync(process.argv[1],"utf8").trim().split("\n")){const p=l.split("  ");console.log(p[0]+" title="+(p[3]===undefined?"none":JSON.stringify(p[3]))+" length="+(p[3]||"").length)}' "$W/list.txt"
pbots chat pb-chat --rename "login zq-planted-7781abc" --conversation pb-secret; echo "rename: exit=$?"
grep -rc 'zq-planted-7781abc' "$W"/state/*/conversations/*.title.json 2>/dev/null; echo "title files holding it: done"
# The chat loop at a terminal opens with one line naming the conversation and its title. `script` gives it a terminal,
# and the piped end of input closes the loop at once.
ptty() {
  if [ "$VARIANT" = external ]; then set -- env PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@"
  else set -- env HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@"; fi
  printf '/exit\n' | script -q /dev/null "$@" --repo "$W/checkout" --skilled-tree "$W/skilled" | tr -d '\r' | grep -a '^bots: chat '
}
ptty chat pb-chat; echo "opening: done"
ptty chat pb-chat --conversation pb-secret; echo "opening secret: done"
# A vault that cannot be read withholds every title and the list still answers.
printf 'not json\n' > "$(ls -d "$W"/state/*/secrets)/index.json"
pbots chat pb-chat --list; echo "withheld list: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
