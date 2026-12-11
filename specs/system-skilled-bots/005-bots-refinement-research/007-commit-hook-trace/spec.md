---
title: "Feature Specification: Phase 7: commit-hook-trace"
description: "A bots enqueue that the CLI refuses for a commit leaves no trace today, because the post-commit hook discards the refusal and exits 0. This phase makes the hook print one stderr line that names the refusal and the off switch, and the commit still succeeds."
trigger_phrases:
  - "commit hook trace"
  - "phase 7 commit hook trace"
  - "post-commit enqueue refusal"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 7: commit-hook-trace

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 7 of 10 |
| **Predecessor** | 006-answer-send-safety |
| **Successor** | 008-docs-and-router |
| **Handoff Criteria** | The hook test prints `post-commit-leg: 34 passed, 0 failed`, the probe prints `hook stderr lines=1`, and `validate.sh --strict` prints `RESULT: PASSED`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 7** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification. It is change set E in `research/combined-synthesis.md` section 4, and it carries item C5 from section 3.

**Scope Boundary**: The bots enqueue leg of the post-commit hook, its hook test and the four doc lines that describe the leg as silent or swallowed. The CLI, the runtime library and the seen marker do not change.

**Dependencies**:
- No ordering dependency on Phase 6 or Phase 8. The parent's transition table says the change sets touch separate files and can land in any order (`../spec.md`, the transition rows for 006 to 008).

**Deliverables** (at build time):
- The hook change, the new hook test cases and the doc line edits named in Section 3.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
In a repository that opts in to the bots git-hook trigger, `bots enqueue --git-commit` can refuse a commit, for example when the repository has no identity. The post-commit hook sends that refusal to `/dev/null` and exits 0. The commit succeeds, and nothing tells the person who made it that no bot will see the commit. The user guide and the architecture doc both describe that silence as design, so they change with the hook.

### Purpose
A refused enqueue leaves one `bots:` line on stderr that names the refusal and the off switch, and the commit still succeeds.

### History
No decision record covers the silence. Run 1 of the research cited `specs/system-skilled-bots/004-continuous-improvement/cycles.md:23` as the cycle 04 item that held this check. Line 23 is cycle 04's CLI row, so that citation is wrong. The held item sits on line 24, in cycle 05's row, as the P2 "the commit-trigger check ignoring the hook". That item concerns setup's commit-trigger check, which reads only the `gitHookTrigger` key (`runtime/lib/first-run-setup.ts:831-835`) and never tests whether the hook is installed. The 004 marker rule, "lost rather than ever run twice", stands at `runtime/lib/request-queue.ts:225`.

<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Command, run before any edit, from the repository root:

```bash
bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh
```

Output, verbatim:

```text
cli exit=4
bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote
hook commit exit=0
hook stderr lines=0
```

The CLI refuses the enqueue with exit 4 and prints one line. The hook's commit exits 0 with no stderr, so the refusal never reaches the person who committed.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Make the post-commit hook print one stderr line when the bots enqueue exits non-zero. The line names the exit status, the CLI's refusal and the off switch `SYSTEM_BOTS_ENQUEUE_DISABLED=1`, and the hook still exits 0.
- Add four checks to the hook test: a queued commit prints nothing on stderr, a refused enqueue exits 0, prints exactly one `bots:` line and that line names the off switch.
- Replace the two doc lines that promise silence, `USER-GUIDE.md:2179` and `ARCHITECTURE.md:777`, and update the hook line that the architecture row cites.
- Replace the two doc lines that say the leg is swallowed, `feature-catalog/requests/commit-triggered-requests.md:26` and `.skilled/scripts/git-hooks/README.md:115` (REQ-007).
- Rewrite the hook's own comment on line 133 that says every failure is swallowed. This item is proposed beyond the synthesis list, and the operator confirmed it (see Section 7).

### Out of Scope
- The at-most-once seen marker in `runtime/lib/request-queue.ts`. The request says to leave the marker rule alone, and the 004 record says a lost event is preferred to a run twice.
- The CLI's refusal wording and exit codes in `.skilled/bin/bots.cjs`. The hook reuses them as they stand.
- The setup commit-trigger check (the held cycle 04 P2). It is a different defect, described in Section 2.
- Phase 8 work: the quarantine paragraph, the router phrases and the `ARCHITECTURE.md:82` anchors.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/scripts/git-hooks/post-commit` | Modify | Capture the enqueue's exit status and first stderr line, and print one `bots:` stderr line when the status is non-zero. Keep exit 0. Rewrite line 133 in place so lines 120 to 136 keep their numbers. |
| `.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` | Modify | Add one check to section 1 and a new section 9b for a refused enqueue. Four checks in total. |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | Replace the sentence "The hook prints nothing" at line 2179. |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modify | Replace "Every failure is swallowed" in the row at line 777, and update the `post-commit:153` citation in that row's evidence cell to the call line's new number. |
| `.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` | Modify | Replace "Every failure in the leg is swallowed, and the hook always exits 0" at line 26 with a sentence that says a refused enqueue prints one `bots:` line on stderr and the hook always exits 0 (REQ-007). |
| `.skilled/scripts/git-hooks/README.md` | Modify | Replace "Every failure in the leg is swallowed, so it never fails a commit" in the `post-commit` row at line 115 with a sentence that says a refused enqueue prints one `bots:` line on stderr (REQ-007). |
| `specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` | Create | Probe that prints the CLI refusal and the hook's stderr for one commit. Written during planning, and run before and after the change. |

<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | When the bots enqueue exits non-zero, the post-commit hook prints exactly one stderr line that starts with `bots:`, names the exit status and the refusal, and names `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. | The new section 9b prints PASS for "a refused enqueue prints exactly one bots: line on stderr" and "the refused enqueue line names the off switch". The probe prints `hook stderr lines=1`, and that line names `identity-unknown` and `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. |
| REQ-002 | The hook exits 0 for every commit, whether the enqueue queues, is refused or is skipped. | Every exit-status check in `post-commit-leg.test.sh` prints PASS, including "a refused enqueue exits 0". The probe prints `hook commit exit=0`. |
| REQ-003 | A commit that queues, or that the hook skips, prints nothing on stderr. The no-config case stays silent. | The new section 1 check "a commit that queues prints nothing on stderr" prints PASS. The existing check "a repository with no bots config prints nothing on stderr" still prints PASS. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The user guide sentence and the architecture row no longer promise silence, and the architecture row's evidence names the call line's new number. | `rg -n 'The hook prints nothing' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints nothing. `rg -n 'Every failure is swallowed' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints nothing. `rg -n 'enqueue --git-commit' .skilled/scripts/git-hooks/post-commit` prints the line number that row 777 cites. |
| REQ-005 | The seen-marker rule and the CLI are unchanged. | `git diff HEAD --stat -- .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts .skilled/bin/bots.cjs` prints nothing. |
| REQ-006 | The hook's own comment no longer says every failure is swallowed (decided in Section 7). | `rg -n 'Every failure is swallowed' .skilled/scripts/git-hooks/post-commit` prints nothing. |
| REQ-007 | The feature catalog request doc and the git-hooks README no longer say the leg is swallowed. Each names the refusal line that the hook now prints. | `rg -n 'Every failure in the leg is swallowed' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md .skilled/scripts/git-hooks/README.md` prints nothing, and `rg -n 'refused enqueue prints one' .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md .skilled/scripts/git-hooks/README.md` prints one line in each file. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 34 passed, 0 failed` and exits 0.
- **SC-002**: The probe in `scratch/probe-enqueue-refusal.sh` prints `hook commit exit=0` and `hook stderr lines=1`, and the one stderr line names the exit status 4, `identity-unknown` and `SYSTEM_BOTS_ENQUEUE_DISABLED=1`.
- **SC-003**: The doc lines named in REQ-004, REQ-006 and REQ-007 no longer state that the hook is silent or that the leg swallows every failure, and each `rg` check in those rows prints nothing.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The bots CLI's `enqueue --git-commit` refusal line and exit status: `describeRefusal` and `enqueueVerb` in `.skilled/bin/bots.cjs`, and exit 4 from `runtime/lib/run-context.ts:44`. | If the CLI changes its refusal text or exit status, the hook line changes with it. If the CLI prints no line, the hook still prints the exit status and the off switch. | The hook prints the CLI's first stderr line as it is. The test asserts the `bots:` prefix and the switch name, not the reason wording. |
| Risk | Every opted-in clone that cannot enqueue prints the line on every commit until someone fixes it or switches the leg off. This includes a clone with no identity. Impact: Medium, because the noise falls on an operator who has not yet set identity or the switch. | The commit still succeeds, so no work is blocked. | Accepted trade-off, recorded here. The line names the off switch and the CLI already names the identity remedy, so the fix is one step. |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Confirm that the hook's own comment on line 133 may change in this phase. It makes the same "every failure is swallowed" claim in code, and the hook file is already in scope. REQ-006 assumes yes. Decision: yes, the comment on line 133 changes in this phase, operator accepted the recommended default.
- Confirm whether two more docs join this phase. `feature-catalog/requests/commit-triggered-requests.md:26` says "Every failure in the leg is swallowed, and the hook always exits 0", and `.skilled/scripts/git-hooks/README.md:115` says "Every failure in the leg is swallowed, so it never fails a commit". The synthesis does not name either line. Recommendation: one sentence edit each in this phase. Until the operator answers, both stay stale after this phase lands. Decision: the two docs join this phase as one sentence edit each (REQ-007), operator accepted the recommended default.
- Should a later phase address the same-sha retry? After a rename failure the seen marker stays, so a manual `bots enqueue --git-commit <sha>` reports `duplicate` with exit 0. The request keeps the marker rule, so this phase does not change it. The gap is recorded in `implementation-summary.md`. Decision: no, the same-sha retry stays a recorded limitation and is not part of this phase, operator accepted the recommended default.
<!-- /ANCHOR:questions -->

---

