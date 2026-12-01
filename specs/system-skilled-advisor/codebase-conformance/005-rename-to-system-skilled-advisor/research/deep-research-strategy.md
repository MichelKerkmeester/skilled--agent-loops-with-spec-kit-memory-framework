---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Inventory everything that must be updated for a full rename of the skill `system-skill-advisor` to `system-skilled-advisor` in this repo (folder, SKILL.md `name`, graph-metadata `skill_id`, package name `@spec-kit/system-skill-advisor`, launcher `system-skill-advisor-launcher.cjs`, OpenCode plugin `system-skill-advisor.js`, runtime mirrors/symlinks, hooks on every runtime, CI workflows and path filters, .gitignore globs, dist-freshness package keys, daemon lease DB paths and process-name matching, mode-registry/routing ids, trigger index and retrieval fixtures, tests, AGENTS.md and the global ~/.claude/CLAUDE.md copy, doctor commands, installers/overlays for linked project repos). KEEP the short `skill-advisor` token unchanged (skill-advisor.cjs CLI, /doctor:skill-advisor, skill-advisor-hook.md, the Bash permission rule) and say where that boundary is ambiguous. Classify every hit as: must-change (machine-read, breaks loudly), must-change (breaks silently), doc/prose should-change, or frozen history (specs/, changelogs, benchmark reports: leave alone, and say whether a redirect entry in sk-doc cite-drift-redirects.json covers them). Produce a file-by-file inventory with counts, a safe cutover order, required rebuilds (advisor graph, trigger index, dist), and a rollback. Read-only research: do not rename or edit anything outside the spec folder.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [ ] Which files outside the skill folder and outside frozen history read the `system-skill-advisor` folder path or name in code or config (CI workflows and actions, .gitignore, launcher and IPC bridge, runtime hooks and plugins, package.json scripts, dist-freshness keys, orphan sweeper, session cleanup, socket server, pre-commit hook), and does each fail loudly or silently when missed?
- [ ] Which routing and identity surfaces key on the `system-skill-advisor` skill_id (graph-metadata files, mode-registry files, the advisor graph and its database, trigger-index.json, retrieval fixtures and allowlists, skill-root inventories and consumer matrices, sk-doc cite-drift redirects and relocation ledger), and which rebuild regenerates each?
- [ ] Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill (.dsh, .vibe, .claude, .opencode, .pi, .cursor, .codex, .skilled/changelog and .skilled/hooks links, AGENTS.md and ~/.claude/CLAUDE.md, the doctor agents-md manifest, doctor install, symlink, overlay and update flows)?
- [ ] Inside `.skilled/skills/system-skill-advisor/` (about 344 files), which hits are machine-read self paths (package name, build scripts, tests, schemas, Python scripts, hook adapters) versus prose, and where is the boundary with the kept short `skill-advisor` token ambiguous?
- [ ] Which hits are frozen history (specs/, changelogs, benchmark reports), does sk-doc cite-drift-redirects.json already cover them, and what is the safe cutover order, rebuild list and rollback?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Performing the rename or editing any file outside this spec folder.
- Renaming the short `skill-advisor` token (skill-advisor.cjs, /doctor:skill-advisor, skill-advisor-hook.md, the Bash permission rule).
- Rewriting frozen history under specs/, changelogs or benchmark reports.

---

## 5. STOP CONDITIONS
- All 10 iterations run (stop policy max-iterations).
- Stop early only on executor unavailability or three consecutive failed iterations.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
[None yet]

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- Pairing occurrence counts with narrow reads of callers exposed silent path-filter and cleanup failures that a global grep alone cannot classify. (iteration 1)
- following the metadata source to the documented rebuild workflow separated source edits from derived database and index outputs. (iteration 2)
- checking the live symlink targets separated direct skill-root links from whole-directory runtime links, which a text search alone does not establish. (iteration 3)
- following `createContext` through `loadManifest` to `planFileOverlay` exposed where source and destination values are anchored. The update workflow confirmed it checks the same per-tree manifest. (iteration 4)
- counting source/config references separately from ignored generated output exposed 14 compiled files that the ordinary search omitted. Reading test assertions distinguished active identity expectations from the frozen routing baseline. (iteration 5)
- reading the package script beside the central freshness registry exposed both halves of the dist build contract. Reading the graph workflow and trigger generator separately kept their rollback and regeneration duties distinct. (iteration 6)
- filtering JSON objects before counting produced a complete, reproducible set despite mixed row types. Excluding repin backups and scratch snapshots isolated the active linked-project manifest. (iteration 7)
- reading the linked tree's setting first established which manifest was active; parsing the manifest by row type separated overlay destinations from generated-path classification and regeneration commands. (iteration 8)
- comparing the manifest pin with `HEAD` and checking the local rename history directly tested whether an exact target existed, without mutating a vendored tree. (iteration 9)
- scanning tracked symlink blobs exposed references that a literal text search misses because Git stores the symlink target separately from the link path. (iteration 10)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- A file-extension filter missed the extensionless pre-commit hook; the separate check corrected the count. The default ripgrep walk also does not cover ignored build outputs or symlink targets. (iteration 1)
- literal search alone cannot establish whether path-valued metadata is consumed or whether historical citations are covered; those need the corresponding readers and path-resolution tests. (iteration 2)
- searching broad doctor assets produced more unrelated path references than could be classified in this pass, and the overlay/update contracts remain to be followed. (iteration 3)
- the generic in-tree fixture cannot reveal actual linked-project entries, and lexical counts do not distinguish live machine consumers from historical snapshots. (iteration 4)
- a glob-only `rg` search returned no dist files because the generated directory is ignored. The explicit path plus `--no-ignore` corrected the scan. This iteration did not review every Markdown file in the skill tree. (iteration 5)
- rg -c reports matching lines, not repeated token occurrences. A direct text-count pass confirmed 45 .gitignore occurrences. One initial search path was also wrong and was corrected using rg --files. (iteration 6)
- the first jq filter attempted object keys on string-valued rules and exited 5. The first gateway process substitution also reached the reader as empty input. The corrections used an explicit type check and piped the one-line delta record through `/dev/stdin`; both recovered paths returned the required evidence. A broad no-ignore search also included historical snapshots, so the manifest inventory was narrowed to canonical non-backup paths. (iteration 7)
- no concrete target commit was available, so the re-pin's exact copy and delete list could not be enumerated. (iteration 8)
- no post-rename commit was present, so there was no changed-path set to derive. (iteration 9)
- the re-pin target check found no commit with the renamed skill root, so no changed-path set could be calculated. (iteration 10)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text.

### A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable.

### No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried.

### None. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces.

### Running a staged or live re-pin without a post-rename target. No such operation was attempted. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Running a staged or live re-pin without a post-rename target. No such operation was attempted.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Running a staged or live re-pin without a post-rename target. No such operation was attempted.

### Using current `HEAD` as the post-rename target: its advisor subtree is unchanged from the pinned commit and still uses the old root. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Using current `HEAD` as the post-rename target: its advisor subtree is unchanged from the pinned commit and still uses the old root.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using current `HEAD` as the post-rename target: its advisor subtree is unchanged from the pinned commit and still uses the old root.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable. (iteration 1)
- None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces. (iteration 1)
- A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text. (iteration 2)
- None. (iteration 2)
- No source or path was rewritten. The previously blocked global replacement remains unsafe and was not retried. (iteration 7)
- Running a staged or live re-pin without a post-rename target. No such operation was attempted. (iteration 9)
- Using current `HEAD` as the post-rename target: its advisor subtree is unchanged from the pinned commit and still uses the old root. (iteration 9)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
- Which routing and identity surfaces key on `skill_id`, and exactly which advisor-graph, trigger-index and dist rebuild regenerates each? (iteration 1)
- Which hits inside the skill folder are live self-paths versus prose, and where should long identity stop while preserving `skill-advisor`? (iteration 1)
- How many frozen-history matches are covered by the redirects, and which remaining docs should change? (iteration 1)
- Which symlinks, runtime mirrors, user-level copies and linked-project installers carry the old path? (iteration 1)
- Which runtime mirrors, symlinks, user-level copies and linked-project install paths name the skill? (iteration 2)
- Which old-name hits inside the skill tree are live self-paths versus prose, while preserving the short skill-advisor token? (iteration 2)
- Which sk-doc inventory and consumer-matrix generator owns the root snapshots, and how much frozen history is covered by redirect rules? (iteration 2)
- What exact runtime package command rebuilds dist after the root rename? (iteration 2)
- Do the doctor overlay and update manifests, generators or linked-project copies contain additional skill-specific source or destination paths? (iteration 3)
- Which self-path references inside the renamed skill tree are machine-read versus prose, while keeping the short skill-advisor token unchanged? (iteration 3)
- How much frozen-history coverage is present in sk-doc cite-drift-redirects.json? (iteration 4)
- Which remaining machine-read runtime/test path literals fail loudly versus leave stale generated identity silently? (iteration 4)
- Which files outside the skill folder and outside frozen history read the old path or name, and which fail loudly versus silently? (iteration 5)
- Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill? (iteration 5)
- Inside the skill tree, which of the remaining prose and machine hits should change, and where is the full-name/short-token boundary ambiguous? (iteration 5)
- Which routing and identity surfaces key on `skill_id`, and which rebuild regenerates each? (iteration 5)
- Which frozen-history matches are covered by cite-drift redirects, and what is the complete cutover and rollback order? (iteration 5)
- Which actual linked-project overlay manifests contain advisor-specific source or destination paths? (iteration 6)
- Which remaining in-tree full-name references are machine-read, prose or historical, and which full-name-derived service and tool identifiers must remain compatible? (iteration 6)
- Which identity snapshots, mode registries, retrieval fixtures and consumer inventories need rebuilding, and what exact owner refreshes each one? (iteration 6)
- Which files across the full repository read the old identity, and which fail loudly or silently when missed? (iteration 6)
- Which frozen-history citations are covered by redirects, and which require a new live-root redirect entry? (iteration 6)
- What exact paths does the Barter re-pin select once a post-rename `--to` commit exists? (iteration 9)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
When a post-rename upstream commit becomes available, derive the exact re-pin additions and deletions from the Barter pin, `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff. Then validate every retained...

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Prior read-only analysis in this session (2026-11-29), all from `git grep` over tracked files:
- 16,292 files and 201,304 occurrences name `system-skill-advisor`; 15,629 files are under specs/, 344 inside the skill folder, about 150 elsewhere are machine-read.
- Folder-path readers seen: AGENTS.md:64 (Gate 2 hook doc path), system-spec-kit/runtime/hooks/claude/user-prompt-submit.ts:17 (TARGET_REL dist path), .github/workflows advisory-checks, prompt-card-sync, routing-registry-drift, skill-advisor-stress, skill-doc-frontmatter, spec-kit-check and .github/actions/setup/action.yml, .gitignore lines 65-82 and 160-163, runtime/package.json (`@spec-kit/system-skill-advisor`, dist-freshness `--package system-skill-advisor/runtime`).
- Symlinks into the folder: .dsh/skills/system-skill-advisor, .vibe/skills/system-skill-advisor, .skilled/changelog/system-skill-advisor, .skilled/hooks/skill-advisor/README.md; .claude/.opencode/.pi link the whole skills/ dir.
- sk-doc package_skill.py:1646 validate_name_matches_folder requires the frontmatter name to equal the folder name; graph-metadata skill_id equals both in every sibling skill.
- ~/.claude/CLAUDE.md is byte-identical to AGENTS.md; ~/.claude/settings.json does not name the skill; .claude/settings.local.json allows `Bash(node .skilled/bin/skill-advisor.cjs *)`.
- 494 non-spec files carry the short `skill-advisor` token; sk-doc cite-drift-redirects.json has 83 lines naming the long id.

resource-map.md not present; skipping coverage gate

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-11-29T07:43:30Z
