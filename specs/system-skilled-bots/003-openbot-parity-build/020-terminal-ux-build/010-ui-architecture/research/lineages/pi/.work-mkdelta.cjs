// Builds research/deltas/iter-NNN.jsonl: the canonical iteration record on line 1,
// then one finding row per finding and any ruled-out rows. Arguments: iteration number.
const fs = require('fs');
const path = require('path');

const here = __dirname;
const n = process.argv[2];
if (!n) {
  console.error('usage: .work-mkdelta.cjs <iteration>');
  process.exit(2);
}
const pad = String(n).padStart(3, '0');
const record = JSON.parse(fs.readFileSync(path.join(here, '.work', `iter-${pad}-record.json`), 'utf8'));
const findings = JSON.parse(fs.readFileSync(path.join(here, '.work', `iter-${pad}-findings.json`), 'utf8'));
const ruledFile = path.join(here, '.work', `iter-${pad}-ruled.json`);
const ruled = fs.existsSync(ruledFile) ? JSON.parse(fs.readFileSync(ruledFile, 'utf8')) : [];

const lines = [JSON.stringify(record)];
for (const f of findings) {
  lines.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity || 'P2',
      label: f.label,
      iteration: Number(n),
      sources: f.sources,
    })
  );
}
for (const r of ruled) {
  lines.push(JSON.stringify({ type: 'ruled_out', direction: r.direction, reason: r.reason, iteration: Number(n) }));
}

const out = path.join(here, 'deltas', `iter-${pad}.jsonl`);
if (fs.existsSync(out)) {
  console.error('refusing to overwrite ' + out);
  process.exit(2);
}
fs.writeFileSync(out, lines.join('\n') + '\n');
console.log(`wrote ${out}: ${lines.length} rows (${findings.length} findings)`);
