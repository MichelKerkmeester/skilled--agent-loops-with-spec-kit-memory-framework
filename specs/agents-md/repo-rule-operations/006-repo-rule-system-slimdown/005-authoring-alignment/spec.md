---
title: "Feature Specification: Phase 5: authoring-alignment"
description: "After the slimdown, the repo rule authoring mode still taught a thirteen-file corpus, never said how an action rule gets loaded by its new skill, and its playbook searched a folder grep cannot read. The moved references also kept rule-era frontmatter the skill reference template does not allow."
trigger_phrases:
  - "authoring alignment"
  - "phase 5 authoring alignment"
  - "repo rule authoring mode alignment"
  - "moved reference trigger phrase trim"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: authoring-alignment

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 5 of 6 |
| **Predecessor** | 004-reference-routing-wiring |
| **Successor** | 006-root-folder-removal |
| **Handoff Criteria** | `check-repo-rules.cjs` passes 7/7 and every edited mode doc validates |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the repo rule system slimdown. A fresh review of the rule system after phase 4 found the authoring mode still describing the old corpus.

**Scope Boundary**: the `sk-create-repo-rule` mode, the `/create:repo-rule` command metadata and the frontmatter of the seven moved references. The doctor's retired-router check is out of scope.

**Dependencies**:
- Phase 3 retired the router, and phase 4 wired the moved references into their skills' routers.

**Deliverables**:
- Mode docs and playbook that describe three reply rules and send action rules to a skill router.
- Moved references whose frontmatter matches the skill reference template.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The authoring mode quoted 255 phrases across 13 rule files and used moved action rules as its examples. Its decision tests sent an action rule to "the references of the skill that owns the action" without saying that a reference no router loads is reachable only by a link. Its playbook searched the root `repo-rules/` folder, whose files are symlinks `grep -r` skips, and two scenarios proposed action rules that decision test 1 now refuses first. The seven moved references carried 18 to 22 trigger phrases each, where the skill reference template allows 3 to 8.

### Purpose
The authoring mode, its command and its playbook describe the slimmed system as it is, and the moved references match the skill reference template.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs
[repo-rules-check] 1/7 PASS phrase uniqueness   - phrases=70 collisions=0
[repo-rules-check] RESULT: PASSED (7/7 checks)

$ grep -rn '^  - "next steps for the operator"' repo-rules/
(no output, exit 1: the root folder holds symlinks grep -r skips)

$ grep -rn '^  - "next steps for the operator"' .skilled/repo-rules/
.skilled/repo-rules/communication-handoff.md:7:  - "next steps for the operator"
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Correct the corpus counts and examples in `creation-standards.md` to the three reply rules.
- Tell the author, in `decision-tests.md`, `agents-md-integration.md` and `SKILL.md`, to add an action rule to its skill's `ROUTER.md` load set and `SKILL.md` references list.
- State in `SKILL.md` that cards are injected only from `.skilled/repo-rules/cards/`.
- Point every playbook corpus search at `.skilled/repo-rules/` and replace prompts that decision test 1 now refuses first.
- Trim the seven moved references to 8 trigger phrases each and bump their versions.

### Out of Scope
- The doctor's retired-router check missing a dangling `REPO RULES.md` link. Another packet owns `agents-md-check.cjs`.
- Making the session-start hook read a root `repo-rules/cards/`. A repository that runs the hook always has `.skilled/repo-rules/`.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-doc/sk-create-repo-rule/SKILL.md`, `README.md` | Modify | Router wiring, card location, a reply-rule Quick Start sample |
| `.skilled/skills/sk-doc/sk-create-repo-rule/references/*.md` | Modify | Decision tests, integration and creation standards |
| `.skilled/skills/sk-doc/sk-create-repo-rule/manual-testing-playbook/` | Modify | Corpus path and prompts in ten files |
| `.skilled/skills/sk-doc/command-metadata.json` | Modify | The `/create:repo-rule` discriminator |
| Seven moved references under sk-code, sk-git, cli-external-orchestration and sk-create-skill | Modify | 8 trigger phrases, version bump |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` and fixtures | Regenerate | The trimmed phrases |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `check-repo-rules.cjs` ends `RESULT: PASSED (7/7 checks)` and every edited mode doc validates with `validate_document.py`. |
| REQ-002 | `decision-tests.md` names the owning skill's `ROUTER.md` load set as the destination of an action rule. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | No playbook command searches the root `repo-rules/` folder, and each scenario prompt appears word for word in `manual-testing-playbook.md`. |
| REQ-004 | Each of the seven moved references carries 8 trigger phrases. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs` prints `RESULT: PASSED (7/7 checks)`.
- **SC-002**: `grep -rn "[ '\`(]repo-rules/" .skilled/skills/sk-doc/sk-create-repo-rule/manual-testing-playbook | grep -v .skilled/repo-rules/` prints nothing.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The trigger index | Stale phrases until it is rebuilt | Rebuild it in the same commit |
| Risk | Trimmed phrases lose retrieval reach | Low | The owning skill's router now loads each reference, and no test depends on a dropped phrase |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

N/A: documentation and frontmatter only, no service runs.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a corpus search with no hit exits 1, which the playbook reads as a free phrase.
- Maximum input: the full playbook, 15 scenarios, each checked against the summary file.
- Failure path: a prompt that no longer passes its decision test makes the scenario test the wrong thing, so each changed prompt was walked through the four tests.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | About 25 docs, one JSON file, the index |
| Risk | 6/25 | No code changed |
| Research | 8/20 | A fresh review and a check of each finding |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator chose to trim the phrases to 8 and to keep `importance_tier: important`.
<!-- /ANCHOR:questions -->
