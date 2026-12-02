// Builds one iteration's gateway record and delta from a spec file, then runs the gateway and the reducer.
// Usage: node record.cjs <lineage dir> <spec json>
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

const [lineage, specPath] = process.argv.slice(2);
const spec = JSON.parse(fs.readFileSync(specPath, 'utf8'));
const cfg = JSON.parse(fs.readFileSync(path.join(lineage, 'deep-research-config.json'), 'utf8'));
const sid = cfg.lineage.sessionId;
const n = spec.iteration;
const nnn = String(n).padStart(3, '0');
const deltaPath = path.join(lineage, 'deltas', `iter-${nnn}.jsonl`);
if (fs.existsSync(deltaPath)) throw new Error('delta exists: ' + deltaPath);

const record = {
  type: 'iteration', iteration: n, runId: sid, sessionId: sid, lineageId: sid,
  mode: 'research', target_agent: 'deep-research', agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=research target_agent=deep-research',
  run: n, status: spec.status, focus: spec.focus, findingsCount: spec.findings.length,
  newInfoRatio: spec.newInfoRatio, noveltyJustification: spec.noveltyJustification,
  keyQuestions: spec.keyQuestions, answeredQuestions: spec.answeredQuestions,
  ruledOut: spec.ruledOut, focusTrack: spec.focusTrack, edgeCase: spec.edgeCase,
  toolsUsed: spec.toolsUsed, sourcesQueried: spec.sourcesQueried,
  graphEvents: spec.graphEvents || [],
};
const eventFile = path.join(lineage, 'scratch', `event-${nnn}.json`);
fs.writeFileSync(eventFile, JSON.stringify(record) + '\n');

const rows = [JSON.stringify(record)];
spec.findings.forEach((f, i) => {
  rows.push(JSON.stringify({ type: 'finding', id: `f-iter${nnn}-${String(i + 1).padStart(3, '0')}`, label: f.label, iteration: n, sources: f.sources }));
});
(spec.ruledOutRows || []).forEach((r) => rows.push(JSON.stringify({ type: 'ruled_out', direction: r.direction, reason: r.reason, iteration: n })));
(spec.frontierProposals || []).forEach((p) => rows.push(JSON.stringify(Object.assign({ type: 'frontier_proposal' }, p))));
fs.writeFileSync(deltaPath, rows.join('\n') + '\n', { flag: 'wx' });

const out = execFileSync('node', ['.skilled/skills/system-deep-loop/runtime/scripts/append-mode-event.cjs', '--mode', 'research', '--run-directory', lineage, '--event-json', eventFile], { encoding: 'utf8' });
console.log('GATEWAY', out.slice(0, 300));
const reg = JSON.parse(fs.readFileSync(path.join(lineage, "findings-registry.json"), "utf8"));
const known = [...(reg.openQuestions || []), ...(reg.resolvedQuestions || [])].map((q) => q.text || q.question).filter(Boolean).concat((reg.rejectedPatterns || []).map((p) => p.pattern));
fs.writeFileSync(path.join(lineage, "frontier-known-texts.json"), JSON.stringify(known));
console.log("ADMIT", execFileSync("node", [".skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs", "admit", "--artifact-dir", lineage, "--iteration", String(n), "--input", deltaPath, "--known-texts", path.join(lineage, "frontier-known-texts.json")], { encoding: "utf8" }).trim());
const red = execFileSync('node', ['.skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs', cfg.specFolder, '--artifact-dir', lineage], { encoding: 'utf8' });
console.log('REDUCER', red.replace(/\s+/g, ' ').slice(0, 400));
const state = fs.readFileSync(path.join(lineage, 'deep-research-state.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
console.log('ITERATION RECORDS', state.filter((r) => r.type === 'iteration').length);
