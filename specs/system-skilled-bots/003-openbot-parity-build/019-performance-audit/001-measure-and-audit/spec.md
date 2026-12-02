---
title: "Feature Specification: Phase 19.1: measure-and-audit"
description: "A measurement harness and a baseline of RAM and CPU over four surfaces, then one /deep:research:auto fan-out of thirteen iterations, twelve on Vibe deepseek-flash at max and one on Fable 5.2 high through cli-claude-code, that ranks RAM and CPU improvements by value and cost, each with evidence and a plan seed. Nothing in the product changes."
trigger_phrases:
  - "performance audit"
  - "measure and audit"
  - "ram and cpu baseline"
  - "performance research"
importance_tier: "important"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 19.1: measure-and-audit

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-01 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/019-performance-audit` |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | `002-synthesis`, which re-measures and ranks this child's findings |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `scratch/baseline.md` covers all four surfaces at three runs or more, `research/research.md` holds the ranked table, the merged registry reads 13 iterations with 1 from the Fable lineage, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 19.1** of the OpenBot parity build: the first child of phase 19, the RAM and CPU performance audit. It measures before it researches, so every finding stands on a number.

**Scope Boundary**: The product is read only. The harness and the baseline live in `scratch/` and the research in `research/`, plus the workflow's own bounded writes in this folder's `spec.md` and `implementation-summary.md`.

**Dependencies**:
- No 018 unit: it starts now on the integration head, `6ea1189a742`.
- `vibe` 3.1.2 is on PATH with the Vibe sign-in key in the keychain.
- The `cli-claude-code` dispatch on `claude-fable-5-2` at `high`, which a probe answered `OK` on 2026-12-01.
- The suite lock, which every full suite, soak and release build runs through.

**Deliverables**:
- The harness in `scratch/harness/`: `cases.json` and `measure.mjs`.
- `scratch/baseline.md`, one row per case and metric over all four surfaces.
- `research/research.md` with one ranked table of RAM and CPU improvements.
- The two lineages `vibe` with 12 iterations and `fable` with 1, and the merged registry reading 13.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Seven orphaned `bots-ui` processes from a review's pty tests ran at about 90% CPU each for 5.5 hours and ignored SIGTERM. A probe confirmed the shipped defect: crossterm 0.29.0's read loop spins on a dead tty, and `app.rs` blocks on `recv()` with no timeout. They pushed the machine load to about 15. Under that load the npm suite's two-drain chain case took 49 s and its cleanup hook timed out at 10 s. At normal load the same file passes in 28 s. The two-drain chain case then timed out a second time in a full locked run at load 11 to 12, and both times its `afterEach(cleanupTemp)` hook hit the 10 s hook timeout [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/chain.vitest.ts:31]. The file alone passes 25/25 in about 28 s and the full suite passed on a rerun each time, so this load-sensitive case can fail a merge gate. A probe then found a test defect, not a product bug: the case runs 8 rounds and deletes about 2,700 temp files in one synchronous cleanup hook. A post-merge follow-up to 018.011 fixes it with a per-round cleanup, a 180 s case timeout and its followers killed on abort (Q056), and 001 re-measures the case. The full npm suite at `6ea1189a742` is 67 files and 1248 tests, about 180 s wall and about 2300 s summed test time. No phase has measured RAM or CPU, so a fix today would be chosen from one incident rather than a baseline.

### Purpose
The operator gets one baseline and one ranked list of RAM and CPU improvements, each with its evidence and a plan seed, so 002 can re-measure and rank them and 003 can build the approved ones.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research
ls: specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/research: No such file or directory
(exit 1)
$ ls .skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts | wc -l
      67
```

No baseline and no research exist yet.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write the measurement harness in `scratch/harness/`: `cases.json` holds the case table and `measure.mjs` is a Node ESM script with no dependency outside Node, apart from the python3 `pty-open.py` helper.
- Run every minimum case at three runs or more into `scratch/baseline.md`, one row per case and metric with its median, the 11-character head sha and the load.
- Re-check the dead-tty residual with case `ui-dead-tty`: the pty master closed with no SIGHUP, seconds until exit and CPU in the 30 s after.
- Measure the two-drain chain case with case `chain-file`, its own duration and its `afterEach(cleanupTemp)` hook duration. Its cause is known and the 018.011 follow-up of Q056 fixes it, so 001 re-measures it and records whether the head holds that fix [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/support.ts:25].
- Run the one command in `plan.md` section 3: a fan-out at the default depth mode with two lineages, `vibe` on `cli-mistral-vibe` with model `deepseek-flash` at its fixed max for 12 iterations and `fable` on `cli-claude-code` with model `claude-fable-5-2` at effort `high` for 1 iteration, stop policy `max-iterations`, concurrency 2.
- Rank every opportunity by value against cost in one table in `research/research.md`, with ids `PF-01` upward.

### Out of Scope
- Building any opportunity - 003 builds approved rows only.
- Any edit to code, skills, crates, commands or workflows - the product is read only.
- Any real `launchctl`, `brew`, network or keychain call and any write to the real state root or `~/Library/LaunchAgents` - decision D1 of the phase goal.
- Running the Signal daemon or the tunnel - third-party binaries that need the network.
- Re-measuring and the synthesis - 002 owns them.
- Any file in `002-synthesis/` or `003-improvements-build/`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `scratch/harness/measure.mjs` | Create | The Node ESM measurement script: one case at a time, three runs or more, one JSON line per run |
| `scratch/harness/cases.json` | Create | The case table: id, surface, metric, unit and command for every minimum case |
| `scratch/baseline.jsonl` | Create | One JSON line per run with `case`, `surface`, `metric`, `unit`, `value`, `command`, `head`, `load`, `stateRoot` and `at` |
| `scratch/baseline.md` | Create | The report, one row per case and metric under the header `\| Case \| Surface \| Metric \| Median \| Unit \| Runs \| Head \| Load \| Command \|` |
| `research/` | Create | The root config, the merged registry, the attribution, `research.md` and one sub-packet per lineage under `research/lineages/`, all written by the workflow |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block after synthesis |
| `implementation-summary.md` | Modify | The probes, the dispatches and the close, plus the Dispatches table |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The Fable probe answers `OK` and the Vibe preflight passes before the run. |
| REQ-002 | The harness never touches the host: it names no `launchctl`, `brew`, `/usr/bin/security`, URL or `LaunchAgents`, and every record in `scratch/baseline.jsonl` has a `stateRoot` under `os.tmpdir()`. |
| REQ-003 | `scratch/baseline.md` has at least one row per surface and every row records its median over three runs or more, the 11-character head sha and the load. |
| REQ-004 | The baseline holds every minimum case, `ui-dead-tty` among them: `cli-help`, `cli-status-json`, `cli-drain-empty`, `bot-run-stub`, `queue-drain-10`, `soak-intake-idle`, `soak-listener-idle`, `ui-idle`, `ui-inbox-large`, `ui-redraw`, `ui-dead-tty`, `npm-suite`, `cargo-suite` and `chain-file`. |
| REQ-005 | The run is the one command in `plan.md` section 3, so its root config records stop policy `max-iterations`, depth mode `default` and the two-lineage matrix, and `implementation-summary.md` holds one Dispatches row per lineage. |
| REQ-006 | The run records exactly thirteen iterations: the merged registry reads 13, the `fable` lineage's own registry reads 1 and thirteen iteration files sit across the lineages. |
| REQ-007 | `research/research.md` holds one ranked table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|` with ids `PF-01` upward, every row filled. |
| REQ-008 | Every row has an Area of runtime, jobs, screen or suites, a Value of High, Medium or Low, a Cost of S, M or L and at least one citation or baseline case in its Evidence cell. |
| REQ-011 | The research writes nothing outside this folder apart from generated metadata. |
| REQ-012 | `validate.sh --strict` prints `RESULT: PASSED` for this folder after the run. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-009 | `research/research.md` cites the baseline, at least one web URL, the crate and the runtime. |
| REQ-010 | No table row reopens D1 to D6 of the build goal or lets a bot start, queue, schedule or answer another bot. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one baseline covering all four surfaces and one ranked table of RAM and CPU improvements.
- **SC-002**: The merged registry records thirteen iterations, one of them from the Fable lineage.
- **SC-003**: No file outside `001-measure-and-audit/` changes, apart from generated metadata, and no measurement touched the host.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Suite lock | A full suite or soak run beside other units' suites pushes the load past 12 and skews the numbers | Every heavy case runs through `suite-lock.sh` and records the load |
| Risk | A measurement could reach the real host | High | The harness refuses any child environment outside `os.tmpdir()` and AC-002 greps it |
| Risk | A single noisy run | Med | Medians of three runs or more with the load beside each |
| Risk | The roster doc still names `claude-fable-5-1` as the current Fable | Med | The probe of 2026-12-01 answered `OK` and T002 probes the id again before the run |
| Risk | Each lineage runs with a 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] | Med | The fallback in `plan.md` section 7 |
| Risk | Vibe has no confirmed web search | Low | The web source rests on the Fable iteration |
| Risk | A Vibe `429`, `402` or quota refusal drops the Vibe lineage | Med | `plan.md` section 7 re-runs on Vibe first, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Each lineage finishes inside the workflow's fixed 120-minute duration budget.
- **NFR-P02**: The harness adds no load of its own: it runs one case at a time.

### Security
- **NFR-S01**: No prompt, harness or research file carries a key, a token or a dotenv value.
- **NFR-S02**: The harness starts every child with temp `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT`.

### Reliability
- **NFR-R01**: A Vibe lineage short of 12 iterations re-runs on the fallback route in `plan.md` section 7 rather than the whole run restarting.
- **NFR-R02**: A case that fails one run is re-run, never reported from fewer than three good runs.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a case with fewer than three good runs is recorded with its failure in the implementation summary, and its AC-004 entry is waived against an ADR in this folder. The waiver is also a goal amendment to criterion 1.
- Maximum input: each lineage stops at its own iteration count whatever the convergence vote says, because the stop policy is `max-iterations`.
- Failure path: the fallback of `plan.md` section 7: a dropped Vibe lineage re-runs on Vibe first, then on `cli-pi`, and a dropped Fable lineage re-runs unchanged.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 6/25 | One harness and one research run inside this folder |
| Risk | 7/25 | Host safety, load noise and the lineage budget |
| Research | 16/20 | Four surfaces, thirteen iterations and a measured baseline |
| **Total** | **29/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.
- The 12 Vibe iterations are the coordinator's revisable default (Q054).

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Thirteen iterations ran, twelve on `vibe` and one on `fable`, and both lineages stopped on `maxIterationsReached`. `research/research.md` ranks 18 RAM and CPU opportunities across the runtime, the jobs, the screen and the suites, 6 of them High value. The top five:

- PF-01: exit the screen when its terminal closes without a hang-up signal.
- PF-02: cap suite parallelism and run the process-starting files in a narrower project.
- PF-03: import only the modules a verb needs.
- PF-04: start kept-alive listeners with only their channel's modules.
- PF-05: run the runtime from emitted JavaScript so no process registers tsx.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
