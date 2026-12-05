// Builds the refresh document and the status and activity payloads the step 4 shots read: the fixture CLI's own refresh with a working
// run's progress, a failed run's reason, two bots that share a first letter and open items in
// another identity. The progress is dated a few seconds before the build, so the age reads short.
const fs = require('fs');
const { execFileSync } = require('child_process');
const [fixture, out] = process.argv.slice(2);
const doc = JSON.parse(execFileSync('bash', [fixture, 'inbox', '--json', '--with', 'status,activity,routines']));
const status = JSON.parse(doc.parts.status.stdout);
const ids = [...new Set(status.rows.map((row) => row.botId).filter(Boolean))];
status.checkout = {
  identity: status.rows[0].identity,
  bots: ids.concat(['pb-alpha', 'pb-beta']).sort(),
  lastBot: null,
  waitingElsewhere: [{ identity: 'local/other-repo', waiting: 2 }],
};
doc.parts.status.stdout = JSON.stringify(status);
const activity = JSON.parse(doc.parts.activity.stdout);
for (const group of activity.groups) {
  for (const row of group.rows) {
    if (group.id === 'working') {
      row.progress = { outputBytes: 18432, lastOutputAt: new Date(Date.now() - 4000).toISOString(), lastEvent: 'assistant' };
    }
    if (group.id === 'failed') {
      row.reason = 'timeout';
      row.detail = 'class runtime';
    }
  }
}
doc.parts.activity.stdout = JSON.stringify(activity);
fs.writeFileSync(out, JSON.stringify(doc, null, 1) + '\n');
// The screen's first reads are separate status and activity calls, so each part is written alone
// beside the refresh document as well.
const dir = require('path').dirname(out);
fs.writeFileSync(require('path').join(dir, 'status-step4.json'), JSON.stringify(status, null, 1) + '\n');
fs.writeFileSync(require('path').join(dir, 'activity-step4.json'), JSON.stringify(activity, null, 1) + '\n');
