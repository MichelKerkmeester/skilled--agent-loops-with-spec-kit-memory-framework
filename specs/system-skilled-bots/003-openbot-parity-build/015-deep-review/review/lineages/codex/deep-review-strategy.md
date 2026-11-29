---
title: Deep Review Strategy Template
description: Runtime template copied to review/ during initialization to track review progress, dimension coverage, findings, and outcomes across iterations.
trigger_phrases:
  - "deep review strategy template"
  - "review dimension tracking"
  - "exhausted review approaches"
  - "review session tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking Template

Runtime template copied into the resolved `{artifact_dir}/` during initialization. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
Review: specs/system-skilled-bots/003-openbot-parity-build (spec-folder). The 380 paths in review-scope-files.txt are the fixed run scope.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Implementation changes are out of scope. Each iteration reviews the active frontier node and one uncovered dimension, while also checking the operator focus.

---

## 5. STOP CONDITIONS
Stop at legal convergence or 24 iterations. The expansive frontier must be answered or explicitly exhausted before a convergence stop.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 1
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Traced the routine-floor failure from the real checker through installer and CLI; this confirmed seeded F001/F002 as one shared path (iteration 1).
- Compared activity group ids and run mapping with phase 001 design context; no mismatch was found (iteration 1).
- Traced `evidence.runFolder` from validated record through rebuild retention and confirmed the suffix check is not tied to the canonical tree (iteration 2).
- Checked XML escaping, cron parsing, and executor command construction; no injection path was confirmed (iteration 2).
- Compared the routine-floor contract with the real-checker install path and focused unit tests; confirmed F001/F002 as one active mismatch and found no separate stale-test-shape issue (iteration 3).
- Checked the F001/F002-linked phase-013 task, recheck, result, and transcript rows; they disclose the remaining defect rather than claiming a clean install (iteration 3).
- Compared Phase 001 and Phase 002 file-touch records with the current `status.ts` and `activity.ts` module boundary; the Phase 002 task explicitly extends the Phase 001 seam (iteration 4).
- Confirmed the checker and installer call the shared `checkRoutineFloor` helper; no separate duplicate-rule maintenance issue was found (iteration 4).
- Audited all 33 phase-013 contract-recheck rows and verified the `pbots check` verb is absent from the manual-testing playbook; the scenario records preserve BOT-036/BOT-038 as product failures (iteration 5).
- Compared the real-checker path with phase-002 AC-005 and its stub-backed test; refined COD-001 to include the unsupported `Met` claim (iteration 5).
- Compared status-index refusal reasons and rebuild guidance across implementation and focused tests; no additional mapping mismatch was confirmed (iteration 6).
- Compared scheduled full-access TTY behavior across parser, CLI test, and feature documentation; refined COD-001 with the scoped manual-playbook claim that repeats the named install refusal (iteration 6).

---

## 9. WHAT FAILED
- The fixed 380-path review list omits `slot-lister.ts` and `contracts/refusals.md` named by F-1-005; the mismatch was recorded and those paths were kept context-only (iteration 1).
- No separate authentication evidence established whether a bot can tamper with local run records; the containment finding stays P2 with that precondition recorded (iteration 2).
- Only checklist rows linked to F001/F002 were inspected; the checklist-evidence protocol remains partial for this frontier slice (iteration 3).
- No Phase 014 task reference to the reviewed F-1-005 paths was found in the targeted search; the negative check is bounded to those path names (iteration 4).
- Phase-002 AC-005 remains marked `Met` although the real-checker install path returns `checker-failed`; this false completion claim is part of COD-001 (iteration 5).
- The traceability stop remains blocked by COD-001: the real-checker top-level refusal differs from the named install refusal recorded in the scoped manual playbook (iteration 6).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### No activity grouping mismatch was found in the reviewed mapping. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No activity grouping mismatch was found in the reviewed mapping.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No full-access TTY documentation/code/test mismatch was confirmed. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: No full-access TTY documentation/code/test mismatch was confirmed.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No independent maintainability finding was split from COD-001; the wrapper behavior and its missing real-checker floor assertion are the same issue. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: No independent maintainability finding was split from COD-001; the wrapper behavior and its missing real-checker floor assertion are the same issue.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No independent status-index refusal-mapping defect was confirmed in the reviewed read, rebuild, and damaged-index paths. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: No independent status-index refusal-mapping defect was confirmed in the reviewed read, rebuild, and damaged-index paths.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No runtime import cycle was found across `status.ts`, `activity.ts`, and `status-index.ts` in the reviewed module boundary. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: No runtime import cycle was found across `status.ts`, `activity.ts`, and `status-index.ts` in the reviewed module boundary.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No separate defect was confirmed in the scenario's expected refusal name; the contract itself registers that name. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No separate defect was confirmed in the scenario's expected refusal name; the contract itself registers that name.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No separate phase-013 false-pass finding was confirmed: T046/T047 and the results explicitly preserve BOT-036/BOT-038 as product failures. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: No separate phase-013 false-pass finding was confirmed: T046/T047 and the results explicitly preserve BOT-036/BOT-038 as product failures.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No shell-command injection path was found in executor pinning or cron translation. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No shell-command injection path was found in executor pinning or cron translation.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No unintended phase collision was confirmed in the reviewed overlap: Phase 002 explicitly extends the Phase 001 `status.ts` activity seam. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: No unintended phase collision was confirmed in the reviewed overlap: Phase 002 explicitly extends the Phase 001 `status.ts` activity seam.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No XML element/key injection was found in the reviewed plist renderer. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No XML element/key injection was found in the reviewed plist renderer.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The AC-005 completion problem is not a second code defect; it is evidence and status attached to COD-001. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: The AC-005 completion problem is not a second code defect; it is evidence and status attached to COD-001.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The floor-specific unit test is not counterevidence to COD-001: its successful checker stub bypasses the real-checker failure path. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: The floor-specific unit test is not counterevidence to COD-001: its successful checker stub bypasses the real-checker failure path.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The later direct floor guard in `installer.ts` does return the named floor reason when reached, but the real-checker failure occurs first; it does not refute F001/F002. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The later direct floor guard in `installer.ts` does return the named floor reason when reached, but the real-checker failure occurs first; it does not refute F001/F002.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The manual playbook’s routine-floor wording adds evidence to COD-001; it does not establish a separate code path or finding. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: The manual playbook’s routine-floor wording adds evidence to COD-001; it does not establish a separate code path or finding.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The symlink and different-identity retention cases are refused by the existing boundary checks and tests. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: The symlink and different-identity retention cases are refused by the existing boundary checks and tests.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS
- No activity group-order or run-row mapping mismatch in F-1-005 correctness review (iteration 1).
- No XML injection, shell-command injection, or unsafe cron execution found in F-1-005 security review (iteration 2).

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- dimension: traceability (cross-reference fallback; canonical dimensions are covered for F-1-005)
- focus area: compare phase-013/014 documentation, acceptance rows, tests, and file-touch records for unsupported verbs, flags, fields, or repeated cross-phase ownership; keep COD-001’s traceability gate active
- reason: the status and full-access schedule mappings are consistent, while COD-001 still has a real-checker reason mismatch and a false `Met` record
- rotation status: recovery continues because the legal-stop traceability gate remains blocked
- blocked/productive carry-forward: productive: compare 013/014 claims with in-scope parser, schema, caller, tests, and write records; blocked: do not broaden code findings beyond the fixed scope or treat a stubbed test as real-checker coverage
- required evidence: paired code/test and phase-013/014 line references for every candidate mismatch; record exact ruled-out names without inferring missing evidence

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
### Bounded Context Snapshot

- Target pointers: F-1-005 covers .skilled/skills/system-skilled-bots/runtime/lib/{installer,plist-render,cron-translator,slot-lister,slot-accounting,status,status-index,activity}.ts and specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md.
- Behavior claims: the contracts document names refusal strings; the activity grouping should match phase 001 design. The operator focus also asks for cross-phase write collisions, unsupported documented verbs/flags/fields/files, and tests asserting stale shapes.
- Reuse and conventions: review only the nine paths in the active frontier for each pass, and confirm any reached seeded finding by current file:line evidence before citing its F id.
- Review risks and gaps: the supplied fixed scope contains 380 paths, while this lineage owns one nine-path frontier node. No resource-map.md is present at the target root.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | fail | 6 | The real-checker install path exposes top-level `checker-failed` while the registered install refusal is `routine-floor-15-minutes`; the scoped manual playbook repeats the named refusal claim, all within COD-001. |
| `checklist_evidence` | core | fail | 6 | Phase-002 AC-005 is marked `Met` although its real-checker install claim is contradicted by COD-001; the focused test uses the successful checker stub and the scoped manual playbook repeats the named install refusal. |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .github/workflows/bots-runtime.yml | — | — | 0 | unreviewed |
| .skilled/bin/bots.cjs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/Cargo.lock | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/Cargo.toml | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/design/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/design/chat-mockups.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/design/mockups.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/app.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/cli.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/data.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/event.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/keys.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/lib.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/main.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/model.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/state.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/terminal.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/theme.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/banner.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/footer.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/header.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/mod.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/overlay.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/panes.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/src/view/tabs.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/lock.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/no_write.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/quit.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/refusal.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/support.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/answer_flow/writes.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/chat.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/chat/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/chat/flow.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/chat/snapshot.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/chat/support.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/cli_client.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/common/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/common/fixture.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/common/frames.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/common/mod.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/end_to_end.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/bots | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/activity.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-empty.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-failed.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-parked.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-redacted.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-reply.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-sending.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-transcript.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/chat-unanswered.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/inbox.grant.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/inbox.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/routines.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/fixtures/payloads/status.json | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/README.md | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/activity.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/budget.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/chat.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/clip.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/inbox.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/markers.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/reorder.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/routines.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/sanitize.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/snapshot.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/states.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/support.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/panes/wide.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/pty_smoke.rs | — | — | 0 | unreviewed |
| .skilled/crates/bots-tui/tests/render_keys.rs | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/ROUTER.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/SKILL.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/assets/bot-template.txt | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/benchmark/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/results.csv | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/source.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/benchmark/reports/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-author/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-author/ROUTER.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/ROUTER.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/SKILL.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/references/approval-ladder.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/references/messaging-channels.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-schedule/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-schedule/SKILL.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-schedule/references/schedule-lifecycle.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-status/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-status/ROUTER.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-status/SKILL.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-status/references/status-and-inbox.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/command-metadata.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/description.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/apps/per-bot-apps.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/conversations/bot-conversations.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/definition/definition-checker.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/foundations/state-layout.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/memory/bot-memory.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/operator-loop/messaging-channels.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-answer.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-items.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/operator-loop/run-delivery.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/runs/executor-posture-and-secret-guard.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/skills/bot-skills.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/status/status-and-inbox-report.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/feature-catalog/working-place/working-place-line.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/graph-metadata.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/hub-router.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/leaf-manifest.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/activity/inbox-json-item-fields.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-unknown-server.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/channels/queue-unknown-not-retried.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/at-bot-routing.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-non-approver.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/memory-proposal-confirm.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/park-answer-scope-once.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/scope-deny-and-unsupported.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/skill-proposal-review.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/answer-resumes-parked-run.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/needs-you-park-and-hold.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-block-injected.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-bound-refuses.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/memory/remember-appends-and-lists.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/routines/cron-start-fires-at-computed-slot.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/routines/fatigue-after-ten-failures.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/routines/floor-fifteen-minutes.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/routines/routine-block-renders.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/routines/until-outcome-completes.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-list-injects-body.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-over-budget.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-stale-and-rebuild.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/inbox-pane-answers.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-reaches-child.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-set-and-list.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/working-place-line.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/mode-registry.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/activity.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/actor.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/approval.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/apps.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/better-sqlite3.d.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-terminal.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/contract.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/definition.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/identity.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/label.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/launchctl-print.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/memory.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/posture.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/secret-matcher.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/skills.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/switches.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/action-kind.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/actor.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/approval-ladder.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/apps.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-approval.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-queue.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-support.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/conversation.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/dedupe.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/delivery.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-events.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-rate-limited.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-send-result.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-unregistered.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-auth-test.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-channel-not-found.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-connections-open.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-frames.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-invalid-auth.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-post-message.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-ratelimited.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-answer-callback.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-bad-request.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-conflict.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-delete-webhook.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-me.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-updates-empty.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-updates.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-send-message.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-too-many-requests.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-unauthorized.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-bad-request.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-rate-limited.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-send-message.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-failed-status.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-other-number.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-statuses.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-text.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/naming-stub/record-calls.sh | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/fixtures/osascript-stub.sh | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/identity.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/isolation.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/label.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/memory.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/needs-you.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/posture.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/quarantine.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/race.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/request-record.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/result-ledger.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/resume.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/retry.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/routine-state.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/routine.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/runner-hardening.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/runner-kill.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/secret-matcher.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/skills.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/state-root.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/status-support.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/switches.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/runtime/vitest.config.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/bot-check.cjs | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/README.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/.utcp_config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/config.json | — | — | 0 | unreviewed |
| .skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/nightly-digest/BOT.md | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/executor-audit-cli-branch-receipts.test.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/executor-audit-receipts.test.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-receipts.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit-ledger-projection.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit-process-group.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit-run-directory.vitest.ts | — | — | 0 | unreviewed |
| .skilled/skills/system-deep-loop/runtime/tests/unit/executor-audit.vitest.ts | — | — | 0 | unreviewed |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 24
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-codex-1795942815799-kltu0c, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=spec_code, checklist_evidence; overlay=skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability
- Started: 2026-11-29T09:08:33Z
<!-- MACHINE-OWNED: END -->

---

## 17. EXAMPLE (POPULATED)

Reference snippet showing a partially populated strategy file mid-review. Use this as a visual anchor when opening a live strategy doc.

```markdown
## 1. REVIEW CHARTER
- Target: .skilled/skills/system-deep-loop/deep-research (skill, v1.4.0)
- Dimensions: correctness, test-coverage, cross-runtime-parity, observability
- Stop conditions: rolling newInfoRatio < 0.08 for 2 iterations OR all dimensions converged OR max=7 reached
- Success criteria: zero P0 in correctness; test-coverage P0 resolved or deferred with rationale

## 4. NEXT FOCUS
- Dimension: test-coverage
- Files: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs, .skilled/skills/system-spec-kit/runtime/cli/tests/deep-research-contract-parity.vitest.ts
- Why: Iteration 2 surfaced a P0 (convergence-path coverage gap); needs a focused follow-up before correctness can terminate PASS.

## 9. COVERAGE MATRIX
| Dimension            | Status     | Iterations touched |
|----------------------|------------|--------------------|
| correctness          | converged  | 1                  |
| test-coverage        | converging | 2, 4               |
| cross-runtime-parity | converging | 3                  |
| observability        | converging | 4                  |
```
