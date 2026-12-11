// Builds the refresh document and the status payload the alias shots read: the fixture CLI's own
// refresh with an alias on two bots, so the bots column and the Activity rows draw the aliases.
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const [fixture, out] = process.argv.slice(2);
const ALIASES = { digest: 'daily', 'nightly-report': 'night-owl' };
const doc = JSON.parse(execFileSync('bash', [fixture, 'inbox', '--json', '--with', 'status,activity,routines']));
const status = JSON.parse(doc.parts.status.stdout);
for (const row of status.rows) {
  if (row.kind === 'bot' && ALIASES[row.botId] !== undefined) row.alias = ALIASES[row.botId];
}
doc.parts.status.stdout = JSON.stringify(status);
fs.writeFileSync(out, JSON.stringify(doc, null, 1) + '\n');
// The screen's first status read is its own call, so the status part is written alone as well.
fs.writeFileSync(path.join(path.dirname(out), 'status-aliases.json'), JSON.stringify(status, null, 1) + '\n');
