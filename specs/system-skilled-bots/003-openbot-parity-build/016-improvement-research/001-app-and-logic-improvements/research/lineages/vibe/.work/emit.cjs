// Builds one iteration's canonical record file and its multi-line delta from a payload.
const fs = require('fs');
const path = require('path');
const [payloadPath] = process.argv.slice(2);
const p = JSON.parse(fs.readFileSync(payloadPath, 'utf8'));
if (!p.focus) p.focus = fs.readFileSync(path.join(__dirname, '..', 'frontier-focus.txt'), 'utf8').trim();
const L = path.resolve(__dirname, '..');
const SESSION = 'fanout-vibe-1795969351716-hwidy5';
const nnn = String(p.iteration).padStart(3, '0');
const record = {
  type: 'iteration',
  iteration: p.iteration,
  runId: SESSION,
  sessionId: SESSION,
  lineageId: SESSION,
  mode: 'research',
  target_agent: 'deep-research',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=research target_agent=deep-research',
  run: p.iteration,
  status: p.status,
  focus: p.focus,
  findingsCount: p.findings.length,
  newInfoRatio: p.newInfoRatio,
  noveltyJustification: p.noveltyJustification,
  keyQuestions: p.keyQuestions,
  answeredQuestions: p.answeredQuestions,
  ruledOut: p.ruledOut,
  focusTrack: p.focusTrack,
  edgeCase: p.edgeCase,
  toolsUsed: p.toolsUsed,
  sourcesQueried: p.sourcesQueried,
  graphEvents: p.graphEvents || [],
};
const recordPath = path.join(L, '.work', `iter-${nnn}-record.json`);
fs.writeFileSync(recordPath, JSON.stringify(record));
const lines = [JSON.stringify(record)];
for (const f of p.findings) {
  lines.push(JSON.stringify({ type: 'finding', id: f.id, label: f.label, iteration: p.iteration, sources: f.sources }));
}
for (const pr of (p.proposals || [])) {
  lines.push(JSON.stringify({ type: 'frontier_proposal', parentId: pr.parentId, question: pr.question, scope: pr.scope, evidence: pr.evidence, iteration: p.iteration }));
}
const deltaPath = path.join(L, 'deltas', `iter-${nnn}.jsonl`);
if (fs.existsSync(deltaPath)) { console.error('delta exists, refusing to overwrite: ' + deltaPath); process.exit(2); }
fs.writeFileSync(deltaPath, lines.join('\n') + '\n');
console.log(JSON.stringify({ recordPath, deltaPath, findings: p.findings.length, proposals: (p.proposals || []).length }));
