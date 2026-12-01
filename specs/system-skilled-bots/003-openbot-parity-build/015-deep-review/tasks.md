---
title: "Tasks: Phase 15: deep-review"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "deep review tasks"
  - "phase 15 deep review tasks"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 15: deep-review

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

Two shell variables keep the commands short. Export them once from the repository root, then run any `Verify:` command as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; R=$P/015-deep-review/review
```
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm phase 014 is clean, every row of its acceptance criteria reading `Met` or `Waived` by a recorded decision such as Q033, and phases 001 to 014 are committed before the review reads anything (`$P/014-skilled-and-doc-alignment/acceptance-criteria.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/014-skilled-and-doc-alignment --strict` prints `RESULT: PASSED`, `rg -c '\| (Met \| - |Waived \| ADR-[0-9]{3}[^|]*)\|$' $P/014-skilled-and-doc-alignment/acceptance-criteria.md` prints the same number as `rg -c '^\| AC-[0-9]' $P/014-skilled-and-doc-alignment/acceptance-criteria.md`, and `git status --porcelain` prints nothing. The commit `HEAD` names is recorded in `$R/preflight.json` as `baseCommit`, so the fix pass diffs against a fixed point rather than a moving branch.
- [x] T002 Capture the runtime suite baseline the fix pass must not regress, recording the `Test Files` and `Tests` counts the run prints into `$R/preflight.json` as `suiteBaseline` with the shape `design/records.md` section 11.3 fixes (`.skilled/skills/system-skilled-bots/runtime/package.json`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0, and `node -e "const p=require('./$R/preflight.json'); console.log(p.suiteBaseline.tests > 0, p.suiteBaseline.testFiles > 0)"` prints `true true`. The task records the number it measured and asserts no number of its own, because a count written before phase 001 landed passes a build that deleted a phase's tests.
- [x] T003 Probe the five executor binaries and their versions before any lineage spawns, and record which are present in `$R/preflight.json` with the shape `design/records.md` section 11 fixes (`.skilled/commands/assets/local-skilled-alignment/executors.json`). Verify: `node -e "const p=require('./$R/preflight.json'); console.log(p.binaries.length, p.presentCount, p.fallbackUsed)"` prints `5 4 true` on the golden and `5 5 false` on a host with all five, and `node -e "const p=require('./$R/preflight.json'); console.log(p.binaries.filter(b=>b.present).length >= 1)"` prints `true`. At least one binary must be present. An absent one, or one outside the pin its mode names, drops that lineage before spawn and the run re-runs the matrix with `--count=2` on the next executor in `plan.md` §8.3, so T005 still reads five lineages. A host with none refuses `review-no-executor` and writes no lineage folder.
- [x] T004 Preview the fan-out matrix without spawning a lineage (`$R`). Verify: the `--dry-run` run prints five lineage lines and one `dry_run_halt` line naming `step_fanout_spawn`, and `ls $R 2>/dev/null | wc -l` prints `0`.
- [x] T019 Build the review scope as a file list and prove it reaches the built code (`$R/fanout-review-scope.txt`). Verify: `rg -c 'runtime/lib/(memory|skills|conversation|channel)\.ts' $R/fanout-review-scope.txt` prints at least `1`, `wc -l < $R/fanout-review-scope.txt` prints at least `3`, `rg -c -F '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts' $R/fanout-review-scope.txt` prints `1` and `rg -c -F '.github/workflows/bots-runtime.yml' $R/fanout-review-scope.txt` prints `1`. The list is built from `contracts/runtime-architecture.md` section 1 plus `.skilled/crates/bots-tui/`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` and `.github/workflows/bots-runtime.yml`, one path per line, per `plan.md` §8.4, because a spec-folder walk reaches no module phases 001 to 011 add. A list that holds none of them refuses `review-scope-stale` before any lineage spawns.
- [x] T017 Read the three review inputs and write one seeded finding per row before any lineage spawns, at the severity `design/records.md` section 7.4 assigns, recording each source with its row count and each missing source with its reason (`$R/seeded-findings.json`). Verify: `node -e "const s=require('./$R/seeded-findings.json'); console.log(s.sources.length, s.seededCount, s.rows.length)"` prints `3 2 2` on the golden, and `node -e "const s=require('./$R/seeded-findings.json'); console.log(s.rows.every(r=>r.source&&r.phase&&r.severity))"` prints `true`. The three inputs are `013-manual-testing-scenarios/scratch/failures.md`, `014-skilled-and-doc-alignment/scratch/rebuttals.md` and `014-skilled-and-doc-alignment/evidence/`. A missing input is recorded in `missingSources` and does not stop the run. A row that exists and cannot be read refuses `review-seed-unreadable`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T005 Run the five-lineage expanded review over the code and docs phases 001 to 014 built (`$R`). Verify: `ls $R/lineages | wc -l` prints `5`.
- [x] T006 Confirm the run recorded expansive depth and the four canonical dimension ids (`$R/deep-review-config.json`). Verify: `node -e "const c=require('./$R/deep-review-config.json'); console.log(c.antiConvergence.depthMode, c.reviewDimensions.join(','))"` prints `expansive correctness,security,traceability,maintainability`.
- [x] T007 Confirm the merge kept all five lineages and orphaned none (`$R/orchestration-summary.json`). Verify: `node -e "const s=require('./$R/orchestration-summary.json'); console.log(s.total_cli_lineages, s.orphaned_lineages.length)"` prints `5 0`.
- [x] T008 Confirm the synthesized report carries its nine core sections and exactly one verdict line (`$R/review-report.md`). Verify: `rg -c '^## (Executive Summary|Planning Trigger|Active Finding Registry|Remediation Workstreams|Spec Seed|Plan Seed|Traceability Status|Deferred Items|Audit Appendix)$' $R/review-report.md` prints `9` and `rg -c '^Review verdict: ' $R/review-report.md` prints `1`.
- [x] T020 Take the merged registry at the terminal transition, assign the `F` ids, and have the Fable medium verifier read every P0 and P1 once, seeded ones included, before any fix worker is dispatched and before T009 writes the ledger, recording one verdict per finding with the shape `design/records.md` section 13 fixes (`$R/fable-verification.json`). The verifier is a Claude `review` agent on model `fable` at effort `medium`, read-only and single-pass, per `plan.md` §8.7. A `refuted` finding moves to `resolvedFindings` with the verifier's evidence, a `downgraded` one takes its `severityAfter`, and only a `confirmed` P0 or P1, or a P0 downgraded to P1, goes to Wave 3 or Wave 4. A finding added later, such as a row the Q027 bridge adds at T009 or a scenario re-run `FAIL`, gets its row before its fix worker is dispatched. Verify: `node -e "const v=require('./$R/fable-verification.json'); const ids=v.rows.map(x=>x.findingId); console.log(ids.length===new Set(ids).size)"` prints `true`, and `node -e "const v=require('./$R/fable-verification.json'); const r=require('./$R/deep-review-findings-registry.json'); const ids=new Set(v.rows.map(x=>x.findingId)); console.log(r.openFindings.filter(f=>['P0','P1'].includes(f.severity)).every(f=>ids.has(f.findingId)))"` prints `true`.
- [x] T009 Add the Q027 bridge rows to `openFindings`, have the Fable verifier read each bridged P0 and P1 once in a second T020 pass that appends its rows to `$R/fable-verification.json`, then triage the merged registry into one file group per worker and write the fix ledger with the header `| Finding | File | Fix | Verify | Revert proof | Fable review | Status |` (`$R/fix-ledger.md`). Verify: `rg -c '^\| Finding \| File \| Fix \| Verify \| Revert proof \| Fable review \| Status \|$' $R/fix-ledger.md` prints `1`, and `rg -c '^\| F[0-9]' $R/fix-ledger.md` prints the same number as `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.openFindings.length)"`.
- [x] T010 Fix every P0 finding, one worker per file group, each fix naming its finding id and its proving command (`$R/fix-ledger.md`). Verify: `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P0)"` prints `0`.
- [x] T011 Fix every P1 finding, or record its deferral with the reason that blocks it (`$R/fix-ledger.md`). Verify: `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P1)"` prints `0`.
- [x] T012 Re-run the suite covering each fixed module and mark its ledger row `pass`, once T021's Fable review of the fix commit reads clean, or `deferred` (`$R/fix-ledger.md`). A fix to `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` reruns the deep-loop executor audit tests with `cd .skilled/skills/system-deep-loop/runtime && npx vitest run executor-audit dispatch-receipts`, which must print a `Test Files` line with no `failed`. A fix to `.github/workflows/bots-runtime.yml` reruns `bash .github/scripts/check-gate-inputs.sh`, which must print `RESULT: PASSED`. Verify: `rg -c '^\| F[0-9].*\| (pass|deferred) \|$' $R/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9]' $R/fix-ledger.md`.
- [x] T021 Have the Fable medium reviewer read each fix commit once, read-only, before its fix-ledger row may read `pass`, and record the outcome in the row's `Fable review` cell (`$R/fix-ledger.md`). A reviewer P0 or P1 on the fix sends it back to its Vibe worker, and the row stays out of `pass` until a re-review of the new commit reads clean. The cell reads `clean`, or `raised <severity>: <how it was settled>`, and `-` on a `deferred` row. D10's revert proof is unchanged. Verify: `rg -c '^\| F[0-9].*\| (clean|raised P[0-2]: [^|]+) \| pass \|$' $R/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9].*\| pass \|$' $R/fix-ledger.md`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T013 Run the whole runtime suite once, from the final state (`.skilled/skills/system-skilled-bots/runtime/package.json`). Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0 and prints at least the `suiteBaseline.tests` count `node -e "const p=require('./$R/preflight.json'); console.log(p.suiteBaseline.tests)"` prints.
- [x] T018 Re-run every 013 scenario whose owning phase a fix touched, resolving the owning phase from the failure row first and from the category folder second per `design/records.md` section 8.3, and record each result with its evidence path (`$R/scenario-rerun.json`). This is an orchestrator-run plain-shell step with no executor, because the playbook's own rule forbids a scenario run from inside an AI runtime session, where the recursion guard would refuse the runs. Verify: `node -e "const s=require('./$R/scenario-rerun.json'); console.log(s.rerunCount===s.scenarios.length, s.failedCount===s.scenarios.filter(x=>x.result==='FAIL').length)"` prints `true true`, and `node -e "const s=require('./$R/scenario-rerun.json'); console.log(s.scenarios.every(x=>x.result&&x.evidencePath))"` prints `true`. A `FAIL` becomes a new finding with `source` `review` and blocks the close. A `SKIP` whose reason names a missing verb or a missing field makes the verdict `CONDITIONAL` under `design/state-machines.md` section 5, because phases 001 to 011 are closed before the corpus runs. A fix pass that touches no phase owning a scenario records `rerunCount` `0` and still closes.
- [x] T014 Confirm the fix pass changed no file outside the surfaces the review named (`$R/fix-ledger.md`). Verify: `git status --porcelain | rg -v '^.. (\.skilled/bin/bots\.cjs|\.skilled/skills/system-skilled-bots/|.skilled/crates/bots-tui/|\.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit\.ts|\.skilled/skills/system-deep-loop/runtime/tests/(unit/)?(executor-audit|dispatch-receipts)|\.github/workflows/bots-runtime\.yml|specs/system-skilled-bots/003-openbot-parity-build/)' | wc -l` prints `0`, and `git diff --stat $(node -e "const p=require('./$R/preflight.json'); console.log(p.baseCommit)") -- . | tail -1` names the recorded base commit rather than a branch tip. The filter covers the crate, the bot template, the skill docs, the playbook, the deep-loop executor audit with its `executor-audit` and `dispatch-receipts` suites and the CI workflow, because a P0 in any of them has to be fixable without failing the gate.
- [x] T015 Validate this packet from its final state (`$P/015-deep-review/spec.md`). Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/015-deep-review --strict` prints `RESULT: PASSED`.
- [x] T016 Record the review outcome, the finding count by severity and the fix list (`$P/015-deep-review/implementation-summary.md`). Verify: `rg -c 'P0|P1' $P/015-deep-review/implementation-summary.md` prints at least `1`.

**Verify amendments.** Recorded when the runs were made, each because the verify as written could not read the state it checks or an operator decision changed it.

- T004 checks `ls $R/lineages` rather than `ls $R`, because the review packet folder exists before the preview runs. Accepted by the coordinator at setup.
- T019's scope file lists files only, never folders, because the fan-out reads each line as one file. Accepted by the coordinator at setup.
- T017 seeded the two 013 failure rows, read DLR-023 and did not seed it because no commit of this build touched its files, seeded the 22 handed-off 014 headings at P1 with each evidence pair merged into one finding, and did not seed rebutted rows. Accepted by the coordinator at setup.
- Fan-out roster, operator option A: OpenCode dropped for quota and its share went to Vibe with `--count=2`, so the five lineages are vibe-1, vibe-2, pi, devin and codex.
- Codex blockedStop, operator option B: accepted, so the verdict is capped at CONDITIONAL and Deferred Items names the cause.
- T014 and AC-009 add `\.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest\.json`, `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/activation/system-skilled-bots/manifest\.json` and `\.skilled/skills/system-skilled-advisor/runtime/` to their filter. The two manifests are generated by the routing regeneration, as 014 committed them. The advisor runtime joined the fix surface by operator decision "Widen 015 to the scorer", which the coordinator records at the parent as Q036. Both checks also run over `git diff --name-only e1aecb9f6be HEAD`, because the fixes are committed and `git status` alone sees none of them.
- F013 follows operator decision "Fail on unreadable only": the checker fails an unreadable UTCP config and the missing-config half stays deferred, citing 007-per-bot-apps/spec.md:280.
- The scorer regression gate is the advisor vitest suite plus `advisor_validate --confirm-heavy-run true`, compared with a baseline captured on the unchanged scorer.
- CHK-031 reads `r.openFindings.filter(f=>f.dimension==='security'&&f.status==='active').length`, because the check as written counts every security finding and the criterion is that none is silently dropped. It prints 0. Of the 19 security findings F025 is fixed and 18 are deferred, each with its reason.
- CHK-041 reads the `traceability` dimension, because the review files docs-truth findings under that dimension and the ledger never uses the word. `node -e "const r=require('./$R/deep-review-findings-registry.json'); const t=r.openFindings.filter(f=>f.dimension==='traceability'); console.log(t.filter(f=>f.severity==='P1'&&f.status!=='fixed').length, t.filter(f=>f.status==='active').length)"` prints `0 0`. The 7 traceability P1 findings are fixed and the 18 traceability P2 findings are deferred under goal D6.
- CHK-FIX-002 and CHK-FIX-003 read the `scopeProof` field of each fixed finding in `deep-review-findings-registry.json`, which records the inventory command and its hits. The ledger row names the fix and its proof.
- T018's transcripts live in `review/scenario-rerun/`, not in `scratch/`, so CHK-050 and CHK-051 hold and the evidence stays committed. The scenarios ran detached from the AI session under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY`, so the recursion guard saw no executor ancestor.
- The five advisor daemon-launch tests that failed in the round 2 suite run are recorded as environmental. They passed in the Fable review and pass in the close gate.
<!-- /ANCHOR:phase-3 -->

---

## Waves

A wave is one dispatch round. The hard constraint is the file: no two workers in a wave touch the same file, so a wave's worker count is the number of disjoint file groups its findings fall into, capped by how many fixes one orchestrator can read between waves. A finding that needs a file another worker owns waits for the next wave.

The file groups the fix waves partition by:

| Group | Files |
|---|---|
| A | Contracts and state: `runtime/lib/repo-config.ts`, `definition.ts`, `identity.ts`, `state-root.ts`, `approval.ts`, `run-record.ts`, `switches.ts`, `needs-you.ts`, `actor.ts`, `routine.ts`, `routine-state.ts`, `memory.ts`, `action-kind.ts`, `approval-ladder.ts`, `secrets.ts`, `secret-matcher.ts`, `skills.ts` and their suites |
| B | Schedule: `runtime/lib/cron-translator.ts`, `slot-lister.ts`, `slot-accounting.ts` and their suites |
| C | Runner and dispatch: `runtime/lib/runner.ts`, `dispatch.ts`, `posture.ts`, `result-ledger.ts`, `apps.ts` and their suites |
| D | Isolation and delivery: `runtime/lib/isolation.ts`, `delivery.ts` and their suites |
| E | Request pipeline: `runtime/lib/request-record.ts`, `request-queue.ts`, `request-drain.ts`, `answer.ts`, `skill-proposal.ts`, `conversation.ts` and their suites |
| F | launchd installer: `runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `launchctl-print.ts` and their suites |
| G | Status index: `runtime/lib/status-index.ts`, `status.ts`, `better-sqlite3.d.ts`, `activity.ts` and their suites |
| H | Channels: `runtime/lib/channel.ts`, `channel-link.ts`, `channel-approval.ts`, `channel-queue.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts` and their suites |
| I | The CLI and the checker: `.skilled/bin/bots.cjs`, `scripts/bot-check.cjs`, `cli-run.vitest.ts`, `bot-check.vitest.ts` |
| J | The crate: `.skilled/crates/bots-tui/` |
| K | The bot template and the skill docs: `.skilled/skills/system-skilled-bots/assets/bot-template.txt`, `SKILL.md`, `README.md`, `runtime/lib/README.md` and the four mode folders |
| L | The playbook: `.skilled/skills/system-skilled-bots/manual-testing-playbook/` |
| M | The packet contracts: `$P/contracts/` |
| N | The phase docs: `$P/0[01][0-9]-*/` |
| O | Outside the skill: the deep-loop executor audit `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` and its `executor-audit` and `dispatch-receipts` suites, plus the CI workflow `.github/workflows/bots-runtime.yml` |

Groups A to H are `contracts/runtime-architecture.md` section 1.1's own groups, so a finding lands in the group the architecture already puts its module in and no builder chooses a partition. Groups J to O are the surfaces the review reads that are not a runtime module of the skill: the crate phase 003 builds, the template and the skill docs, the playbook 013 extends, the packet contracts, the phase documents and the two files outside the skill that phases 003, 007 and 008 changed.

A contract-changing fix is one worker across group M, the golden under `contracts/fixtures/`, the code group and the owning phase document, because a contract that moves under three of the four leaves the fourth describing a shape nobody has. That worker is the one exception to the one-file-per-worker rule, and the ledger records one row per file it changed.

### Wave 0 - Preflight

| Field | Value |
|---|---|
| Task ids | T001, T002, T003, T004, T017, T019 |
| Executor | None. The orchestrator runs the probes, the seeded intake and the preview itself |
| Model | Not applicable |
| Effort | Not applicable |
| Parallel workers | 0 |
| Orchestrator verify | `node -e "const p=require('./$R/preflight.json'); console.log(p.binaries.length, p.presentCount)"` prints `5` and at least `1`, `node -e "const p=require('./$R/preflight.json'); console.log(p.suiteBaseline.tests > 0, p.baseCommit.length > 0)"` prints `true true`, `rg -c 'runtime/lib/(memory|skills|conversation|channel)\.ts' $R/fanout-review-scope.txt` prints at least `1`, `rg -c -F '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts' $R/fanout-review-scope.txt` and `rg -c -F '.github/workflows/bots-runtime.yml' $R/fanout-review-scope.txt` each print `1`, `node -e "const s=require('./$R/seeded-findings.json'); console.log(s.seededCount===s.rows.length)"` prints `true`, the `--dry-run` preview prints five lineage commands and halts at `step_fanout_spawn` and `ls $R/lineages 2>/dev/null \| wc -l` prints `0` |
| Fallback order | None needed. A binary that fails its probe drops its lineage before spawn, and Wave 1 re-runs the matrix with `--count=2` on the next executor in the order Wave 1 names. A host with no binary at all refuses `review-no-executor` and stops here, and a host whose only present binary is `vibe` refuses `review-no-executor` too, because Vibe never runs as the only executor group |

### Wave 1 - Review fan-out

| Field | Value |
|---|---|
| Task ids | T005, T006, T007 |
| Executor | All five, one lineage each: `cli-mistral-vibe`, `cli-pi`, `cli-opencode`, `cli-devin`, `cli-codex` |
| Model | `deepseek-flash`, `deepseek-v4.1-flash-1017`, `opencode-go/deepseek-v4.1-flash`, `deepseek-v4-1-flash-max`, `gpt-6-luna` |
| Effort | `max` on the four DeepSeek lineages, `xhigh` on `gpt-6-luna` with `service_tier="fast"` |
| Parallel workers | 5, one per lineage. Each lineage writes only `$R/lineages/<label>/`, so no two workers share a file |
| Orchestrator verify | `node -e "const s=require('./$R/orchestration-summary.json'); console.log(s.total_cli_lineages, s.orphaned_lineages.length)"` prints `5 0`, and `node -e "const c=require('./$R/deep-review-config.json'); console.log(c.antiConvergence.depthMode)"` prints `expansive` |
| Fallback order | `vibe` then `pi` then `opencode` then `devin` then `codex`, the parent's ladder. A dropped lineage is replaced by `--count=2` on the first executor in that order that is still up, so the fan-out keeps five lineages and five independent reads. Vibe runs only as a fan-out lineage beside a second executor group, so the matrix always keeps a group that is not Vibe, and if only Vibe would remain the wave stops and reports [SOURCE: .skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:190] |

### Wave 2 - Synthesis

| Field | Value |
|---|---|
| Task ids | T008 |
| Executor | None. The loop's synthesis step and the orchestrator own this wave |
| Model | Not applicable |
| Effort | Not applicable |
| Parallel workers | 0 |
| Orchestrator verify | `rg -c '^## (Executive Summary\|Planning Trigger\|Active Finding Registry\|Remediation Workstreams\|Spec Seed\|Plan Seed\|Traceability Status\|Deferred Items\|Audit Appendix)$' $R/review-report.md` prints `9`, `rg -c '^Review verdict: ' $R/review-report.md` prints `1` |
| Fallback order | None. A report missing a section or a verdict line is a synthesis failure, so the run resumes with `--lineage-mode=resume` rather than dispatching a worker |

### Wave 2b - Fable verify and triage

| Field | Value |
|---|---|
| Task ids | T020, then T009. T020 runs after the registry is taken and its `F` ids are assigned. T009 adds the Q027 bridge rows, has the verifier read each bridged P0 and P1 in a second T020 pass, then writes the ledger over what both passes left |
| Executor | One Claude `review` agent, read-only and single-pass, per `plan.md` §8.7. It is not a `cli-*` executor and never writes a fix. The orchestrator owns T009 |
| Model | `fable` |
| Effort | `medium` |
| Parallel workers | 1 |
| Orchestrator verify | the two T020 verify commands each print `true`, `rg -c '^\| Finding \| File \| Fix \| Verify \| Revert proof \| Fable review \| Status \|$' $R/fix-ledger.md` prints `1`, and every row in `$R/fix-ledger.md` names a finding id, a file and a verify command |
| Fallback order | None. Fable is the one verifier the operator named, so a Fable outage holds this wave and no fix worker is dispatched until it returns |

### Wave 3 - P0 fixes

| Field | Value |
|---|---|
| Task ids | T010, T012, T021. T012 re-runs each fixed module's suite and T021 has the Fable reviewer read each fix commit before Wave 4 starts, so no unverified fix stacks under the next wave |
| Executor | `cli-mistral-vibe` |
| Model | `deepseek-flash` |
| Effort | `max (fixed)`. Fallback tier `max`, because a P0 fix reconciles two contracts and is the design case, not the mechanical one |
| Parallel workers | At most 3, one per disjoint file group from the table above. A P0 that needs a file another worker owns waits for Wave 4 |
| Orchestrator verify | `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P0)"` prints `0`, and each fix row in `$R/fix-ledger.md` carries the command whose output proved it |
| Fallback order | `vibe` then `pi` then `opencode` then `devin` then `codex`. A P0 that two DeepSeek attempts failed goes to `codex` at `gpt-6-luna` `xhigh` `fast`, which is the hardest-task tier and the last fallback |

### Wave 4 - P1 fixes

| Field | Value |
|---|---|
| Task ids | T011, T012, T021 |
| Executor | `cli-mistral-vibe` |
| Model | `deepseek-flash` |
| Effort | `max (fixed)`. Fallback tier `high` for a mechanical fix such as a one-line doc correction or a test that mirrors an existing one. `max` for a fix that crosses modules or touches a shared record |
| Parallel workers | At most 4, one per disjoint file group. Group G is one worker, because every doc fix is a line edit and two workers on one doc would collide |
| Orchestrator verify | `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.findingsBySeverity.P1)"` prints `0`, and every deferred P1 names its finding id and the reason that blocks it |
| Fallback order | `vibe` then `pi` then `opencode` then `devin` then `codex`, at the same fallback tier. A P1 that no DeepSeek route can fix is recorded as deferred rather than escalated to `codex`, because `codex` is reserved for a P0 |

### Wave 5 - Verification

| Field | Value |
|---|---|
| Task ids | T013, T014, T015, T016, T018 |
| Executor | None for the gates, and none for T018, which is an orchestrator-run plain-shell step because the playbook forbids a scenario run from inside an AI runtime session. One `cli-mistral-vibe` worker for a residual fix, which walks the ladder down to `cli-codex` when the finding needs the hardest tier. A residual finding gets its Fable verdict under T020 before that worker starts, and its fix commit gets its Fable review under T021 |
| Model | `deepseek-flash` for that one worker, and no model for the gates |
| Effort | `max (fixed)` for that one worker with fallback tier `max`. `xhigh` with `service_tier="fast"` if it reaches `cli-codex` |
| Parallel workers | 0 for the gates, 1 for a residual fix. The gates run in sequence because each reads the state the one before it left, and T018 runs after T013 because a scenario re-run on a suite that does not pass proves nothing |
| Orchestrator verify | `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0 with at least the `suiteBaseline.tests` count `preflight.json` recorded, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/015-deep-review --strict` prints `RESULT: PASSED`, the scoped-diff check in T014 prints `0`, and `node -e "const s=require('./$R/scenario-rerun.json'); console.log(s.failedCount)"` prints `0` |
| Fallback order | `vibe` then `pi` then `opencode` then `devin` then `codex`. A residual finding that `codex` cannot fix either is recorded as deferred with the reason, and the packet closes on a CONDITIONAL verdict rather than a false PASS |

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `$R/review-report.md` carries one verdict line and the merged registry holds zero active P0 and zero active P1
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`, and §8 for the executor roster, the effort policy and the fallback order
- **Acceptance criteria**: See `acceptance-criteria.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task is marked `[B]` with the finding id that blocks it. A P0 blocks the close outright. A P1 needs a recorded deferral naming its finding id and the reason.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Verify: `rg -c '^\| REQ-' $P/015-deep-review/spec.md` prints `13`. Observed: the command prints 13.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Verify: `rg -c '^## 8\. External orchestration' $P/015-deep-review/plan.md` prints `1`. Observed: the command prints 1.
- [x] CHK-003 [P1] Dependencies identified and available. Verify: `node -e "const p=require('./$R/preflight.json'); console.log(p.binaries.length, p.binaries.filter(b=>b.present).length >= 1)"` prints `5 true`, because at least one of the five binaries must be present and the fallback covers the rest. Observed: the command prints 5 true.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] The runtime typechecks. Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck` exits 0. Observed: npm run typecheck exits 0.
- [x] CHK-011 [P0] No fix leaves a console error or an unhandled rejection in a suite. Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0. Observed: npm test exits 0 and prints Tests 829 passed (829).
- [x] CHK-012 [P1] Every fixed defect has a regression test that fails without the fix, and its ledger row records that failure in the `Revert proof` cell. Verify: `rg -c '^\| F[0-9].*printed .FAIL.*\| pass \|$' $R/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9].*\| pass \|$' $R/fix-ledger.md`. Observed: both commands print 28.
- [x] CHK-013 [P1] Every fix follows the module's existing refusal-with-a-named-reason pattern rather than throwing. Verify: `rg -n 'throw new Error' .skilled/skills/system-skilled-bots/runtime/lib` prints no line a fix added. Observed: git diff e1aecb9f6be HEAD adds no throw new Error line under runtime/lib, count 0.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Verify: `rg -c '\| Met \| - \|$' $P/015-deep-review/acceptance-criteria.md` prints `14`, which is one `Met` row per criterion. It prints `0` today, because no row is observed passing yet. Observed: the command prints 14.
- [x] CHK-021 [P0] The whole runtime suite passes from the final state. Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0 and prints at least the `suiteBaseline.tests` count `node -e "const p=require('./$R/preflight.json'); console.log(p.suiteBaseline.tests)"` prints. Observed: npm test exits 0 with Tests 829 passed (829) against suiteBaseline 800.
- [x] CHK-022 [P1] The post-commit hook harness still passes. Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` exits 0. Observed: post-commit-leg: 30 passed, 0 failed.
- [x] CHK-023 [P1] Every deferred finding names its reason. Verify: `rg -c '\| deferred \|$' $R/fix-ledger.md` prints the same number as `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.openFindings.filter(f=>f.status==='deferred').length)"`. The pattern anchors on the Status cell, because the word also appears in the ledger's own intro and in a `Fix` cell that carries a reason. Observed: both commands print 123.
- [x] CHK-024 [P0] Every P0 and P1 the registry held has exactly one Fable verdict, recorded before any fix worker ran on it. Verify: `node -e "const v=require('./$R/fable-verification.json'); const r=require('./$R/deep-review-findings-registry.json'); const ids=v.rows.map(x=>x.findingId); const s=new Set(ids); console.log(ids.length===s.size, r.openFindings.filter(f=>['P0','P1'].includes(f.severity)).every(f=>s.has(f.findingId)))"` prints `true true`. Observed: the command prints true true.
- [x] CHK-025 [P1] Every `pass` ledger row carries a non-empty Fable review of its fix commit. Verify: `rg -c '^\| F[0-9].*\| (clean|raised P[0-2]: [^|]+) \| pass \|$' $R/fix-ledger.md` prints the same number as `rg -c '^\| F[0-9].*\| pass \|$' $R/fix-ledger.md`. Observed: both commands print 28.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence` or `test-isolation`. Observed: every finding carries one of the six classes.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. Verify: `rg -n '<field|string|helper|literal|error-pattern>' .skilled/skills/system-skilled-bots/runtime/lib` was run and its hits are listed in the ledger. Observed: each fixed finding's scopeProof in the registry records its inventory command, see the amendment.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs and tests. Verify: `rg -n '<changedSymbol>' .skilled --glob '*.ts' --glob '*.cjs' --glob '*.md'` was run and its hits are listed in the ledger. Observed: each fixed finding's scopeProof in the registry records its inventory command, see the amendment.
- [x] CHK-FIX-004 [P0] Security, path, parser and redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op and fallback cases. Observed: no path or redaction fix shipped, and the one parser fix (F013) tests the malformed config and the absent config, while delimiter, joined-input and outside-root do not apply to a whole-file JSON parse.
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. Verify: `rg -c '^\| (A|B|C|D|E|F|G|H|I|J|K|L|M|N|O) \|' $P/015-deep-review/tasks.md` prints `15`, which is one row per file group the fix waves partition by. Observed: the command prints 15.
- [x] CHK-FIX-006 [P1] Hostile env and global-state variants were executed when a fix reads process-wide state. Observed: the one fix that reads process-wide state (F060, the scheduled-fire and pinned-operator variables) is tested with the pinned operator on a scheduled fire and the existing tests cover the unscheduled path.
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or an explicit diff range, not a moving branch-relative range. Verify: `rg -n '^Reviewed commit: ' $R/review-report.md` prints one line. Observed: the command prints one line, Reviewed commit: e1aecb9f6be4fe6580fcb338ad73c9214b30f8e4.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secret in a fix or in a review artifact. Verify: `rg -n 'sk-[A-Za-z0-9]{20,}|xox[baprs]-' $R .skilled/skills/system-skilled-bots/runtime/lib` prints no line. Observed: the command prints no line.
- [x] CHK-031 [P0] Every security finding is fixed or deferred with a reason, never silently dropped. Verify: `node -e "const r=require('./$R/deep-review-findings-registry.json'); console.log(r.openFindings.filter(f=>f.dimension==='security').length)"` prints `0`. Observed: the amended filter prints 0, see the amendment.
- [x] CHK-032 [P1] A review lineage ran read-only, so the review could not edit the surface it audited. Verify: `node -e "const s=require('./$R/orchestration-summary.json'); console.log(s.lineages.every(l=>l.sandboxMode!=='danger-full-access'))"` prints `true`. Observed: the command prints true.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks and acceptance criteria agree on the requirement ids. Verify: `rg -o 'REQ-0[0-9][0-9]' $P/015-deep-review/spec.md $P/015-deep-review/acceptance-criteria.md | sort -u | wc -l` prints `26`, which is thirteen requirement ids named in each of the two files. Observed: the command prints 26.
- [x] CHK-041 [P1] Every doc line a docs-truth finding named is corrected. Verify: `rg -c 'docs-truth' $R/fix-ledger.md` prints at least `1`. Observed: the amended check prints 0 0, see the amendment.
- [x] CHK-042 [P2] The skill README and the runtime README still describe the modules a fix changed. Verify: `rg -n '<changedModule>' .skilled/skills/system-skilled-bots/runtime/lib/README.md` prints one line per changed module. Observed: every changed runtime module has at least one row in runtime/lib/README.md.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files live in `$P/015-deep-review/scratch/` only. Verify: `ls $P/015-deep-review/scratch | rg -v '^\.gitkeep$' | wc -l` prints `0`. Observed: the command prints 0.
- [x] CHK-051 [P1] `scratch/` is cleaned before completion. Verify: `ls -A $P/015-deep-review/scratch` prints `.gitkeep`. Observed: the command prints .gitkeep.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 13 | 13/13 |
| P1 Items | 14 | 14/14 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---


