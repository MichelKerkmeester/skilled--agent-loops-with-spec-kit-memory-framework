// ───────────────────────────────────────────────────────────────────
// MODULE: Loop pattern grammar tests
// ───────────────────────────────────────────────────────────────────
'use strict';

const assert = require('node:assert/strict');
const test = require('node:test');

const { findLoopCap } = require('../loop-patterns.cjs');

const UNITS = ['rounds', 'rotations', 'cycles', 'passes', 'generations', 're-runs', 'review rounds'];
const NUMBERS = [
  ['3', 3],
  ['three', 3],
  ['twenty-one', 21],
];
const BOUNDS = ['', 'at most ', 'up to ', 'cap at ', 'round cap: '];

test('findLoopCap reads every unit, number form and bound phrase', () => {
  for (const unit of UNITS) {
    for (const [number, cap] of NUMBERS) {
      for (const bound of BOUNDS) {
        const text = 'Loop: rotation. ' + bound + number + ' ' + unit + '.';
        assert.equal(findLoopCap(text), cap, text);
      }
    }
  }
});

test('findLoopCap returns null when the text names no cap', () => {
  assert.equal(findLoopCap('no cap here'), null);
  assert.equal(findLoopCap('50 iterations'), null);
});

test('findLoopCap accepts a zero cap and the last-round form', () => {
  assert.equal(findLoopCap('Cap: 0 rotations'), 0);
  assert.equal(findLoopCap('Round twenty-eight is the last'), 28);
});

test('findLoopCap ignores a number word past the supported range', () => {
  assert.equal(findLoopCap('Cap: sixty-one rounds'), null);
  assert.equal(findLoopCap('seventy-five rounds'), null);
  assert.equal(findLoopCap('Cap: sixty one rounds'), null);
  assert.equal(findLoopCap('seventy five rounds'), null);
  assert.equal(findLoopCap('ninety–nine rounds'), null);
  assert.equal(findLoopCap('Cap: fifty-nine rounds'), 59);
  assert.equal(findLoopCap('Cap: twenty one rounds'), 21);
  assert.equal(findLoopCap('Cap: 3 rounds'), 3);
});

test('findLoopCap reads only whole supported numbers across separators', () => {
  const unsupported = [
    'Cap: sixty-one rounds',
    'Cap: sixty one rounds',
    'sixty  one rounds',
    'sixty - one rounds',
    'sixty\u2013one rounds',
    'sixty\u2014one rounds',
    'sixty\u2010one rounds',
    'seventy five rounds',
    'no more than eighty one rounds',
    'NINETY-NINE ROUNDS',
    'a hundred and one rounds',
    'one hundred one rounds',
    'a thousand and one rounds',
    'Round sixty one is the last',
  ];
  for (const text of unsupported) {
    assert.equal(findLoopCap(text), null, text);
  }
  const supported = [
    ['Cap: twenty one rounds', 21],
    ['twenty\u2013one rounds', 21],
    ['twenty  one rounds', 21],
    ['twenty\u2014one rounds', 21],
    ['fifty nine cycles', 59],
    ['Cap: thirty-nine rounds', 39],
    ['Cap: 100 rounds', 100],
    ['Round twenty-eight is the last', 28],
    ['capped at seven review rounds', 7],
    ['Cap: one round', 1],
  ];
  for (const [text, cap] of supported) {
    assert.equal(findLoopCap(text), cap, text);
  }
});

test('findLoopCap reads the first count phrase and refuses one it cannot read', () => {
  const refused = [
    'Cap: 1.000 rounds',
    'Cap: 2.5 rounds',
    'Loop: rotation, at most seventy rounds, two review passes per round, a no-progress round stops and reports',
    'Cap: sixty-one rounds; each round runs three review passes',
    'Cap: sixty-one rounds. Round three is the last',
    'sixty−one rounds',
    'sixty/one rounds',
    'sixty, one rounds',
    'a million and one rounds',
    'four score and seven rounds',
  ];
  for (const text of refused) {
    assert.equal(findLoopCap(text), null, text);
  }
  const read = [
    ['Cap: 1,000 rounds', 1000],
    ['Cap: 10,000 cycles', 10000],
    ['Cap: 1 000 rounds', 1000],
    ['Round 61 is the last', 61],
    ['Phase one: three rounds', 3],
    ['Loop: rotation, at most 3 rounds, two review passes per round', 3],
  ];
  for (const [text, cap] of read) {
    assert.equal(findLoopCap(text), cap, text);
  }
});

test('findLoopCap skips a per-round count and reads the cap', () => {
  assert.equal(findLoopCap('four review passes per round, at most 2 rounds'), 2);
  assert.equal(findLoopCap('two review passes per round, at most seventy rounds'), null);
  assert.equal(findLoopCap('at most 3 full rounds, two review passes per round'), null);
  assert.equal(findLoopCap('at most 4 rounds, two passes each.'), 4);
  assert.equal(findLoopCap('3 rounds each of 2 passes'), 3);
  assert.equal(findLoopCap("Cap: 1'000 rounds"), null);
});

test('findLoopCap returns fast on a long run of digits and spaces', () => {
  const started = Date.now();
  assert.equal(findLoopCap('1 '.repeat(2500)), null);
  assert.equal(findLoopCap('1,'.repeat(2500)), null);
  assert.ok(Date.now() - started < 1000, 'took ' + (Date.now() - started) + 'ms');
});

test('findLoopCap prefers a round-type count over a per-round pass count', () => {
  const read = [
    ['Four review passes every round, at most 2 rounds', 2],
    ['each round runs 3 passes, cap 2 rounds', 2],
    ['two review passes in each round, at most 3 rounds', 3],
    ['two passes a round, at most 3 rounds', 3],
    ['two per-round passes, at most 3 rounds', 3],
    ['two passes per-round, at most 3 rounds', 3],
    ['two passes/round, at most 3 rounds', 3],
    ['two passes for each round, at most 3 rounds', 3],
    ['Cap: 5 passes', 5],
    ['at most 3 re-runs', 3],
  ];
  for (const [text, cap] of read) {
    assert.equal(findLoopCap(text), cap, text);
  }
  for (const text of ['Cap: 1’000 rounds', 'Cap: 1‘000 rounds', 'Cap: 1`000 rounds', 'Cap: 1·000 rounds']) {
    assert.equal(findLoopCap(text), null, text);
  }
});

test('findLoopCap reads a Cap: key first and refuses an unread round count', () => {
  const read = [
    ['Loop: rotation, Cap: 3 passes, stop after one rotation with no fix', 3],
    ['Loop: rotation. Round cap: at most 2 rotations. No-progress exit: a full rotation that fixes nothing stops and reports', 2],
    ['Cap: maximum of 4 cycles', 4],
    ['at most 3 rounds, stop after one rotation with no fix', 3],
    ['3 passes (Q12). Round 4 is the last', 4],
    ['Phase one: three rounds', 3],
  ];
  for (const [text, cap] of read) {
    assert.equal(findLoopCap(text), cap, text);
  }
  const refused = [
    'Loop: rotation, at most 2 full rounds; each round runs 4 review passes; a no-progress round stops and reports',
    'Loop: rotation, 2 review passes, at most 1’000 rounds, stall stops',
    '2 review passes, 1_000 rounds',
    '2 review passes, 3 more rounds',
    'Round cap: 3',
  ];
  for (const text of refused) {
    assert.equal(findLoopCap(text), null, text);
  }
});

test('findLoopCap reads only the first key and refuses an unread round count of any shape', () => {
  const refused = [
    'Loop: rotation. Round cap: 1’000 rounds. Pass cap: 3 passes. No-progress exit: a rotation with no fix stops and reports',
    'Round cap: at most 2 full rounds. Pass cap: 4 passes',
    'Loop: rotation, at most two (2) rounds; each round runs 4 review passes; a no-progress round stops and reports',
    'at most 2 very full rounds, 4 review passes',
    '4 review passes, at most 2 (two) rounds',
    '4 review passes, II rounds',
  ];
  for (const text of refused) {
    assert.equal(findLoopCap(text), null, text);
  }
  assert.equal(findLoopCap('Loop: rotation. at most 3 passes. No-progress exit: stall stops'), 3);
});

test('findLoopCap refuses an unread round count before a readable one', () => {
  const refused = [
    'Loop: rotation. At most two (2) rotations; each rotation runs 4 cycles of fix and verify. No-progress exit: stall stops',
    'II rounds; stop at 9 rounds',
    '2 very full rounds, then 9 rounds of polish',
    '1’000 rounds, at most 3 rounds',
  ];
  for (const text of refused) {
    assert.equal(findLoopCap(text), null, text);
  }
  const read = [
    ['after the first round, at most 4 rounds', 4],
    ['Loop: graph. at most 3 rounds. No-progress exit: a full graph pass with no verified node stops; the last round reports', 3],
    ['two passes per-round, at most 3 rounds', 3],
  ];
  for (const [text, cap] of read) {
    assert.equal(findLoopCap(text), cap, text);
  }
});
