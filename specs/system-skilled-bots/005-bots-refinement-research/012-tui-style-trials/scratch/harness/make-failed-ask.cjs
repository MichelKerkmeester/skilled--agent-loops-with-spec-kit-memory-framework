// Builds the refresh document and the status payload the failed-run ask shots read: the fixture
// CLI's own refresh with hello's last run failed, so the Chat tab on hello offers the ask key and
// the key writes a line naming the run, its reason and its class.
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const [fixture, out] = process.argv.slice(2);
const doc = JSON.parse(execFileSync('bash', [fixture, 'inbox', '--json', '--with', 'status,activity,routines']));
const status = JSON.parse(doc.parts.status.stdout);
for (const row of status.rows) {
  if (row.kind === 'bot' && row.botId === 'hello') {
    row.state = 'ok';
    row.flags = ['ok'];
    row.heldBy = null;
    row.lastRun = {
      runId: '20261125T211304Z-e7d1c0a5',
      dispatchedAt: '2026-11-25T21:13:04.000Z',
      exitReason: 'crash',
      exitClass: 'environment',
      needsYouItemId: null,
      delivery: [],
      branch: null,
      worktreePath: null,
    };
  }
}
doc.parts.status.stdout = JSON.stringify(status);
fs.writeFileSync(out, JSON.stringify(doc, null, 1) + '\n');
// The screen's first status read is its own call, so the status part is written alone as well.
fs.writeFileSync(path.join(path.dirname(out), 'status-failed-ask.json'), JSON.stringify(status, null, 1) + '\n');
