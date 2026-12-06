---
title: "Implementation Plan: Phase 10: final-gate-and-merge"
description: "Runs every bots playbook scenario through DeepSeek workers on the Mistral Vibe CLI, on the stub and on pi llmgateway GLM 5.3 Flash, records one verdict row per scenario, then the coordinator runs the whole gate and merges."
trigger_phrases:
  - "final gate and merge plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 10: final-gate-and-merge

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash and Node driver scripts over the bots runtime (TypeScript) and the `bots-ui` crate (Rust) |
| **Framework** | The manual testing playbook of `system-skilled-bots` |
| **Storage** | Run logs and worker reports as files |
| **Testing** | The playbook scenarios themselves, judged against their Expected lines |

### Overview
A background driver walks a run list built from the playbook validator's own file walk, writes one prompt per run and starts DeepSeek workers on the Mistral Vibe CLI through `vibe-worker.sh`, five at once. The lane started on `pi-worker.sh`, three at once. Each worker runs its scenario through a helper that starts the scenario's block in a detached tmux server under `env -i`, so no AI process is in the run's ancestry, then judges the log against the Expected lines and reports a verdict. The lane reads each report against its log and writes one row per scenario.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] The validator prints `scenarios=160` and the run list built from its walk holds the same 160 ids.
- [x] `pi auth check --provider llmgateway` prints `ready` and a clean `env -i` shell finds `pi`.
- [x] The proof batch of six runs across four shapes returns a verdict for each.

### Definition of Done
- [ ] `rg -c '^\| BOT-[0-9]{3} \|' evidence/scenario-runs.md` prints 160.
- [ ] `rg -c 'LLMGATEWAY_API_KEY=[^<]' evidence` prints nothing.
- [ ] Every FAIL is reported to the coordinator with its class, log and reproduction.
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Driver, worker, helper.

### Key Components
- **`driver.sh`** (lane state folder): reads the run list, starts at most five workers, retries a run once when its worker died without a verdict, removes a world or tmux server a dead worker left, and appends one result row per run.
- **`run-scenario.sh` and `blocks.cjs`** (lane state folder): pick the block a variant runs, run it under `env -i` in a private tmux server, and for screen scenarios give the worker `tstart`, `tkeys`, `tcap` and `tend`.
- **`vibe-worker.sh`** (lane state folder, `pi-worker.sh` at the start): one DeepSeek Flash worker per run, the only agent that runs and judges a scenario.

### Data Flow
Validator walk to `scenarios.tsv`, to `plan.tsv` with one line per run, to one prompt per run, to a worker that writes the run log under `evidence/runs/` and its verdict report, to `results.tsv`, to the row in `evidence/scenario-runs.md`.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup builds and proves the run list and the driver, Implementation runs the whole list in batches and corrects any scenario text defect, Verification writes the record and checks it against the validator's count.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each scenario is its own test. Variants per scenario:

- Routing scenarios BOT-001 to BOT-008 run once: the advisor and the scenario's router command.
- A scenario that dispatches no bot executor runs once on the stub path.
- A scenario with a `VARIANT`, `EXECUTOR` or External block runs its stub and its external variant.
- BOT-087 and BOT-088 are live conversations only, so they run once on `pi`.
- Every other scenario that dispatches a bot runs on the stub, then on an adapted copy of its block where each `cli-codex` bot declares `cli-pi` on `glm-5.3-flash` with `sandbox: read-only` and the operator's pi login is linked into the world home. Expected lines that only the stub can produce are judged N/A in that run.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`tmux`, `node`, `git`, `cargo`, the `pi` CLI logged in to llmgateway, the `vibe` CLI with its Mistral key in the keychain, and `vibe-worker.sh` from the lane state folder. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a scenario correction turns out wrong. Revert that commit; the evidence commits only add files under this child.
<!-- /ANCHOR:rollback -->

---
