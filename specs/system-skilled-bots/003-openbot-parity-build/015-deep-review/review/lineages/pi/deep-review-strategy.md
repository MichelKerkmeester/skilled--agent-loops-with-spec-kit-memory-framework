# Deep Review Strategy - OpenBot parity build (fan-out lineage `pi`)

## 1. REVIEW CHARTER

- Target: `specs/system-skilled-bots/003-openbot-parity-build` (spec folder, 15 child phases plus `contracts/` and the shared spec docs)
- Review target type: spec-folder
- Dimensions: correctness, security, traceability, maintainability
- Stop conditions: composite convergence below `convergenceThreshold` 0.10, or `maxIterations` 24, whichever comes first; expansive frontier veto applies while a node is open
- Success criteria: every configured dimension covered, both core traceability protocols recorded, seeded findings F001-F024 either confirmed or refuted with file:line evidence

---

## 2. TOPIC

Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Seeded findings F001-F024 from phases 013 and 014 are confirmed or refuted with file:line evidence and cited by their F id.

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Implementing fixes: this loop reports findings only.
- Reviewing code outside the declared 380-file scope list (`review-scope-files.txt`).
- Re-deriving the 24 seeded findings from scratch; each is confirmed or refuted in place.
- Auditing the `.skilled/skills/system-deep-loop` loop runtime itself, beyond reading it for contract evidence.

---

## 5. STOP CONDITIONS

- `convergence.cjs` returns `STOP_ALLOWED` and the frontier holds no open or active node.
- `maxIterations` 24 reached.
- Stuck count at `stuckThreshold` 2 for the active frontier node.
- Wall-clock budget `maxDurationMinutes` 120 from `createdAt`.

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
- P2 (Suggestions): 19
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading a module header or a doc row as a falsifiable claim and finding the branch or the file that could falsify it: produced twelve confirmed seeded rows and five new findings without a single phantom (iterations 1, 2, 5, 8).
- Reconciling a count against the filesystem or a corpus-wide grep instead of eyeballing it: the FILES-table row count (48 of 50 modules) and the four playbook gaps were settled by counting, not by impression (iteration 2).
- Diffing a capability matrix and a CLI option table against the docs that promise them: proved the `--mono`, `--full-access`, `--conversation` and numbered-reply claims accurate (iterations 7, 11).
- Refuting a candidate against its own guard before writing it: six candidates died this way (run-id traversal, the memory-cap retry, the choice-word answer, the lockout reset, the vault file default, the native-runtime claim) (iterations 1, 3, 4, 9, 10).
- Keeping the seeded F ids on confirmed rows so the original phase keeps authorship (iteration 2).

---

## 9. WHAT FAILED

- No runtime execution: no bot run, install, channel send or UI launch was performed, so behaviour is proven by call-path reading and by the code's own tests, never by an observed run (all iterations).
- The coverage graph was seeded at init but not projected per iteration until the stop pass, so the first stop decision read `uncovered_dimensions` at 0% and was blocked; replaying the per-iteration upsert lifted it to 1.0 (iterations 1-12, corrected before synthesis).
- A first row count of the FILES table read 49 rows as 49 listed modules, because the declaration file's row was counted as a module; the correction came from listing disk files against row keys (iteration 2).
- A depth-2 node (F-2-009) was admitted from a single call site's evidence, and its four iterations found no active defect; the duplication finding in iteration 12 is the only product, so the node cost more than it returned (iterations 9-12).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### "`--mono` is a `bots ui` flag the CLI does not accept": refuted, the CLI never accepts it and never should: it passes it to the crate binary, exactly as the doc says. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "`--mono` is a `bots ui` flag the CLI does not accept": refuted, the CLI never accepts it and never should: it passes it to the crate binary, exactly as the doc says.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`readQuarantineReasons` is dead code that can be removed outright": it is used by the test suite, so removal is a decision about test coverage rather than a no-op. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: "`readQuarantineReasons` is dead code that can be removed outright": it is used by the test suite, so removal is a decision about test coverage rather than a no-op.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`readQuarantineReasons` parses reason files without a guard, so a torn file breaks the status reader": the parse is unguarded (`request-queue.ts:352-356`), but the function has no production caller, so the exposure is a dead export, not a reachable crash. Carried to a maintainability pass rather than raised here. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "`readQuarantineReasons` parses reason files without a guard, so a torn file breaks the status reader": the parse is unguarded (`request-queue.ts:352-356`), but the function has no production caller, so the exposure is a dead export, not a reachable crash. Carried to a maintainability pass rather than raised here.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A chat message can close its own conversation block": refuted. The escape covers the reserved tokens with an optional closing slash, any case, and a lookahead for space, `>`, `/` or end (`memory.ts:177-179`), and the render replaces line feeds so one message stays one line (`conversation.ts:496`). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "A chat message can close its own conversation block": refuted. The escape covers the reserved tokens with an optional closing slash, any case, and a lookahead for space, `>`, `/` or end (`memory.ts:177-179`), and the render replaces line feeds so one message stays one line (`conversation.ts:496`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A crash between the seen-key marker and the inbox rename loses a request": documented as the chosen trade at `request-queue.ts:14-16` and `:149`, so it is a decision, not drift. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "A crash between the seen-key marker and the inbox rename loses a request": documented as the chosen trade at `request-queue.ts:14-16` and `:149`, so it is a decision, not drift.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A doc tells an operator to link the terminal channel": refuted, no doc names that command. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: "A doc tells an operator to link the terminal channel": refuted, no doc names that command.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A group participant can answer as the linked actor": refuted, groups are refused before the prompt is resolved. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: "A group participant can answer as the linked actor": refuted, groups are refused before the prompt is resolved.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A non-approver can start a link and answer as themselves": refuted, `startLink` refuses a non-approver before writing a code. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: "A non-approver can start a link and answer as themselves": refuted, `startLink` refuses a non-approver before writing a code.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A precheck that is skipped on the settle retry lets a proposal past the memory bound": refuted. `appendMemoryEntry` re-checks inside itself (`memory.ts:282-288`). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "A precheck that is skipped on the settle retry lets a proposal past the memory bound": refuted. `appendMemoryEntry` re-checks inside itself (`memory.ts:282-288`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A prompt that was never delivered can be answered": refuted, the candidate filter requires the queue entry to be `delivered` (`channel-approval.ts:548`). -- RULED OUT (iteration 9, 1 attempt)
- What was tried: "A prompt that was never delivered can be answered": refuted, the candidate filter requires the queue entry to be `delivered` (`channel-approval.ts:548`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A redelivered chat message answers twice": refuted at the adapter seam, which marks the platform message id seen before it answers, and the answer seam treats the second identical answer as a duplicate (telegram and slack at `:485-486`, `answer.ts:333-339`). -- RULED OUT (iteration 9, 1 attempt)
- What was tried: "A redelivered chat message answers twice": refuted at the adapter seam, which marks the platform message id seen before it answers, and the answer seam treats the second identical answer as a duplicate (telegram and slack at `:485-486`, `answer.ts:333-339`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A restarted bot forgets a lockout and lets a guessing chat continue": refuted, lockouts are read back from the same file the writer maintains. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: "A restarted bot forgets a lockout and lets a guessing chat continue": refuted, lockouts are read back from the same file the writer maintains.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A review item's answer can overwrite an already recorded decision through `--no-resume`": no CLI flag exposes the branch, and the one production caller passes a fixed text, so the route is not in reach. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "A review item's answer can overwrite an already recorded decision through `--no-resume`": no CLI flag exposes the branch, and the one production caller passes a fixed text, so the route is not in reach.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A review item's request id makes the bot wait for a resume that never runs": refuted, because both hold predicates exclude review kinds (`needs-you.ts:449-453`, `:483-491`). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "A review item's request id makes the bot wait for a resume that never runs": refuted, because both hold predicates exclude review kinds (`needs-you.ts:449-453`, `:483-491`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A typed choice word answers the newest prompt when two are open": refuted. `parseReply` returns `chat` for any line that is not a bare number or yes/no (`channel-approval.ts:654-663`), so the line never reaches the answer call. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: "A typed choice word answers the newest prompt when two are open": refuted. `parseReply` returns `chat` for any line that is not a bare number or yes/no (`channel-approval.ts:654-663`), so the line never reaches the answer call.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "An item's `runId` can traverse outside the state root because `proposalFile` and `readRunRecord` join it": refuted. `needs-you.ts:198` requires `id === runId` and `isSafeSegment(id)`, so a stored item cannot carry a traversing run id. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "An item's `runId` can traverse outside the state root because `proposalFile` and `readRunRecord` join it": refuted. `needs-you.ts:198` requires `id === runId` and `isSafeSegment(id)`, so a stored item cannot carry a traversing run id.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "Nine verbs missing from the hub docs is a documentation gap": refuted as a defect, each is in its mode reference and the hub carries no verb list of its own. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "Nine verbs missing from the hub docs is a documentation gap": refuted as a defect, each is in its mode reference and the hub carries no verb list of its own.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The `delivery.ts` row might be right because only desktop sends from the CLI": refuted, `CHAT_CHANNELS` and `deliverRecord` handle all five (`delivery.ts:49-55`), and `feature-catalog/operator-loop/run-delivery.md` already documents five. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "The `delivery.ts` row might be right because only desktop sends from the CLI": refuted, `CHAT_CHANNELS` and `deliverRecord` handle all five (`delivery.ts:49-55`), and `feature-catalog/operator-loop/run-delivery.md` already documents five.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The adapters duplicate the answer decision itself": refuted, the decision lives once in `answerFromChat`; what is copied is the call site and its `delivered` predicate. -- RULED OUT (iteration 12, 1 attempt)
- What was tried: "The adapters duplicate the answer decision itself": refuted, the decision lives once in `answerFromChat`; what is copied is the call site and its `delivered` predicate.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The answer header's refusal list is the only drift in the pipeline": already reported as R1-P2-002; not re-raised here. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: "The answer header's refusal list is the only drift in the pipeline": already reported as R1-P2-002; not re-raised here.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The bot template tells an author a `native` runtime is refused while the code defaults to it": refuted, the default exists in `definition.ts:101` but `posture.ts:94-96` refuses it before any dispatch, which is exactly what the template warns. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "The bot template tells an author a `native` runtime is refused while the code defaults to it": refuted, the default exists in `definition.ts:101` but `posture.ts:94-96` refuses it before any dispatch, which is exactly what the template warns.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The catalog restating entry text is drift": refuted as a defect, it is the index the set describes, and the counts and the key claims still agree. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: "The catalog restating entry text is drift": refuted as a defect, it is the index the set describes, and the counts and the key claims still agree.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The drain's `requestIds` filter can dispatch more than the one chat request it names": refuted, the filter compares the stripped file name against the wanted set (`request-drain.ts:230-232`). -- RULED OUT (iteration 5, 1 attempt)
- What was tried: "The drain's `requestIds` filter can dispatch more than the one chat request it names": refuted, the filter compares the stripped file name against the wanted set (`request-drain.ts:230-232`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The duplicated stamp block can lose a generation": refuted, every branch that writes the item sets `changed` and every branch that sets it calls the stamp (`answer.ts:365,369,382,395,404,405,430`). -- RULED OUT (iteration 6, 1 attempt)
- What was tried: "The duplicated stamp block can lose a generation": refuted, every branch that writes the item sets `changed` and every branch that sets it calls the stamp (`answer.ts:365,369,382,395,404,405,430`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The playbook asserts a numbered reply on a buttons channel": refuted, BOT-033 names the terminal transport and says Signal and WhatsApp share the grammar. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: "The playbook asserts a numbered reply on a buttons channel": refuted, BOT-033 names the terminal transport and says Signal and WhatsApp share the grammar.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The playbook's `--value` turn asserts a flag the CLI accepts": refuted, the turn exists to prove the flag is an unknown option and the verb's table holds only `store` (`bots.cjs:182`). -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "The playbook's `--value` turn asserts a flag the CLI accepts": refuted, the turn exists to prove the flag is an unknown option and the verb's table holds only `store` (`bots.cjs:182`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The playbook's absence of `--full-access` may be covered by a schedule scenario that names the sandbox without the flag": refuted by a corpus-wide grep for `full-access`, which returns no file, so no scenario names the sandbox at all. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "The playbook's absence of `--full-access` may be covered by a schedule scenario that names the sandbox without the flag": refuted by a corpus-wide grep for `full-access`, which returns no file, so no scenario names the sandbox at all.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The playbook's inline scenarios duplicate the scenario files and will drift": today they agree at 58/58 with matching ids; recorded as a maintenance risk rather than a finding because no drift exists to act on. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: "The playbook's inline scenarios duplicate the scenario files and will drift": today they agree at 58/58 with matching ids; recorded as a maintenance risk rather than a finding because no drift exists to act on.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The references use `--http`, which the CLI lacks": refuted, it belongs to `signal-cli`, which the doc names. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "The references use `--http`, which the CLI lacks": refuted, it belongs to `signal-cli`, which the doc names.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The state-root references may resolve because the checker walks upward": refuted, the walk starts at the README folder inside the checkout and never reaches the user state root (`check_readme_references.py:60`). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "The state-root references may resolve because the checker walks upward": refuted, the walk starts at the README folder inside the checkout and never reaches the user state root (`check_readme_references.py:60`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The vault defaults to a file store, weaker than the documented keychain": refuted, `secrets.ts:827-829` prefers the keychain and falls back only when the host offers no program. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "The vault defaults to a file store, weaker than the documented keychain": refuted, `secrets.ts:827-829` prefers the keychain and falls back only when the host offers no program.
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

[None yet]

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining
- Focus area: the frontier is drained once F-2-009 closes; the next step is the stop decision, which the convergence script computes
- Reason: all three nodes now have all four dimensions covered
- Rotation status: all dimensions complete for F-2-009
- Required evidence: none
- Recovery note: none

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `review-scope-files.txt` holds the 380 in-scope files. The heavy surfaces are `.skilled/skills/system-skilled-bots/runtime/lib/*` (50 modules), `.skilled/skills/system-skilled-bots/runtime/tests/*` (57 vitest files), `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/*`, the skill's doc set (`SKILL.md`, `README.md`, mode READMEs, `feature-catalog/`, `manual-testing-playbook/`) and the child phase packets `001`-`014`.
- Behaviour claims: phase packets carry `spec.md`/`acceptance-criteria.md`/`implementation-summary.md`; the seed file `review/seeded-findings.json` carries 24 findings filed by phases 013 and 014 with `file` and `observed` fields.
- Reuse and conventions: severity scale is P0/P1/P2 only; seeded rows carry their own `ownSeverity`, so a seeded P1 whose own severity is P2 is calibrated against the reviewed code rather than accepted at face value.
- Review risks and gaps: `resource-map.md` is absent, so the Resource Map Coverage Gate is skipped. Runtime mirrors (`.claude/`, `.opencode/`) are packaging surfaces and read-only.

---

## 14. CROSS-REFERENCE STATUS

<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pending | - | - |
| `checklist_evidence` | core | pending | - | - |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | notApplicable | - | No agent definition is in scope; the runtime mirrors are read-only packaging surfaces |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW

<!-- MACHINE-OWNED: START -->
| Area | Files | Last Iteration | Status |
|------|-------|----------------|--------|
| `.skilled/skills/system-skilled-bots/runtime/lib/` | 50 modules | - | not started |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | 57 test files | - | not started |
| `.skilled/skills/system-skilled-bots/scripts/` | helpers | - | not started |
| `.skilled/skills/system-skilled-bots/` docs | SKILL.md, README.md, mode docs, feature-catalog, playbook | - | not started |
| `.skilled/crates/bots-tui/` | crate sources, tests, design docs | - | not started |
| `.skilled/bin/bots.cjs`, `.github/workflows/bots-runtime.yml` | entry point, CI | - | not started |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES

<!-- MACHINE-OWNED: START -->
- Max iterations: 24
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-pi-1795942815799-kltu0c, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-11-29T09:01:20Z
<!-- MACHINE-OWNED: END -->
