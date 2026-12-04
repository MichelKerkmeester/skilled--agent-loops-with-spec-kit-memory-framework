---
title: Deep Review Strategy - system-skilled-bots docs against the runtime
description: Review progress, dimension coverage, findings and exhausted approaches for the docs-vs-code lineage of the bots skill.
importance_tier: normal
contextType: planning
version: 1.0.0
---

# Deep Review Strategy - system-skilled-bots docs-vs-code lineage

## 1. OVERVIEW

### Purpose

Persistent review brain for this lineage: which dimensions remain, what was found, which approaches worked, and where the next iteration points.

### Usage

Read at every iteration. Updated in place by the iteration agent after each pass.

---

## 2. TOPIC

Doc-vs-code audit of the `system-skilled-bots` skill surfaces (`SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `USER-GUIDE.md`, and six mode-packet reference files) against `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- No style, wording, tone or formatting findings.
- No implementation of fixes; this lineage reports only.
- No review of the docs' subject matter as design opinion: a claim is judged only against what the code does.
- No review of the runtime for defects except where it contradicts a doc claim.

---

## 5. STOP CONDITIONS

- `config.stopPolicy` is `max-iterations` with `maxIterations` 3, so the loop runs all three iterations and treats convergence as telemetry.
- Terminal gate script must record `deep_review.terminal_gates_recorded` before synthesis.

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
- P1 (Required): 0
- P2 (Suggestions): 7
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading each quoted refusal line against the code line that emits it, instead of against the prose around it: found the enqueue source omission and the secret prompt abort gap (iteration 1).
- Extracting every fenced `bots ...` command line from the eleven scope docs and handing it to the real `parseArgs`: cleared every documented command example in one pass instead of reading them one by one (iteration 1).
- Diffing the approval table's word lists against `ACTION_WORDS` as sets rather than by eye: exact match, so the whole ladder's word vocabulary is cleared (iteration 1).
- Tracing each of the five named code changes to both its code line and the doc line that would have to agree with it, which separated two real gaps from three confirmed-clean changes (iteration 1).
- Resolving every citation from the doc's own directory and then reading the cited code line: cleared all `runtime/lib` anchors and found the packet-internal `cli-json.md` break in the same pass (iteration 2).
- Comparing the doc's own duplicate commands (the offered build versus the manual build) rather than comparing each to the code alone: found the `--locked` split in one comparison (iteration 3).
- Tracing each documented child-write refusal to the bar function that prints it, which cleared the whole security surface in one pass (iteration 3).

---

## 9. WHAT FAILED

- Hunting for a doc claim that `bots secret list` writes state, or that a drained malformed id keeps `.json`: neither claim exists in any scope doc, so both directions cost reads and produced nothing (iteration 1).
- Looking for a broken documented command: every fenced command parses, so command-level proof yields no finding and the remaining value is in prose claims about behavior (iteration 1).
- Treating a regex sweep of quoted `bots: <reason>` strings as evidence: template literals with interpolation produce false positives, so each candidate had to be confirmed by hand (iteration 1).
- Counting stale anchors with a symbol-window heuristic: 28 of 42 flagged, but hand-reading was still needed to separate real displacement from a citation that points inside the right function, so the count is only a scan result (iteration 2).
- Looking for a doc claim that diverges from the secret or setup code paths: every bar function and every secret rule matched, so the security pass produced no finding, only a cleared surface (iteration 3).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`ARCHITECTURE.md:439` claiming an empty drain still creates the state folders.** The fast path calls `queueFolders`, which calls `ensureIdentityState` (`request-queue.ts:140-142`), so the folders are made before the early return at `bots.cjs:870`. The claim holds; no finding. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`ARCHITECTURE.md:439` claiming an empty drain still creates the state folders.** The fast path calls `queueFolders`, which calls `ensureIdentityState` (`request-queue.ts:140-142`), so the folders are made before the early return at `bots.cjs:870`. The claim holds; no finding.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`ARCHITECTURE.md:439` drain-path citations.** `request-drain.ts:343` is `drainQueue`, `:169` is `routeOutcome`, `:426` holds the chat-retry rule and `request-queue.ts:44` is `RETRY_BOUND = 3`. All four hold. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`ARCHITECTURE.md:439` drain-path citations.** `request-drain.ts:343` is `drainQueue`, `:169` is `routeOutcome`, `:426` holds the chat-retry rule and `request-queue.ts:44` is `RETRY_BOUND = 3`. All four hold.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`ARCHITECTURE.md:787` claiming no `runtime/lib` module refuses on the run markers.** `dispatch.ts:578` sets the markers and no module refuses on them, so the claim holds. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`ARCHITECTURE.md:787` claiming no `runtime/lib` module refuses on the run markers.** `dispatch.ts:578` sets the markers and no module refuses on them, so the claim holds.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`bot-definition.md:58` claiming a skill body over the bound refuses the run and the list over the bound refuses it.** `skills.ts:113-160` returns `skill-too-large` and `skills-over-budget` exactly, and the checker fails them under its own ids. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`bot-definition.md:58` claiming a skill body over the bound refuses the run and the list over the bound refuses it.** `skills.ts:113-160` returns `skill-too-large` and `skills-over-budget` exactly, and the checker fails them under its own ids.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`INSTALL-GUIDE.md:302` building without `--locked` while the CLI's own offer uses `--locked`.** The unqualified command still builds the same crate; the guide states the offered command with `--locked` at `:145` and `:316`. Deferred to the maintainability iteration as a consistency question rather than a correctness contradiction. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`INSTALL-GUIDE.md:302` building without `--locked` while the CLI's own offer uses `--locked`.** The unqualified command still builds the same crate; the guide states the offered command with `--locked` at `:145` and `:316`. Deferred to the maintainability iteration as a consistency question rather than a correctness contradiction.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`INSTALL-GUIDE.md:650-651` printing an un-locked build command.** Those rows reproduce the CLI's own message text at `bots.cjs:3236,3247` word for word, so they are not a doc defect; the instruction lines are, which is finding 1. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`INSTALL-GUIDE.md:650-651` printing an un-locked build command.** Those rows reproduce the CLI's own message text at `bots.cjs:3236,3247` word for word, so they are not a doc defect; the instruction lines are, which is finding 1.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`SKILL.md:39` claiming `bots schedule uninstall` takes service and listener ids.** `labelFor` maps `listen:`, `intake:`, `daemon:` and `tunnel:` ids to their own labels (`installer.ts:189-199`), and `uninstallSchedule` routes through it. Claim holds. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`SKILL.md:39` claiming `bots schedule uninstall` takes service and listener ids.** `labelFor` maps `listen:`, `intake:`, `daemon:` and `tunnel:` ids to their own labels (`installer.ts:189-199`), and `uninstallSchedule` routes through it. Claim holds.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`status-and-inbox.md:101` claiming every exit 4 under `--json` writes the object.** `writeRefusal` is used for the config refusal and for the index failure in `statusVerb` (`bots.cjs:2867,2874`), so the object form holds; only the file the sentence points at is wrong (finding 3). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`status-and-inbox.md:101` claiming every exit 4 under `--json` writes the object.** `writeRefusal` is used for the config refusal and for the index failure in `statusVerb` (`bots.cjs:2867,2874`), so the object form holds; only the file the sentence points at is wrong (finding 3).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`status-and-inbox.md:107` omitting `--bell` from the flags `bots ui` forwards.** `uiVerb` does forward `--bell` (`bots.cjs:3244`), but the doc line is a positive statement about `--mono` and `--ascii` rather than a closed list, and `USAGE` documents `--bell` (`bots.cjs:171-174`). Recorded as wording, not a contradiction, per the focus rule against style findings. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`status-and-inbox.md:107` omitting `--bell` from the flags `bots ui` forwards.** `uiVerb` does forward `--bell` (`bots.cjs:3244`), but the doc line is a positive statement about `--mono` and `--ascii` rather than a closed list, and `USAGE` documents `--bell` (`bots.cjs:171-174`). Recorded as wording, not a contradiction, per the focus rule against style findings.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`status-and-inbox.md:39-40` claiming status prints and emits listener and quarantined rows.** `status.ts:537-591` builds both arrays and the report carries them, so the claim holds. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`status-and-inbox.md:39-40` claiming status prints and emits listener and quarantined rows.** `status.ts:537-591` builds both arrays and the report carries them, so the claim holds.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`status-and-inbox.md:44` claiming `bots status --rebuild` rebuilds the index first.** `statusVerb` calls `status.rebuildStatusIndex` before `statusReport` under `--rebuild` (`bots.cjs:2891,2897`). Claim holds. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`status-and-inbox.md:44` claiming `bots status --rebuild` rebuilds the index first.** `statusVerb` calls `status.rebuildStatusIndex` before `statusReport` under `--rebuild` (`bots.cjs:2891,2897`). Claim holds.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A stale `secret-keychain-unavailable` exit class in the docs.** `SECRET_USAGE_REASONS` (`bots.cjs:235`) still maps that reason to exit 2, but no scope doc prints the reason, so there is no doc line to contradict. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A stale `secret-keychain-unavailable` exit class in the docs.** `SECRET_USAGE_REASONS` (`bots.cjs:235`) still maps that reason to exit 2, but no scope doc prints the reason, so there is no doc line to contradict.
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

[Review angles investigated and eliminated -- consolidated from iteration dead ends]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining — synthesis
- Focus area: consolidate the seven open findings into the review report, run the terminal gates and close the lineage
- Reason: the configured three iterations are spent (`stopPolicy: max-iterations`, `maxIterations: 3`); convergence is telemetry for this run
- Rotation status: correctness, traceability, maintainability and security each reviewed at least once
- Blocked/productive carry-forward: productive -- tracing each documented refusal to the bar function that prints it cleared the whole security surface in one pass
- Required evidence: the findings registry plus this iteration's file:line set
- Recovery note: none

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: the eleven scope files, led by `.skilled/skills/system-skilled-bots/SKILL.md` (139 lines) and `USER-GUIDE.md` (2688 lines); the code side is `.skilled/bin/bots.cjs` (3554 lines) plus the `runtime/lib/*.ts` modules it calls.
- Behavior claims to verify: the CLI's documented verb table, option forms, exit-code table (0 success, 1 internal, 2 usage, 3 refused, 4 needs a terminal, 5 awaiting a decision), state folders, env variables and setup steps named in the docs.
- Reuse and conventions: `bots.cjs`'s `USAGE` block is the CLI's own contract text; `EXIT_CODES` and the refusal vocabulary live in `runtime/lib`; docs must agree with both.
- Review risks and gaps: the docs are long and prose-heavy, so a claim is only reported when a code line can be quoted against it; recent code changes (enqueue source refusals, drained id suffix, secret prompt abort keys, `secret list` state writes, setup job undo ids) are the highest-yield places for stale doc text.

---

## 14. CROSS-REFERENCE STATUS

<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 3 | Doc-to-code trace holds for every behavior claim checked except the seven recorded findings; the coverage gate still reports `traceability-incomplete` because `checklist_evidence` is not applicable to a files target. |
| `checklist_evidence` | core | notApplicable | 2 | The review target is a set of doc files, not a spec packet; no `checklist.md` or `implementation-summary.md` exists for it. |
| `skill_agent` | overlay | pass | 2 | The four `/bots:*` commands, `/doctor:bots` and the four packet folders the mode table names all exist and route as claimed. |
| `playbook_capability` | overlay | pass | 3 | The Telegram setup walk and the derived secret-name bound match `channel-setup.ts` and the secret-name grammar. |
| `agent_cross_runtime` | overlay | notApplicable | 2 | The review target is a hub skill with no agent definitions of its own, so cross-runtime parity has nothing to compare. |
| `feature_catalog_code` | overlay | notApplicable | 2 | `feature-catalog/` is outside the declared review scope, so its anchors were not audited. |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW

<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/skills/system-skilled-bots/SKILL.md` | correctness, traceability | 2 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/README.md` | correctness, traceability | 2 | 1 | finding R2-P2-002 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | correctness, traceability | 2 | 1 | finding R2-P2-001 |
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | maintainability, security | 3 | 1 | finding R3-P2-001 |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | correctness, traceability, maintainability | 3 | 2 | findings R1-P2-002, R3-P2-002 |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | maintainability, security | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/approval-ladder.md` | correctness, security | 1 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md` | maintainability, security | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md` | correctness, security | 3 | 1 | finding R1-P2-001 |
| `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md` | maintainability, security | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md` | correctness, traceability | 3 | 1 | finding R2-P2-003 |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES

<!-- MACHINE-OWNED: START -->
- Max iterations: 3 (stopPolicy max-iterations)
- Convergence threshold: 0.1
- Session lineage: sessionId=fanout-deepseek-1796345003084-kjg7y1, parentSessionId=2026-12-04T00:43:00Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T00:43:57.000Z
<!-- MACHINE-OWNED: END -->
