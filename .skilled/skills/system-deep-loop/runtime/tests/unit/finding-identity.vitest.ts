// ───────────────────────────────────────────────────────────────────
// MODULE: Finding Identity
// ───────────────────────────────────────────────────────────────────

import { createRequire } from 'node:module';

import { describe, expect, it } from 'vitest';

const require = createRequire(import.meta.url);

type Finding = { findingId?: string; title?: string; file?: string; severity?: string };
type Identity = { identityKey: string; file: string; severity: string; findingIds: string[]; members: number[] };

const { groupFindingIdentities, countDistinctFindings, normalizeFindingPath } = require('../../lib/deep-loop/finding-identity.cjs') as {
  groupFindingIdentities: (findings: Finding[], options?: { threshold?: number }) => Identity[];
  countDistinctFindings: (findings: Finding[]) => { P0: number; P1: number; P2: number; identities: Identity[] };
  normalizeFindingPath: (value: unknown) => string;
};

const AC = 'specs/demo/acceptance-criteria.md';

// The four rows four lineages filed for one defect in the audited round 14.
const REPEATED_AC_003: Finding[] = [
  { findingId: 'R3-P1-001', severity: 'P1', file: AC, title: 'AC-003 certifies a 167-scenario validator run where the package holds 170' },
  { findingId: 'R14-P1-002', severity: 'P1', file: AC, title: 'AC-003 certifies a 167-scenario validator run while the package holds 170' },
  { findingId: 'V2-P1-002', severity: 'P1', file: AC, title: 'AC-003 certifies a 167-scenario validator run while the package holds 170 leaves' },
  { findingId: 'R14-P1-001', severity: 'P1', file: AC, title: 'AC-003 certifies a 167-scenario validator run while the package holds 170 scenarios' },
];

describe('finding identity', () => {
  it('counts four rewordings of one finding on one file once', () => {
    const counts = countDistinctFindings(REPEATED_AC_003);

    expect(counts.P1).toBe(1);
    expect(counts.identities).toHaveLength(1);
    expect(counts.identities[0].findingIds).toHaveLength(4);
  });

  it('keeps distinct findings on the same file apart', () => {
    const counts = countDistinctFindings([
      ...REPEATED_AC_003,
      { findingId: 'V3-P1-001', severity: 'P1', file: AC, title: 'AC-006 says round fourteen is eight lineages across vibe, pi and opencode' },
    ]);

    expect(counts.P1).toBe(2);
  });

  it('keeps the same title on two files apart', () => {
    const counts = countDistinctFindings([
      { findingId: 'A', severity: 'P1', file: 'a.md', title: 'The facts line still ends with the arrow' },
      { findingId: 'B', severity: 'P1', file: 'b.md', title: 'The facts line still ends with the arrow' },
    ]);

    expect(counts.P1).toBe(2);
  });

  it('gives an identity the highest severity of its rows', () => {
    const counts = countDistinctFindings([
      { findingId: 'A', severity: 'P1', file: AC, title: 'The rollback sentence undercounts the commit' },
      { findingId: 'B', severity: 'P0', file: AC, title: 'The rollback sentence undercounts what the commit holds' },
    ]);

    expect(counts.P0).toBe(1);
    expect(counts.P1).toBe(0);
  });

  it('keys an identity the same whatever order its rows arrive in', () => {
    const forward = groupFindingIdentities(REPEATED_AC_003);
    const reversed = groupFindingIdentities([...REPEATED_AC_003].reverse());

    expect(reversed[0].identityKey).toBe(forward[0].identityKey);
    expect(forward[0].identityKey).toMatch(/^fid-[0-9a-f]{12}$/);
  });

  it('does not join untitled rows and normalizes path spellings', () => {
    const counts = countDistinctFindings([
      { findingId: 'A', severity: 'P1', file: AC },
      { findingId: 'B', severity: 'P1', file: AC },
    ]);

    expect(counts.P1).toBe(2);
    expect(normalizeFindingPath('./specs\\demo\\spec.md:12')).toBe('specs/demo/spec.md');
    expect(countDistinctFindings([]).identities).toEqual([]);
  });
});
