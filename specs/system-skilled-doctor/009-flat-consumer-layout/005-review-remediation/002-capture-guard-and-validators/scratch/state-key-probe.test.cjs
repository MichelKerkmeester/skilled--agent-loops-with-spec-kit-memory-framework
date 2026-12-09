'use strict';
const test = require('node:test');
const fs = require('node:fs');
const F = require('/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs');

test('state map keys outside the files map are not validated', (t) => {
  const fx = F.createSyncFixture(t);
  fx.run(['apply']);
  for (const [field, value] of [['files', 'x'.repeat(64)], ['links', 'target']]) {
    const state = F.readJson(fx.statePath);
    const saved = JSON.stringify(state);
    state[field] = { ...(state[field] || {}), '../escape': value };
    fs.writeFileSync(fx.statePath, JSON.stringify(state, null, 2) + '\n');
    const s = fx.run(['status']);
    console.log(field.toUpperCase() + ' code=' + s.code + ' ' + (s.output.split('\n').find((l) => /invalid|unsupported/.test(l)) || 'no state refusal'));
    fs.writeFileSync(fx.statePath, saved);
  }
});
