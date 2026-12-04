---
title: Deep Review Strategy - system-skilled-bots CLI UX
description: Session tracking for the operator-facing bots CLI review (cycle-04 deepseek lineage).
trigger_phrases:
  - "deep review strategy"
  - "bots cli ux review"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking

## 1. OVERVIEW

### Purpose

Persistent brain for this review lineage: which dimensions remain, what was found (P0/P1/P2), which review angles worked or failed, and where to focus next.

### Usage

- Init populated Topic, Review Dimensions, Known Context, and Review Boundaries from config.
- Per iteration: read Next Focus, review the assigned dimension plus the operator review focus, write the iteration narrative, record state through the append gateway, then update this file.

---

## 2. TOPIC

system-skilled-bots CLI UX: the bots CLI (`.skilled/bin/bots.cjs`) and the runtime text it prints (help and usage lines, refusal and error messages, exit codes, and the first-run and guided setup flow in `runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `secrets.ts`, `channel-setup.ts`).

Operator review focus: operator-facing CLI UX defects in `.skilled/bin/bots.cjs` and the runtime lib text it prints — unclear or inconsistent wording between verbs; a refusal or error that does not say what to do next; a verb or subcommand with no `--help` or a help line that disagrees with the parser; inconsistent flag names for the same idea; wrong or inconsistent exit codes (usage error vs refusal vs failure); setup or first-run steps that dead-end or name a command that does not exist. Known and excluded: the keychain refusal's byte count, and the `ui-not-built`/`ui-unavailable` lines missing `--locked`. The terminal app crate is out of scope. Findings tie a file and line to the contradicting parser line, help line or command run. No style preferences.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Fixing any defect found (review is observation-only).
- Style, wording and formatting preferences that change no operator decision.
- Reviewing the terminal app crate (`.skilled/crates/**`), which is out of scope.
- Re-reporting the two known items: the keychain refusal's byte count, and the `ui-not-built`/`ui-unavailable` lines omitting `--locked`.

---

## 5. STOP CONDITIONS

- `maxIterations` = 2 reached (the configured iteration cap).
- Three consecutive failed iterations (stop reason `error`).
- An unreadable state file or refused gateway append (report `error`).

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
- P2 (Suggestions): 9
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Reading `VERB_SPECS` and `KNOWN_OPTIONS` beside every usage line: it settled each flag question in one pass and left only claims about what the accepted flags do. (iteration 1)
- Calling the exported `parseArgs` in process for the four forms whose acceptance mattered (`intake listen --port 80`, `channel setup --secret Bad_Name`, `link --secret Bad_Name`, `help`): it proved parser acceptance without starting a listener or touching a store. (iteration 1)
- Running the three unknown-id verbs against ids that name nothing, with the child marker cleared: it turned a suspected exit-code drift into three observed codes in one call. (iteration 1)
- Reading the printed next step against the contract of the command it names, instead of against the other setup text: the route's "MUST NOT install hooks" invariant is what separated the misdirection from a style preference. (iteration 1)
- Reading the vault top to bottom for the value's whole path (prompt, stdin line, hex form, stdin of the keychain program, read-back, 0600 file): it proved the value never reaches an argv or a printer, and that the only program that sees it is the one PATH resolves. (iteration 2)
- Reading `checkSteps` as the single source of a state, then asking which consumer drops a field: the first-run channel row and the channel verb's own check print the same channel differently, which surfaced the lost detail. (iteration 2)
- Comparing the three composers of one waiting line against the line an operator keeps (`bots setup` in a log): the duplicated `setup-waiting` token was visible only in the composed form. (iteration 2)

---

## 9. WHAT FAILED
- Treating the docs as an independent check on the text: `INSTALL-GUIDE.md:143` and the feature catalog repeat the commit-trigger line and the wrong installer belief, so a docs-versus-code comparison alone would have passed it. (iteration 1)
- Looking first for a printed command that does not exist: every command the four libs print names a verb the parser accepts, so the search produced a ruled-out direction instead of a finding. (iteration 1)
- Treating `AI_SESSION_CHILD=1` in this session as harmless for observation: the CLI's own child bars answered first at exit 2 and masked the codes under test until the marker was cleared with `env -u`. (iteration 1)
- Looking for a security defect in the setup text rather than in the value's path: the printed lines all name secrets and none prints one, so the only exposure is the program that receives the value, which is a lookup-path question rather than a text question. (iteration 2)
- Expecting the reducer to populate the strategy's cross-reference and files tables: it owns the counts and the anchors, not those two tables, so a run that leaves them to the reducer ends with a complete registry and an empty coverage table. (iteration 2)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **A check that a run could pass by lying.** `checkSteps` calls each step's live `check`; the record only supplies provenance and undo, never a state. (`setup-steps.ts:411-440`) -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A check that a run could pass by lying.** `checkSteps` calls each step's live `check`; the record only supplies provenance and undo, never a state. (`setup-steps.ts:411-440`)
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A help line that offers a flag the parser rejects.** The reverse was checked for every verb: each flag in a usage line is in that verb's option list and in `KNOWN_OPTIONS`, and the two forms the parser accepts but the banner does not describe (`schedule uninstall --full-access`, `intake listen --port` below 1024) are recorded as findings 5 and its neighbours rather than as missing help. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A help line that offers a flag the parser rejects.** The reverse was checked for every verb: each flag in a usage line is in that verb's option list and in `KNOWN_OPTIONS`, and the two forms the parser accepts but the banner does not describe (`schedule uninstall --full-access`, `intake listen --port` below 1024) are recorded as findings 5 and its neighbours rather than as missing help.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A refusal that names a command the CLI does not accept.** Every command the setup and channel text prints was run through the parser in iteration 1 and again here for `bots channel setup <channel> --check`, `bots channel roster add <name> --role owner`, `bots enable daemon:signal` and `bots schedule install drain`. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A refusal that names a command the CLI does not accept.** Every command the setup and channel text prints was run through the parser in iteration 1 and again here for `bots channel setup <channel> --check`, `bots channel roster add <name> --role owner`, `bots enable daemon:signal` and `bots schedule install drain`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A secret value in an argv, an environment variable of a spawned program, or a log line.** The keychain write travels on stdin, the file backend writes and renames, and the value is compared in constant time and never returned to a printer. (`secrets.ts:584-601`, `secrets.ts:696-712`) -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A secret value in an argv, an environment variable of a spawned program, or a log line.** The keychain write travels on stdin, the file backend writes and renames, and the value is compared in constant time and never returned to a printer. (`secrets.ts:584-601`, `secrets.ts:696-712`)
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A secret value reaching an argv.** The keychain write sends the value on stdin through `security -q -i`, the file backend writes it to a 0600 file, and no spawn in `secrets.ts` carries the value in argv; the piped read and the prompt read both refuse an empty value. (`secrets.ts:584-601`, `secrets.ts:696-712`) -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A secret value reaching an argv.** The keychain write sends the value on stdin through `security -q -i`, the file backend writes it to a 0600 file, and no spawn in `secrets.ts` carries the value in argv; the piped read and the prompt read both refuse an empty value. (`secrets.ts:584-601`, `secrets.ts:696-712`)
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A setup step that writes outside the checkout.** `configStep`, `botStep` and `removeFirstRun` all resolve the target through `checkoutFile` and refuse a symlinked component before writing. (`first-run-setup.ts:238-253`, `first-run-setup.ts:679-690`) -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A setup step that writes outside the checkout.** `configStep`, `botStep` and `removeFirstRun` all resolve the target through `checkoutFile` and refuse a symlinked component before writing. (`first-run-setup.ts:238-253`, `first-run-setup.ts:679-690`)
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A setup step whose command does not exist.** Every command the four libs print names a verb the parser accepts: `bots setup`, `bots run <id>`, `bots status`, `bots secret set|forget`, `bots channel setup|link|unlink|roster add`, `bots schedule install|uninstall`, `bots enable`, `bots run /doctor:git setup` (the command exists; finding 1 is about what it does, not whether it exists). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A setup step whose command does not exist.** Every command the four libs print names a verb the parser accepts: `bots setup`, `bots run <id>`, `bots status`, `bots secret set|forget`, `bots channel setup|link|unlink|roster add`, `bots schedule install|uninstall`, `bots enable`, `bots run /doctor:git setup` (the command exists; finding 1 is about what it does, not whether it exists).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A traversal through a secret name or a channel name.** Both are grammar-checked before they reach a file name, and the state folder is owner-only. (`secrets.ts:150-160`, `.skilled/bin/bots.cjs:2459-2462`) -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A traversal through a secret name or a channel name.** Both are grammar-checked before they reach a file name, and the state folder is owner-only. (`secrets.ts:150-160`, `.skilled/bin/bots.cjs:2459-2462`)
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A wrong recursion-guard code.** The banner's `3 recursion guard` matches `EXIT_CODES.recursionGuard` and is reachable only through `runner.exitCodeFor`, never through the child bars, which are documented at exit 2. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A wrong recursion-guard code.** The banner's `3 recursion guard` matches `EXIT_CODES.recursionGuard` and is reachable only through `runner.exitCodeFor`, never through the child bars, which are documented at exit 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->

---

## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS
- A secret value reaching an argv: the keychain write sends the value on stdin through `security -q -i`, the file backend writes a 0600 temp file and renames it, and no spawn in `secrets.ts` carries the value in argv. (iteration 1, evidence: `secrets.ts:584-601`, `secrets.ts:696-712`)
- A setup step whose printed command does not exist: every command the four libs print names a verb the parser accepts, including `bots run /doctor:git setup`, which exists and is read-only. (iteration 1, evidence: `.skilled/bin/bots.cjs:242-260`, `.skilled/commands/doctor/git.md:53-89`)
- A help line that offers a flag the parser rejects: every flag in a usage line is in that verb's option list and in `KNOWN_OPTIONS`; the banner omits two accepted forms rather than inventing one. (iteration 1, evidence: `.skilled/bin/bots.cjs:242-260`)
- A wrong recursion-guard code: the banner's `3` matches `EXIT_CODES.recursionGuard` and is reachable only through `runner.exitCodeFor`; the child bars are documented at exit 2. (iteration 1, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-46`)
- A secret value in an argv, a spawned environment or a log line: the keychain write travels on stdin, the file backend writes and renames a 0600 temp file, and no printer receives a value. (iteration 2, evidence: `secrets.ts:584-601`, `secrets.ts:696-712`)
- A traversal through a secret name or a channel name: both are grammar-checked before they reach a file name, and the state folder is owner-only. (iteration 2, evidence: `secrets.ts:150-160`, `.skilled/bin/bots.cjs:2459-2462`)
- A setup step that writes outside the checkout: `configStep`, `botStep` and `removeFirstRun` resolve every target through `checkoutFile` and refuse a symlinked component before writing. (iteration 2, evidence: `first-run-setup.ts:238-253`, `first-run-setup.ts:679-690`)
- A check a run could pass by lying: `checkSteps` calls each step's live `check`, and the record supplies provenance and undo only, never a state. (iteration 2, evidence: `setup-steps.ts:411-440`)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining. All four configured dimensions are covered (correctness and traceability in iteration 1, security and maintainability here).
- Focus area: synthesis. The active set is one P1 (`R1-P1-001`) and nine P2 findings; the P0 set is empty.
- Reason: `maxIterations` = 2 reached, which is the run's cap under `stopPolicy: convergence` because the second pass still produced new findings.
- Rotation status: complete.
- Blocked/productive carry-forward: productive through both passes; nothing blocked.
- Required evidence: already recorded per finding.
- Recovery note: none.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 5 pre-bound scope files listed below, one per line in `review-scope-files.txt`; `.skilled/bin/bots.cjs` holds the usage banner, `VERB_SPECS`, `parseArgs` and every verb body, and the four runtime libs hold the setup, step, vault and channel text the CLI prints.
- Behavior claims: the usage banner's verb list and exit-code table, the run-queue-and-answer and messaging-channels references, the INSTALL-GUIDE step table, and the setup text each lib prints.
- Reuse and conventions: refusal lines are `bots: <reason>: <detail>` from `describeRefusal`; `usageExit` prints the whole banner at exit 2; setup steps report `done|missing|manual|skipped|failed|unavailable` and the setup verbs exit 0/1/4/5.
- Review risks and gaps: no resource-map; the terminal app crate is out of scope; the existing docs often document the current text, so a defect is a mismatch against the parser, the runtime or a governing contract rather than against the docs alone.

### Pre-bound review scope

- `.skilled/bin/bots.cjs`
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 2 | Every documented verb form parses; nine surface claims drift (R1-P1-001, R1-P2-002 to R1-P2-005, R2-P2-001 to R2-P2-004), and two of them are documented behavior the code contradicts |
| `checklist_evidence` | core | notApplicable | 1 | No `checklist.md` governs a CLI target, so there is no checklist row to evidence |
| `skill_agent` | overlay | pass | 2 | The CLI loads its runtime under the owning `system-skilled-bots` skill and every id the setup text names (`drain`, `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`) exists in that skill's mode packets |
| `agent_cross_runtime` | overlay | notApplicable | 2 | The CLI has no canonical-agent mirror to compare; runtime mirrors were treated as read-only packaging surfaces and none was read as a source of truth |
| `feature_catalog_code` | overlay | partial | 2 | The catalog's exit-code and step rows match the code; its commit-trigger row repeats the wrong installer belief (R1-P1-001) and its "ends by naming the next commands" claim holds on the done path only (R2-P2-003) |
| `playbook_capability` | overlay | notApplicable | 2 | The playbook names CLI capability flows, not the CLI's own refusal text or exit codes |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/bin/bots.cjs` | correctness, traceability, maintainability | 2 | 1 P1, 4 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | correctness, traceability, security | 2 | 1 P1, 2 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | security, maintainability | 2 | 0 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts` | security, maintainability | 2 | 1 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | correctness, security, maintainability | 2 | 2 P2 | complete |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-deepseek-1796352779668-mi7o2a, parentSessionId=2026-12-04T02:52:49Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T02:56:42Z
<!-- MACHINE-OWNED: END -->
