# Review Iteration 003

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `swe`)
- Session: fanout-swe-1796251042223-o8t7c3, generation 1, lineageMode new
- Iteration: 3 of 10
- Dimension: traceability — spec_code + checklist_evidence at depth: REQ↔AC↔task chains, VR rows to test names and visual-spec sections, M/DV/CC/PD/OX/Q citations to their targets, Orca §16 paths to the pinned source
- Sources read this iteration: `spec.md` (REQ rows, Files to Change, VR row cells), `acceptance-criteria.md` (21 rows), `tasks.md` (verify cells, waves, cross-references), `goal.md` (decisions, completion criteria), `design/visual-spec.md` (§14 DV table, §16 lifted paths, §11.3, §17), `design/mockups/frames.md` + `compare.html` (M-id and CC-id coverage), `research/research.md` (OX-13 definition, SOURCE tags), `evidence/review.md`, parent `020 spec.md` (PD-1..15, eight-children statements), `003 spec.md` (row 20), `decision-record.md` (Q rows), `tests/` layout, `specs/system-skilled-bots/context/orca-main` (all 53 cited paths, 3 spot-reads).

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md` (all reference surfaces)
- `.../009-visual-redesign/{tasks,acceptance-criteria,goal,plan}.md` (verify cells and cross-references)
- `.../009-visual-redesign/design/visual-spec.md` (DV/CC/section/P reference web)
- `.../009-visual-redesign/research/research.md:11,81,188` (OX-13 definition)
- `.../009-visual-redesign/design/mockups/{frames.md,compare.html}` (M-id and CC-id citation sets)
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:86-186` (PD rows, children count)
- `specs/system-skilled-bots/003-openbot-parity-build/{spec.md,decision-record.md}` (row 20, Q rows)
- `specs/system-skilled-bots/context/orca-main/` (53 cited files, 3 content spot-reads)
- `.skilled/crates/bots-tui/tests/` (all Breaks-named test files)

## Findings - New

### P0 Findings

None. Every citation resolves or resolves-by-design: all 53 Orca paths exist at cited lines, all 58 M-ids exist as files, all named test files exist, every REQ maps to a verifying task or gate.

### P1 Findings

None confirmed on the traceability dimension this iteration.

### P2 Findings

1. **D-row and spec citations of Q075-Q078 and the ninth-child parent state are forward references with no marker** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:40,146,148` -- `D1` cites `(Q076)`, `D3` and `spec.md:40` cite `(Q077)`, yet `rg '^### Q07[5-8]' $P/decision-record.md` finds nothing: T009 writes those rows in Phase 1b. The 020 parent still reads "eight children" everywhere (`020/spec.md:3,70,130,184,234`) and PD-1's order omits 009 (`020/spec.md:106`), while `goal.md:46,48` repeats the same Q cites. The packet documents the deferral (`spec.md:103`, T007-T009), so a reader can trace the intent — but a validator or a reader resolving the parenthesized cites today hits absent rows and stale counts, and nothing in the citing lines marks them as pending.
   Finding class: dangling-reference
   Scope proof: `rg -n 'Q07[5-8]' $P/decision-record.md` prints nothing; the citing rows are `spec.md:40` (Q077), `spec.md:146` D1 (Q076), `spec.md:148` D3 (Q077), `goal.md:46,48`; the write side is T009 (`tasks.md:76`) gated on the 020.008 merge.
   Affected surface hints: ["spec.md D1/D3", "goal.md decisions", "020 parent phase map + PD-1", "003 decision-record", "T007-T009"]

## Edge Cases

- The same forward-reference pattern (`(Q0NN)` pending Phase 1b) is the packet's documented dependency on the 020.008 merge; it is a designed window, flagged because the window is real and unmarked at the cite sites.
- `OX-13` resolves inside the packet itself (`research/research.md:188` defines it with source links) — external-definition risk ruled out.

## Confirmed-Clean

- REQ→AC→task coverage is complete: AC-001..021 map 1:1 to REQ-001..021 (`acceptance-criteria.md:66-86`); every REQ has a verifying task or gate — design REQs on T002-T019/Z1, `vr_NN_` REQs on T101-T117, REQ-006 on T010, REQ-007 on Z2/Z5, REQ-009/012/013/015 on Z4's gate run, REQ-020 on T021, REQ-021 on T020+T119.
- Test-name single-copy holds: `spec.md` section 3 is the only place `vr_NN_` names are spelled (29 names); tasks and AC cells verify by `ct vr_NN_` prefix — no duplicate-name drift possible; the two names repeated in AC-010/tasks (`vr_03_…`, `vr_10_…`) match spec verbatim.
- All 53 Orca paths in `visual-spec.md` §16/§11 resolve under `specs/system-skilled-bots/context/orca-main` at in-range lines; three spot-reads confirm content: `mobile-theme.ts:165,169,173` = `statusAmber #ca8a04`, `agentQuestion #ea580c`, `statusRed #e40014`; `BotItemStatusIcon.tsx:1-4` = the status-shape comment; `bot-avatar-color.ts:6` = `DEFAULT_BOT_AVATAR_COLOR #b3dbf4`.
- M-id coverage is total: 58 `M`-files exist, all 58 are cited, none cited is missing.
- DV-01..41 defined in `visual-spec.md` §14; every DV id cited anywhere resolves. CC-01..18 defined in `research/claude-code-shapes.md`; every CC cite in visual-spec/compare.html resolves.
- Every file named in Breaks columns exists under `tests/` (including `tests/panes/` and `tests/answer_flow/` subdirs); only `view/sidebar.rs` is a marked `(new)` create.
- PD-1/PD-5/PD-6/PD-11/PD-15 resolve to real rows in `020/spec.md:86-186`; the texts say what this packet's docs claim (PD-11 same-commit copy rule, PD-15's escape clauses, PD-5's light-palette values the T007 amendment targets).
- Cross-reference targets exist: `016-improvement-research/006-terminal-ux-research/research/research.md`, `008-screen-captures/captures/before/emulated/` (87 PNGs).
- `run-meta.txt` next to `captures/before/` reads `Head: f34615e45da…` matching T018's retake claim; `compare.html`'s `Head:` line is generated from it.

## Ruled Out

- "Q-cites are dangling" — partially refuted, kept as P2: the citation sites are unmarked forward references, but spec.md:103 + tasks.md:74-76 document the Phase-1b write side, so the chain traces — recorded as a documentation defect, not a missing-requirement defect.
- "Parent 'eight children' contradicts this packet's existence" — refuted as a finding beyond the same row: the inconsistency window is the designed Phase-1b deferral, one root cause with the Q rows.
- "VR rows might name missing test files in Breaks" — refuted: every `.rs` name resolves under `tests/`; only `view/sidebar.rs` is a create.
- "Orca paths might be stale against the pin" — refuted: all 53 resolve at cited lines; T013 already verified and re-verified here.

## Traceability Checks

- `spec_code` — pass: every spec/test/doc reference resolves to a real target at the named site — M-ids 58/58, test files all present, Orca paths 53/53 in-range with matching content, DV/CC/PD/OX ids all defined; the only unresolved class is the designed forward-reference window (finding R3-P2-007).
- `checklist_evidence` — pass: AC-001..021 each carry an executable verification cell (`acceptance-criteria.md:66-86`); all design-phase cells were rerun as written in iterations 1-3 and print the named outputs (REQ-001..006, REQ-011 set, REQ-016/021 greps); Phase-3 cells are deliberately fail-closed or pending-by-design and say so (`acceptance-criteria.md:74`, `implementation-summary.md:141-152`).

## Next Focus

Iteration 4 — maintainability dimension: the 58-frame grammar and build tooling's operability (roles, tags, renderer), doc-to-frame drift risk, the sidebar/phone rows' maintainability claims (one rule, no special cases), and whether the build plan keeps the crate gate green per commit.

## Integration Evidence

- `prompts/iteration-3.md` rendered this pass; `deltas/iter-003.jsonl` carries the iteration record, one finding row, classification, both traceability checks (checklist_evidence raised to pass with evidence refs) and ruled-out rows.
- `append-mode-event.cjs --mode review` remains the only writer of `deep-review-state.jsonl`.

Review verdict: PASS