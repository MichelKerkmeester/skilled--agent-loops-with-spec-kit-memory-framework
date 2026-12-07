#!/bin/sh
# Post-iteration workflow steps: known texts, frontier admit, reduce, graph upserts.
L="$1"; S="$2"; N="$3"; G=.skilled/skills/system-deep-loop/runtime/scripts
PAD=$(printf '%03d' "$N")
node -e '
const fs=require("fs");const L=process.argv[1];
let out=[];try{const r=JSON.parse(fs.readFileSync(L+"/findings-registry.json","utf8"));
for(const k of ["keyQuestions","openQuestions","resolvedQuestions"]) for(const q of (r[k]||[])) if(q&&q.text) out.push(q.text);
for(const p of (r.rejectedPatterns||[])) if(p&&p.pattern) out.push(p.pattern);}catch{}
try{const s=fs.readFileSync(L+"/deep-research-strategy.md","utf8");const m=s.split("<!-- ANCHOR:exhausted-approaches -->")[1];
if(m) for(const l of m.split("<!-- /ANCHOR")[0].split("\n")) if(l.trim()&&!l.startsWith("## ")) out.push(l.trim());}catch{}
fs.writeFileSync(L+"/frontier-known-texts.json",JSON.stringify([...new Set(out)]));' "$L"
echo "-- admit"; node $G/frontier-admit.cjs admit --artifact-dir "$L" --iteration "$N" --input "$L/deltas/iter-$PAD.jsonl" --known-texts "$L/frontier-known-texts.json"; echo " exit $?"
echo "-- reduce"; node .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs "$S" --artifact-dir "$L" | grep -E "iterationsCompleted|corruption"; echo " exit $?"
echo "-- graph"; node $G/iteration-graph-upsert.cjs --delta-dir "$L/deltas" --state-log "$L/deep-research-state.jsonl" --iteration "$N" --spec-folder "$S" --session-id fanout-fable-1796017295392-2kfdg6 2>&1 | cut -c1-300; echo " exit $?"
echo "-- frontier graph"; node $G/frontier-admit.cjs graph --artifact-dir "$L" --output "$L/frontier-graph-events.json" 2>&1 | cut -c1-200
node $G/upsert.cjs --spec-folder "$S" --loop-type research --session-id fanout-fable-1796017295392-2kfdg6 --events "$L/frontier-graph-events.json" 2>&1 | cut -c1-300; echo " exit $?"
