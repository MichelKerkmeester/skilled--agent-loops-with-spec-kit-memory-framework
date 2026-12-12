#!/usr/bin/env bash
# Reproduces the four P1 findings. Run from the worktree root.
set -u
L=.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs
G=.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
git -C "$D" init -q
cat > "$D/goal.md" <<'G1'
### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report. |
G1
cat > "$D/loop.md" <<'L1'
| id | after | executor | mutates | evidence bar | verify |
| --- | --- | --- | --- | --- | --- |
| inspect |  | local agent | no | finding recorded | true |
| report | inspect | local agent | no | report written | true |

repeat: inspect over a, b
L1
echo "== P1-1 rotation stop with a dependent non-repeat item"
for area in a b; do
  node $L record --packet "$D" --item inspect --area $area --status verified --verify-cmd true --exit 0 --p0 0 --p1 0 --fixed 0 >/dev/null
done
node $L status --packet "$D"; echo
node $L next --packet "$D"; echo
echo "== P1-2 cap wording: runner vs goal lint on 'twenty-one rounds'"
sed -i '' 's/Cap: 3 rotations/Cap: twenty-one rotations/' "$D/goal.md"
node $L check --packet "$D"; echo
echo "== P1-3 dsh and Vibe prompt mirrors"
ls .dsh/prompts/deep-loop.md .vibe/prompts/deep-loop.md 2>&1
echo "== P1-4 hub-only prompt"
node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill" 2>&1 | head -c 600; echo
