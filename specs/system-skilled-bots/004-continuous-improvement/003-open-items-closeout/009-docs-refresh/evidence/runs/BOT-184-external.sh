# 1. Build a throwaway world with one bot.
VARIANT="${VARIANT:-stub}"
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
SHEET="$REPO_ROOT/.skilled/skills/system-skilled-bots/assets/channels/telegram.md"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots/pb-sheet" "$W/state"
git -C "$W/checkout" init -q
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then RUNTIME='runtime: {kind: cli-pi, model: glm-5.3-flash}'; else RUNTIME='runtime: {kind: cli-codex}'; fi
printf -- "---\nid: pb-sheet\ntrigger: {kind: manual}\n$RUNTIME\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n" > "$W/checkout/bots/pb-sheet/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bot"
# 2. Turn 1: the shipped sheet keeps the address in backticks.
grep -c '`https://t.me/BotFather`' "$SHEET"
# 3. Turn 2: setup at a pseudo-terminal, with no token typed.
( cd "$W/checkout" && SKILLED_BOTS_STATE_ROOT="$W/state" script -q "$W/setup.txt" "$NODE" "$BOTS_CLI" channel setup telegram --repo "$W/checkout" < /dev/null > /dev/null 2>&1 ); echo "exit=$?"
tr -d '\r' < "$W/setup.txt" | sed -n '1,5p'
# 4. Turn 3: the printed lines hold the bare address and no backtick.
tr -d '\r' < "$W/setup.txt" | grep -c '^1\. Open BotFather at https://t.me/BotFather and send /newbot\.$'
tr -d '\r' < "$W/setup.txt" | grep -c '`'
# 5. Turn 4: nothing was written.
ls "$W"/state/*/channels/config.json 2>/dev/null | wc -l
