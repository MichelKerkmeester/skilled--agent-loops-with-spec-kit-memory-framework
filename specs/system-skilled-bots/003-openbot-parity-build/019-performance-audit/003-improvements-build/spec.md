---
title: "Feature Specification: Phase 19.3: improvements-build"
description: "Builds the PF rows of the 002 ranking that the operator approves, each with a test named after its row, and shows each one better than 002's re-measure past the noise margin by the same harness case, with 001's baseline kept beside it. It opens only after every 018 code unit has merged."
trigger_phrases:
  - "performance improvements build"
  - "phase 19 improvements build"
  - "approved performance rows"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 19.3: improvements-build

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-01 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/019-performance-audit` |
| **Phase** | 3 of 3 |
| **Predecessor** | `002-synthesis`, which must close with its approved rows |
| **Successor** | None |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, or Waived against `ADR-001` when the operator approved no row, every approved row reads `better`, or `waived` against an ADR that names it, in the Approved rows table, the runtime and crate gates pass, one review records a pass and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 19.3** of the OpenBot parity build: the third and last child of phase 19. It is the only child of the phase that changes the product.

**Scope Boundary**: It writes only the files each approved row's task names, the tests named after the rows, the harness copy in `scratch/harness/`, the readings in `scratch/` that `plan.md` section 3 names, `evidence/review.md` and this folder's docs.

**Dependencies**:
- 002 closed with `Final verdict: PASS` and an `Approved rows:` line.
- 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up merged into `system-skilled-bots`, so no file is shared with a unit in flight.
- 001's harness.

**Deliverables**:
- The approved rows built.
- The Approved rows table with every Verdict filled.
- `scratch/after.md`.
- `evidence/review.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 002 ranking names RAM and CPU costs with a measured baseline and a plan seed each, and none is built. Without a build that measures each change with the same harness case, a change could be merged on belief rather than on a number.

### Purpose
Each approved row ships with its own test and a measured improvement better than 002's re-measure past the noise margin, with 001's baseline kept beside it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md
ls: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md: No such file or directory
(exit 1)
```

That was the state when the folder was planned. 001 and 002 have closed since and the Approved rows table below holds their numbers.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Fill the Approved rows table from 002's `Approved rows:` line.
- Add one build task per approved row from its plan seed.
- Build each row with a test named after it, `describe('PF-nn ` in a Vitest file or `fn pf_nn_` in the crate.
- Re-run each row's harness case three times and fill After median and Verdict.
- Keep the architecture map current when a row changes how parts connect.

### Out of Scope
- Any row the operator did not approve - D4 builds only the rows 002 ranks and the operator approves.
- Any real `launchctl`, `brew`, network or keychain call in a test or a measurement - D1 keeps every measurement off the host.
- Any change that lets a bot start, queue, schedule or answer another bot - D8 bars it.
- Any file an 018 unit still writes - D6 opens this child only after those units have merged.

### Approved rows

T001 fills this table from the `Approved rows:` line of `../002-synthesis/research/research.md`. Verdict reads `better` when the after median beats the Re-measure median in the metric's direction, where lower is better for time, RSS, CPU and wake-ups, by more than the larger max-minus-min spread of the two sets, with both taken at a 1-minute load within 2.0 of each other. The Baseline median stays as the record of where 001 started. When the two loads differ by more than 2.0, T004 replaces the Re-measure median with the re-run median, as `plan.md` section 3 says.

| ID | Opportunity | Harness case | Baseline median | Re-measure median | After median | Unit | Verdict |
|----|-------------|--------------|-----------------|-------------------|--------------|------|---------|
| PF-01 | Exit the screen when its terminal closes without a hang-up signal | `ui-dead-tty` cpu-after-close | 29980 | 30010 | 130 | ms | better |
| PF-02 | Cap suite parallelism and run the process-starting files in a narrower project | `npm-suite` wall | 206114.9 | 284695.2 | 269777.4 | ms | not better |
| PF-03 | Load only the modules a verb needs by cutting the import edges that pull in the runner | `cli-status-json` max-rss | 146.5 | 141 | 130.9 | MB | better |
| PF-04 | Start kept-alive listeners with only their channel's modules | `soak-listener-idle` rss | 102.4 | 102.8 | 99.7 | MB | better |
| PF-06 | Serve one screen refresh from one child process and skip it when nothing changed | `ui-idle` treeCpuMs | 6385.2 | 7828.5 | 3612.9 | ms | better |
| PF-07 | Bound the status read and relax the index's sync mode | `cli-status-seed-20000` wall | none | 227.1 | 165.2 | ms | waived |
| PF-08 | Exit an empty or held drain before the runtime and job environment load | `cli-drain-empty` cpu | 560 | 490 | 270 | ms | better |
| PF-09 | Read the secret vault once per drain process and keep every value | `queue-drain-10-vault` wall | none | 5528 | 5502.9 | ms | not better |
| PF-11 | Split `runner.vitest.ts` into several files, since it sets the suite wall by itself | `npm-suite` wall | 206114.9 | 284695.2 | 315348.4 | ms | not better |
| PF-12 | Let the screen wait on input with one timer in place of two | `ui-idle` idle-wakeups | 14.78 | 15 | 10.18 | per-s | not better |
| PF-13 | Back off the 10 ms poll that waits on a screen child | `ui-idle` idle-wakeups | 14.78 | 15 | 9.32 | per-s | better |
| PF-15 | Replace fixed sleeps in the crate's pty tests with waits on output | `cargo-suite` wall | 32194.1 | 32552.8 | 21383.1 | ms | better |

Every approved id comes from Q081. `ADR-001` to `ADR-005` carry the amendments its approval needs. PF-07 and PF-09 have no baseline case, so their Baseline median reads `none` and their Re-measure median is filled by T004's reading on `4cde0025d48`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| The product files each approved row names | Modify | Listed in `tasks.md` Phase 2 by T002 |
| `.skilled/skills/system-skilled-bots/runtime/tests/` and `.skilled/crates/bots-tui/` tests | Create/Modify | One test per row, named after it |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when a row changes how parts connect |
| `scratch/harness/` | Create | A copy of 001's harness with four new cases and the shim answer PF-06 needs |
| `scratch/after.jsonl`, `scratch/after.md` and the interim and re-run readings beside them | Create | The measurements |
| `decision-record.md` | Create | The amendments and the row verdicts that read `waived` |
| `evidence/review.md` | Create | The review rows |
| `spec.md`, `tasks.md`, `acceptance-criteria.md` and `implementation-summary.md` | Modify | The rows table, the build tasks, the Met rows and the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The phase opens only when 002 has closed with `Final verdict: PASS` and an `Approved rows:` line, and every 018 code unit named above has merged. |
| REQ-002 | The Approved rows table holds exactly the ids of 002's `Approved rows:` line. |
| REQ-003 | Every approved row has a test named after it and the test passes. |
| REQ-004 | Every approved row reads `better`, and `scratch/after.md` holds each row's case at three runs or more. |
| REQ-005 | The runtime suite, its type check and the crate suite pass, each full suite through the suite lock. |
| REQ-006 | Every write verb stays refused inside a bot run. |
| REQ-007 | The manual testing playbook still validates with 58 scenarios. |
| REQ-008 | One review of the phase diff records `fable \| medium \| pass`, or `opus \| high \| pass` when Fable is out (Q049), and no open fail. |
| REQ-009 | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-010 | A row that changes how parts connect updates the architecture map in the same commit, checked by hand at the review. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every approved row ships with its test and is shown better than 002's re-measure past the noise margin, with 001's baseline kept beside it, so it reads `better`.
- **SC-002**: The runtime and crate gates pass at the close.
- **SC-003**: No measurement or test touched the host.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Every 018 code unit merged | A shared file with a unit in flight | T000 checks each before the first write |
| Risk | A change helps one surface and costs another | Med | The after run re-measures every case a row's files touch, not only its own |
| Risk | Load noise reads as a gain | Med | Suite lock and medians of three runs with the load beside each |
| Risk | The operator approves no row | Low | `ADR-001` and `Waived` rows |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: No approved row makes any baseline case worse by more than its run-to-run spread.
- **NFR-P02**: N/A: no throughput target.

### Security
- **NFR-S01**: No test calls the real `launchctl`, `brew`, keychain or network.
- **NFR-S02**: No file carries a key or a token.

### Reliability
- **NFR-R01**: The suites stay green at the close.
- **NFR-R02**: N/A: no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: `Approved rows: none` closes the phase through `ADR-001`.
- Maximum input: many rows run at most 4 workers at once on disjoint files.
- Failure path: a row that does not read `better` is reverted or reworked before the close and named in the implementation summary.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | Twelve rows across the runtime, the CLI, the crate and the suites |
| Risk | 9/25 | A change can help one surface and cost another |
| Research | 4/20 | The ranking and the plan seeds come from 002 |
| **Total** | **33/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Answered: the operator approved every ranked row except PF-05 (Q081).
- The build timing, after every 018 code unit, is the coordinator's reading of Q054.
<!-- /ANCHOR:questions -->

---
