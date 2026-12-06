---
title: "Feature Specification: Phase 8: other-recommendations"
description: "The screen payloads beyond four had no contract check, the screen needed cargo, nothing joined the catalog to test results, inbound text was never read for a hijack attempt and schedules were macOS only. This child builds Fable's section 4 items 4.1, 4.3, 4.4, 4.6, 4.8 and 4.9, confirms 4.2 and names the crate half of 4.7."
trigger_phrases:
  - "other recommendations"
  - "phase 8 other recommendations"
  - "systemd user timers"
  - "bots ui download"
  - "capability report"
  - "injection warnings"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 8: other-recommendations

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `worktrees/655-openbot-closeout-runtime`, cut from `system-skilled-bots` at `35d301b310c` |
| **Parent Spec** | ../spec.md |
| **Phase** | 8 of 10 |
| **Predecessor** | 007-terminal-visual-recommendations |
| **Successor** | 009-docs-refresh |
| **Handoff Criteria** | `validate.sh <child> --strict` prints `RESULT: PASSED`, every acceptance row is Met except the publish row (child 010, Q166) and the Linux CI row (the coordinator's draft PR, Q168), and `evidence/scenario-runs.md` holds a stub and an external row per new scenario |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the open items close-out: the section 4 "Other" items of `002-reference-repo-review/research/fable-review.md`. Item 4.5 belongs to child 009. Item 4.2 was built in child 003 and is confirmed here.

**Scope Boundary**: the bots runtime library, `.skilled/bin/bots.cjs`, the skill's `scripts/`, the two workflows `bots-runtime.yml` and `bots-ui-release.yml`, their tests, playbook scenarios BOT-180 to BOT-183 and the docs. No file under `runtime/bots-tui/` is edited: the crate lane is busy, so the crate halves of 4.1 and 4.7 are named for the coordinator.

**Dependencies**:
- Child 003's `queue-property.vitest.ts` and the `fast-check` devDependency (4.2), already on the base.
- Operator ruling Q142: 4.3 and 4.8 are built, and the first release publish waits for a yes (D6).
- Operator rulings Q166 to Q168: the first publish is a yes, run in child 010 after the main merge; the release carries a build attestation that `bots ui --download` checks; the Linux CI row closes on a draft PR's CI run.

**Deliverables**:
- 4.1 a payload contract test, 4.3 the release workflow, manifest, verify path and `bots ui --download`, 4.4 the capability report, 4.6 the audit-only injection scan, 4.8 systemd user units behind the installer seam with a Linux CI job, and 4.9 the five-axes row.
- Four playbook scenarios, each run on the stub and on pi by external DeepSeek workers.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
CI kept four screen payloads equal to their source and left the chat transcript, the conversation list and the inbox with grants unchecked, so a runtime change could break the screen with both suites green. The screen needed cargo on the host, schedules were macOS only, nothing said which catalog feature has a passing automated test, and a chat or webhook text that tried to redirect a bot left no trace.

### Purpose
Close Fable's section 4 items in the runtime lane: each behaviour built red first, documented, and run as a playbook scenario on the stub and on a real external executor, with the release publish held for the operator.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git grep -n 'Schedules use launchd only' 35d301b310c -- .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md
35d301b310c:.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:62:| macOS | Schedules use launchd only. On another host the install stops at its lint step before any `l
$ git grep -c -E 'injectionWarnings|systemctl|bots-ui-manifest|capability-report' 35d301b310c -- .skilled/bin .skilled/skills/system-skilled-bots/runtime/lib .skilled/skills/system-skilled-bots/scripts .github/workflows; echo "matches: $?"
matches: 1
$ git grep -n 'no reader yet' 35d301b310c -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md
35d301b310c:.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:36:| `inbox.grant.json` | `bots inbox --json` with a `grants` object on each item | no | no reader ye
35d301b310c:.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:66:`inbox.grant.json` has no reader yet. No test opens it by name, and the fake CLI never prints it.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Hold the chat transcript, the conversation list and the inbox with grants to a frozen shape per payload contract and to the crate's samples (4.1).
- Build the macOS release workflow, its checksum manifest and verify step, a build attestation per binary, and `bots ui --download` behind one typed yes, which checks the contract, the checksum and the attestation, stopping before the first publish (4.3, Q167).
- Add a capability report that joins the catalog's test listings to vitest and cargo results (4.4).
- Scan request text at enqueue and record warnings on the request, the record and `runs show`, refusing nothing (4.6).
- Answer the installer's seam with systemd user units on Linux, golden-tested, with a Linux CI job (4.8), and place the project on the five harness axes (4.9).

### Out of Scope
- Item 4.5, the document corrections - child 009 owns it.
- The crate halves of 4.1 and 4.7 - the crate lane is busy, so they are named for the coordinator.
- The first real release publish - Q166 runs it in child 010 after the main merge.
- The "Do not adopt" rows of `fable-review.md` section 4: a self-updater, a Homebrew tap, a session-long approval, an own sandbox, a rollout trace and lifts from AGPL, GPL, BUSL or unlicensed trees - each keeps the reason the review gives.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/injection-scan.ts` | Create | The six audit-only rules |
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts` | Create | Property-list reader and systemd unit renderer |
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts` | Create | The installer seams on Linux |
| `.skilled/skills/system-skilled-bots/runtime/lib/{installer,request-record,request-drain,runner,run-record,run-history}.ts` | Modify | Platform seam, warnings through the queue, record and `runs show` |
| `.skilled/bin/bots.cjs` | Modify | `ui --download` and the typed-yes reader's EAGAIN wait |
| `.skilled/skills/system-skilled-bots/scripts/{bots-ui-release,capability-report}.cjs` | Create | Release manifest and capability report |
| `.github/workflows/bots-ui-release.yml`, `.github/workflows/bots-runtime.yml` | Create, Modify | Release workflow and the `bots-systemd` Linux job |
| `.skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts`, `tests/fixtures/{systemd,payload-shapes.json}` | Create | Five suites, goldens and the frozen shapes |
| Guides, feature catalog, playbook and READMEs | Modify | INSTALL-GUIDE, USER-GUIDE, ARCHITECTURE, catalog entries, BOT-180 to BOT-183 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | 4.6: a request whose text trips a rule carries `injectionWarnings` on the request, the run record and `runs show`, and still runs | `npx vitest run tests/injection-scan.vitest.ts` passes after a recorded red, and BOT-180 passes on stub and pi |
| REQ-002 | 4.8: on Linux the installer's seam installs systemd user units, holds a first install with no unit, never calls root, fires a schedule that restricts both day fields on either, as cron and launchd do, and refuses a control character before writing a unit | `npx vitest run tests/systemd-backend.vitest.ts` passes after the recorded reds, and BOT-181 passes on stub and pi |
| REQ-003 | 4.3: `bots ui --download` installs a binary only after one typed yes and three checks: the contract, the SHA-256 against the manifest, and `gh attestation verify` against the release workflow on a private non-executable copy; gh missing or a failed verify refuses with exit 4 and no bypass | `npx vitest run tests/ui-release.vitest.ts` passes after the recorded reds, and BOT-182 passes on stub and pi |
| REQ-004 | No install, release publish or push happens in this lane | `bots-ui-release.yml` publishes only on `workflow_dispatch` with `publish: true`, and the final message asks the operator |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | 4.1: the three unchecked payloads fail a test when their shape changes while `PAYLOAD_CONTRACT` stays | `npx vitest run tests/payload-contract.vitest.ts` passes, and a mutated shape file fails it |
| REQ-006 | 4.4: the capability report prints pass only when every listed test passed, and never a pass without a result | `npx vitest run tests/capability-report.vitest.ts` passes after a recorded red, and BOT-183 passes |
| REQ-007 | 4.9: `ARCHITECTURE.md` places the project on the five harness axes | `rg -n 'Where it sits among agent harnesses' ARCHITECTURE.md` finds the row |
| REQ-008 | 4.2 is confirmed, not rebuilt; 4.7 names its crate half | `tests/queue-property.vitest.ts` exists and passes in the gate; the final message names the 4.7 crate test |
| REQ-009 | Docs match the behaviour, and the gate holds | INSTALL-GUIDE, USER-GUIDE, ARCHITECTURE and the catalog name each behaviour; `npm test`, typecheck, the playbook validator and `validate.sh --strict` pass |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `npm test` in the bots runtime passes with more tests than the baseline 1842 and no failure.
- **SC-002**: each of BOT-180 to BOT-183 has a PASS row for the stub and for pi in `evidence/scenario-runs.md`.
- **SC-003**: the playbook validator prints `PASS` with `violations=0`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | A systemd host to prove the units on | Med | Golden units on every platform, a fake `systemctl` in tests and BOT-181, and the `bots-systemd` CI job with `systemd-analyze calendar` on Linux |
| Risk | A release replaced by someone with write access | High | The SHA-256 manifest comes from the same release, so it catches corruption or one swapped asset only. The build attestation, checked with `gh attestation verify --signer-workflow <release workflow> --source-ref refs/heads/main` before the binary is installed or made executable, is what catches a replaced release or a copy of the workflow dispatched from another branch. The publish job alone holds write, id-token and attestation permissions |
| Risk | The injection scan raises false alarms on real traffic | Low | Audit only: nothing is refused until the rate is measured |
| Risk | A payload sample in the crate lags the runtime | Med | The lag is named exactly in `payload-shapes.json`, and the crate update is listed for the coordinator |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The injection scan is six regular expressions per request text, bounded to one sentence each, and adds no process.
- **NFR-P02**: `bots ui --download` loads no runtime module; it needs only Node.

### Security
- **NFR-S01**: A downloaded binary is installed only after the contract, its SHA-256 and its build attestation pass; a refusal, a disk error or a redirect away from https writes nothing and leaves no staged file.
- **NFR-S02**: Every systemd call is `systemctl --user`, and unit paths come from the account's home, never the shell's XDG variables.

### Reliability
- **NFR-R01**: A held systemd label writes no unit, as launchd loads nothing for a disabled label.
- **NFR-R02**: The capability report never reads a missing result as a pass.

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: an empty request text trips no rule and the request carries no `injectionWarnings` key; a catalog run with no results reads every feature `not run` and exits 0.
- Maximum input: a release manifest with no entry for the machine refuses `ui-release-target-missing`; a drain inbox that keeps a waiting request makes the systemd drain service sleep out its 60-second throttle before the path unit fires again.
- Failure path: a tampered binary exits 4 with `ui-checksum-mismatch`, a failed attestation with `ui-attestation-failed` and a missing gh with `ui-attestation-unavailable`, each with nothing installed; a typed yes read before input arrives waits out `EAGAIN` instead of failing; a newline in a unit value refuses `systemd-job-invalid`.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 18/25 | About 30 files: three new modules, two scripts, two workflows, five suites, four scenarios and the guides |
| Risk | 14/25 | A supply chain step held for the operator, a second scheduler backend behind a shared seam |
| Research | 8/20 | The installer seam and the release layout were read in code; systemd semantics from its manual |
| **Total** | **40/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- The first real release publish: answered yes by Q166, run in child 010 after the main merge.
- The build attestation: built by Q167; `gh attestation verify` against the release workflow is required for a download.
<!-- /ANCHOR:questions -->

---
