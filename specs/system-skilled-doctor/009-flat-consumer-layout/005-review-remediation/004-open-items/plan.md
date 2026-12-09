---
title: "Implementation Plan: Phase 4: open-items"
description: "Redirect the self-check gateway call's stdin and prove two rows land, author the SKD-015 repository-root stage scenario through sk-doc's playbook contract, and tune the advisor so staged re-pin requests reach system-skilled-doctor while sk-git keeps its own."
trigger_phrases:
  - "open items plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: open-items

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | YAML workflow with bash blocks, TypeScript vitest, Markdown, JSON |
| **Framework** | vitest 4 in `system-deep-loop/runtime` |
| **Storage** | The skill advisor's graph and boost tables |
| **Testing** | `npx vitest run`, `validate-playbook-package.cjs`, `run-probes.cjs` |

### Overview
Three independent items. The deep-review self-check loop gets `</dev/null` on its gateway call, a vitest that runs the block with two rows, and a regenerated compiled contract. Scenario `SKD-015` is authored from sk-doc's snippet template and indexed in four places. The advisor is tuned through `/doctor:skill-advisor tune`, and the repin route gains staged and repository-root phrases, so seven re-pin probes reach system-skilled-doctor and five sk-git controls stay with sk-git.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] The bookkeeping vitest prints 3 passed, the playbook validator prints `scenarios=81 ... violations=0`, and the probe files print `pass=7 fail=0` and `pass=5 fail=0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Three separate fixes.

### Key Components
- **Self-check block in `deep-review.yaml`** (`:2208-2225`): the gateway call reads `/dev/null`, so the heredoc feeds only `read`.
- **`deep-review-bookkeeping-emission.vitest.ts`**: the new test lifts the block out of the YAML, fills its placeholders, runs it with bash in a scratch folder whose `scripts/append-mode-event.cjs` stub reads stdin and logs each call, and expects two calls. `scratch/selfcheck-loop-probe.cjs` is the working model.
- **`overlays/repository-root-repin-stage.md`**: scenario `SKD-015`, built from `assets/manual-testing-playbook-snippet-template.md` of `sk-create-manual-testing-playbook` and modelled on `SKD-014`. It stages a re-pin of a tree that holds `.git`, a project folder and an overlay folder with a `repin-runs/` record, and checks the stage copies none of them.
- **Advisor vocabulary**: the repin route's `trigger_phrases` in `_routes.yaml` feed the `command-doctor-overlay-repin` row through `derive-command-bridges.cjs`, and `tune` proposes `graph-metadata.json` triggers and boost-table entries for the skill.

### Data Flow
The self-check block reads its rows from the heredoc and hands each to the gateway, which appends to the ledger. The advisor reads trigger phrases and boosts at rebuild and scores each prompt against them.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reruns the stdin probe, the playbook validator and both probe files. Implementation fixes the loop with its test first, authors and indexes `SKD-015`, then tunes the routing with the operator's approvals. Verification reruns every baseline, the drift checks and the advisor suite. The ordered tasks are in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The self-check vitest is written first and must fail with one call on the unchanged YAML. The playbook validator and the two probe files have baselines recorded in `spec.md`, and each must move to its target: 81 scenarios with 0 violations, `pass=7` and `pass=5`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The D-2 item needs the operator at each `tune` phase boundary. Restraint pass: one new file, the `SKD-015` scenario, which B-2 asks for and nothing else provides. The loop test extends the existing bookkeeping vitest rather than adding a file.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a self-check run fails at the gateway, the playbook validator fails, or a control probe leaves sk-git. Revert the commit that holds the item, then rerun `/doctor:skill-advisor rebuild` when the routing item is the one reverted. `tune` also writes its own rollback script before its first write.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

No Planning Packet covers these items. The stdin bug comes from the review report's process deviations, and B-2 and D-2 from the alignment run's report.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `deep-review.yaml:2212-2223` | Self-check adjudication loop | Update one line | New vitest, `scratch/selfcheck-loop-probe.cjs` |
| `deep-research.yaml`, the rest of `.skilled/commands/deep` | Other deep workflows | Unchanged, no such loop | `rg -n -e "while read" -e "while IFS" .skilled/commands/deep` prints one line |
| `compiled/deep-review.contract.markdown` | Generated contract with source digests | Regenerate | `check-contract-drift.cjs` |
| `manual-testing-playbook.md:121`, `:244-250`, `:410`, `:512` | Index, scenario sections, range, coverage | Update | `validate-playbook-package.cjs` |
| `README.md:163`, `doctor-commands/README.md:44` | The two stated SKD ranges | Update | `rg -n "SKD-015"` |
| `_routes.yaml:713-716` | Repin route trigger phrases | Update | Probe files, `derive-command-bridges.cjs --check` |
| `command-bridges.generated.json` | Generated command rows | Regenerate | `derive-command-bridges.cjs --check` prints no change |
| `system-skilled-doctor/graph-metadata.json`, advisor boost tables | Skill triggers and boosts | Update as `tune` proposes | Advisor suite inside `tune` |
| `doctor-overlay-contract.test.cjs:115-117` | Pins the repin route's flags and one phrase | Unchanged, must still pass | The overlay suite |

Matrix axes for routing: wording (re-pin, repin, move to a newer commit), stage cue (stage, staged plan, none), location cue (repository root, repo root, vendored copy), and the git-only controls (commit, worktree, push, rebase, stage files). Each probe file row covers one cell.
<!-- /ANCHOR:affected-surfaces -->

---
