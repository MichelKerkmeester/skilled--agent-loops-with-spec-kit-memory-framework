#!/usr/bin/env bash
# usage: runner.sh <model>  -- pulls batches until none are left
model="$1"; cd "/Users/michelkerkmeester/worktrees/public/674-cli-hub-rename"
for b in /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/batches/b*.txt; do
  id=$(basename $b .txt)
  mkdir /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/claims/$id 2>/dev/null || continue
  prompt="$(cat /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/head.txt; echo; echo 'FILES (only these):'; sed 's/^/- /' $b; cat /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/rules.txt)"
  pre=""; case "$model" in openscale/*) pre="/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/cli-external-orchestration/cli-pi/scripts/openscale-slot.sh";; esac
  SYSTEM_SPEC_GATE_ENFORCE=0 AI_SESSION_CHILD=1 PI_BLACKHOLE_PASSIVE=true $pre pi -p "$prompt" --model "$model" --thinking max --mode text --offline </dev/null > /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/logs/$id.out 2> /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/logs/$id.err
  echo "exit=$? model=$model" >> /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/cli-external-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename/003-classifier-history-scrub/scratch/logs/$id.err
done
