'use strict';
// Runs the self-check adjudication block of deep-review.yaml, as written, in a
// scratch folder whose stub gateway reads its stdin the way the real one does,
// and prints how many of the fed rows reached the gateway.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const yamlPath = path.resolve(process.argv[2] || '.skilled/commands/deep/assets/deep-review.yaml');
const lines = fs.readFileSync(yamlPath, 'utf8').split('\n');
const loop = lines.findIndex((line) => line.trim().startsWith('while read -r FINDING_ID'));
let start = loop;
while (start > 0 && !lines[start].trim().startsWith('GATEWAY=')) start -= 1;
const end = lines.findIndex((line, index) => index > start && line.trim() === 'DEEP_LOOP_SELFCHECK_ADJUDICATIONS');
if (start < 0 || end < 0) throw new Error('self-check block not found in ' + yamlPath);
const indent = lines[start].match(/^ */)[0].length;
const rows = ['F-001 P1', 'F-002 P2'];
const block = lines.slice(start, end + 1).map((line) => line.slice(indent)).join('\n')
  .replace('{selfcheck_adjudications}', rows.join('\n'))
  .replace(/\{[a-z0-9_.]+\}/g, (token) => (token === '{state_paths.state_log}' ? 'run/state.jsonl' : '0'));

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'selfcheck-loop-'));
fs.mkdirSync(path.join(work, 'run'));
fs.mkdirSync(path.join(work, 'scripts'));
fs.writeFileSync(path.join(work, 'scripts', 'append-mode-event.cjs'), [
  "const fs = require('node:fs');",
  "fs.readFileSync(0);",
  "const event = JSON.parse(fs.readFileSync(process.argv[process.argv.indexOf('--event-json') + 1], 'utf8'));",
  "fs.appendFileSync('run/gateway-calls.txt', event.data.findingId + '\\n');",
].join('\n'));
fs.writeFileSync(path.join(work, 'block.sh'), block + '\n');
const result = spawnSync('bash', ['block.sh'], { cwd: work, encoding: 'utf8' });
const calls = fs.existsSync(path.join(work, 'run', 'gateway-calls.txt'))
  ? fs.readFileSync(path.join(work, 'run', 'gateway-calls.txt'), 'utf8').trim().split('\n').filter(Boolean)
  : [];
if (process.env.PROBE_DEBUG) console.log(result.stderr, block);
console.log(`fed=${rows.length} reached=${calls.length} ids=${calls.join(',')} exit=${result.status}`);
fs.rmSync(work, { recursive: true, force: true });
process.exit(calls.length === rows.length ? 0 : 1);
