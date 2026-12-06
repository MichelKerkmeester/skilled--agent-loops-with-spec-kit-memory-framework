# 1. Build a throwaway world with five bots.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots/pb-ask" "$W/checkout/bots/pb-done" "$W/checkout/bots/pb-fail" "$W/checkout/bots/pb-paused" "$W/checkout/bots/pb-routine" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-ask\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAsk a question.\nSTUB:decide=Ship the release notes now or wait for review?\nSTUB:option=ship now\nSTUB:option=wait for review\n' > "$W/checkout/bots/pb-ask/BOT.md"
printf -- '---\nid: pb-done\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nFinish the work.\n' > "$W/checkout/bots/pb-done/BOT.md"
printf -- '---\nid: pb-fail\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nFail the work.\nSTUB:exit=1\n' > "$W/checkout/bots/pb-fail/BOT.md"
printf -- '---\nid: pb-paused\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nWait to be resumed.\n' > "$W/checkout/bots/pb-paused/BOT.md"
printf -- '---\nid: pb-routine\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\nroutine:\n  what: Summarize the week.\n  starts:\n    - kind: manual\n  does: act\n---\nSummarize the week.\n' > "$W/checkout/bots/pb-routine/BOT.md"
# 2. Commit the world and define one helper.
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "five bots"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
pbots enable pb-ask >/dev/null 2>&1
# 3. Turn 1: read activity before any run, which must print no group.
pbots activity; echo "exit=$?"
# 4. Turn 2: drive four bots into four states.
pbots chat pb-ask --message "Ask a question."; echo "exit=$?"
pbots run pb-done; echo "exit=$?"
pbots run pb-fail; echo "exit=$?"
pbots pause pb-paused; echo "exit=$?"
pbots run pb-paused; echo "exit=$?"
# 5. Turn 3: read the grouped plain output.
pbots activity; echo "exit=$?"
# 6. Turn 4: read the group ids in the order they printed.
pbots activity | cut -f1 | grep -v '^$'
# 7. Turn 5: read the JSON output.
pbots activity --json; echo "exit=$?"
# 8. Turn 6: read the group ids and row keys from the JSON.
pbots activity --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const o=JSON.parse(s);for(const g of o.groups){console.log([g.id,g.title,Object.keys(g.rows[0]||{}).join(",")].join(" | "))}})'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots
