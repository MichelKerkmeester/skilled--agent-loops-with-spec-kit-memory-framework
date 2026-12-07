// Builds the one-record gateway event and the delta file for an iteration from its narrative.
const fs = require('fs'); const path = require('path');
const L = process.argv[2]; const spec = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
const n = spec.iteration; const pad = String(n).padStart(3, '0');
const md = fs.readFileSync(path.join(L, 'iterations', `iteration-${pad}.md`), 'utf8');
const sec = md.split(/^## Findings\s*$/m)[1].split(/^## /m)[0];
const findings = sec.split('\n').filter(l => /^\d+\. /.test(l));
const sid = 'fanout-fable-1796017295392-2kfdg6';
const rec = { type: 'iteration', iteration: n, runId: sid, sessionId: sid, lineageId: sid, mode: 'research', target_agent: 'deep-research', agent_definition_loaded: true, resolved_route: 'Resolved route: mode=research target_agent=deep-research', run: n, status: spec.status, focus: spec.focus, findingsCount: findings.length, newInfoRatio: spec.newInfoRatio, noveltyJustification: spec.noveltyJustification, keyQuestions: spec.keyQuestions, answeredQuestions: spec.answeredQuestions, ruledOut: spec.ruledOut, focusTrack: spec.focusTrack, edgeCase: spec.edgeCase, toolsUsed: spec.toolsUsed, sourcesQueried: spec.sourcesQueried, graphEvents: spec.graphEvents || [] };
fs.writeFileSync(path.join(L, 'work', `record-${pad}.json`), JSON.stringify(rec));
const rows = [rec];
findings.forEach((l, i) => {
  const text = l.replace(/^\d+\. /, '');
  const sources = [...new Set([...text.matchAll(/\[SOURCE: ([^\]:]+):/g)].map(m => m[1]))];
  rows.push({ type: 'finding', id: `f-iter${pad}-${String(i + 1).padStart(3, '0')}`, label: text.replace(/\s*\[(SOURCE|INFERENCE):[^\]]*\]/g, '').trim(), iteration: n, sources });
});
for (const r of spec.ruledOutRows || []) rows.push({ type: 'ruled_out', direction: r.direction, reason: r.reason, iteration: n });
for (const p of spec.proposals || []) rows.push({ type: 'frontier_proposal', ...p });
const delta = path.join(L, 'deltas', `iter-${pad}.jsonl`);
if (fs.existsSync(delta)) throw new Error('delta exists');
fs.writeFileSync(delta, rows.map(r => JSON.stringify(r)).join('\n') + '\n');
console.log(JSON.stringify({ findings: findings.length, noSource: rows.filter(r => r.type === 'finding' && r.sources.length === 0).map(r => r.id) }));
