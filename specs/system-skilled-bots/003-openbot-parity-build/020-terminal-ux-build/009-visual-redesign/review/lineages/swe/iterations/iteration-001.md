# Review Iteration 001

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `swe`)
- Session: fanout-swe-1796251042223-o8t7c3, generation 1, lineageMode new
- Iteration: 1 of 10
- Dimension: correctness — is every VR row buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names, and do the packet docs verify themselves?
- Operator review focus: design-package review of `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`; this pass proves row buildability and doc-internal consistency, and reruns the design-phase acceptance commands.
- Sources read this iteration: no `steer.md` in the lineage dir; `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `implementation-summary.md`, `evidence/review.md`, `design/visual-spec.md` (section markers, §11.3, §12-18), `design/mockups/compare.html` (all `src=` refs), `.skilled/crates/bots-tui/src/theme.rs:23-33`, `src/state.rs:858`, `src/view/mod.rs:91`, `src/model.rs:45-214` (StatusRow, Routine, LastRun), `tests/fixtures/payloads/status.json` + `routines.json` (`lastRun` shapes), `../008-screen-captures/captures/before/emulated/` (87 PNGs), `design/mockups/before/` (25 PNGs, hash-compared), `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, suite-lock path resolution.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:1-245`
- `.../009-visual-redesign/plan.md:1-196`
- `.../009-visual-redesign/tasks.md:1-181`
- `.../009-visual-redesign/acceptance-criteria.md:1-114`
- `.../009-visual-redesign/goal.md:1-106`
- `.../009-visual-redesign/implementation-summary.md:1-166`
- `.../009-visual-redesign/evidence/review.md:1-60`
- `.../009-visual-redesign/design/visual-spec.md` (markers, §11.3-11.5, §12-18)
- `.../009-visual-redesign/design/mockups/compare.html` (58 `class="pair…"`, all `src=` resolved)
- `.../009-visual-redesign/design/mockups/before/` (25 PNGs, sha256-compared with `captures/before/emulated/`)
- `.skilled/crates/bots-tui/src/theme.rs:23-33`, `src/state.rs:858`, `src/view/mod.rs:91`, `src/view/{mod,tabs,panes}.rs` REVERSED counts, `src/model.rs:45-214`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/{status,routines}.json` (lastRun shapes per row kind)
- `specs/.../008-screen-captures/captures/before/emulated/` (87 PNGs)
- `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`

## Findings - New

### P0 Findings

None. No row proved unbuildable: every Files cell names a path that exists or a file explicitly marked `(new)`, every named test file exists in scope, and the measured-behavior block reproduces exactly at head.

### P1 Findings

None confirmed on the correctness dimension this iteration.

### P2 Findings

1. **The Definition-of-Ready pin is a stale base sha** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:42` -- the DoR asks that `Base: 5642c84f779` be written under `### Gates` in `implementation-summary.md`, but that file records `Base: ce58a78e8d9` (`implementation-summary.md:58`, restated at line 150), which is the sha T000 was told to write (`tasks.md:49`). The pinned sha in the plan is text a later rewrite never updated, so the DoR item as literally worded can never be ticked: a worker running the DoR verbatim sees `ce58a78e8d9` where the check names `5642c84f779` and can wrongly conclude readiness fails.
   Finding class: doc-drift
   Scope proof: `rg -n 'Base:' implementation-summary.md` prints exactly `Base: ce58a78e8d9` at line 58 (plus a `Build base` T100 row reference) — the DoR's literal pattern can only match the wrong sha.
   Affected surface hints: ["plan.md DoR", "implementation-summary.md Gates", "coordinator readiness check"]

2. **The crate-gate harness path is machine-local, names a different checkout, and is unresolvable in this worktree** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:36` and `acceptance-criteria.md:59` -- both helper blocks set `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`, an absolute path into the coordinator's main checkout. `suite-lock.sh` is a gitignored `.state` runtime artifact (`git check-ignore` exit 0) that exists at that absolute path on this machine but not under `.skilled/skills/.state/` in this worktree. REQ-012, AC-012, CHK-006 and `plan.md:149,156` all run `cargo test` "through `suite-lock.sh`" yet name no resolvable path; `$L` itself is never referenced in any doc. As written the P0 gate cannot be reproduced from any checkout but the coordinator's own — and anywhere else it silently binds whichever machine owns that path.
   Finding class: environment-coupling
   Scope proof: `rg -n '\$L\b'` across `spec.md plan.md tasks.md acceptance-criteria.md` returns nothing (dead definition); `ls .skilled/skills/.state/openbot-build/suite-lock.sh` fails in this worktree while the absolute `L=` path resolves on this machine only.
   Affected surface hints: ["tasks.md helper block", "acceptance-criteria.md helper block", "REQ-012 / AC-012 / CHK-006 gate", "plan.md test strategy"]

3. **Task-document order diverges from the mandated build order with no row-level marker** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:85,91` -- the task list reads T108 = VR-08 before T114 = VR-14 in numeric order, while the mandated build order (`spec.md:118`, `visual-spec.md:479`) runs VR-14 after VR-07 and before VR-08. Only the W4 wave-table cell (`tasks.md:122`, "in the order of visual-spec.md section 16") re-pins the real order. A per-row worker brief that names "the next unchecked task" inverts the order and lands VR-08's panes changes before the sidebar row it was sequenced after.
   Finding class: ambiguity
   Scope proof: the task list is strictly ascending ids with no in-row ordering note; the only order statement is one wave-table cell delegated to another document.
   Affected surface hints: ["tasks.md T101-T117 rows", "W4 wave cell", "dispatch briefs"]

4. **The before-set provenance named in the limitations is a stale sha** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/implementation-summary.md:160` -- the limitation says the `design/mockups/before/` PNGs are copies of the set "retaken at the merge `5fef2225ede`", but sha256 comparison shows all 25 are byte-identical to `captures/before/emulated/` — the version-3 set the T018 check records as retaken at `f34615e45da` in SF Mono Medium 15 (`implementation-summary.md:74`). `5fef2225ede` was the version-2 retake (`implementation-summary.md:72`). The named provenance describes a superseded set.
   Finding class: doc-drift
   Scope proof: hash-compare — `design/mockups/before/*.png` (25 files) are all sha256-equal to `captures/before/emulated/*.png`; T016's `5fef2225ede` set predates the T018 `f34615e45da` retake.
   Affected surface hints: ["implementation-summary.md limitations", "compare.html before shots", "font-consistency claim"]

5. **Two completed tasks carry a stale REQ-005 verify count** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:60` and `tasks.md:66` -- T004 and T014 verify `REQ-005 prints 18`, the version-2 row count, while version 3 added VR-19 and the check prints `19` today (T019's own line at `tasks.md:71` was updated to 19). A reader replaying the stated verifications gets a mismatch on two rows marked done.
   Finding class: doc-drift
   Scope proof: `rg -c '^[|] VR-[0-9]{2} [|]' spec.md` prints `19`; the T004/T014 verify cells still say 18.
   Affected surface hints: ["tasks.md T004/T014 verify cells", "replayable verification"]

## Edge Cases

- The 24x8 floor, the too-wide flag moving to the status row, a panel taller than the body, the empty pane and both phone grids are each named in `spec.md` edge cases and each maps to a row's test (VR-02 body rect at 24x8, VR-15 grids) — coverage is designed, not implied.
- Two distinct base keys exist (`Base:` design capture vs `Build base:` written by T100); AC-009 deliberately fails until T100 writes the second. Correct by design.
- The v3-design pass row and the `build:` row REQ-007 needs are absent because the Fable re-check and Phase 3 have not run — a designed-in Unmet, not a defect (`evidence/review.md:9,43`).

## Confirmed-Clean

- Measured-behavior block is exact: `theme.rs:23,29,31,33` (DarkGray/Blue/DarkGray/Magenta), `state.rs:858` and `view/mod.rs:91` `saturating_sub(7)`, `Modifier::REVERSED` counts 2/3/7 in mod/tabs/panes, no `BorderType` and no `fn vr_` anywhere.
- VR-14's premise is true: the status fixture's bot-row `lastRun` holds `runId, dispatchedAt, exitReason, exitClass, needsYouItemId, delivery, branch, worktreePath`; `StatusRow` parses no `lastRun` at all, and the routine `LastRun` (`runId/at/outcome`, `model.rs:207-213`) matches `routines.json` — the extension VR-14 names is exactly the unparsed bot field.
- Mockup counts: 58 `.ans` + 58 `.png` + 58 `.txt`; `compare.html` has 58 `class="pair…"` and every `src=` resolves; 87-shot before set exists and its 25 local copies are byte-identical.
- Doc counts: 19 `VR-` rows, 41 `DV-` rows, 4 area headings + 12 `Current/Target/Change`, 7 colour-role rows — all match their REQ/AC checks; approval line correctly `Pending`.
- `evidence/review.md` holds 30 `| fable | medium | pass |` rows including the `| v2 design: …` row, zero `| fail |`, and no `v3 design: pass` or `build:` row yet — exactly the pre-build shape; the v3- rows read `open` by design.
- `THIRD_PARTY_NOTICES.md` exists without `## Orca` — correct pre-VR-01 state; `src/keys.rs` and `Cargo.toml` appear only as not-edited rows.
- Section 11.3 names exactly four key items; T007's "the four key items" is right and review.md's `v2-3` "three items" is reconciled by `v3-17` adding the fourth (prompt opens with no chosen reply).

## Ruled Out

- "VR-14's `lastRun` premise is false because `model.rs` never sees those fields" — refuted: the claim is about the status payload, not the current parser; the fixture's bot rows hold all three fields and `StatusRow` carries no `lastRun` — VR-14 is the parser extension itself.
- "Routine `LastRun.at/outcome` are dead fields" — refuted: `routines.json` rows carry exactly `runId/at/outcome`; the struct is live, the bot-row shape is simply a different payload the model ignores today.
- "evidence/review.md `v2-3` (`three items`) contradicts T007 (`four key items`)" — refuted: `v3-17` records the fourth item (chosen-reply on open) added after the v2 fix; the rows compose, not conflict.
- "REQ-006 fails because the approval line is not `Met`" — refuted: `Pending` is the required state until the coordinator sets `Met` after the operator approves; the design is working as specified.
- "REQ-016 fails because `## Orca` is absent" — refuted: VR-01 writes the section; absence is the required pre-build state.

## Traceability Checks

- `spec_code` — pass: every VR-row Files cell resolves to an existing path or an explicit `(new)` create; every named test file exists under `tests/`; the measured-behavior numbers reproduce 1:1 (`spec.md:118-140`, `tasks.md:78-97`, `theme.rs:23-33`, `state.rs:858`, `model.rs:45-214`, `tests/fixtures/payloads/status.json`).
- `checklist_evidence` — partial: AC-001..AC-021 verification cells are executable commands and all design-phase cells were rerun as written and match; Phase-3 cells (vr_ tests, crate gate, after sets) are structurally present but intentionally unrunnable pre-approval (`acceptance-criteria.md:64-86`, `implementation-summary.md:141-152`).

## Next Focus

Iteration 2 — security dimension: the key/dependency freeze (REQ-009, D2/D7), payload-parse safety of the new `lastRun` fields, pty byte handling for the VR-16 key rail, untrusted-content handling in the mockups tooling, and no-bot-to-bot surfaces (D7).

## Integration Evidence

- `prompts/iteration-1.md` rendered this pass; `deltas/iter-001.jsonl` carries the iteration record, five finding rows, classification, traceability checks and ruled-out rows.
- `append-mode-event.cjs --mode review` is the only writer of `deep-review-state.jsonl`; `reduce-state.cjs --create-missing-anchors` refreshes registry/strategy after the append.

Review verdict: PASS