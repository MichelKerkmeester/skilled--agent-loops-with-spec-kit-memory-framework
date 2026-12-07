#!/bin/bash
# Runs the workflow's post-iteration steps for iteration $1, from the repository root.
SF=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring
F=$SF/research/lineages/fable
S=.skilled/skills/system-deep-loop/runtime/scripts
N=$1; NNN=$(printf "%03d" $N)
node $F/work/finish-iter.cjs $F $N || exit 1
node $S/append-mode-event.cjs --mode research --run-directory $F --event-json $F/work/record-$N.json > $F/work/receipt-$N.json; G=$?
echo "gateway exit $G: $(cut -c1-160 $F/work/receipt-$N.json)"; [ $G -eq 0 ] || exit $G
node -e '
const fs=require("fs");const F=process.argv[1];let out=[];
try{const r=JSON.parse(fs.readFileSync(F+"/findings-registry.json","utf8"));for(const q of (r.keyQuestions||[]))if(q&&q.text)out.push(q.text);for(const p of (r.rejectedPatterns||[]))if(p&&p.pattern)out.push(p.pattern);}catch(e){}
try{const s=fs.readFileSync(F+"/deep-research-strategy.md","utf8");const m=s.match(/<!-- ANCHOR:exhausted-approaches -->([\s\S]*?)<!-- \/ANCHOR:exhausted-approaches -->/);if(m)for(const l of m[1].split("\n")){const t=l.trim();if(t&&!t.startsWith("#")&&!t.startsWith("["))out.push(t.replace(/^- /,""));}}catch(e){}
fs.writeFileSync(F+"/frontier-known-texts.json",JSON.stringify(out));' $F
node $S/frontier-admit.cjs admit --artifact-dir "$F" --iteration "$N" --input "$F/deltas/iter-$NNN.jsonl" --known-texts "$F/frontier-known-texts.json"; echo " admit exit $?"
node .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs $SF --artifact-dir $F | grep -E "iterationsCompleted|corruption"; echo "reduce exit ${PIPESTATUS[0]}"
SID=fanout-fable-1795969355802-xq63ou
node $S/iteration-graph-upsert.cjs --delta-dir "$F/deltas" --state-log "$F/deep-research-state.jsonl" --iteration "$N" --spec-folder "$SF" --session-id "$SID" 2>&1 | cut -c1-120; echo "graph exit ${PIPESTATUS[0]}"
node $S/frontier-admit.cjs graph --artifact-dir "$F" --output "$F/frontier-graph-events.json" | cut -c1-40 && node $S/upsert.cjs --spec-folder "$SF" --loop-type research --session-id "$SID" --events "$F/frontier-graph-events.json" 2>&1 | cut -c1-100
node $S/verify-iteration.cjs --loop-type research --artifact-dir $F --iteration $N; echo "verify exit $?"
grep -c '"type":"iteration"' $F/deep-research-state.jsonl
grep -n "## 11. NEXT FOCUS" -A2 $F/deep-research-strategy.md | cut -c1-260
