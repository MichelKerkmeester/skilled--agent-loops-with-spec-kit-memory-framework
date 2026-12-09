---
title: "Implementation Plan: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots"
description: "Confirm each named reference through the GitHub API, shallow-clone the real ones into the context folder, read their code against the agent loop and UI/UX criteria and write the scored, ranked findings to research/research.md."
trigger_phrases:
  - "reference repo review plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Reference repo review: agent loop and terminal UI/UX references scored against skilled bots

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown research over TypeScript, Python, Rust, Go and Swift reference code |
| **Framework** | None |
| **Storage** | Shallow clones under `specs/system-skilled-bots/context/` |
| **Testing** | `validate.sh --recursive --strict` on the 004 parent |

### Overview
The lane writes one research document and one clone index and changes no product code. Each repo is confirmed by `gh api`, cloned with `--depth 1` and read by targeted search for the mechanism each criterion names. The proof is the clone index count and a strict recursive validate pass.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `validate.sh specs/system-skilled-bots/004-continuous-improvement --recursive --strict` prints `RESULT: PASSED`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Read-only code review

### Key Components
- **Clone index**: `context/REFERENCE-REPOS.md` names each clone's URL, license, commit and folder so a later lane can find and trust it.
- **Findings**: `research/research.md` holds the confirmation table, claim checks, score tables and ranked adoption lists.

### Data Flow
A name from the write-up goes to web search, then to `gh api` for the canonical repo and license, then to a shallow clone, then to targeted reads whose cited lines feed the score tables and the ranking.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the skill's `README.md` and `ARCHITECTURE.md` and confirms each repo by `gh api`. Implementation clones the confirmed repos, writes `context/REFERENCE-REPOS.md` and writes `research/research.md` from targeted code reads. Verification checks the clone count and runs the recursive strict validate on the 004 parent. The ordered work is in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`rg -c '^\| .* \| https://github.com/' specs/system-skilled-bots/context/REFERENCE-REPOS.md` prints 22 after the Tellurion lane (21 before it), and the recursive strict validate prints `RESULT: PASSED`. Citation line numbers were spot-checked with `grep -n` against the clones.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`git`, `gh` with read access to public GitHub, `rg` and web search. No package was installed.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the review is withdrawn. Delete this folder and the `*-main` folders that `context/REFERENCE-REPOS.md` lists, then delete that index. No product file changed.
<!-- /ANCHOR:rollback -->

---
