---
title: "Feature Specification: Phase 11: bot-identity-and-sessions"
description: "Bot chat sessions have no names, a bot is known only by its id, and a bot has no file for who it is apart from the task in BOT.md. This phase adds session titles with rename, a unique alias per bot and an optional per-bot AGENTS.md."
trigger_phrases:
  - "bot identity and sessions"
  - "phase 11 bot identity and sessions"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-05 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Phase** | 11 of 11 |
| **Predecessor** | 005-logic-recommendations (runtime half), 007-terminal-visual-recommendations (crate half) |
| **Successor** | 009-docs-refresh |
| **Handoff Criteria** | Session titles, aliases and AGENTS.md are merged, `npm test` and `cargo test --locked` exit 0 and this phase validates strict |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 11** of the open items close-out. It builds the three bot identity features the operator ruled in Q159 to Q162 of the parent `decision-record.md`.

**Scope Boundary**: Session titles and rename (Q160), a unique `alias` key in `BOT.md` (Q161) and an optional per-bot `bots/<id>/AGENTS.md` (Q162). Per-bot memory already exists and gets no new work (Q159).

**Dependencies**:
- The runtime half starts after 005 is merged, because the runtime lane has one writer at a time.
- The crate half starts after 007 is merged, because the crate lane has one writer at a time.

**Deliverables**:
- Chat session titles with rename from the CLI and the Chat tab.
- A unique `alias` key shown everywhere and addressable as `@<alias>`.
- An optional per-bot `AGENTS.md` put before every run and chat.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A bot's chat conversations carry no name, so `bots chat --list` and the Chat tab cannot tell one session from another the way Claude Code sessions can. A bot is shown and addressed only by its id, and it has no place for its tone, rules and boundaries apart from the task text in the body of `BOT.md`.

### Purpose
Every chat session has a readable title the operator can rename, every bot can carry a unique alias it is shown and addressed by, and a bot's `AGENTS.md` shapes every run and chat it takes part in.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: the three features do not exist yet, so no command shows current behavior for them. The builder records the before state of `bots chat --list` when the phase starts.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Give each chat conversation a short title taken from its first message, and let the operator rename it with `bots chat <bot> --rename <title>` or a key in the Chat tab (Q160).
- Show the title in the Chat tab, `bots chat --list` and search results (Q160).
- Add an optional `alias` key to `BOT.md`, unique within the checkout, shown on the screen, in chat replies and in notices, and addressable as `@<alias>` in chats and the composer as well as by id (Q161).
- Put an optional `bots/<id>/AGENTS.md` before every run's prompt and every chat, while the body of `BOT.md` stays the task (Q162).

### Out of Scope
- Per-bot memory - each bot already has its own memory file and the shared one, on by default (Q159).
- A SOUL.md and AGENTS.md pair or a personality key in `BOT.md` - the operator chose a single `AGENTS.md` file (Q162).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Modify | Accept and check the `alias` key and its uniqueness |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Modify | Store, derive and rename session titles |
| `.skilled/bin/bots.cjs` | Modify | `bots chat <bot> --rename <title>` and titles in `bots chat --list` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Modify | Show titles and aliases, the rename key and `@<alias>` addressing |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Modify | Check the `alias` key and the optional `AGENTS.md` |

The builder confirms the exact files when the phase starts.
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A new chat conversation gets a short title from its first message, and `bots chat <bot> --rename <title>` changes it (Q160) | A test that failed first shows the derived title and the renamed title in `bots chat --list` |
| REQ-002 | A `BOT.md` `alias` key is accepted, and two bots with the same alias in one checkout fail the definition check (Q161) | A test that failed first shows the duplicate alias refused by name |
| REQ-003 | A bot named by `@<alias>` in a chat or the composer is addressed as if named by its id (Q161) | A test that failed first routes an `@<alias>` message to the bot |
| REQ-004 | When `bots/<id>/AGENTS.md` exists, its text comes before every run's prompt and every chat turn, and a bot without one runs as today (Q162) | A test that failed first shows the file's text ahead of the `BOT.md` body, and one shows no change without the file |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | The Chat tab shows session titles with a rename key, and the screen, chat replies and notices show the alias where one is set (Q160, Q161) | `cargo test --locked` covers the title and alias rendering and exits 0 |
| REQ-006 | Each behaviour change ships a playbook scenario and each chat change a test conversation, run on an external executor CLI (parent D8) | The scenario rows are recorded as PASS |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0 with the title, alias and `AGENTS.md` tests included.
- **SC-002**: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0 with the Chat tab title and alias tests included.
- **SC-003**: This phase validates strict with `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Children 005 and 007 own the runtime and crate lanes first | 011 cannot start a half while its lane is busy | Start each half only after its lane's child is merged, per the parent handoff table |
| Risk | Adding `alias` widens the closed 17-key `BOT.md` set that other tools check | Med | Change the definition check and `bot-check.cjs` in the same change and test both |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None. The operator settled the scope in Q159 to Q162.
<!-- /ANCHOR:questions -->

---
