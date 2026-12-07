#!/bin/bash
# Runs the workflow's post-iteration steps for one iteration: frontier admit, then the reducer.
set -u
N="$1"
L="specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research/lineages/vibe"
node "$L/.work/known-texts.cjs" >/dev/null
echo "--- ADMIT ---"
node .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs admit --artifact-dir "$L" --iteration "$N" --input "$L/deltas/iter-$(printf '%03d' "$N").jsonl" --known-texts "$L/frontier-known-texts.json"
echo "--- REDUCE ---"
node .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements --artifact-dir "$L" 2>&1 | node -e "let s='';process.stdin.on('data',d=>s+=d).on('end',()=>{try{const j=JSON.parse(s);console.log(JSON.stringify({iters:j.iterationsCompleted,corrupt:j.corruptionCount}))}catch(e){console.log(s.slice(-400))}})"
echo "--- NEXT FOCUS ---"
sed -n '/ANCHOR:next-focus/,/\/ANCHOR:next-focus/p' "$L/deep-research-strategy.md" | sed -n '3p'
