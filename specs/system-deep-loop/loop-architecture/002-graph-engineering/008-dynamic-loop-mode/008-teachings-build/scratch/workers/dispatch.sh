#!/usr/bin/env bash
# usage: dispatch.sh <n> ; reads brief-<n>.md, snapshots targets, runs the worker, prints the diff
W=/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode
S=$W/specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build/scratch/workers
n=$1; cd $W
F=(.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md .skilled/commands/deep/assets/deep-loop.yaml .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs)
mkdir -p $S/before-$n; for f in "${F[@]}"; do cp $f $S/before-$n/; done
export MK_SPEC_GATE_ENFORCE=0 SYSTEM_SPEC_GATE_ENFORCE=0 AI_SESSION_CHILD=1
timeout 1500 command opencode run --standalone -m 'opencode-go/deepseek-v4.1-flash#max' "$(cat $S/brief-$n.md)" </dev/null > $S/item-$n.log 2>&1
echo "WORKER_EXIT=$?"; tail -4 $S/item-$n.log
for f in "${F[@]}"; do diff -u $S/before-$n/$(basename $f) $f; done
