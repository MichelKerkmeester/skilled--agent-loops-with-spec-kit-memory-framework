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
mkbot pb-chat '' 'Answer the newest chat message in one short sentence. BODY-MARK-4c1' 'You are a test chat bot. Answer the newest chat message in one short sentence. Do not run tools or edit files. BODY-MARK-4c1'
printf 'You are a cheerful ship captain. End every reply with the single word AHOY in capitals. PERSONA-MARK-9d2\n' > "$W/checkout/bots/pb-chat/AGENTS.md"
commit
"$NODE" "$CHECKER" "$W/checkout" | grep -E '^(PASS|FAIL): agents-md'; echo "check: exit=${PIPESTATUS[0]}"
pbots enable pb-chat >/dev/null 2>&1; echo "enable: exit=$?"
printf 'What is a terminal UI?\nName one keyboard shortcut.\n' > "$W/conversation.txt"
: > "$W/replies.txt"
while IFS= read -r line; do pbots chat pb-chat --message "$line" </dev/null | tee -a "$W/replies.txt"; echo "chat: exit=${PIPESTATUS[0]}"; done < "$W/conversation.txt"
if [ "$VARIANT" = stub ]; then
  "$NODE" -e 'const fs=require("fs"),p=require("path");const d=process.argv[1];const f=fs.readdirSync(d).filter(n=>n.endsWith(".json"));let ok=0;for(const n of f){const t=JSON.parse(fs.readFileSync(p.join(d,n),"utf8")).prompt;const a=t.indexOf("PERSONA-MARK-9d2"),b=t.indexOf("BODY-MARK-4c1");if(a>-1&&b>a&&t.includes("--- Bot personality and standing rules: bots/pb-chat/AGENTS.md ---"))ok++;}console.log("prompts with persona before body: "+ok+" of "+f.length)' "$W/acct/stub-receipts"
else
  echo "replies ending AHOY: $(grep -ciE 'AHOY[[:punct:][:space:]]*$' "$W/replies.txt") of $(grep -c '^pb-chat › ' "$W/replies.txt")"
fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
