---
title: "Feature Specification: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots"
description: "A pasted write-up named 23 agent loop, UI/UX and resource references with no URLs and claims nobody had checked. This lane confirms each repo, clones it, scores its code against the agent loop and UI/UX criteria and ranks what a local, file-based terminal tool can adopt."
trigger_phrases:
  - "reference repo review"
  - "reference repo review agent loop and terminal ui"
  - "agent loop reference repos"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-05 |
| **Branch** | `system-skilled-bots` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator pasted a prior write-up that names 13 agent loop repos, seven UI/UX repos and three resources, with no URLs, and makes specific claims about their code. Nobody had checked that the repos exist, what their licenses allow or whether the claims hold, so none of it could steer the next build.

### Purpose
Every named reference is confirmed or named not found, cloned when real, scored on code evidence and ranked by what skilled bots can adopt, with license terms for any lift.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -n 'quarantined rather than re-run' .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts
359:  // A claim whose drain died is quarantined rather than re-run, because that drain may already have dispatched it.
$ rg -c '^\| .* \| https://github.com/' specs/system-skilled-bots/context/REFERENCE-REPOS.md
22
```
The first line is the current orphaned-claim rule that the top logic pattern changes. The second counts the indexed reference repos: the 21 of the write-up plus Tellurion, added on 2026-12-08.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Find each named repo by web search, confirm it and its license through the GitHub API, and name the ones not found.
- Shallow-clone each confirmed repo into `specs/system-skilled-bots/context/<repo>-main/` and index it in `context/REFERENCE-REPOS.md`.
- Read the code against six agent loop criteria and seven UI/UX criteria, and check the write-up's specific claims with file citations.
- Rank the top logic and UI/UX patterns our project can adopt, with landing module, rough size and license, and name what does not fit, in `research/research.md`.
- Tellurion lane, added on 2026-12-08 at the operator's request: clone `steventsvik/Tellurion`, have SWE 2 Max, GPT-6 Luna max and DeepSeek V4.1 Flash max each read it against the bots terminal app, and merge their picks into `research/tellurion-review.md` with the citations checked. The operator chose to file it in this packet, and chose to go on without SWE if devin's quota still refused it. The operator then asked for a fresh Claude Opus high review, followed by a final synthesis of all four.

### Out of Scope
- Building any adopted pattern - this lane only ranks them, a later build packet takes them.
- Running, installing or building any cloned repo - the clones are untrusted data and are only read.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md` | Create | Confirmation table, claim checks, score tables and ranked adoption lists |
| `specs/system-skilled-bots/context/REFERENCE-REPOS.md` | Create | Index of the 21 clones with URL, license, commit and folder |
| `specs/system-skilled-bots/context/<repo>-main/` | Create | 21 shallow clones, outside git through the context symlink |
| `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/tellurion-review.md` | Create | Merged and checked Tellurion picks, ranked for the terminal app |
| `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/tellurion/` | Create | The three models' raw reports |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every named reference is confirmed with URL and license or named not found, with no guessed URL | `research/research.md` section 3 has one row per named item, and each URL resolves through `gh api repos/<owner>/<name>` |
| REQ-002 | Every confirmed repo is cloned and indexed | `context/REFERENCE-REPOS.md` lists 21 repos, each with a commit sha that `git -C <folder> rev-parse HEAD` prints |
| REQ-003 | The write-up's specific claims are verified or refuted with a cited file | `research/research.md` section 4 gives a verdict and a `[SOURCE:]` path for each claim |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | Each repo is scored per criterion on code evidence, with the harness, managed runtime and orchestrator types kept apart | `research/research.md` sections 5 and 6 hold the two score tables, a type column and an evidence bullet per repo |
| REQ-005 | The top five logic and top five UI/UX patterns are ranked for our project with landing module, size and license, and the misfits are named | `research/research.md` sections 7, 8 and 9 |
| REQ-006 | Tellurion is cloned and indexed, read by the three named models, and their picks are merged with each load-bearing citation checked | `context/REFERENCE-REPOS.md` has a Tellurion row, `research/tellurion/` holds three reports and `research/tellurion-review.md` section 3 marks each citation checked or not read |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `rg -c '^\| .* \| https://github.com/' specs/system-skilled-bots/context/REFERENCE-REPOS.md` prints 22: the 21 of the write-up plus Tellurion.
- **SC-002**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement --recursive --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | GitHub API through `gh` and web search | No URL could be confirmed without them | Each URL was confirmed by `gh api repos/<owner>/<name>`, never by a search snippet alone |
| Risk | Targeted reading misses a mechanism and scores a repo too low | Med | A score is given only where a file was read, and "n/s" marks not seen rather than absent |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Which ranked pattern goes to a build packet first? The review recommends the orphaned-claim recovery, but the choice is the operator's.
<!-- /ANCHOR:questions -->

---
