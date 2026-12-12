---
title: "Feature Specification: Phase 10: integration-polish"
description: "Close the integration gaps left around /deep:loop: a router that fails the command family's drift check, loop files that fail strict spec validation, changelog entries off their standard and a spec kit that does not name the loop files."
trigger_phrases:
  - "integration polish"
  - "phase 10 integration polish"
  - "deep loop integration gaps"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 10: integration-polish

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/673-dynamic-loop-mode` |
| **Parent Spec** | ../spec.md |
| **Phase** | 10 of 10 |
| **Predecessor** | 009-review-remediation |
| **Successor** | None |
| **Handoff Criteria** | Every acceptance row is Met, the router drift check and the loop-file probe exit 0, and the parent goal names this phase |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 10** of the dynamic loop mode packet. It audits the operator's seven integration asks against each owning standard and fixes only what fails one.

**Scope Boundary**: the gaps listed under In Scope. Each ask the audit found already done, or not required by its standard, is named under Out of Scope with its evidence. Phase 009 closed 101 of 106 review findings; this phase does not redo them.

**Dependencies**:
- The sk-create-command, sk-create-changelog and parent-hub routing standards, read at the paths cited below
- The generator and check scripts named in `plan.md`, which this phase runs and never edits

**Deliverables**:
- A `/deep:loop` router with an input gate and the presentation asset its family contract requires
- A loop contract and workflow that write `loop.md` so strict spec validation accepts its packet
- Changelog entries that pass their standard, and the hub at 2.3.0.3
- Spec kit docs that name `loop.md` and `loop-state.jsonl`
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`/deep:loop` routes and runs, but three standards still fail on it. The command family's router drift check exits 1 because `loop.md` names no presentation asset, and a packet that holds a bare `loop.md` fails `validate.sh --strict`, so the closure gate breaks on the first real loop. The spec kit never mentions the loop files, and four changelog entries miss parts of their standard.

### Purpose
Every surface the operator named either passes its owning standard with a command to prove it, or is recorded as already done or not needed with its evidence.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/system-spec-kit/runtime/cli/codex/generate-command-routers.cjs --check   (exit 1)
  DRIFT .skilled/commands/deep/loop.md [mode-pair]
        - PATH-DRIFT missing=[".skilled/commands/deep/assets/deep-loop-presentation.txt"]
routers=43 clean=42 path-drift=1 shape-drift=0

$ validate.sh --strict on a scratch copy of 009-review-remediation plus a bare loop.md and loop-state.jsonl
x GREP_CONVENTION: Grep convention: 1 error(s) and 0 warning(s) across 8 document(s)
    - path=loop.md line=0 category=missing severity=error rawKey=- reason=Document has no frontmatter block, so it carries no retrievable trigger phrases
Summary: Errors: 3  Warnings: 1      (the same copy without loop.md: Errors: 2  Warnings: 1)

$ same copy, loop.md with a five-key frontmatter block
+ GREP_CONVENTION: Grep convention: 8 document(s) conform

$ python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py .skilled/skills/system-deep-loop/changelog/v2.3.0.1.md
  - [changelog_internal_id] Changelog prose names an internal id (LM-001, LM-004); ids belong only on the spec-folder line

$ grep -c '"deep-loop 1.0.0.0"' .skilled/skills/system-deep-loop/deep-loop/changelog/v1.0.0.0.md
0

$ node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/
ℹ tests 78
ℹ fail 0

$ node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop | tail -1   (exit 0)
OK: parent-skill-check, all hard invariants passed, 0 warnings   (the tool prints a dash after the check name)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add the `/deep:loop` presentation asset and name it in the router, with a mandatory input gate, per `sk-create-command/SKILL.md:134-141` and `:198-210` and the deep family entry in `sk-create-command/assets/command-contract.json`.
- Require a frontmatter block on `loop.md` in the loop contract and the workflow, pinned by one runner test.
- Bring four changelog entries to `sk-create-changelog/SKILL.md:134` (both identity phrases) and `:296-303` (Upgrade section, spec folder line, no internal ids).
- Bump the hub to 2.3.0.3 with its changelog entry, then regenerate the contract digests and the routing manifest.
- Name the loop files in the spec kit's folder structure reference and `SKILL.md`, and bump the spec kit to 2.18.0.1.

### Out of Scope
- Hub routing JSONs, `ROUTER.md`, advisor vocabulary and the mode table - already done: `parent-skill-check` is OK, and `/deep:loop` routes through both stages with confidence 0.90.
- The changelog symlink - already done: `.skilled/changelog/system-deep-loop/deep-loop` points to `../../skills/system-deep-loop/deep-loop/changelog`.
- A `routing-allowlist.json`, feature catalog or playbook inside the `deep-loop` packet - not needed: no script reads `routing-allowlist.json`, `deep-review` ships none, and the hub-level catalog and playbook already carry `loop-mode/` (`parent-skills-nested-packets.md:329`).
- A dedicated agent - an operator decision, see Open Questions.
- A `validate.sh` rule that checks loop contracts - not needed: `deep-loop.yaml` already runs `loop.cjs check` before any round, and nothing fails without it.
- Root README and other doc surfaces - already done: `README.md:260`, `:292` and `:614` cover `/deep:loop`, and 009 updated the command and spec kit READMEs.
- The skill-graph reindex and a trigger-index rebuild - operator-gated, as 009 recorded.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | Modify | loop.md opens with a frontmatter block, with an example |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modify | One test: a frontmatter loop.md passes `check` |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Modify | The draft step writes the frontmatter block |
| `.skilled/commands/deep/assets/deep-loop-presentation.txt` | Create | Setup prompt, approval view, result displays, examples |
| `.skilled/commands/deep/loop.md` | Modify | Input gate, presentation row, prompt source, presentation boundary |
| `.skilled/skills/system-deep-loop/deep-loop/changelog/v1.0.0.0.md` | Modify | Second identity phrase and the frontmatter note |
| `.skilled/skills/system-deep-loop/changelog/v2.3.0.0.md`, `v2.3.0.1.md`, `v2.3.0.2.md` | Modify | Upgrade section and spec folder line; internal ids removed |
| `.skilled/skills/system-deep-loop/changelog/v2.3.0.3.md` | Create | Hub patch entry for this phase |
| `.skilled/skills/system-deep-loop/SKILL.md`, `description.json`, `mode-registry.json`, `hub-router.json` | Modify | Version 2.3.0.3 |
| `.skilled/skills/system-spec-kit/references/structure/folder-structure.md` | Modify | Outside criterion 6: a loop files subsection |
| `.skilled/skills/system-spec-kit/SKILL.md` | Modify | Outside criterion 6: one line naming the loop files, version 2.18.0.1 |
| `.skilled/skills/system-spec-kit/changelog/v2.18.0.1.md` | Create | Outside criterion 6: spec kit patch entry |
| `.skilled/commands/deep/assets/compiled/*.contract.markdown`, compiled routing manifests | Regenerate | By `compile-command-contracts.cjs` and `compiled-route-manifest.cjs`, never by hand |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `generate-command-routers.cjs --check` exits 0 and prints `path-drift=0`, and `.skilled/commands/deep/assets/deep-loop-presentation.txt` exists. |
| REQ-002 | `loop-contract.md` shows a frontmatter example that `checks/probe-loop-frontmatter.sh` turns into a `loop.md` passing strict validation's grep convention, `deep-loop.yaml` tells the draft step to write it, and the loop test suite runs 79 tests with 0 failures. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | `.skilled/commands/deep/loop.md` carries a `### MANDATORY INPUT GATE` before `## 1. ROUTER CONTRACT`, and `validate_document.py --type command` reports 0 issues. |
| REQ-004 | `deep-loop/changelog/v1.0.0.0.md` and hub entries v2.3.0.0 to v2.3.0.2 each pass `check_changelog_shape.py` and report 0 issues in `validate_document.py`. |
| REQ-005 | The hub reads 2.3.0.3 in `SKILL.md` and its three routing JSONs, `changelog/v2.3.0.3.md` exists, and `parent-skill-check.cjs .skilled/skills/system-deep-loop` prints OK. |
| REQ-006 | `folder-structure.md` and the spec kit `SKILL.md` name `loop.md` and `loop-state.jsonl`, and the spec kit reads 2.18.0.1 with a matching changelog entry. |
| REQ-007 | After regeneration, `check-contract-drift.cjs`, the compiled route freshness check, `compiled-route-admission.cjs --all`, the four prompt sync checks and `validate-command-tree-parity.sh` all pass, and both route replays return their expected action. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `generate-command-routers.cjs --check` prints `routers=43 clean=43 path-drift=0 shape-drift=0`.
- **SC-002**: `checks/probe-loop-frontmatter.sh` prints `+ GREP_CONVENTION` and exits 0, where it exits 1 today.
- **SC-003**: `validate.sh --strict --recursive` on `008-dynamic-loop-mode` prints `RESULT: PASSED` for every folder.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Parent goal criterion 6 lists the paths this worktree may change | The spec kit edits fall outside it, so the parent cannot close | Hold T016 to T019 until the operator extends criterion 6 |
| Risk | The hub version bump moves the compiled contract digests and may move the routing policy hash | Med: the front door serves legacy routing until the manifest is refreshed | Run G2 in `plan.md` right after T015, then the route replays |
| Risk | Adding frontmatter to an existing `loop.md` changes its contract digest | Low: a loop with a state file refuses `next` until rebound | The hub changelog's Upgrade note says to run `loop.cjs rebind` after approval |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A. The change adds a doc rule, one test and a presentation asset. No runtime path changes.

### Security
- **NFR-S01**: The presentation asset and the router read no credential and widen no `allowed-tools` entry.

### Reliability
- **NFR-R01**: `loop.cjs` is not edited. The new test pins that a frontmatter block leaves `check` unchanged.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: `/deep:loop` with only a suffix or flags stops at the input gate and asks for the situation.
- Maximum input: N/A. No size limit changes.
- Failure path: a frontmatter line that contains `|` or starts with `repeat` would be read by the runner, so the contract forbids both.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | 17 files, about 260 lines, two skills and one command |
| Risk | 8/25 | Routing hash and contract digests move; both have generators and checks |
| Research | 6/20 | Standards read; the validation gap was reproduced on a scratch copy |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should `/deep:loop` get a dedicated agent? Recommendation: no. `/deep:research` and `/deep:review` dispatch `@deep-research` and `@deep-review` because each iteration runs one fixed protocol (`deep-research.yaml:156-157`). A loop item names its own executor in `loop.md`, which can be any agent or CLI, and the router forbids the runner from dispatching (`loop.md:16`). The registry already records `agent: null`. An agent would only pay off if many loops repeat one item protocol.
- May criterion 6 of the parent goal grow to cover the spec kit files this phase lists? The parent's durable slice is at 3999 of 4000 characters, so a binding row for this phase needs a cut first.
- Should the hub `graph-metadata.json` causal summary name the loop mode? It names only research and review (`graph-metadata.json:170`). It is advisor input, so the change waits for the operator reindex.
<!-- /ANCHOR:questions -->

---
