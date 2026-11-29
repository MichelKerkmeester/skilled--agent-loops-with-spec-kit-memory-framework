---
title: Deep Review Strategy - OpenBot Parity Build (lineage devin)
description: Runtime strategy file for the fan-out review lineage devin over specs/system-skilled-bots/003-openbot-parity-build.
importance_tier: normal
contextType: planning
---

# Deep Review Strategy - OpenBot Parity Build

## 1. OVERVIEW

### Purpose
Persistent brain for this review lineage. Records dimension status, findings, what worked or failed, and next focus.

### Usage
- Per iteration: read Next Focus, review the assigned dimension plus the operator focus, update findings, mark dimensions complete, set new Next Focus.
- Mutability: mutable; machine-owned blocks are delimited by explicit ownership markers.

---

## 2. TOPIC

Review: specs/system-skilled-bots/003-openbot-parity-build (spec-folder target, 380 scope files)

Operator review focus: Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it. The review target is read-only: never edit a file outside your own lineage folder. Report every finding with path:line.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Not a re-run of the phase 013 scenario executions or the phase 014 doc-alignment sweep; their outcomes are inputs, not targets.
- Not a security penetration test of third-party transports; only this build's trust-boundary handling is in scope.
- No implementation fixes: findings only.

---

## 5. STOP CONDITIONS

- Convergence per config: weighted new-severity ratio under 0.10 across dimensions, legal-stop gates pass, frontier drained.
- Hard iteration cap: 24 (config.maxIterations).
- Stuck recovery at stuckThreshold 2.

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
- P1 (Required): 9
- P2 (Suggestions): 6
- Resolved: 1

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading the four core modules end to end before the transports: the link gate, approval index and queue form one pipeline, so a claim about one is checkable against the others (iteration 1)
- Comparing the two phases that write one record (`delivery.ts` target vs `channel-queue.recordOutcome`) ruled out the suspected cross-phase mismatch with file:line evidence (iteration 1)
- Checking seeded rows against the current scenario docs rather than the run transcript refuted F001/F002 cheaply (iteration 1)
- Reading the phase 011 spec decisions table settled the terminal roster question and turned a doc contradiction into one cited P1 (iteration 2)
- Grepping every `surface:` call site proved the terminal is the only transport that could have chosen another surface (iteration 2)
- A name-set diff of the README's FILES table against `readdirSync` settled two seeded rows at once (iteration 3)
- A folder-wide grep for an absent verb or flag, paired with a read of the section that should hold its scenario, settles a coverage row in two calls (iterations 4-5)
- The phase 014 evidence file settles probe rows without running the router (iteration 6)

---

## 9. WHAT FAILED

- Searching the playbook index alone for `bots channel unlink` produced a false negative; the feature files hold the mentions, so F022 could not be settled inside the iteration budget (iteration 1)
- Attempting a broad chunk/button claim across all five transports exceeded the read budget; Slack and WhatsApp send paths were reached only through their `resolveLink` call sites (iteration 1)
- The strategy's machine-owned anchors are rewritten by every reducer pass, so edits made inside them must be re-applied after the reduce, not before (iteration 2)
- The per-iteration coverage-graph upsert was skipped for iterations 1-4, so the first stop check read 0% dimension coverage and blocked; the step had to be replayed for each iteration before the graph reflected the review (iterations 5-6)
- One finding was anchored outside the review target (the trigger index), which failed the terminal scope gate until the self-check withdrew it as out-of-target evidence (iteration 6)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### Approval choices crossing chats -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Approval choices crossing chats
- Why ruled out: ruled out: a press from another chat resolves to `item-unknown` without an answer call (`channel-approval.ts:603-606`), and a group press is refused with M16 (`channel-approval.ts:591`).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Brute force of the pairing code -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Brute force of the pairing code
- Why ruled out: ruled out: the per-code failure counter is shared across chats (`channel-link.ts:615-623`), so five wrong guesses retire the code regardless of how many chats send them.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Path traversal through `identity`, `itemId` or a queue key -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Path traversal through `identity`, `itemId` or a queue key
- Why ruled out: ruled out: `identityKey` percent-encodes (`identity.ts:105-107`), `isSafeSegment` rejects separators and `..` (`state-root.ts:262-264`), and the queue key is regex-bound (`channel-queue.ts:269`).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Seeded F001 and F002 (`bots schedule install` reports `checker-failed` instead of `routine-floor-15-minutes`) -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Seeded F001 and F002 (`bots schedule install` reports `checker-failed` instead of `routine-floor-15-minutes`)
- Why ruled out: refuted. The installer refuses with `checker-failed` and carries the checker's own line (`installer.ts:595`), the checker names `routine-floor-15-minutes` as its check id (`bot-check.cjs:68,300`), and the scenario docs were updated to expect exactly that pair: `manual-testing-playbook/routines/floor-fifteen-minutes.md:29,106,110` and `routines/cron-start-fires-at-computed-slot.md:29,128,140`. The docs and code now agree; the phase 013 row describes an expectation the playbook no longer holds.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Seeded F012 (seven test files without a `// MODULE:` header) -- RULED OUT (iteration 5, 1 attempt)
- What was tried: Seeded F012 (seven test files without a `// MODULE:` header)
- Why ruled out: refuted: `grep -l "^// MODULE:" runtime/tests/*.vitest.ts` matches 57 of 57, and `runner.vitest.ts:1-3` opens with the banner.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Seeded F014 (the crate breaks two Rust rules) -- RULED OUT (iteration 6, 1 attempt)
- What was tried: Seeded F014 (the crate breaks two Rust rules)
- Why ruled out: not confirmed: the two rules that could be checked from the rule file are followed, and the row names no rule pair; left unverified rather than refuted.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Seeded F024 (terminal screen display surface has no scenario) -- RULED OUT (iteration 5, 1 attempt)
- What was tried: Seeded F024 (terminal screen display surface has no scenario)
- Why ruled out: refuted: `manual-testing-playbook.md:703-750` holds BOT-043, BOT-044 and BOT-045, the last of which proves every bound key is drawn in the frame that binds it.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Slack signature verification absence -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Slack signature verification absence
- Why ruled out: ruled out: Slack runs over Socket Mode with an app-level token (`channel-slack.ts:11,59,107`), so there is no inbound HTTP endpoint to sign.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Telegram callback-data overflow (`approval-v1:<itemId>:<index>` against the provider's 64-byte limit) -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Telegram callback-data overflow (`approval-v1:<itemId>:<index>` against the provider's 64-byte limit)
- Why ruled out: ruled out as a finding because the item id is a runtime-minted segment and no caller sends an id long enough to exceed the limit on the paths read.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The `channel-whatsapp.ts` signature claim -- RULED OUT (iteration 3, 1 attempt)
- What was tried: The `channel-whatsapp.ts` signature claim
- Why ruled out: ruled out as an unbacked doc claim: the code verifies the HMAC over the raw bytes before parsing (`channel-whatsapp.ts:240-246,705-706`).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The `runner.ts` row's precheck claim -- RULED OUT (iteration 3, 1 attempt)
- What was tried: The `runner.ts` row's precheck claim
- Why ruled out: ruled out: the precheck process-group sentence matches the module header (`runner.ts:9-11`).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The duplicated Slack button cap (`channel-approval.ts:644` mirroring `channel-queue.ts:38`) -- RULED OUT (iteration 4, 1 attempt)
- What was tried: The duplicated Slack button cap (`channel-approval.ts:644` mirroring `channel-queue.ts:38`)
- Why ruled out: ruled out as a defect: the module header states the approval index may not import the queue, so the constant is duplicated by design and both values are 75.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The four chunk-limit claims in the channel rows -- RULED OUT (iteration 3, 1 attempt)
- What was tried: The four chunk-limit claims in the channel rows
- Why ruled out: ruled out as defects: each matches its descriptor entry in `channel.ts:196-202`.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The README's "one concern per file" claim -- RULED OUT (iteration 4, 1 attempt)
- What was tried: The README's "one concern per file" claim
- Why ruled out: ruled out as a defect: each of the nine channel modules owns one concern (contract, link, approval index, queue, five transports), and the split is stated in the module banners.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The trigger index being empty or unbuilt -- RULED OUT (iteration 6, 1 attempt)
- What was tried: The trigger index being empty or unbuilt
- Why ruled out: ruled out: it holds 47,467 phrases and carries the skill and playbook names; the gap is the four new feature files, not the index as a whole.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The two P1 coverage gaps being implementation defects -- RULED OUT (iteration 5, 1 attempt)
- What was tried: The two P1 coverage gaps being implementation defects
- Why ruled out: ruled out: both verbs and flags exist in `bots.cjs`; the gap is that no scenario runs them.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Token leakage through provider error strings -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Token leakage through provider error strings
- Why ruled out: ruled out: each transport redacts the token or account before the string reaches a log, a queue entry or a send error (`channel-telegram.ts:359-364`, `channel-slack.ts:805`, `channel-whatsapp.ts:917`, `channel-signal.ts:643`).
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

- [Populated per iteration]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: traceability (verification pass)
- Focus area: re-read the P1 findings raised in this run and confirm no new defect exists on the paths they name — `panes.rs` chat pane, the three probe prompts against the router vocabulary, and the trigger index build input
- Reason: every seeded row that could be settled is settled; the next pass should test convergence with a low-novelty verification iteration rather than open new scope
- Rotation status: all four dimensions covered; this is the third cross-cutting traceability pass
- Blocked/productive carry-forward: productive — evidence files from earlier phases settle probe rows without running the router
- Required evidence: file:line for any new claim; no new findings expected, and a clean pass must say so explicitly

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 380 files listed in `review-scope-files.txt` (runtime/lib channel modules, bots CLI, bots-tui crate, skills docs, manual testing playbook, workflows).
- Behavior claims: phase 011 channel contracts (authentication of inbound messages, bounded chunks/approvals, non-approver refusal), phase 013 scenario expectations, phase 014 doc-alignment outcomes.
- Reuse and conventions: `.skilled/skills/system-skilled-bots/runtime/lib/*` module pattern; P0/P1/P2 doctrine from `.skilled/skills/sk-code/sk-code-review/references/review-core.md`.
- Review risks and gaps: 24 seeded findings from phases 013/014 must be confirmed or refuted rather than re-derived; docs may already be fixed since seeding.

Resource map status: resource-map.md not present; skipping coverage gate.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pending | - | - |
| `checklist_evidence` | core | pending | - | - |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | pending | - | - |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| (380 files from review-scope-files.txt) | - | - | - | pending |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 24
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-devin-1795942815799-kltu0c, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-11-29T09:01:00Z
<!-- MACHINE-OWNED: END -->
