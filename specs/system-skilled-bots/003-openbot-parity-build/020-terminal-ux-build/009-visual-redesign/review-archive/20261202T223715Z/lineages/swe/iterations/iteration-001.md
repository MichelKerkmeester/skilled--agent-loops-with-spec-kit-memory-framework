# Review Iteration 001

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `swe`)
- Session: fanout-swe-1796245719404-t7dyzw, generation 1, lineageMode new
- Iteration: 1 of 10
- Dimension: correctness — is every VR row buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names?
- Operator review focus: design-package review of `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign`; this pass proves row buildability and doc-internal consistency.
- Sources read this iteration: no `steer.md` in the lineage dir; `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `implementation-summary.md`, `evidence/review.md`, `design/visual-spec.md` (markers + §16), `design/mockups/build.py`, `design/mockups/compare.html` (src refs + pair classes), `.skilled/crates/bots-tui/src/theme.rs:23-33`, `src/state.rs:858`, `src/view/mod.rs:91`, `src/model.rs:195-214`, `tests/fixtures/payloads/status.json` (`lastRun` shape), sibling `../008-screen-captures/` (before set + renderer), `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:1-311`
- `.../009-visual-redesign/plan.md:1-246`
- `.../009-visual-redesign/tasks.md:69-117`
- `.../009-visual-redesign/acceptance-criteria.md:96-155`
- `.../009-visual-redesign/goal.md:190-212`
- `.../009-visual-redesign/implementation-summary.md:54-138`
- `.../009-visual-redesign/evidence/review.md:1-40`
- `.../009-visual-redesign/design/visual-spec.md` (section markers, role table, §16 build rows)
- `.../009-visual-redesign/design/mockups/build.py:244-351`, `compare.html` (all `src=` refs)
- `.skilled/crates/bots-tui/src/theme.rs:23-33`, `src/state.rs:858`, `src/view/mod.rs:91`, `src/model.rs:195-214`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json` (row 0 `lastRun`)
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/captures/before/emulated/` (87 PNGs), `scratch/capture/render.py`

## Findings - New

### P0 Findings

None. No row proved unbuildable: every Files cell names a path that exists or a file explicitly marked `(new)`, every named test file exists in scope, and the measured-behavior block is exact at head `f34615e45da`.

### P1 Findings

None confirmed on the correctness dimension this iteration.

### P2 Findings

1. **The Definition-of-Ready pin is a stale v1 base sha** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:42` -- the DoR asks that `Base: 5642c84f779` be written under `### Gates` in `implementation-summary.md`, but that file records `Base: ce58a78e8d9` (`implementation-summary.md:56`, restated at line 138). `ce58a78e8d9` is the version-2 design base (`spec.md:72`), so the summary is right and the plan's pinned sha is v1 text the rewrite never updated. A worker running the DoR verbatim sees `ce58a78e8d9` where the check names `5642c84f779` and can wrongly conclude readiness fails.
   Finding class: doc-drift
   Scope proof: `rg -n 'Base:' implementation-summary.md` prints one `Base:` line and one `Build base` task (T100) — only `Base:` exists today, so the DoR's literal pattern can only match the wrong sha.
   Affected surface hints: ["plan.md DoR", "implementation-summary.md Gates", "coordinator readiness check"]

2. **The crate-gate harness path is machine-local and names a different checkout** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:100` -- the helper block sets `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`, an absolute path outside this worktree that points at the main checkout's `.state` dir. REQ-012/AC-012 run `suite-lock.sh` for `cargo fmt/clippy/test`; as written the gate is not reproducible from this worktree or anywhere else, and the helper silently resolves the gate of a *different* checkout if that path exists.
   Finding class: environment-coupling
   Scope proof: the path exists nowhere under this repo (`suite-lock.sh` is a `.state` runtime artifact, not committed); AC-012 names no alternative, so the check binds whichever checkout owns that absolute path.
   Affected surface hints: ["acceptance-criteria.md helper block", "REQ-012 / AC-012 gate", "plan.md §5 test strategy"]

3. **Task-document order diverges from the mandated build order with no row-level marker** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:80-89` -- the task list reads T108 = VR-08 before T114 = VR-14 in numeric order, while the build order mandated by `spec.md:116` and `visual-spec.md:429` runs VR-14 after VR-07 and before VR-08. Only the W4 wave-table cell (`tasks.md:116`, "in the order of visual-spec.md section 16") re-pins the real order. A per-row worker brief that names "the next unchecked task" inverts the order and lands VR-08's panes changes before the sidebar row it was sequenced after.
   Finding class: ambiguity
   Scope proof: `rg -n 'T10[0-9]|T11[0-7]' tasks.md` shows strictly ascending task ids with no in-row ordering note; the only order statement is one wave-table cell delegated to another document.
   Affected surface hints: ["tasks.md T101-T117 rows", "W4 wave cell", "dispatch briefs"]

## Edge Cases

- The 24x8 floor, the too-wide warning flag moving to the status row, a panel taller than the body, the empty pane and both phone grids are all named in `spec.md` L2 Edge Cases and each maps to a row's test (VR-02 body rect at 24x8, VR-15 grids) — coverage is designed, not implied.
- `render.py` lives in `../008-screen-captures/scratch/capture/` — a sibling's `scratch/` dir; all 53 PNGs already exist so REQ-003 passes now, but a scratch cleanup would break re-rendering. Noted as environment fragility, not a defect.
- Two distinct base keys exist (`Base:` design capture vs `Build base:` written by T100); AC-009 deliberately fails until T100 writes the second. Correct by design.

## Confirmed-Clean

- Measured-behavior block is exact at `f34615e45da`: `theme.rs:23,29,31,33` (DarkGray/Blue/DarkGray/Magenta), `state.rs:858` and `view/mod.rs:91` `saturating_sub(7)`, `Modifier::REVERSED` counts 2/3/7, and `BorderType|fn vr_` exits 1 — every number in `spec.md:75-89` reproduced.
- VR-14's premise is true: the status fixture's `lastRun` holds `dispatchedAt`, `exitReason`, `exitClass` (`tests/fixtures/payloads/status.json` row 0); `model.rs:207-214` parses only `runId/at/outcome`, which is exactly the gap VR-14 extends.
- Mockup counts: 53 `.ans` + 53 `.png` + 53 `.txt`; `compare.html` has 53 `class="pair…"` (51 plain, 1 `declined` = M29, 1 `weighed` = M33) and every `src=` resolves; 87-shot before set and 25 local before copies exist; `build.py --render` is satisfiable by `../008-screen-captures/scratch/capture/render.py`.
- Doc counts: 18 `VR-` rows, 26 `DV-` rows, 4 area headings + 12 `Current/Target/Change`, 7 colour-role rows — all match their REQ/AC checks; approval line correctly `Pending`.
- Build order identical across `spec.md:116`, `plan.md:118-137` and `visual-spec.md:429`; task→row map T101..T117 ↔ VR-01..VR-17 with T100 writing `Build base:` and T021 the operator phone check.
- `evidence/review.md` holds 30 `| fable | medium | pass |` rows including the `| v2 design: …` row, zero `| fail |`, and no `| build: …` row yet — exactly the pre-build shape REQ-007 wants.
- `THIRD_PARTY_NOTICES.md` exists without `## Orca` — correct pre-VR-01 state; `src/keys.rs` and `Cargo.toml` appear only as "not a consumer"/not-edited rows.

## Ruled Out

- "VR-14's `lastRun` premise is false because `model.rs` never sees those fields" — refuted: the claim is about the status payload, not the current parser; the fixture proves the payload holds all three fields and VR-14 is the parser extension itself.
- "The 87-shot before set and renderer might be absent" — refuted: 87 PNGs under `../008-screen-captures/captures/before/emulated/`, `scratch/capture/render.py` present, `build.py:329` takes `--render` as a required arg.
- "A VR row might name a non-existent file or test file" — refuted for every row: each Files cell names existing paths plus `src/view/sidebar.rs` and `F/captures/*` explicitly marked `(new)`/created-by-the-row, and every named test file exists under `tests/`.

## Next Focus

Iteration 2 — security dimension: the key/dependency freeze (REQ-009, D2/D7), payload-parse safety of the new `lastRun` fields, pty byte handling for the VR-16 key rail, and untrusted-content handling in frames/mockups tooling (`build.py` over frame text).

## Integration Evidence

- `prompts/iteration-1.md` rendered this pass; `deltas/iter-001.jsonl` carries the iteration record, finding rows, classification, traceability checks and ruled-out rows.
- `append-mode-event.cjs --mode review` is the only writer of `deep-review-state.jsonl`; `reduce-state.cjs --create-missing-anchors` refreshes registry/strategy after the append.

Review verdict: PASS
