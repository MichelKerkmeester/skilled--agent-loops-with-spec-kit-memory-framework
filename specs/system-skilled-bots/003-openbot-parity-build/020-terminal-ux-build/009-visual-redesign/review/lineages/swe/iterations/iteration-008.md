# Review Iteration 008

Mode: review
Dimension: review-focus pass — acceptance rows and goal criteria that can fail (operator focus item 7)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## What was checked

All 21 AC rows' verification commands for runnability, correct targets and fail-closed posture, plus goal.md's completion criteria and D1–D11 for check-vs-text gaps.

**Runnable today — all pass or hold correctly Unmet:**
- AC-001/002: regex counts verified earlier (4 areas, 12 subsections, 7 roles).
- AC-003: 58 `.ans` + 58 `.png` present.
- AC-004: 58 pair classes in compare.html, every `src=` resolves.
- AC-005: 19 `| VR-NN |` rows in spec.md.
- AC-007: `| v2 design: ... | pass |` row exists (r2 re-check at `45df5292859`); `| v3 design: ... |` row reads `| revise |` with its v3-* rows `open` — correctly Unmet pending the v3 re-check the file itself says "is the reviewer's to add"; no `| fail |` rows.
- AC-011: both doc diffs empty (verified iter 4).
- AC-013: playbook validator run live → `PASS ... scenarios=58 ... violations=0`.
- AC-016: `THIRD_PARTY_NOTICES.md` — currently no `## Orca` section (correctly Unmet; task-layer gap is R4-P2-008).
- AC-021: 87 PNGs + `index.md` has all three provenance fields (`Head`, `bots-ui`, `font`) — the command passes today, though the row stays Unmet until the gate sweep runs it.
- CHK-001/002/011/014 verified live: `Base:` written, 87 before PNGs, no secret patterns in `$F`, `scratch/` holds only `.gitkeep` + `window-font.patch`.

**Fail-closed-by-design (cannot pass until the named event):**
- AC-006: tail reads `Pending` — becomes Met only via AskUserQuestion approval (correct).
- AC-008/010/017/018: `ct vr_*` — tests don't exist pre-build; AC-010's own text says so explicitly.
- AC-009: `Build base:` absent until T100; `test -n "$BB"` fails closed — explicitly "fails while no build base is written".
- AC-012: `suite-lock.sh` — machine-local path, only runnable on the coordinator checkout (R1-P2-002).
- AC-014/019/020: post-build captures and the operator phone check.

**Check-vs-text audit:**
- Goal criterion 4 checks `fn vr_NN_` *exists* (rg) while AC-008 checks it *passes* (ct) — AC-008 is the stricter gate, so the looser goal check is safe.
- Goal's review criterion drops AC-007's "no `| fail |`" clause — the AC chain (AC-015 requires all rows Met) makes the stricter gate govern. Ruled out.
- goal.md D5's wording "each design version *that goes to the operator*" resolves the AC-007 "each design version" phrasing — v1 was reviewed (r1-* rows, all pass) under the older convention; v2-13 documents the deliberate criterion change. Not a defect.

## Findings

None this iteration. The two genuine gate-layer defects are already recorded: R1-P2-002 (REQ-012/CHK-006 machine-local) and R4-P2-008 (REQ-016 no task-layer coverage).

## Confirmed clean (ruled out)

- AC commands with wrong paths/counts: every runnable command verified against live state.
- Goal criteria unverifiable or permanently green: each criterion fails closed or names a distinct post-event artifact.
- review.md row mechanics: `vN design:` verdict-row convention is load-bearing (v2-13) and correctly implemented; `build:` row pending by design.
- AC-021 currency: index.md provenance fields are self-reported (same convention as `Base:`); T119 rewrites the set from VR-13.

## Operator review focus

Direct coverage of item (7): walked every acceptance row's verification for fail modes — wrong paths, un-runnable commands, counts that drift, checks that pass without proof — and the goal's completion criteria against the AC table for asymmetries.

## Verdict rationale

Zero new findings; cumulative 9 open P2s. The gate lattice is fail-closed and internally consistent.

Review verdict: PASS
