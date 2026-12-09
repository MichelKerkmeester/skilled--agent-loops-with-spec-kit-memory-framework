'use strict';
const test = require('node:test');
const fs = require('node:fs');
const path = require('node:path');
const F = require('/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs');

test('token ancestor capture', (t) => {
  const fx = F.createSyncFixture(t);
  fx.run(['apply']);
  F.writeFile(fx.tree, 'directory-live/readme.md', 'hand edit\n');
  const rel = fx.run(['apply', '--capture', 'directory-live/readme.md'], fx.tree);
  console.log('tree=' + fx.tree + '\nCAPTURE relative code=' + rel.code + ' ' + rel.output.split('\n').slice(0, 2).join(' | '));
});

test('case-mismatched destination below the root', (t) => {
  const fx = F.createSyncFixture(t);
  fx.manifest.overlays.find((e) => e.id === 'directory-files').destination = 'Directory-Live';
  F.writeManifest(fx);
  const s = fx.run(['status']);
  console.log('BELOW STATUS code=' + s.code + ' escapes=' + /escapes/.test(s.output) + '\n' + s.output.split('\n').filter((l) => /irectory|escape|RESULT|error/.test(l)).join('\n'));
});

test('root spelled in another case', (t) => {
  const fx = F.createSyncFixture(t);
  const upper = fx.tree.replace(/\/tree$/, '/TREE');
  const s = F.runEngine(['status', '--root', upper], fx.workspace);
  console.log('ROOT-CASE STATUS code=' + s.code + ' escapes=' + /escapes/.test(s.output) + '\n' + s.output.split('\n').filter((l) => /escape|RESULT|error/.test(l)).join('\n'));
  fx.run(['apply']);
  F.writeFile(fx.tree, 'directory-live/readme.md', 'hand edit\n');
  const c = F.runEngine(['apply', '--capture', path.join(fx.tree, 'directory-live/readme.md'), '--root', upper], fx.workspace);
  console.log('ROOT-CASE CAPTURE code=' + c.code + ' ' + c.output.split('\n').slice(0, 2).join(' | '));
});
