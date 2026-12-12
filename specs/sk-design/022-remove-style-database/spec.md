---
title: "Feature Specification: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator"
description: "sk-design-md-generator carries an opt-in SQLite style database and an in-memory SQLite FTS ranker that the generator does not need. This packet deletes both and leaves the flat-file engine with one lexical ranking path."
trigger_phrases:
  - "remove style database"
  - "remove the sqlite style database and the fts"
  - "sk-design-md-generator sqlite removal"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `main` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The style library in sk-design-md-generator ships a persistent SQLite style database with its own indexer, vector store, operator commands, migration adapter, differential oracle and test suites, and the flat-file engine also builds a throwaway SQLite FTS5 index on every query. The operator decided the generator needs no database or SQLite feature at all, so this code is dead weight that every reader, test run and fixture has to carry.

### Purpose
The style library answers every query and hydration from flat files with one lexical ranker, and no file under the skill imports `node:sqlite`.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ rg -l "node:sqlite" .skilled/skills/sk-design/sk-design-md-generator/styles/lib .skilled/skills/sk-design/sk-design-md-generator/styles/tests | wc -l
      11
$ git ls-files <database paths> | wc -l
      43
$ node style-library.mjs query --request '{"text":"product interface restrained motion","limit":3}' | jq .rankingMode
"fts5-bm25"
$ node --test styles/tests/engine/index.mjs   (summary)
ℹ tests 20  ℹ pass 20  ℹ fail 0
$ node --test styles/tests/database/index.mjs   (summary)
ℹ tests 73  ℹ pass 73  ℹ fail 0
```
The database paths are `styles/lib/database`, `styles/tests/database`, `styles/tests/oracle`, `styles/database` and `styles/lib/engine/persistent-adapter.mjs`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Delete the persistent style database: its modules, its migration adapter, its differential oracle, its tests and its git-ignored publication folder.
- Remove the in-memory SQLite FTS5 ranker so the bounded source scan is the only lexical ranker, and rename its module to match.
- Drop the `--backend` and `--database` CLI options, the `useFts` and `acceleratorGenerationHash` request inputs and the `SK_DESIGN_STYLE_DB_MODE` switch.
- Update the styles READMEs and the fixtures in other skills that name the deleted paths.

### Out of Scope
- The generated spec-kit retrieval fixtures (`corpus-manifest.json`, `generation-diagnostics.json`) - the trigger-index rebuild regenerates them, so a hand edit would be overwritten.
- A skill changelog entry and version bump - release notes are authored through `/create:changelog`, which the operator runs.
- The flat-file manifest, eligibility, cards, hydration and corpus-use proof - they never touched SQLite and keep their behavior.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `styles/lib/database/` | Delete | Schema, indexer, retrieval, vectors, operator, generation manifest, telemetry, canonical helpers |
| `styles/tests/database/` | Delete | The 73-test SQLite suite |
| `styles/tests/oracle/` | Delete | Differential oracle that compared the two retrieval paths, with its golden fixtures |
| `styles/database/` | Delete | Git-ignored publication folder note and `.gitignore` |
| `styles/lib/engine/persistent-adapter.mjs` | Delete | Legacy/shadow/persistent mode switch |
| `styles/lib/engine/rank-fts.mjs` | Rename to `rank-lexical.mjs` and modify | Drop the FTS5 path, keep the bounded source scan |
| `styles/lib/engine/style-library.mjs` | Modify | Call the flat-file query and hydrate directly, drop the backend options |
| `styles/lib/paths.mjs` | Modify | Drop `DATABASE_ROOT` |
| `styles/tests/engine/fallback.test.mjs` | Rename to `rank-lexical.test.mjs` and modify | Test the single ranker |
| `styles/tests/engine/index.mjs`, `eligibility-first.test.mjs` | Modify | Follow the rename, drop `useFts` |
| Seven styles READMEs | Modify | Describe one flat-file path |
| `.env.example` | Modify | Drop `SK_DESIGN_STYLE_DB_MODE` |
| `sk-doc/scripts/tests/code-folder/*.json` | Regenerate | README manifest and verdict baseline |
| `system-spec-kit/runtime/cli/retrieval/fixtures/lane-residue-allowlist.json` | Modify | Drop the seven rows for deleted files |

Paths under `styles/` are relative to `.skilled/skills/sk-design/sk-design-md-generator/`.
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | No SQLite remains: `rg -l "node:sqlite\|DatabaseSync\|fts5" .skilled/skills/sk-design/sk-design-md-generator --glob '!node_modules' --glob '!changelog'` prints nothing, and the four deleted folders and the adapter do not exist. |
| REQ-002 | The CLI query still answers: `style-library.mjs query --request '{"text":"product interface restrained motion","limit":3}'` exits 0 with `ok: true`, `rankingMode: "source-scan"`, `degraded: false` and three cards. |
| REQ-003 | The engine suite passes: `node --test styles/tests/engine/index.mjs` reports 0 failures. |
| REQ-004 | The committed manifest still matches the corpus: `style-library.mjs build --check` exits 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | No live reference names the removed surface: `rg` for `persistent-adapter`, `SK_DESIGN_STYLE_DB`, `lib/database`, `tests/database`, `tests/oracle`, `rank-fts`, `useFts` and `--backend` over `.skilled`, `.claude`, `.opencode` and `.env.example`, excluding changelogs, `.skilled/output` and the generated retrieval fixtures, prints nothing. |
| REQ-006 | The README checks in sk-doc pass: `test_readme_manifest.py` prints `manifest=reproducible` and `test_readme_verdict_parity.py` prints `PARITY PASS`. |
| REQ-007 | A truncated scan says so: when the scan limit stops before every eligible record, the ranker returns `degraded: true`, and a test proves it. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: The `node:sqlite` file count under `styles/lib` and `styles/tests` drops from 11 to 0.
- **SC-002**: The 43 tracked database files are gone and the engine suite still reports 0 failures.
- **SC-003**: A default CLI query reports `rankingMode: "source-scan"` where it reported `"fts5-bm25"` before.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | sk-doc README manifest and verdict baseline | The README tests fail once three README folders disappear | Regenerate the manifest with its own `--write` flag and rerun both tests |
| Risk | Default ranking changes from BM25 to the term-count scan, so the top cards for a text query can differ | Med | The source scan was already the documented fallback and the README example ran it. Record the before and after top three in the implementation summary |
| Risk | A caller still passes `--backend persistent` or `useFts` | Low | `rg` finds no caller outside the deleted files. An unknown CLI flag and an unknown request key are ignored, so an old call still gets flat-file results |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- FILL: Name one measurable limit per line. Write `N/A` and one reason when the packet runs no service, or delete the whole section. GOOD: The option adds under 5 ms to a run. WEAK: Performance is good. -->
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A. The source scan already ran as the fallback within the same record and byte limits, and no service runs.

### Security
- **NFR-S01**: The scan keeps the realpath containment check, so a DESIGN.md that escapes the corpus still throws `path-escape`.

### Reliability
- **NFR-R01**: The engine suite reports 0 failures on Node 22 and later, which no longer need the experimental `node:sqlite` module.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: a request with no text scores every eligible record 0 on the lexical axis and orders by the deterministic score, then by id.
- Maximum input: past 1,290 records the scan stops, the unscanned records score 0 and the result reports `degraded: true`. The 64 MiB byte cap sits well above the 26 MB corpus, so it never binds first under the defaults, and a custom cap that truncates a document also reports `degraded: true`.
- Failure path: query text over 1,000 characters throws `invalid-query`, and a DESIGN.md that resolves outside the corpus throws `path-escape`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 18/25 | 43 files deleted, about 15 modified, about 6,700 lines removed |
| Risk | 8/25 | Deletion of an opt-in path whose default was already off, plus one ranking change |
| Research | 6/20 | Callers and fixtures mapped with `rg` before planning |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- Does the FTS accelerator count as part of the database feature? Decision: yes. The operator answered "design md generator doesnt need any database or sqlite feature".
<!-- /ANCHOR:questions -->

---
