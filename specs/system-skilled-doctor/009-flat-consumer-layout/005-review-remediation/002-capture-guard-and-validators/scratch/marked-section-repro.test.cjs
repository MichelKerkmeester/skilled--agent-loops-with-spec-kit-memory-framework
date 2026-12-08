'use strict';
const test = require('node:test');
const fs = require('node:fs');
const path = require('node:path');
const F = require('/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs');

test('marked-section base copy without pinnedSha256', (t) => {
  const fx = F.createSyncFixture(t);
  const marked = fx.manifest.overlays.find((e) => e.id === 'marked-block');
  delete marked.pinnedSha256;
  F.writeManifest(fx);
  const a = fx.run(['apply']);
  console.log('APPLY code=' + a.code);
  F.writeFile(fx.tree, 'marked.md', '# Header\n');
  const s = fx.run(['status']);
  console.log('STATUS code=' + s.code + '\n' + s.output.split('\n').filter((l) => /marked|Next|RESULT/.test(l)).join('\n'));
  const c = fx.run(['apply', '--capture', 'marked.md']);
  console.log('CAPTURE code=' + c.code + '\n' + c.output);
});

test('capture with an absolute path', (t) => {
  const fx = F.createSyncFixture(t, { });
  const a = fx.run(['apply']);
  console.log('tree=' + fx.tree + ' APPLY code=' + a.code);
  F.writeFile(fx.tree, 'directory-live/readme.md', 'hand edit\n');
  const c = fx.run(['apply', '--capture', path.join(fx.tree, 'directory-live/readme.md')]);
  console.log('CAPTURE plain code=' + c.code + ' ' + c.output.split('\n')[0]);
});
