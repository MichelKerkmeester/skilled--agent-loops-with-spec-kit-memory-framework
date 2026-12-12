Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. Edit only the three files named below. One change: replace the five shape-agreement branches with one rule.

File 1: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs
In checkPacket (lines 370 to 388) there is an if / else-if chain on goal.shape ('list', 'rotation', 'graph'). Replace that whole chain with exactly:

  if (goal.shape === 'rotation' && !loop.hasRepeatLine) {
    addError(errors, 'rotation shape requires a repeat line');
  } else if (goal.shape !== null && goal.shape !== 'rotation' && loop.hasRepeatLine) {
    addError(errors, goal.shape + ' shape does not allow a repeat line. Declare Loop: rotation or remove the repeat line');
  }

File 2: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md
Line 34 starts "The table must agree with the Loop decision." Keep that first sentence and replace the rest of the line with:
A `rotation` shape requires a `repeat:` line, and a `list` or `graph` shape must not have one. Any shape may use `after` edges.

File 3: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs
(a) The test 'rejects after edges for list shape' (near line 275): rename it to 'accepts after edges for list shape', keep its packet setup, and replace its assertContractError line with: assert.equal(require('../loop.cjs').checkPacket(packetDir).ok, true);
(b) The test 'requires an after edge for graph shape' (near line 290): rename it to 'accepts a graph shape without after edges', keep its packet setup, and replace its assertContractError line with: assert.equal(require('../loop.cjs').checkPacket(packetDir).ok, true);
Keep every other test unchanged.

Then run: node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/
It must print fail 0. Print the final pass and fail counts.
