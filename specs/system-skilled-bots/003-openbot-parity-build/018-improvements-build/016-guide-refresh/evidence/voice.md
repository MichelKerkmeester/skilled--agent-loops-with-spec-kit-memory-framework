# Voice

The voice check is `hvr_scan.py`, which reports hard blockers and mechanical deductions, plus the voice part of one Fable medium pass per guide. The verdict is the pass's.

## Round 1

Both round 1 reports hold claim findings only. Neither names a voice finding and neither gives a verdict, so the verdict is not recorded and no voice fix was due from the round. The scan numbers are those of the guides after the round 1 fixes.

| Guide | Lines | Hard blockers | Deductions | Verdict |
|-------|-------|---------------|------------|---------|
| INSTALL-GUIDE.md | 681 | 0 | 5 | not given |
| USER-GUIDE.md | 2688 | 0 | 28 | not given |

## Round 2

Both round 2 passes gave the verdict `revise`. The scan numbers are those of the guides after the round 2 fixes. The re-check verdicts are below.

| Guide | Lines | Hard blockers | Deductions | Verdict |
|-------|-------|---------------|------------|---------|
| INSTALL-GUIDE.md | 681 | 0 | 5 | revise |
| USER-GUIDE.md | 2688 | 0 | 28 | revise |

### Round 2 voice findings

- INSTALL-GUIDE.md L424 and L348, serial commas: fixed.
- INSTALL-GUIDE.md L362, "Documented, not run here": kept, see the ruling below.
- USER-GUIDE.md L2548, L2546, L1122, L3, L14, L592, L945, L1209 and L1522, serial commas: fixed.

The reviewers did not read every candidate, so both guides were scanned by script for a comma before "and" or "or" outside code, 51 candidates in the install guide and 335 in the user guide. A list of three or more items, phrases or short clauses lost its comma or was split into sentences. A comma that joins two independent clauses, or that closes an aside, stayed. The fixes removed 8 such commas from the install guide and 36 from the user guide. The counts include sentences that were reworded. Deciding which candidates are lists was judgment.

### Ruling on `Documented, not run here.`

The sentence stays everywhere it stands in both guides. The goal's D5 states it word for word as the reading of a provider-bound step, so it is the guide's required wording and not a voice fault.

## Re-check

The Fable 5.2 medium re-check of each guide at `3aa691dd714` gave the verdict `publish`. The scan numbers are those of the guides at that commit.

| Guide | Lines | Hard blockers | Deductions | Verdict |
|-------|-------|---------------|------------|---------|
| INSTALL-GUIDE.md | 681 | 0 | 5 | publish |
| USER-GUIDE.md | 2688 | 0 | 28 | publish |
