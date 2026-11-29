#!/bin/bash
# Lineage-local working helper: takes an iteration spec JSON (record + rows), writes the
# one-record event file and the write-once delta, hands the record to the append gateway,
# then runs frontier admission, the reducer and the graph upserts as the workflow YAML does.
# Usage: bash record-iteration.sh <N>   (spec is prompts/iter-<NNN>-spec.json)
set -u
F=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements/research/lineages/fable
SPEC_FOLDER=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/001-app-and-logic-improvements
SID=fanout-fable-1795969351716-hwidy5
N="$1"
NNN=$(printf '%03d' "$N")
R=.skilled/skills/system-deep-loop/runtime/scripts

[ -f "$F/iterations/iteration-$NNN.md" ] || { echo "iteration file missing"; exit 1; }
[ -e "$F/deltas/iter-$NNN.jsonl" ] && { echo "delta already exists"; exit 1; }

F="$F" NNN="$NNN" N="$N" SID="$SID" node -e '
const fs=require("fs");const {F,NNN,N,SID}=process.env;
const spec=JSON.parse(fs.readFileSync(`${F}/prompts/iter-${NNN}-spec.json`,"utf8"));
const rec=Object.assign({type:"iteration",iteration:Number(N),runId:SID,sessionId:SID,lineageId:SID,mode:"research",target_agent:"deep-research",agent_definition_loaded:true,resolved_route:"Resolved route: mode=research target_agent=deep-research",run:Number(N)},spec.record);
rec.findingsCount=spec.findings.length;
fs.writeFileSync(`${F}/prompts/iter-${NNN}-event.json`,JSON.stringify(rec)+"\n");
const rows=[rec];
spec.findings.forEach((f,i)=>rows.push({type:"finding",id:`f-iter${NNN}-${String(i+1).padStart(3,"0")}`,label:f.label,iteration:Number(N),sources:f.sources}));
(spec.ruledOut||[]).forEach(r=>rows.push({type:"ruled_out",direction:r.direction,reason:r.reason,iteration:Number(N)}));
(spec.proposals||[]).forEach(p=>rows.push(Object.assign({type:"frontier_proposal"},p)));
fs.writeFileSync(`${F}/deltas/iter-${NNN}.jsonl`,rows.map(r=>JSON.stringify(r)).join("\n")+"\n",{flag:"wx"});
console.log("findings",spec.findings.length);
' || exit 1

node $R/append-mode-event.cjs --mode research --run-directory "$F" --event-json "$F/prompts/iter-$NNN-event.json" | cut -c1-200
GW=${PIPESTATUS[0]}
echo "gateway exit $GW"
[ "$GW" -eq 0 ] || exit "$GW"

F="$F" node -e '
const fs=require("fs");const F=process.env.F;
let texts=[];
try{const r=JSON.parse(fs.readFileSync(F+"/findings-registry.json","utf8"));
 (r.keyQuestions||[]).forEach(q=>q&&q.text&&texts.push(q.text));
 (r.openQuestions||[]).forEach(q=>q&&q.text&&texts.push(q.text));
 (r.resolvedQuestions||[]).forEach(q=>q&&q.text&&texts.push(q.text));
 (r.rejectedPatterns||[]).forEach(p=>p&&p.pattern&&texts.push(p.pattern));}catch(e){}
fs.writeFileSync(F+"/frontier-known-texts.json",JSON.stringify([...new Set(texts)]));'
node $R/frontier-admit.cjs admit --artifact-dir "$F" --iteration "$N" --input "$F/deltas/iter-$NNN.jsonl" --known-texts "$F/frontier-known-texts.json"; echo " admit exit $?"
node .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs "$SPEC_FOLDER" --artifact-dir "$F" | grep -E "iterationsCompleted|corruption"; echo "reduce exit ${PIPESTATUS[0]}"
export DEEP_LOOP_COVERAGE_DB_DIR="$F/graph-db"
node $R/iteration-graph-upsert.cjs --delta-dir "$F/deltas" --state-log "$F/deep-research-state.jsonl" --iteration "$N" --spec-folder "$SPEC_FOLDER" --session-id "$SID" 2>&1 | cut -c1-300; echo "graph exit ${PIPESTATUS[0]}"
node $R/frontier-admit.cjs graph --artifact-dir "$F" --output "$F/frontier-graph-events.json" 2>&1 | cut -c1-200
node $R/upsert.cjs --spec-folder "$SPEC_FOLDER" --loop-type research --session-id "$SID" --events "$F/frontier-graph-events.json" 2>&1 | cut -c1-200; echo "frontier graph exit ${PIPESTATUS[0]}"
node $R/loop-lock.cjs refresh --lock-path "$F/.deep-research.lock" --owner-pid "$(cat "$F/prompts/lock-pid.txt")" --nonce "$(cat "$F/prompts/lock-nonce.txt")" | cut -c1-80
echo "--- iteration rows in projection: $(grep -c '"type":"iteration"' "$F/deep-research-state.jsonl")"
sed -n '/ANCHOR:next-focus/,/\/ANCHOR:next-focus/p' "$F/deep-research-strategy.md"
git status --short | grep -v "016-improvement-research/001-app-and-logic-improvements/research/\|002-workflow-triggers-and-authoring/research/" || echo "no out-of-scope changes"
