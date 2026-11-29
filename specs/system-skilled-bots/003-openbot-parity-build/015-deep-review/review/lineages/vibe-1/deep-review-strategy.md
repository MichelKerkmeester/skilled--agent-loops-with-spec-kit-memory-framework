---
title: Deep Review Strategy - vibe-1 lineage
description: Runtime strategy for the vibe-1 fan-out lineage of the phase 015 deep review over the OpenBot parity build.
trigger_phrases:
  - "deep review strategy"
  - "review dimension tracking"
  - "exhausted review approaches"
  - "review session tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - vibe-1 Lineage

Runtime strategy for the `vibe-1` fan-out lineage. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for this review lineage. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
Review: specs/system-skilled-bots/003-openbot-parity-build (spec-folder). Fan-out lineage `vibe-1` of the phase 015 deep review. Frontier nodes bound to this lineage: F-1-001 (contracts-and-state modules) and F-1-006 (CLI front door, definition checker, CI workflow).

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
- Not a fix pass: this lineage is read-only against the review target and reports findings only.
- Not a re-derivation of the 24 seeded findings: each is confirmed or refuted by its `F` id with file:line evidence.
- Not a review of the other four lineages' frontier nodes (F-1-002 through F-1-005 and F-1-007 onward).
- Not a build or test run of the repository tooling: `npm test`, `validate.sh`, and `generate-context.js` are out of scope for this lineage.

---

## 5. STOP CONDITIONS
- Convergence per `convergence.cjs` stop decision (threshold 0.10, stopPolicy `convergence`).
- `maxIterations` 24 reached.
- Three consecutive failed iterations (status `error` or `timeout`).
- Wall-clock budget `maxDurationMinutes` 120 reached.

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
- P1 (Required): 12
- P2 (Suggestions): 7
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Reading the contract document first and then the writer it cites: every citation defect and the one validator gap fell out of the comparison, and the record shapes themselves could be cleared in the same pass (iteration 1)
- Checking the contract envelope table against each printing site: seven `--json` verbs cleared in one pass, and the one real gap (the checker apps row) fell out of reading the refusal branches rather than the happy path (iteration 2)

- Running the design document own verification table against the code: four stale rows fell out in one pass, and the table is the cheapest traceability probe in the packet (iteration 3)
- Reading the exit-code table row by row and then the function that returns each code: the one code whose condition is broader than its row fell out, and the tty gates and the `secret set` stdin path cleared in the same pass (iteration 4)
- Taking the seeded rows that name one file and checking each claim against the folder itself: six rows confirmed and one refuted in a single pass, and the refutation was a two-command search for the checker the row names (iteration 5)
- Searching the playbook for the verb string rather than the scenario title: all four uncovered verbs fell out in one pass, and the index table confirmed the gap is in the group design rather than a missing row (iteration 6)
- Running the style checklist as a scan over all fourteen scoped modules at once: four rules cleared in one pass and the two format deviations were the only residue (iteration 7)
- Taking a census of the whole test suite before calling a missing section header a defect: 20 of 24 suite files carry none, so the four CLI suites follow the convention and the finding was ruled out instead of filed (iteration 8)
- Searching the router file for each probe phrase instead of re-running the probes: all three probe results reproduced from the file alone, which is the cheapest way to confirm a routing row (iteration 9)
- Enumerating the versioning contract own file list instead of sampling it: ten state files verified in one pass and the queue entry was found in `request-record.ts` rather than the module named for the queue (iteration 10)

---

## 9. WHAT FAILED
- Reading four small modules in one batched `cat` call: the tool truncated the output and each file had to be re-read, which cost budget without adding evidence (iteration 1)
- Trusting a seeded finding file list without re-reading the files: F012 named seven test files as headerless, and all seven carry a `// MODULE:` header now, so the row was stale (iteration 2)

- Reading a design document as prose instead of running its commands: the first pass over `leak-checks.md` read as correct until the quoted line numbers were checked (iteration 3)
- Trusting the two exit-code tests as coverage of the exit table: both use a stub child that exits 0 or a pre-dispatch guard refusal, so neither exercises a non-zero child exit and the broader condition at `runner.ts:1673` stayed invisible (iteration 4)
- Counting the FILES table with a regex that required a plain `.ts` name: it missed the `better-sqlite3.d.ts` row and made the table look one row shorter than it is, so the count had to be redone by hand (iteration 5)
- Reading BOT-045 by its title alone: the title reads like a display assertion, and only the body showed it draws key rows and the tab bar rather than payload rows (iteration 6)
- Measuring comment density on the raw line count: the divider header and prose block inflated `approval-ladder.ts` to 3.2 per 10 lines, and the body measures 2.1, so the first reading was a phantom finding (iteration 7)
- Reading `bots.cjs` line 2 as the header line: the shebang and the strict directive push the header to line 3, so a line-2 check reports a missing header on a file that has one (iteration 8)
- Treating the last eight seeded rows as one pass: two of them (F014, F020) need a checklist this lineage never loaded and a rebuild that writes outside the lineage, so they had to be deferred rather than confirmed (iteration 9)
- Looking for the queue entry version in `request-queue.ts`: the entry shape and its validator live in `request-record.ts`, so the first module read reported it unversioned (iteration 10)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### "`--as <me>` without a tty is a privilege escalation": ruled out. The gate allows it only when the name equals the OS user (`bots.cjs:273`), which is the documented "unless it is you" rule. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "`--as <me>` without a tty is a privilege escalation": ruled out. The gate allows it only when the name equals the OS user (`bots.cjs:273`), which is the documented "unless it is you" rule.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`approval-ladder.ts` breaks the comment-density rule": ruled out once the header block is excluded; the body measures 2.1 comments per 10 lines. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "`approval-ladder.ts` breaks the comment-density rule": ruled out once the header block is excluded; the body measures 2.1 comments per 10 lines.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`bots channel unlink` is an alias of `link` and needs no scenario": ruled out. It has its own dispatch branch and two option refusals (`bots.cjs:344-345`). -- RULED OUT (iteration 6, 1 attempt)
- What was tried: "`bots channel unlink` is an alias of `link` and needs no scenario": ruled out. It has its own dispatch branch and two option refusals (`bots.cjs:344-345`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`bots ui` looks for a binary the crate does not build": ruled out. `Cargo.toml:16-18` declares `[[bin]] name = "bots-ui"`, the name `bots.cjs:1987` resolves. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "`bots ui` looks for a binary the crate does not build": ruled out. `Cargo.toml:16-18` declares `[[bin]] name = "bots-ui"`, the name `bots.cjs:1987` resolves.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`bots.cjs` is missing its module header": ruled out. The header sits at lines 3 to 5, behind the shebang and the strict directive. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: "`bots.cjs` is missing its module header": ruled out. The header sits at lines 3 to 5, behind the shebang and the strict directive.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`listSecrets` prints a stored value": ruled out. It builds each row from five named fields (`secrets.ts:888-891`). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "`listSecrets` prints a stored value": ruled out. It builds each row from five named fields (`secrets.ts:888-891`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`postRunCauses` accepts a fourth key or a non-string name": ruled out. `run-record.ts:420-428` requires exactly three keys and a string array. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "`postRunCauses` accepts a fourth key or a non-string name": ruled out. `run-record.ts:420-428` requires exactly three keys and a string array.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`request.grant` accepts a scope outside `once`/`deny`": ruled out. `run-record.ts:399-402` checks the scope literal and the action kind against `ALL_ACTION_KINDS`. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "`request.grant` accepts a scope outside `once`/`deny`": ruled out. `run-record.ts:399-402` checks the scope literal and the action kind against `ALL_ACTION_KINDS`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "`secret set` echoes the value": ruled out. The prompt path sets raw mode and writes nothing but the prompt and a newline (`bots.cjs:1661-1688`). -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "`secret set` echoes the value": ruled out. The prompt path sets raw mode and writes nothing but the prompt and a newline (`bots.cjs:1661-1688`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A `--json` verb prints a human line on stdout": ruled out for `status` (`bots.cjs:1831` routes info to stderr when `--json` is set) and for `routines` (`bots.cjs:2292` writes its warning to stderr). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "A `--json` verb prints a human line on stdout": ruled out for `status` (`bots.cjs:1831` routes info to stderr when `--json` is set) and for `routines` (`bots.cjs:2292` writes its warning to stderr).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A later matching stage rescues the probe phrasings": ruled out. The stage-one vocabulary is the closed list `graph-metadata.json:44` states, and no later stage widens it. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: "A later matching stage rescues the probe phrasings": ruled out. The stage-one vocabulary is the closed list `graph-metadata.json:44` states, and no later stage widens it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A scoped file parks deferred work in a marker": ruled out. The marker count is zero in all six files. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: "A scoped file parks deferred work in a marker": ruled out. The marker count is zero in all six files.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A scoped module has a gap in its section numbering": ruled out, all fourteen run contiguously from 1. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "A scoped module has a gap in its section numbering": ruled out, all fourteen run contiguously from 1.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A scoped module is missing its `// MODULE:` header": ruled out, all fourteen carry one at line 2. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: "A scoped module is missing its `// MODULE:` header": ruled out, all fourteen carry one at line 2.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A secret shorter than 8 characters is silently unredacted by mistake": ruled out as a defect. `leak-checks.md:35` states the floor and files it as threat-model row T9, and `dispatch.ts:61` documents why the floor exists. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "A secret shorter than 8 characters is silently unredacted by mistake": ruled out as a defect. `leak-checks.md:35` states the floor and files it as threat-model row T9, and `dispatch.ts:61` documents why the floor exists.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "A state file the versioning contract names is written without a version": ruled out across all ten. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: "A state file the versioning contract names is written without a version": ruled out across all ten.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The CI workflow reads a path its sparse checkout excludes": ruled out; no suite reads under `review/`, `scratch/`, `research/` or `z_archive/`. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: "The CI workflow reads a path its sparse checkout excludes": ruled out; no suite reads under `review/`, `scratch/`, `research/` or `z_archive/`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The FILES table lists a module that no longer exists": ruled out. All 49 rows resolve to a file in the folder. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: "The FILES table lists a module that no longer exists": ruled out. All 49 rows resolve to a file in the folder.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The four CLI suites are missing their section headers": ruled out as a defect. Twenty of the twenty-four suite files carry none, so the four follow the convention rather than break it. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: "The four CLI suites are missing their section headers": ruled out as a defect. Twenty of the twenty-four suite files carry none, so the four follow the convention rather than break it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The module count is a group count": ruled out. The sentence introduces the one-row-per-file table. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: "The module count is a group count": ruled out. The sentence introduces the one-row-per-file table.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The needs-you item gained a version key": ruled out, `needs-you.ts` carries no `schemaVersion` reference. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: "The needs-you item gained a version key": ruled out, `needs-you.ts` carries no `schemaVersion` reference.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The needs-you item validator accepts a stored `state` key": ruled out. `ITEM_KEYS` has no `state`, so `validateNeedsYouItem` refuses it `unknown-key` at `needs-you.ts:196-197`. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: "The needs-you item validator accepts a stored `state` key": ruled out. `ITEM_KEYS` has no `state`, so `validateNeedsYouItem` refuses it `unknown-key` at `needs-you.ts:196-197`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The playbook index is missing rows for scenarios that exist": ruled out. The index and the folder agree at 1,063 lines and three screen files. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: "The playbook index is missing rows for scenarios that exist": ruled out. The index and the folder agree at 1,063 lines and three screen files.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The recursion guard can be bypassed by a scheduled fire": ruled out. The guard runs before any child (`executor-audit.ts:1591-1599`) and the scheduled-fire environment only relaxes the `--as` gate (`bots.cjs:278`). -- RULED OUT (iteration 4, 1 attempt)
- What was tried: "The recursion guard can be bypassed by a scheduled fire": ruled out. The guard runs before any child (`executor-audit.ts:1591-1599`) and the scheduled-fire environment only relaxes the `--as` gate (`bots.cjs:278`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The secrets index is written world-readable": ruled out. `secrets.ts:342` writes with `STATE_FILE_MODE` (0600) and `prepareFolder` chmods the folder 0700 and re-narrows the index on every write (`secrets.ts:353-361`). -- RULED OUT (iteration 3, 1 attempt)
- What was tried: "The secrets index is written world-readable": ruled out. `secrets.ts:342` writes with `STATE_FILE_MODE` (0600) and `prepareFolder` chmods the folder 0700 and re-narrows the index on every write (`secrets.ts:353-361`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### "The three probes were run against a stale router file": ruled out. The file on disk holds the same literal lists the probes name, so the result reproduces. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: "The three probes were run against a stale router file": ruled out. The file on disk holds the same literal lists the probes name, so the result reproduces.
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
- `bots ui` resolving a binary the crate does not build: ruled out, `Cargo.toml:16-18` declares `[[bin]] name = "bots-ui"` (iteration 2, evidence: `.skilled/crates/bots-tui/Cargo.toml:16`)
- A `--json` verb printing a human line on stdout: ruled out for `status` and `routines` (iteration 2, evidence: `.skilled/bin/bots.cjs:1831`)
- The CI workflow reading a path its sparse checkout excludes: ruled out, no suite reads under `review/`, `scratch/`, `research/` or `z_archive/` (iteration 2, evidence: `.github/workflows/bots-runtime.yml:139`)
- Seeded finding F012 (A-01) refuted: all seven named test files carry a `// MODULE:` header (iteration 2, evidence: `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts:2`)
- A stored `state` key on a needs-you item: ruled out, `ITEM_KEYS` has no `state` and the validator refuses it `unknown-key` (iteration 1, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:196`)
- A fourth key or a non-string name in `postRunCauses`: ruled out, the validator requires exactly three keys and a string array (iteration 1, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:420`)
- A `request.grant` scope outside `once`/`deny`: ruled out, the validator checks the scope literal and the action kind (iteration 1, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:399`)

- A secret shorter than 8 characters being unredacted by mistake: ruled out, `leak-checks.md:35` states the floor as threat-model row T9 (iteration 3, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:61`)
- The secrets index being world-readable: ruled out, the index is written 0600 and the folder chmodded 0700 on every write (iteration 3, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:342`)
- `listSecrets` printing a stored value: ruled out, each row is built from five named fields (iteration 3, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:888`)
- `--as <me>` without a tty being a privilege escalation: ruled out, the gate allows it only when the name equals the OS user (iteration 4, evidence: `.skilled/bin/bots.cjs:273`)
- `secret set` echoing the value: ruled out, the prompt path sets raw mode and writes only the prompt and a newline (iteration 4, evidence: `.skilled/bin/bots.cjs:1661`)
- The recursion guard being bypassed by a scheduled fire: ruled out, the guard runs before any child and the scheduled-fire environment only relaxes the `--as` gate (iteration 4, evidence: `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1591`)
- Seeded finding F011 (C-06) refuted: it names `check_readme_references.py` and an `S5-readme-references` battery row, and neither string occurs anywhere in the repository (iteration 5, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:80`)
- A FILES table row naming a module that no longer exists: ruled out, all 49 rows resolve to a file in the folder (iteration 5, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:45`)
- The playbook index missing rows for scenarios that exist: ruled out, the index and the folder agree at 1,063 lines and three screen files (iteration 6, evidence: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1048`)
- `bots channel unlink` being an alias of `link` that needs no scenario: ruled out, it has its own dispatch branch and two option refusals (iteration 6, evidence: `.skilled/bin/bots.cjs:344`)
- A scoped module missing its `// MODULE:` header or having a gap in its section numbering: ruled out, all fourteen carry the header at line 2 and run contiguously from 1 (iteration 7, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts:2`)
- `approval-ladder.ts` breaking the comment-density rule: ruled out once the header block is excluded, the body measures 2.1 comments per 10 lines (iteration 7, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:1`)
- `bots.cjs` missing its module header: ruled out, the header sits at lines 3 to 5 behind the shebang and the strict directive (iteration 8, evidence: `.skilled/bin/bots.cjs:3`)
- The four CLI suites missing their section headers: ruled out as a defect, 20 of the 24 suite files carry none (iteration 8, evidence: `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:1`)
- The three probes having been run against a stale router file: ruled out, the file on disk holds the same literal lists the probes name (iteration 9, evidence: `.skilled/skills/system-skilled-bots/hub-router.json:59`)
- A later matching stage rescuing the probe phrasings: ruled out, the stage-one vocabulary is the closed list `graph-metadata.json:44` states (iteration 9, evidence: `.skilled/skills/system-skilled-bots/graph-metadata.json:44`)
- A state file the versioning contract names being written without a version: ruled out across all ten (iteration 10, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:174`)
- The needs-you item gaining a version key: ruled out, `needs-you.ts` carries no `schemaVersion` reference (iteration 10, evidence: `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:97`)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining
- Focus area: synthesis — the traceability closeout is complete and the coverage gate's last input is satisfied
- Reason: both bound nodes covered across all four canonical dimensions, all 24 seeded rows dispositioned, and the versioning contract verified complete
- Rotation status: F-1-001 all four dimensions covered; F-1-006 all four dimensions covered; cross-reference fallback complete; traceability closeout complete
- Blocked/productive carry-forward: productive — enumerating the contract's own file list turned a vague "records are versioned" claim into ten verified rows
- Required evidence: none; the next step is the terminal gates and the synthesis report

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder), 380 scope files listed in `review-scope-files.txt`. Frontier F-1-001 covers `.skilled/skills/system-skilled-bots/runtime/lib/{actor,routine,routine-state,memory,action-kind,approval-ladder,secrets,secret-matcher,skills,definition,state-root,run-record,needs-you,label}.ts` plus `contracts/records.md`. Frontier F-1-006 covers `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, the four `cli-*.vitest.ts` suites, `.github/workflows/bots-runtime.yml` and `contracts/cli-json.md`.
- Behavior claims: the phase 001 to 014 acceptance criteria, the `contracts/` documents (records, refusals, cli-json), and the docs that name verbs, flags, fields and files.
- Reuse and conventions: the SKILLED TypeScript and Rust checklists, the `// MODULE:` header convention, and the existing runtime module patterns.
- Review risks and gaps: the review target is read-only; the seeded findings in `review/seeded-findings.json` are prior-phase filings that must be confirmed or refuted by id, not re-derived.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 1, 2, 3 | `contracts/records.md` sections 1, 2, 4, 6, 7, 8 checked against their writers (iteration 1); every `--json` envelope in `contracts/cli-json.md` section 2 checked against its printing verb (iteration 2); `contracts/records.md` section 8 and `008-vault/design/leak-checks.md` checked against `secrets.ts` and the code the design quotes (iteration 3) |
| `checklist_evidence` | core | notApplicable | 1 | iteration 1 reviewed runtime modules and a contract, not a phase checklist |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | pending | - | - |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | D1 | 1 | 0 P0, 1 P1, 0 P2 | complete |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | D1 | 1 | 0 P0, 0 P1, 2 P2 | complete |
| `.skilled/bin/bots.cjs` | D1 | 2 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | D1 | 2 | 0 P0, 1 P1, 0 P2 | complete |
| `.github/workflows/bots-runtime.yml` | D1 | 2 | 0 P0, 0 P1, 0 P2 | complete |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | D1 | 2 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts` | D1, D2 | 3 | 0 P0, 0 P1, 1 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/secret-matcher.ts` | D2 | 3 | 0 P0, 0 P1, 0 P2 | complete |
| `specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md` | D2 | 3 | 0 P0, 0 P1, 1 P2 | complete |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 24
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-vibe-1-1795942815799-kltu0c, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-11-29T10:00:00Z
<!-- MACHINE-OWNED: END -->
