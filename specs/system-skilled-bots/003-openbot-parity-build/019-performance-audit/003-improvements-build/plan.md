---
title: "Implementation Plan: Phase 19.3: improvements-build"
description: "Builds each PF row the operator approved, one Vibe worker per file and one test per row, then re-runs each row's harness case and shows it better than 002's re-measure past the noise margin, with 001's baseline kept beside it, before one review and the merge."
trigger_phrases:
  - "performance improvements plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 19.3: improvements-build

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript on Node for the runtime, Rust for the `bots-ui` crate, 001's Node harness |
| **Framework** | Vitest and cargo test, the unit brief's Vibe workers |
| **Storage** | The product files each row names, `scratch/` for the after run, `evidence/` for the review |
| **Testing** | One test per row, the after run, `npm test`, `npm run typecheck` and `cargo test --frozen` through the suite lock, `validate.sh --strict` |

### Overview
This phase builds only the rows 002 ranks and the operator approves. Each row ships with a test named after it, and each one is measured before and after with the same harness case, so a merge rests on a number rather than on belief. The proof is `scratch/after.md`, a Verdict of `better` on every approved row and one review pass over the phase diff.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] 002 closed with `Final verdict: PASS` and an `Approved rows:` line, checked by `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/peer-review.md` printing `1` and `rg -c '^Approved rows: ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md` printing `1`
- [ ] 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up merged into `system-skilled-bots`
- [ ] The unit's worktree holds that head, so no file is shared with a unit in flight

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`, or `Waived` against `ADR-001` when the operator approved no row
- [ ] Every Verdict in the Approved rows table reads `better`
- [ ] `npm test`, `npm run typecheck` and `cargo test --frozen` pass, each full suite through the suite lock
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build --strict` prints `RESULT: PASSED`
- [ ] One review pass is recorded in `evidence/review.md` as `fable | medium | pass`, or `opus | high | pass` when Fable is out (Q049), with no open fail
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Approve, build one row at a time per file, measure after, review

### Key Components
- **The unit orchestrator**: reads 002's `Approved rows:` line, fills the Approved rows table and the build tasks, writes one brief per file, keeps at most 4 workers live, runs the after measurement and the gates, then fills After median and Verdict
- **The Vibe `deepseek-flash` workers**: run through `vibe-worker.sh`, at most 4 at once, one change per brief and no two live workers on one file. The fallback is cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin
- **001's harness**: `measure.mjs` and its case table, which produced the baseline and now produces the after run on the same case ids
- **The reviewer**: one Fable 5.2 medium pass over the phase diff, or Opus 5.5 high when Fable is out (Q049), which writes only `evidence/review.md`

### Data Flow
T001 reads 002's `Approved rows:` line and fills the Approved rows table in `spec.md`, with the baseline median from `001-measure-and-audit/scratch/baseline.md` and the re-measure median from `002-synthesis/scratch/remeasure.md`. T002 adds one build task per row to `tasks.md` from the row's plan seed. Z1 then builds each row, one brief per file, at most 4 workers at once, and each brief carries the file, the edit, the test named after the row and its verify command. When the build is green, the orchestrator runs each row's harness case and every case its files touch three times into `scratch/after.jsonl`, and the report writes `scratch/after.md`. Z2 reviews the phase diff once, Z3 fixes each finding with a re-review per fix commit and Z4 fills After median and Verdict, ticks the tasks, marks the acceptance rows and closes the packet.

### Build waves

| Wave | What | Executor |
|------|------|----------|
| Z1 | Build the approved rows, one brief per file, at most 4 workers | Vibe |
| Z2 | One review of the phase diff | Fable 5.2 medium, or Opus 5.5 high when Fable is out (Q049) |
| Z3 | Fix each review finding | Vibe, with an Opus 5.5 high re-review per fix commit |
| Z4 | The after run, the gates, the ticks, the Met rows and the close | Vibe workers for every doc write and the orchestrator for the commands |

### Worker brief rules

Every brief carries these rules, and the orchestrator refuses a brief that breaks one.

- One change per brief, and the brief names the file, the edit, the test named after the row and its verify command.
- The worker reads the file before it edits.
- No em dash in any file the worker writes.
- No spec path, packet number or task id in a code comment.
- No dispatch of another CLI or agent.
- No commit.
- Every full suite runs through the suite lock.
- No real `launchctl`, `brew`, network or keychain call in a test.

### The after measurement

Every case an approved row names, and every case its files touch, runs three times from the repository root.

```bash
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case <id> --runs 3 --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch --name after
node specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --report --out specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/scratch --name after
```

The first command appends one JSON line per run and metric to `scratch/after.jsonl`. The second writes `scratch/after.md` in the harness table format. T-close then fills After median and Verdict from `scratch/after.md`.

Verdict is `better` when the after median beats 002's re-measure median in the metric's direction, where lower is better for time, RSS, CPU and wake-ups, by more than the larger max-minus-min spread of the two sets, with both taken at a 1-minute load within 2.0 of each other. Otherwise it reads `not better`, except the `waived` row below. When the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head in a detached worktree beside the after run, and records both under `### Verdicts`, the re-run in the row's Re-measure columns and the after run in its After columns. The re-run, with the variables `tasks.md` exports: from the repository root, `R0=$PWD; T=$(mktemp -d)/base; git worktree add --detach "$T" <002 head> && git -C "$R0" ls-files -o -i --exclude-standard --directory | rg '(^|/)node_modules/$' | while read -r d; do d=${d%/}; [ -d "$T/$(dirname "$d")" ] && ln -s "$R0/$d" "$T/$d"; done`. For a screen case, `bash $L "$T" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. Then, for attempt n, `(cd "$T" && node $H/measure.mjs --case <id> --runs 3 --out "$R0/$C/scratch" --name rerun-n)` and `node $H/measure.mjs --case <id> --runs 3 --out $C/scratch --name after-n` back to back, then `node $H/measure.mjs --report --out $C/scratch` with `--name rerun-n` and with `--name after-n`. The row's Re-measure columns come from `rerun-n.md` and its After columns from `after-n.md`, and finally `git worktree remove --force "$T"`. If the two loads still differ by more than 2.0 after a second attempt, that row's Verdict reads `waived` in the Approved rows table and under `### Verdicts`, against an ADR in `decision-record.md` that names its id and records both loads. The Baseline median column stays in the table as the record of where 001 started. T004 writes each row's medians, margin and loads under `### Verdicts` in `implementation-summary.md`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

T002 fills this from each approved row's plan seed: the files it touches, the callers it changes and the contract pages it reads. No surface is named before the operator approves rows.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks the gates and fills the Approved rows table and the build tasks. Build runs Z1. Verify runs the after measurement, the gates, Z2 and Z3. Close runs Z4.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | One test per row, named after it | Vitest in the runtime, cargo test in the crate |
| Integration | The after run of each row's harness case, better than 002's re-measure past the noise margin, with 001's baseline kept beside it | `measure.mjs` with `--runs 3` |
| Suite | `npm test`, `npm run typecheck` and `cargo test --frozen`, each full suite through the suite lock | The suite lock |
| Manual | The reviewer reads the diff | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 002 closed with approved rows | Internal | Red until 002 closes | No row to build, so the phase does not start |
| Every 018 code unit merged | Internal | Red until they merge | A shared file with a unit in flight, so the first write waits |
| 001's harness | Internal | Red until 001 closes | No case to run, so no after median and no Verdict |
| The suite lock | Internal | Green | No full suite runs, so the gates cannot pass |
| Vibe and its fallbacks | External | Green | No worker builds a row |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a row that does not read `better`, a failed gate or a failed review.
- **Procedure**: revert that row's commit with `git revert`, record it in `implementation-summary.md` and either rework it in a new brief or close its row `Waived` against an ADR the operator approves.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Build ──► Verify ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 002 closed with its approved rows and every 018 code unit merged | Build |
| Build | Setup | Verify |
| Verify | Build | Close |
| Close | Verify | The merge into `system-skilled-bots` |
<!-- /ANCHOR:phase-deps -->

---
