// Emits one iteration's delta file and its one-record gateway event file.
// Usage: node tools/emit-iteration.cjs <iteration-spec.json>
// The spec file holds: iteration, focus, status, newInfoRatio, noveltyJustification,
// findings [{id,label,sources}], ruledOut [], toolsUsed [], sourcesQueried [],
// keyQuestions [], answeredQuestions [], edgeCase, focusTrack, graphEvents [],
// frontierProposals [{parentId,question,scope,evidence,budget}]
const fs = require('fs');
const path = require('path');

const SESSION = 'fanout-vibe-1796166678565-33euwm';
const ROOT = path.resolve(__dirname, '..');

function pad(n) {
  return String(n).padStart(3, '0');
}

function main() {
  const specPath = process.argv[2];
  if (!specPath) {
    console.error('usage: node tools/emit-iteration.cjs <iteration-spec.json>');
    process.exit(2);
  }
  const spec = JSON.parse(fs.readFileSync(specPath, 'utf8'));
  const n = spec.iteration;
  const findings = spec.findings || [];

  const record = {
    type: 'iteration',
    iteration: n,
    runId: SESSION,
    sessionId: SESSION,
    lineageId: SESSION,
    mode: 'research',
    target_agent: 'deep-research',
    agent_definition_loaded: true,
    resolved_route: 'Resolved route: mode=research target_agent=deep-research',
    run: n,
    status: spec.status,
    focus: spec.focus,
    findingsCount: findings.length,
    newInfoRatio: spec.newInfoRatio,
    noveltyJustification: spec.noveltyJustification,
    keyQuestions: spec.keyQuestions || [],
    answeredQuestions: spec.answeredQuestions || [],
    ruledOut: spec.ruledOut || [],
    focusTrack: spec.focusTrack || 'terminal-ux',
    edgeCase: spec.edgeCase || 'none',
    toolsUsed: spec.toolsUsed || [],
    sourcesQueried: spec.sourcesQueried || [],
    graphEvents: spec.graphEvents || [],
  };

  const lines = [JSON.stringify(record)];
  for (const f of findings) {
    lines.push(JSON.stringify({
      type: 'finding',
      id: f.id,
      label: f.label,
      iteration: n,
      sources: f.sources || [],
    }));
  }
  for (const r of spec.ruledOut || []) {
    lines.push(JSON.stringify({ type: 'ruled_out', direction: r, reason: 'Tried this iteration without a usable result.', iteration: n }));
  }
  for (const p of spec.frontierProposals || []) {
    const row = { type: 'frontier_proposal', parentId: p.parentId, question: p.question, scope: p.scope, evidence: p.evidence };
    if (p.budget) row.budget = p.budget;
    lines.push(JSON.stringify(row));
  }

  const deltaPath = path.join(ROOT, 'deltas', 'iter-' + pad(n) + '.jsonl');
  if (fs.existsSync(deltaPath)) {
    console.error('refusing to overwrite existing delta ' + deltaPath);
    process.exit(2);
  }
  fs.writeFileSync(deltaPath, lines.join('\n') + '\n');

  const eventPath = path.join(ROOT, '.event-iter-' + pad(n) + '.json');
  fs.writeFileSync(eventPath, JSON.stringify(record) + '\n');

  console.log(JSON.stringify({ delta: deltaPath, event: eventPath, findingsCount: findings.length, rows: lines.length }));
}

main();
