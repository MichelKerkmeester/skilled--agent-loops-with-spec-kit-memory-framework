---
title: "Feature Specification: Phase 2: reply-card-delivery"
description: "Deliver the three reply rules as generated cards in the session-start brief, so a session has them without choosing to read the files, and rewrite Gate 6 to rely on that delivery."
trigger_phrases:
  - "reply card delivery"
  - "reply rules in the session brief"
  - "session prime reply cards"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: reply-card-delivery

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/664-repo-rule-slimdown` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 3 |
| **Predecessor** | 001-action-rules-to-skills |
| **Successor** | 003-router-retirement |
| **Handoff Criteria** | A startup brief built from the repository root carries all three cards, and Gate 6 names the brief as the source |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the repo rule system slimdown.

**Scope Boundary**: The card files, the shared `session-prime` hook, its tests, Gate 6 and the injection contract. The router and Gate 5 belong to phase 3.

**Dependencies**:
- Phase 1, which leaves only the three reply rules in `.skilled/repo-rules/`, so the cards folder holds exactly those.

**Deliverables**:
- `.skilled/repo-rules/cards/` with one generated card per reply rule.
- A `## Reply Rules` section at the end of every session-prime brief.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Gate 6 asks every session to read the reply rules before its first substantive reply, and most sessions do not. The October experiment showed that what a reply does depends on whether the rule was read, not on how it is worded.

### Purpose
The reply rules arrive in the session brief on every runtime that runs `session-prime`, so compliance no longer depends on a voluntary read.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ python3 .skilled/skills/sk-doc/sk-create-repo-rule/scripts/measure-rule-compliance.py ~/.claude/projects/-Users-michelkerkmeester-MEGA-Development-Skilled 200 2026-11-15
reply rules miss (first reply per window): write sessions 55.9% of 222 [49.3-62.2] | read-only sessions 78.8% of 33 [62.2-89.3]
```
Before this phase a startup brief held only `## Session Context` and `## Recovery Tools`, so 55.9% and 78.8% of first replies went out without the reply rules.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Generate the three cards with the existing `build-rule-cards.cjs`.
- Append a `## Reply Rules` section built from the cards to every `session-prime` brief, outside the token-budget cut.
- Rewrite Gate 6 to apply the delivered cards and fall back to the files when no section arrived.
- Record the new injection in `.skilled/hooks/injection-contract.md`.

### Out of Scope
- OpenCode delivery. It runs no `session-prime`, and its v2 config schema could not be confirmed to accept instruction files, so it keeps the Gate 6 fallback.
- Rewording the reply rules. The card is generated from the rule as written.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/repo-rules/cards/*.md` | Create | Three generated cards |
| `.skilled/skills/system-spec-kit/runtime/hooks/claude/session-prime.ts` | Modify | `buildReplyRulesSection` and the append after truncation |
| `.skilled/skills/system-spec-kit/runtime/tests/hook-session-start.vitest.ts` | Modify | Three cases for the new section |
| `AGENTS.md`, `agents-md-manifest.json` | Modify | Gate 6 rewritten, manifest regenerated |
| `.skilled/hooks/injection-contract.md` | Modify | The new section documented |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Run from the repository root with a startup payload, the built `session-prime.js` prints a `## Reply Rules` section holding all three cards. |
| REQ-002 | A compact brief cut by the token budget still ends with the complete cards. |
| REQ-003 | A project with no cards folder gets the brief unchanged and no warning. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Gate 6 names the brief as the source and the files as the fallback, and the `AGENTS.md` prefix stays within 16,384 bytes. |
| REQ-005 | `build-rule-cards.cjs --check` and the corpus checker's card-sync check pass. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The session-start suite passes with the three new cases and the 21 existing ones.
- **SC-002**: The Vibe, Pi and compact-cycle session-start suites pass unchanged.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Each runtime adapter runs `session-prime.js` from the project root | A wrong working directory finds no cards | Codex, Cursor and Devin inherit the hook's root working directory, Pi passes `ctx.cwd`, DSH passes `projectDir` |
| Risk | The cards add about 1,460 tokens to every session start | Low | Measured at 5,840 bytes, and the cards replace a read most sessions skipped |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Reading three small files adds no measurable time inside Codex's three-second SessionStart limit.

### Security
- **NFR-S01**: N/A, the hook reads committed text from the project and writes nothing.

### Reliability
- **NFR-R01**: An unreadable card drops the section, never the brief.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a cards folder with no `.md` file adds no section.
- Maximum input: a compact brief of 32,015 characters is cut to budget and the cards follow it whole.
- Failure path: a missing folder returns no section silently, any other read error logs a warning and returns no section.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | One hook function, three tests, one gate |
| Risk | 12/25 | Every session on six runtimes sees the change |
| Research | 6/20 | Adapter working directories traced per runtime |
| **Total** | **26/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
