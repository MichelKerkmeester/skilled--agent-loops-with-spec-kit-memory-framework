# 1. Build a throwaway world with five bodies at exact byte counts and five bots.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
mkbody() { # mkbody <path> <total-bytes> <name>
  mkdir -p "$(dirname "$1")"
  printf -- '---\nname: %s\ndescription: "padding"\n---\n' "$3" > "$1"
  head -c "$(( $2 - $(wc -c < "$1") ))" /dev/zero | tr '\0' 'a' >> "$1"
  printf '%s %s\n' "$3" "$(wc -c < "$1" | tr -d ' ')"
}
mkbody "$W/skilled/.skilled/skills/pb-exact/SKILL.md" 16384 pb-exact
mkbody "$W/skilled/.skilled/skills/pb-over/SKILL.md" 16385 pb-over
mkbody "$W/skilled/.skilled/skills/pb-sum-a/SKILL.md" 10240 pb-sum-a
mkbody "$W/skilled/.skilled/skills/pb-sum-b/SKILL.md" 10241 pb-sum-b
mkbody "$W/skilled/.skilled/skills/pb-sum-c/SKILL.md" 10240 pb-sum-c
mkbot() { # mkbot <id> <skills-flow-list>
  mkdir -p "$W/checkout/bots/$1"
  printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\nskills: %s\n---\nWrite the release notes.\n' "$1" "$2" > "$W/checkout/bots/$1/BOT.md"
}
mkbot pb-exact '[pb-exact]'
mkbot pb-over '[pb-over]'
mkbot pb-sum '[pb-sum-a, pb-sum-b]'
mkbot pb-dup '[pb-exact, pb-exact]'
mkbot pb-badname '[pb_bad]'
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "five bots"
pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
# 2. Turn 1: the body at exactly 16,384 bytes is accepted.
pbots run pb-exact; echo "exit=$?"
# 3. Turn 2: one byte more is refused, and no body is truncated.
pbots run pb-over; echo "exit=$?"
pbots run pb-over 2>&1 | grep -c 'skill-too-large'
# 4. Turn 3: the list at exactly 20,480 bytes is accepted.
mkbot pb-sum-exact '[pb-sum-a, pb-sum-c]'
pbots run pb-sum-exact; echo "exit=$?"
# 5. Turn 4: one byte more is refused and names the skill that crossed.
pbots run pb-sum; echo "exit=$?"
pbots run pb-sum 2>&1 | grep -c 'skills-over-budget): pb-sum-b'
# 6. Turn 5: a duplicate name and a name outside the grammar are parse refusals.
pbots run pb-dup; echo "exit=$?"
pbots run pb-badname; echo "exit=$?"
# 7. Turn 6: the checker reports both budget invariants on the two shipped defect fixtures.
"$NODE" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large"; echo "exit=$?"
"$NODE" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large" | grep -c '^FAIL: skills-too-large'
"$NODE" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget"; echo "exit=$?"
"$NODE" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bot-check.cjs" "$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget" | grep -c '^FAIL: skills-over-budget'
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots mkbody mkbot
