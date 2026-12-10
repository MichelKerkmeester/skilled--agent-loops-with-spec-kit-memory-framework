// Writes one iteration's canonical record (single object) and its multi-line delta.
// Input: a JSON file path holding {iteration,status,findingsCount,newInfoRatio,noveltyJustification,
// keyQuestions,answeredQuestions,ruledOut,focusTrack,edgeCase,toolsUsed,sourcesQueried,findings,proposals}
const fs = require('node:fs');
const path = require('node:path');
const dir = path.resolve(__dirname, '..');
const input = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const cfg = JSON.parse(fs.readFileSync(path.join(dir, 'deep-research-config.json'), 'utf8'));
const sid = cfg.lineage.sessionId;
const n = input.iteration;
const pad = String(n).padStart(3, '0');
const focus = fs.readFileSync(path.join(dir, 'frontier-focus.txt'), 'utf8').trim();
const record = {
  type: 'iteration', iteration: n, runId: sid, sessionId: sid, lineageId: sid,
  mode: 'research', target_agent: 'deep-research', agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=research target_agent=deep-research',
  run: n, status: input.status, focus,
  findingsCount: input.findingsCount, newInfoRatio: input.newInfoRatio,
  noveltyJustification: input.noveltyJustification,
  keyQuestions: input.keyQuestions, answeredQuestions: input.answeredQuestions,
  ruledOut: input.ruledOut, focusTrack: input.focusTrack, edgeCase: input.edgeCase,
  toolsUsed: input.toolsUsed, sourcesQueried: input.sourcesQueried,
  graphEvents: input.graphEvents || [],
};
fs.writeFileSync(path.join(dir, 'prompts', `iter-${pad}-record.json`), JSON.stringify(record));
const rows = [record, ...(input.findings || []), ...(input.proposals || [])];
fs.writeFileSync(path.join(dir, 'deltas', `iter-${pad}.jsonl`), rows.map((r) => JSON.stringify(r)).join('\n') + '\n');
console.log(`iter ${n}: record + ${rows.length - 1} delta rows written (findings ${input.findingsCount})`);
