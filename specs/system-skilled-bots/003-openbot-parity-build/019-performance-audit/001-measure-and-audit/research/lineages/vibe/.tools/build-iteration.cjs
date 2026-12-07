'use strict';

// Builds one iteration's gateway record file and delta file from a JSON spec.
// Usage: node .tools/build-iteration.cjs <spec.json>
// The spec holds { record, findings: [[id,label,[sources]]], ruledOut: [[direction,reason]] }.

const fs = require('node:fs');
const path = require('node:path');

const specPath = process.argv[2];
if (!specPath) {
  process.stderr.write('usage: build-iteration.cjs <spec.json>\n');
  process.exit(2);
}
const spec = JSON.parse(fs.readFileSync(specPath, 'utf8'));
const root = path.resolve(__dirname, '..');
const n = spec.record.iteration;
const pad = String(n).padStart(3, '0');

const recordPath = path.join(root, `.iter-${pad}-record.json`);
fs.writeFileSync(recordPath, JSON.stringify(spec.record));

const lines = [JSON.stringify(spec.record)];
for (const [id, label, sources] of spec.findings) {
  lines.push(JSON.stringify({ type: 'finding', id, label, iteration: n, sources }));
}
for (const [direction, reason] of spec.ruledOut || []) {
  lines.push(JSON.stringify({ type: 'ruled_out', direction, reason, iteration: n }));
}
const deltaPath = path.join(root, 'deltas', `iter-${pad}.jsonl`);
if (fs.existsSync(deltaPath)) {
  process.stderr.write(`refusing to overwrite ${deltaPath}\n`);
  process.exit(2);
}
fs.writeFileSync(deltaPath, lines.join('\n') + '\n');
process.stdout.write(JSON.stringify({ recordPath, deltaPath, lines: lines.length, findings: spec.findings.length }) + '\n');
