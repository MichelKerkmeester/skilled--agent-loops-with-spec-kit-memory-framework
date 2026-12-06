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

<!-- SPECKIT_LEVEL: 3 -->
---

<!-- ANCHOR:metadata -->
## EXECUTIVE SUMMARY

A bot's chat sessions carried no names, a bot was known only by its id, and it had no file for who it is apart from the task in `BOT.md`. This phase names every conversation by its first message with an operator rename, adds an optional `alias` key that is shown and addressed like an id, and reads an optional `bots/<id>/AGENTS.md` before the body of every run and chat. The runtime half is proven by `runtime/tests/bot-identity.vitest.ts` and the alias cases in `runtime/tests/channel-transports.vitest.ts`, each red before its change, and by playbook scenarios BOT-160 to BOT-167 run on the stub and on pi; the crate half shows the titles and aliases on the screen.

**Key Decisions**: titles are derived on read and only a rename writes a file beside the conversation (ADR-001); an alias takes the id grammar and an id always wins at resolve (ADR-002); `AGENTS.md` sits just before the body and is covered by the definition approval (ADR-003); memory needs nothing new (ADR-004).

**Critical Dependencies**: child 005 merged before the runtime half and child 007 before the crate half, because each lane has one writer at a time.

---

## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | In Progress |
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

**Scope Boundary**: Session titles and rename (Q160), a unique `alias` key in `BOT.md` (Q161) and an optional per-bot `bots/<id>/AGENTS.md` (Q162). Per-bot memory already exists and gets no new work (Q159). The runtime half (runtime, CLI, payloads, checker, docs, scenarios) is built in worktree 655; the crate half (the screen) in worktree 656.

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
$ (cd .skilled/skills/system-skilled-bots/runtime && npx vitest run tests/bot-identity.vitest.ts)   # before the change, evidence/red/bot-identity-red.txt
AssertionError: expected 'manual-ok  cli  2026-12-06T05:22:31Z\n' to match /^manual-ok {2}cli {2}\S+Z {2}Plan the…/
FAIL: definition.unknown-key: bots/pb-one/BOT.md: unknown-key (alias)
FAIL: definition.unknown-key: bots/pb-two/BOT.md: unknown-key (alias)
      Tests  15 failed (15)
```
The list line named the id, the channel and the time and no title, an `alias` key was refused `unknown-key`, and an `AGENTS.md` never reached a prompt.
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
- Per-bot memory - each bot already has its own memory file and the shared one, on by default (Q159, ADR-004).
- A SOUL.md and AGENTS.md pair or a personality key in `BOT.md` - the operator chose a single `AGENTS.md` file (Q162).
- A chat command that renames a channel conversation from the chat itself - the CLI renames any conversation with `--conversation`.
- The transcript JSON envelope - a contract golden pins its keys, so titles travel in the list (ADR-001).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | Modify | Titles (derive, store, rename, list, search, remove) and alias resolution and display |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Modify | The `alias` key and `readAgentsFile` |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Modify | The `agents` block in `buildBotPrompt` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | Read, cap, scan and pass `AGENTS.md` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` | Modify | Two refusal causes |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval.ts` | Modify | `agentsDigest` in the approval |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Modify | `alias` on bot rows and `aliases` on the checkout scope |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-{telegram,slack,signal,whatsapp,terminal}.ts` | Modify | Resolve `@<alias>` and show the alias |
| `.skilled/bin/bots.cjs` | Modify | `--rename`, titles in `--list` and `--search`, the positional alias and the alias display |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Modify | `duplicate-alias`, `alias-id-clash` and the `agents-md` findings |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Modify | Crate half: titles, aliases, the rename key and `@<alias>` in the composer |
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
| REQ-007 | The status and chat payloads name the title and the alias the screen draws, and the docs describe every change | `bots status --json` and `bots chat --list --json` carry the fields; USER-GUIDE, ARCHITECTURE, the catalog, the reference and the template say so |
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
| Risk | Adding `alias` widens the closed `BOT.md` key set, which the code holds at 20 keys before it (the docs said 17) | Med | The parser, the checker and every doc list change in one commit, all brought to the code's 21 |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## 7. NON-FUNCTIONAL REQUIREMENTS

N/A as a service: the runtime runs no service. The limits below are the ones the change sets.
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: A listing reads each conversation once and scans its first human line with one matcher pass; no model call makes a title.
- **NFR-P02**: Alias resolution reads every `BOT.md` only when the address names no id.

### Security
- **NFR-S01**: A title never shows a stored secret value or a token prefix, and a rename holding one is refused naming the key only.
- **NFR-S02**: An `AGENTS.md` changed after the approval never reaches an unattended run.

### Reliability
- **NFR-R01**: The conversation file is never rewritten for a title.
- **NFR-R02**: A bot with no `AGENTS.md` gets a prompt byte-identical to the one before the change.

<!-- ANCHOR:edge-cases -->
## 8. EDGE CASES

- Empty input: `--rename ""` exits 2; a conversation with no human message lists no title; a blank `AGENTS.md` adds nothing.
- Maximum input: a first message over 60 characters is cut at a word with `…`; a rename over 80 characters is refused `title-too-long`; an `AGENTS.md` over 8,192 bytes is refused `agents-md-too-large`.
- Failure path: a rename of a missing conversation exits 4 `conversation-missing`; an alias two bots share is refused `alias-ambiguous`; an edited `AGENTS.md` refuses unattended runs `definition-drifted` until approved.
<!-- /ANCHOR:edge-cases -->

<!-- ANCHOR:complexity -->
## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | About 20 files across the runtime, the CLI, the checker, docs and eight scenarios |
| Risk | 15/25 | A closed key set grows, the approval gains a digest, and payloads gain fields |
| Research | 8/20 | The code, Claude Code's session naming and three reference clones |
| Multi-Agent | 8/15 | Workstreams: runtime half, crate half, scenario workers |
| Coordination | 10/15 | Dependencies: 005 and 007 merged first; the crate half reads the runtime's fields |
| **Total** | **61/100** | **Level 3** |
<!-- /ANCHOR:complexity -->

<!-- ANCHOR:questions -->
## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | An alias takes another bot's address | H | L | An id wins at resolve and the checker fails `alias-id-clash` |
| R-002 | A run rewrites its own `AGENTS.md` | H | L | The approval digest refuses the next unattended run |
| R-003 | A title shows a secret | H | L | The whole first message is scanned against every stored value and the token prefixes |

## 11. USER STORIES

### US-001: Tell sessions apart (Priority: P0)

**As a** bot operator, **I want** each chat session listed by what it was about and renamable, **so that** I can find the right one again.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: A bot with a name and a personality (Priority: P1)

**As a** bot author, **I want** to give a bot a nickname and a personality file, **so that** I address it by name and it behaves the same way in every run and chat.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Decision Record**: See `decision-record.md`

---

## 12. OPEN QUESTIONS

- None. The operator settled the scope in Q159 to Q162.
<!-- /ANCHOR:questions -->

---
