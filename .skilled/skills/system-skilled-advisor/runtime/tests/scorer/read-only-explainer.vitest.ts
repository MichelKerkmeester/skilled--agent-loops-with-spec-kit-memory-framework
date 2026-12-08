// ───────────────────────────────────────────────────────────────
// MODULE: Read-Only Explainer Classification Tests
// ───────────────────────────────────────────────────────────────

import { describe, expect, it } from 'vitest';
import { isReadOnlyExplainer } from '../../lib/scorer/text.js';

// A prompt classified as a read-only explainer is held at the explainer floor and
// abstains. A request that also runs or switches something off is write work, even
// when it ends by asking to be shown or told the result.
describe('isReadOnlyExplainer', () => {
  it.each([
    'run the quality gate on this repository and tell me which checks fail',
    'turn off the nightly ci workflow and then show me what still runs',
    'disable the release workflow switch and tell me what changed',
    'turn on the nightly ci workflow again, then show me what i enabled',
    'enable the nightly ci switch and tell me what it starts',
    'execute the quality gate on my files and tell me which checks fail',
    'switch off the nightly ci workflow, then show me what stopped',
    'rerun the failing checks and tell me which still fail',
  ])('treats a run or switch-off request as write work: %s', (prompt) => {
    expect(isReadOnlyExplainer(prompt)).toBe(false);
  });

  it('still treats a plain explain request as read-only', () => {
    expect(isReadOnlyExplainer('explain how the quality gate picks its checks')).toBe(true);
  });

  it.each([
    "please show me the parser config, don't change anything yet",
    'please show me the parser config so i can update it later, no changes yet',
    'please show me what the fix would be, don\u2019t touch any files',
    'please show me the parser config and what to edit, make no changes',
  ])('treats a read-only request that rules out a change as read-only: %s', (prompt) => {
    expect(isReadOnlyExplainer(prompt.toLowerCase())).toBe(true);
  });

  // A re-pin moves a vendored tree to a new upstream commit, so asking to see its
  // staged plan along the way is still a request to re-pin.
  it.each([
    're-pin the vendored skilled tree that sits at my repository root to the new upstream commit, and show me the staged plan first',
    'move the vendored skilled at my repository root to a newer upstream commit and show the staged plan',
  ])('treats a re-pin or a move to a commit as write work: %s', (prompt) => {
    expect(isReadOnlyExplainer(prompt)).toBe(false);
  });

  it('still treats a request to show past re-pin runs as read-only', () => {
    expect(isReadOnlyExplainer('show me the repin runs')).toBe(true);
  });

  it('does not match a run verb inside another word', () => {
    expect(isReadOnlyExplainer('tell me about the runtime lanes')).toBe(true);
  });
});
