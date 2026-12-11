#!/usr/bin/env bash
# Probe for change set E (C5). An opted-in repository with no identity and no origin remote
# refuses the enqueue. This prints the CLI's own refusal, then the stderr the real post-commit
# hook gives one commit in that repository. Everything lives in a temp folder that is removed on exit.
set -uo pipefail

REPO_ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
W="$(mktemp -d "${TMPDIR:-/tmp}/c5-probe.XXXXXX")"
trap 'rm -rf "$W"' EXIT

mkdir -p "$W/repo/bots/on-commit" "$W/repo/.skilled/skills/system-spec-kit" "$W/repo/.skilled/bin" \
  "$W/repo/.skilled/hooks/shared" "$W/repo/.skilled/scripts/git-hooks/lib" "$W/hooks"
printf -- '---\nname: system-spec-kit\n---\n' > "$W/repo/.skilled/skills/system-spec-kit/SKILL.md"
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$W/repo/.skilled/bin/bots.cjs"
ln -s "$REPO_ROOT/.skilled/hooks/shared/hook-flags.sh" "$W/repo/.skilled/hooks/shared/hook-flags.sh"
ln -s "$REPO_ROOT/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh" \
  "$W/repo/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh"
ln -s "$REPO_ROOT/.skilled/scripts/git-hooks/post-commit" "$W/hooks/post-commit"
printf '{"gitHookTrigger": true}\n' > "$W/repo/bots/config.json"
printf -- '---\nid: on-commit\ntrigger: {kind: git-hook}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReview the commit.\n' \
  > "$W/repo/bots/on-commit/BOT.md"
printf 'seed\n' > "$W/repo/file.txt"
git init -q "$W/repo"
git -C "$W/repo" add -A
git -C "$W/repo" -c core.hooksPath=/dev/null -c user.email=probe@example.invalid -c user.name=probe commit -q -m seed
git -C "$W/repo" config --local skilled.trustRepoHooks true

export HOME="$W/home" XDG_STATE_HOME="$W/state" GIT_CONFIG_NOSYSTEM=1
# A dispatched session's child marker makes the CLI refuse the write before it reads the
# identity, which would hide the refusal this probe measures, so it is cleared here.
unset AI_SESSION_CHILD SKILLED_BOT_RUN_ID SYSTEM_BOTS_ENQUEUE_DISABLED

# 1. The CLI on its own: its exit status and the one line it prints on stderr.
node "$W/repo/.skilled/bin/bots.cjs" enqueue --git-commit "$(git -C "$W/repo" rev-parse HEAD)" \
  --repo "$W/repo" </dev/null >"$W/cli-out" 2>"$W/cli-err"
echo "cli exit=$?"
cat "$W/cli-err"

# 2. One commit through the real post-commit hook: its exit status and the stderr it leaves.
printf '1\n' >> "$W/repo/file.txt"
git -C "$W/repo" add file.txt
git -C "$W/repo" -c core.hooksPath="$W/hooks" -c user.email=probe@example.invalid -c user.name=probe \
  commit -q -m change 2>"$W/hook-err"
echo "hook commit exit=$?"
echo "hook stderr lines=$(wc -l < "$W/hook-err" | tr -d ' ')"
cat "$W/hook-err"
