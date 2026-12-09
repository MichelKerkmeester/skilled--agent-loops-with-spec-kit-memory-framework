'use strict';
const test = require('node:test');
const fs = require('node:fs');
const F = require('/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs');

test('capture drops keys and regeneratePending', (t) => {
  const fx = F.createSyncFixture(t);
  fx.manifest.regenerate = [{ id: 'rebuild', argv: ['node', '-e', 'process.exit(0)'] }];
  F.writeManifest(fx);
  fx.run(['apply']);
  const state = F.readJson(fx.statePath);
  state.keys = { 'settings.json': [{ path: [], identityKey: 'id', key: 'k' }] };
  state.regeneratePending = true;
  fs.writeFileSync(fx.statePath, JSON.stringify(state, null, 2) + '\n');
  console.log('BEFORE fields=' + Object.keys(F.readJson(fx.statePath)).join(','));
  const before = fx.run(['status']);
  console.log('STATUS BEFORE code=' + before.code + ' ' + before.output.split('\n').filter((l) => /REGEN|RESULT/.test(l)).join(' | '));
  F.writeFile(fx.tree, 'guarded.txt', 'hand edit\n');
  const c = fx.run(['apply', '--capture', 'guarded.txt']);
  console.log('CAPTURE code=' + c.code + ' ' + c.output.trim());
  console.log('AFTER fields=' + Object.keys(F.readJson(fx.statePath)).join(','));
  const after = fx.run(['status']);
  console.log('STATUS AFTER code=' + after.code + ' ' + after.output.split('\n').filter((l) => /REGEN|RESULT/.test(l)).join(' | '));
});
