---
title: "Feature Specification: Phase 25: vibe-3-2-1-repin"
description: "Vibe moved from 3.1.2 to 3.2.1 on the machine and every dispatch refused to start, because the packet pins the version exactly. This phase re-pins the packet from a fresh capture, keeps thinking at max against the new --thinking flag and moves each version dependent test and doc."
trigger_phrases:
  - "vibe 3 2 1 repin"
  - "phase 25 vibe 3 2 1 repin"
  - "vibe thinking flag max"
  - "vibe 3.2.1 pin"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 25: vibe-3-2-1-repin

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P0 |
| **Status** | Complete |
| **Created** | 2026-12-05 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 25 of 25 |
| **Predecessor** | 024-vibe-hook-review-2-remediation |
| **Successor** | None |
| **Handoff Criteria** | The pin reads 3.2.1 everywhere it is enforced, the dispatch rule refuses a `--thinking` level below max, the touched suites pass and one live deepseek-flash dispatch with `--add-dir` finishes on 3.2.1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 25** of the Mistral Vibe runtime mode build specification.

**Scope Boundary**: Every surface that pins or depends on vibe 3.1.2 behavior: the packet's docs, the dispatch rule check, the deep-loop runner and its tests, the bots stub and the repository's `.vibe/` docs. Interactive-runner scenarios and the 3.1.2 source citations are not re-run.

**Dependencies**:
- Phase 004 (`004-vibe-contract-pin`): the 3.1.2 captures this phase diffs against.
- Phase 020 (`020-vibe-dispatch-hardening`): the hard-rule engine this phase extends.
- The installed `vibe 3.2.1` and `MISTRAL_API_KEY` in the environment.

**Deliverables**:
- `evidence/` holding the 3.2.1 help text, the export records and `capture-notes.md`.
- A pin of 3.2.1 in the packet, the runner and the tests, with the changed contract written down.
- A `--thinking` guard in the `vibe-closed-roster` rule, with tests.
- One live end-to-end proof.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`vibe --version` prints 3.2.1, and the packet's preflight and the deep-loop runner refuse any version but 3.1.2, so no Vibe dispatch can start. The newer binary also changes what the contract rests on: a `--thinking` flag now overrides the model row that pins max, the model catalog dropped `mistral-medium-3.5`, and `--enabled-tools` rejects `grep`.

### Purpose
A speckit implement run can dispatch deepseek-flash at max thinking on 3.2.1 through one documented shape that the dispatch hook checks.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ vibe --version </dev/null
vibe 3.2.1
$ rg -c 'vibe 3\.1\.2' .skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md
7
$ vibe -p hi --model deepseek-flash --thinking low ...   (export.json, config.models["deepseek-flash"].thinking)
low
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Capture 3.2.1 help, `export.json`, hook loading, `--add-dir` writes, print-mode approval and the thinking override.
- Move the pin from 3.1.2 to 3.2.1 in the packet docs, the hub docs, the feature catalog, the playbook and `.vibe/` docs.
- Refuse a `--thinking` level other than max in `vibe-closed-roster`, with tests.
- Move the runner's `VIBE_VERSION`, its tests, its stress shim and the bots stub to 3.2.1, and drop `grep` from the read-only allowlist.
- Teach the session relaunch wrapper the two new value-taking options, with a test that fails on the old list.
- Run one live dispatch on 3.2.1 that writes a file through `--add-dir`.

### Out of Scope
- Downgrading or upgrading Vibe, because the operator chose to follow the installed binary.
- Adopting `--approval-policy`, because `--auto-approve` already covers the one other posture a dispatch needs.
- Re-running the interactive hook scenarios and re-reading the 3.1.2 hook source, because the hook runner moved and the live behavior was re-proved instead.
- Changing any `.vibe/config.toml` setting, because 3.2.1 needs none.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md` | Modify | Pin, thinking, approval, upgrade and `--add-dir` notes |
| `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/references/` | Modify | CLI reference, providers, guards and runtime docs |
| `.skilled/skills/cli-external-orchestration/cli-mistral-vibe/hard-rules.json` | Modify | Roster message names the thinking limit |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` | Modify | Parse `--thinking`, refuse levels below max |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs` | Modify | Cover the thinking cases |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | Modify | `VIBE_VERSION` and the read-only tool list |
| `.skilled/skills/system-deep-loop/runtime/tests/` | Modify | Pin and allowlist expectations, shim and contracts |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/vibe-stub.cjs` | Modify | Stub reports 3.2.1 |
| `.skilled/bin/skilled-loop` | Modify | Value-taking Vibe options gain `--thinking` and `--approval-policy` |
| `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-launch-arguments.test.cjs` | Modify | A hop replays both options with their values |
| `.vibe/README.md`, `.vibe/SYNC.md`, `.vibe/config.toml` | Modify | Version and the stale no-flag claim |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `rg -l 'vibe 3\.1\.2' .skilled/skills/cli-external-orchestration/cli-mistral-vibe .vibe/README.md` prints nothing |
| REQ-002 | `fanout-run.cjs` exports `VIBE_VERSION` `3.2.1` and its three touched unit suites report `failed` zero times |
| REQ-003 | A `vibe` dispatch with `--thinking low` or `--thinking=high` fails `vibe-closed-roster`, and one with no `--thinking` or `--thinking max` passes it |
| REQ-004 | A live deepseek-flash dispatch with `--add-dir` writes one file there, and its `export.json` records `exit_code` 0, `outcome` `finished` and `vibe_version` `3.2.1` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | The hook suites report the same pass count plus the new cases, `node --test` on the rule suite prints `fail 0` |
| REQ-006 | The packet records each contract choice: thinking, approval policy, catalog, read-only tools and the upgrade finding |
| REQ-007 | A Vibe loop started with `--thinking max` or `--approval-policy accept-edits` keeps the next word as the prompt and hops, and the two new tests fail on the old option list |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `vibe --version` and the preflight agree on 3.2.1 in the packet, the runner and the playbook.
- **SC-002**: One keyed dispatch on 3.2.1 finishes with a file written through `--add-dir`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Mistral API and `MISTRAL_API_KEY` | High: no live proof without them | Test the key with `[ -n "${MISTRAL_API_KEY-}" ]` only |
| Risk | Vibe upgrades itself again | Med: the pin breaks the same way | The exact-version preflight reports it, and the finding is recorded |
| Risk | The hook runner moved, so 3.1.2 source citations are stale | Low: docs cite lines that no longer exist | State it in `guards-and-hooks.md` and rely on the live re-proof |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Security
- **NFR-S01**: No key value reaches a file, a prompt or a log. The saved `export.json` records carry zero hits for the key value.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a dispatch with no `--thinking` passes the roster rule, because the row's max stands.
- Maximum input: a repeated `--thinking` flag keeps the last value the parser reads, and `--thinking=max` passes.
- Failure path: `--thinking low` makes `vibe-closed-roster` fail and the preflight hook refuses the command.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | About 30 files, mostly version strings and doc corrections, one rule change |
| Risk | 10/25 | A dispatch contract, with no data or auth |
| Research | 10/20 | A fresh capture of 3.2.1 behavior |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Does `allowed_models` still refuse a catalog model on 3.2.1? UNKNOWN: the preflight blocks the probe, so it stays recorded as UNKNOWN.
- Why did Vibe upgrade on 2026-12-05? UNKNOWN: `enable_auto_update` defaults to true, and no log in this session names the trigger.
<!-- /ANCHOR:questions -->

---
