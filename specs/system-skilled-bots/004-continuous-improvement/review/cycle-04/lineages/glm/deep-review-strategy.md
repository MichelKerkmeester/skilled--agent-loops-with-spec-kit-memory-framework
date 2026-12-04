---
title: Deep Review Strategy
description: Runtime strategy for the glm fan-out lineage of cycle-04 deep review: system-skilled-bots CLI UX.
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - glm lineage

## 1. OVERVIEW

### Purpose

Persistent brain for this lineage's review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copied this template to the lineage directory and populated Topic, Review Dimensions, Known Context, and Review Boundaries from config.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC

Review: system-skilled-bots CLI UX: the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints: help and usage lines, refusal and error messages, exit codes, and the first-run and guided setup flow (runtime/lib/first-run-setup.ts, setup-steps.ts, secrets.ts, channel-setup.ts).

Review target type: files. Operator review focus (cover it in addition to the dimension of this iteration, and say in the narrative how you addressed it): Operator-facing CLI UX defects in .skilled/bin/bots.cjs and the runtime lib text it prints. Look for: unclear or inconsistent wording between verbs; a refusal or error that does not say what to do next; a verb or subcommand with no --help or a help line that disagrees with what the parser accepts; inconsistent flag names for the same idea; wrong or inconsistent exit codes (usage error vs refusal vs failure); and setup or first-run steps that dead-end or name a command that does not exist. Already known, do not report: the keychain refusal says 1984 bytes; the ui-not-built and ui-unavailable lines omit --locked. The terminal app crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence (the parser line, the help line, or the command run). No style preferences.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] security
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- The terminal app crate (.skilled/crates/**) is out of scope.
- No implementation work: review is read-only; findings only.
- Do not re-report operator-known issues: the keychain refusal says 1984 bytes; the ui-not-built and ui-unavailable lines omit --locked.
- No style preferences; report only defects tied to file and line with the parser/help/command-run evidence.

---

## 5. STOP CONDITIONS

- Stop policy: convergence. Max iterations: 2. Convergence threshold: 0.1 (weighted P0/P1/P2 severity ratio).
- The iteration cap (2) is evaluated before every veto: when iteration_count >= 2 the loop stops with reason maxIterationsReached.
- Any active P0 keeps the verdict at FAIL.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] traceability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Full-file read of each scope file before severity calls: exit-code and wording findings carry exact line anchors with no inference (iteration 1)
- Checking the usage table against the runtime EXIT_CODES and SETUP_EXIT constants first turned the exit-code taxonomy into a citable contract (iteration 1)
- Verifying named commands exist (first-run-setup.ts:837 → .skilled/commands/doctor/git.md) before reporting a dead-end claim kept one candidate out of the findings (iteration 1)
- Re-reading all five carried findings' anchors before the stop gave the synthesis line-exact proof they did not drift (iteration 2)
- Running the two read-only checklist commands (node --check exit 0; the tasks.md:54 anchor at bots.cjs:3287) turned checklist_evidence from a claim into observed evidence (iteration 2)

---

## 9. WHAT FAILED
- Nothing failed; the iteration completed inside budget with 5 findings, all file:line backed (iteration 1)
- The 2-iteration cap left security and maintainability uncovered; recorded as uncovered-by-cap in the iteration-2 narrative and next focus, not as a pass (iteration 2)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### `bot-id-invalid` detail without the id grammar (first-run-setup.ts:654): the menu above the prompt shows the valid names and the pattern is the gallery loader's shared rule. Terse but not a dead end; ruled out as style. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: `bot-id-invalid` detail without the id grammar (first-run-setup.ts:654): the menu above the prompt shows the valid names and the pattern is the gallery loader's shared rule. Terse but not a dead end; ruled out as style.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### `inbox --with` naming, `answer --scope/--expires` coupling, `schedule install --port/--team` restrictions, `channel setup --tunnel/--hostname` gating, `secret set --store` values, `remember --list/--forget` mutual exclusion: each help line matches its parser check (bots.cjs:383-394, 341-347, 600-603, 506-521, 541-543, 369-376). No help/parse disagreement found. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: `inbox --with` naming, `answer --scope/--expires` coupling, `schedule install --port/--team` restrictions, `channel setup --tunnel/--hostname` gating, `secret set --store` values, `remember --list/--forget` mutual exclusion: each help line matches its parser check (bots.cjs:383-394, 341-347, 600-603, 506-521, 541-543, 369-376). No help/parse disagreement found.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Machine-reason prefixes on some refusals (`intake-port-invalid`, `grant-scope-unsupported`, `secret-name-invalid`) versus plain prose on others: the prefixed ones are the reasons `--json` consumers classify (bots.cjs:796-802); the split is a documented convention, not drift. Not reported as style. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Machine-reason prefixes on some refusals (`intake-port-invalid`, `grant-scope-unsupported`, `secret-name-invalid`) versus plain prose on others: the prefixed ones are the reasons `--json` consumers classify (bots.cjs:796-802); the split is a documented convention, not drift. Not reported as style.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Port validation difference between `schedule install intake:<provider>` (1024–65535, bots.cjs:600-601) and `intake listen` (1–65535, bots.cjs:639-641): intentional privilege difference, both messages state their own range. Not a defect. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Port validation difference between `schedule install intake:<provider>` (1024–65535, bots.cjs:600-601) and `intake listen` (1–65535, bots.cjs:639-641): intentional privilege difference, both messages state their own range. Not a defect.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Raising a new finding from CHK-023's coverage gap: the gap is the same defect glm-i1-1 already records; a second finding would duplicate it. Recorded as traceability context instead. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Raising a new finding from CHK-023's coverage gap: the gap is the same defect glm-i1-1 already records; a second finding would duplicate it. Recorded as traceability context instead.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Recording overlay protocols as pending: the traceability contract says leave out protocols not run, so they are omitted rather than padded. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Recording overlay protocols as pending: the traceability contract says leave out protocols not run, so they are omitted rather than padded.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Spec/implementation drift on the review scope: spec.md:68-83 and the review's actual surface agree; no mismatch found. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Spec/implementation drift on the review scope: spec.md:68-83 and the review's actual surface agree; no mismatch found.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The channel-offer answer grammar (`yes, no or later`, channel-setup.ts:1021) versus the typed-yes confirm (`Type yes to run them`, bots.cjs:1997-2002): each prompt states its own accepted answers at the point of ask. Not reported. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The channel-offer answer grammar (`yes, no or later`, channel-setup.ts:1021) versus the typed-yes confirm (`Type yes to run them`, bots.cjs:1997-2002): each prompt states its own accepted answers at the point of ask. Not reported.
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
[Review angles that were investigated and definitively eliminated -- consolidated from iteration dead-end data]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- dimension: none — this lineage's cap (2) is reached; the loop stops after this iteration with reason maxIterationsReached
- focus area for the merge: security and maintainability dimensions remain uncovered by this lineage; the cross-lineage merge and the operator decide whether a follow-up run covers them
- carry-forward: 1 active P1 (glm-i1-1) and 4 active P2 (glm-i1-2 .. glm-i1-5), all anchor-verified this iteration
- required evidence: n/a (loop ends)

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

resource-map.md not present; skipping coverage gate.

### Bounded Context Snapshot

- Target pointers: .skilled/bin/bots.cjs (CLI entry, arg parsing, help text, exit codes); .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts; setup-steps.ts; secrets.ts; channel-setup.ts (setup flow text, refusals, errors).
- Behavior claims: the CLI's help and usage lines must agree with what the parser accepts; refusal and error messages must say what to do next; exit codes must be consistent (usage error vs refusal vs failure); setup/first-run steps must not dead-end or name a command that does not exist.
- Reuse and conventions: the bots CLI is the operator surface for the system-skilled-bots skill; its verbs and flags are the contract the help text claims.
- Review risks and gaps: runtimes may print additional text from files outside the five scope files (for example lib modules those files import); such text is context evidence, and findings stay bound to the five scope files. Known issues to exclude: keychain refusal byte count (1984), missing --locked on ui-not-built/ui-unavailable lines.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `checklist_evidence` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | [] | - | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts | [] | - | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts | [] | - | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts | [] | - | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts | [] | - | 0 P0, 0 P1, 0 P2 | partial |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796352779668-mi7o2a, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T02:55:35Z
<!-- MACHINE-OWNED: END -->
