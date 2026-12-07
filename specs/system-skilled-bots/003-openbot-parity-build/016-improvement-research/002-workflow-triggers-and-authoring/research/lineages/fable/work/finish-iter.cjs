// Builds the gateway record and the delta file of one iteration from work/iter-N.json.
const fs = require('fs'); const path = require('path');
const dir = process.argv[2]; const n = Number(process.argv[3]);
const pad = String(n).padStart(3, '0');
const input = JSON.parse(fs.readFileSync(path.join(dir, 'work', `iter-${n}.json`), 'utf8'));
const config = JSON.parse(fs.readFileSync(path.join(dir, 'deep-research-config.json'), 'utf8'));
const sid = config.lineage.sessionId;
const findings = input.findings.map((f, i) => ({ type: 'finding', id: `f-iter${pad}-${String(i + 1).padStart(3, '0')}`, label: f.label, iteration: n, sources: f.sources }));
const graphEvents = [];
const q = input.questionNode;
if (q) graphEvents.push({ type: 'node', id: q.id, kind: 'QUESTION', label: q.label });
findings.forEach((f) => {
  graphEvents.push({ type: 'node', id: f.id, kind: 'FINDING', label: f.label.slice(0, 110) });
  if (q) graphEvents.push({ type: 'edge', id: `e-${f.id}-ans`, source: f.id, target: q.id, relation: 'ANSWERS' });
});
const record = {
  type: 'iteration', iteration: n, runId: sid, sessionId: sid, lineageId: sid, mode: 'research',
  target_agent: 'deep-research', agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=research target_agent=deep-research',
  run: n, status: input.status, focus: input.focus, findingsCount: findings.length,
  newInfoRatio: input.newInfoRatio, noveltyJustification: input.noveltyJustification,
  keyQuestions: input.keyQuestions, answeredQuestions: input.answeredQuestions,
  ruledOut: input.ruledOut.map((r) => r.direction), focusTrack: input.focusTrack, edgeCase: input.edgeCase,
  toolsUsed: input.toolsUsed, sourcesQueried: input.sourcesQueried, graphEvents,
};
fs.writeFileSync(path.join(dir, 'work', `record-${n}.json`), JSON.stringify(record));
const rows = [record, ...findings,
  ...input.ruledOut.map((r) => ({ type: 'ruled_out', direction: r.direction, reason: r.reason, iteration: n })),
  ...(input.proposals || []).map((p) => ({ type: 'frontier_proposal', ...p }))];
fs.writeFileSync(path.join(dir, 'deltas', `iter-${pad}.jsonl`), rows.map((r) => JSON.stringify(r)).join('\n') + '\n', { flag: 'wx' });
console.log(`record + delta written: findings=${findings.length}`);
