---
title: "Implementation Plan: Phase 11: bot-identity-and-sessions"
description: "Session titles derived on read with an operator rename kept beside the conversation, an optional unique alias key resolved after the id, and an optional per-bot AGENTS.md placed before the body and held to the definition approval. The runtime half lands first; the crate half draws the fields it names."
trigger_phrases:
  - "bot identity and sessions plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (bots runtime, Node 22), CommonJS (`bots.cjs`, `bot-check.cjs`), Rust (the crate half) |
| **Framework** | None; the runtime is plain modules under `runtime/lib` |
| **Storage** | Files: `<identity>/conversations/<id>.jsonl` and `<id>.title.json`, `bots/<id>/BOT.md` and `AGENTS.md`, the definition approval file |
| **Testing** | vitest for the runtime, `cargo test --locked` for the crate, playbook scenarios on the stub and on pi |

### Overview
A title is computed from the first human message each time a conversation is read, and only an operator rename writes a file beside the conversation. An `alias` key joins the closed `BOT.md` key set and is resolved after the id wherever an address is read. A bot's optional `AGENTS.md` becomes one prompt block before the body, capped, secret-scanned and covered by the approval digest.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Q159 to Q162 ruled by the operator in the parent `decision-record.md`.
- [x] Child 005 merged into the runtime lane before this half started.
- [x] The four ADRs in `decision-record.md` checked against the code.

### Definition of Done
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test)` under `suite-lock.sh` prints every file passed and exits 0, at or above 1811 tests in 95 files.
- [ ] `npm run typecheck` exits 0.
- [ ] The playbook validator prints `violations=0`.
- [ ] `validate.sh <this child> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Plain functions over files. Nothing new runs as a service, and no new module is added: each feature lives in the module that already owns its data.

### Key Components
- **`conversation.ts`**: titles (`autoTitle`, `readTitle`, `renameConversation`, `conversationTitle`) and addresses (`resolveBotAddress`, `addressedBot`, `botAliases`, `botDisplayName`).
- **`definition.ts`**: the `alias` key and `readAgentsFile`.
- **`dispatch.ts` and `runner.ts`**: the `agents` prompt block and its read, cap and secret scan.
- **`approval.ts`**: `agentsDigest` beside the definition digest.
- **`status.ts`**: `alias` on bot rows and `checkout.aliases`.
- **`bot-check.cjs`**: `duplicate-alias`, `alias-id-clash` and `agents-md` findings.
- **`bots.cjs`**: `--rename`, the title column and label, the positional alias and the alias display.

### Data Flow
A listing reads each conversation file, takes the stored title when `<id>.title.json` exists, and otherwise derives one from the first human message after a secret scan against every stored value. An address token resolves to an id when a bot folder has that id, otherwise to the one bot whose `BOT.md` carries it as `alias`. A run reads `AGENTS.md` after the memory, scans it with the body's secret check and hands it to `buildBotPrompt`, which places it just before the body; the approval check compares its digest before any unattended run.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

1. Design: the four ADRs in `decision-record.md`, checked against the code.
2. Red: `runtime/tests/bot-identity.vitest.ts` and the alias block in `runtime/tests/channel-transports.vitest.ts`, failing output kept in `evidence/red/`.
3. Build: titles, alias, `AGENTS.md`, the checker and the CLI, until the red tests pass and older shape tests are brought to the new fields.
4. Docs: USER-GUIDE, ARCHITECTURE, the feature catalog, the bot-definition reference, the template and the lib README.
5. Scenarios: BOT-160 to BOT-167 authored, validated and run by `pi-worker.sh` workers on the stub and on pi.
6. Gate and commit; the crate half follows in its own worktree.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each behaviour gets one test that failed before its change: the derived title, its cut and secret scan, the rename and its refusals, a reset dropping the title, the alias key and its refusals, `@alias` resolution and display, the checker findings, the status fields, and `AGENTS.md` placement, cap, scan and approval drift. The four network transports share one alias test block. Older tests that pin list, status and definition shapes are updated to the new fields. Playbook scenarios prove the same behaviours end to end on the stub and on a real model.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Status | Note |
|------------|--------|------|
| Child 005 merged | Done | `04a241ef5e1` is the start commit |
| Child 007 merged | Coordinator's | Needed before the crate half only |
| `pi` logged in to llmgateway | Available | The external scenario variant |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Revert the runtime-half commit. No stored data changes shape: title files are new files a reverted build ignores, the transcript is unchanged, and an approval written with `agentsDigest` is still read by the older code, which ignores the field.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/conversation.ts` | Conversations and addresses | update | conversation, cli-chat, bot-identity vitest |
| `runtime/lib/channel-{telegram,slack,signal,whatsapp}.ts` | Read the address before the store | update: alias resolved after the roster gate | channel-transports, channel-conformance vitest |
| `runtime/lib/status.ts` | Status payload | additive fields | status vitest; the crate ignores unknown fields |
| `runtime/lib/approval.ts` | Definition approval | additive digest | bot-identity vitest; an approval without the field reads as absent |
| `bots-tui` | Draws the payloads | not touched here | the crate half |

Required inventories:
- Consumers of the list payload: `rg -n "conversations\b|titleSource" .skilled/skills/system-skilled-bots/runtime/bots-tui/src` (crate half).
- Address readers: `rg -n "botDefined\(|resolveBotAddress|addressedBot" .skilled/skills/system-skilled-bots/runtime/lib`.
- Algorithm invariant: an id always wins over an alias, and a record, memory file or approval is keyed by the id only.
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Design -> Red -> Build -> Docs -> Scenarios -> Gate and commit -> Crate half
```

| Phase | Depends on | Blocks |
|-------|------------|--------|
| Red | Design | Build |
| Build | Red | Docs, Scenarios |
| Scenarios | Build, Docs | Gate |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
definition.ts (alias, readAgentsFile)
   |-> conversation.ts (resolveBotAddress) -> channels, bots.cjs
   |-> runner.ts -> dispatch.ts (agents block)
   |-> approval.ts (agentsDigest)
   |-> status.ts, bot-check.cjs
conversation.ts (titles) -> bots.cjs (--list, --search, --rename)
```

### Dependency Matrix

| Component | Depends on | Output | Used by |
|-----------|------------|--------|---------|
| `definition.ts` | None | `alias`, `AgentsFile` | conversation, runner, status, checker |
| `conversation.ts` | definition | titles, resolved ids | bots.cjs, channels |
| `runner.ts` | definition, dispatch | the prompt | every run |
| `bots.cjs` | conversation | the CLI and payloads | operators and the crate |
<!-- /ANCHOR:dependency-graph -->

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **The `alias` key and `readAgentsFile`** - first, because every other piece reads them - CRITICAL
2. **Address resolution and titles in `conversation.ts`** - CRITICAL
3. **The CLI payload fields** - the crate half reads them - CRITICAL

**Total Critical Path**: one build session in the runtime lane.

- The docs and the scenario authoring can run beside the build once the payload fields are fixed.
- The stub and external scenario waves run one after the other on eight workers each.
<!-- /ANCHOR:critical-path -->

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Red kept | `evidence/red/bot-identity-red.txt` shows 15 failed | Phase 2 |
| M2 | Runtime green | the touched suites and typecheck exit 0 | Phase 3 |
| M3 | Runtime half handed off | full suite, validator and strict validation pass, commit made | Phase 6 |
<!-- /ANCHOR:milestones -->

## AI Execution Protocol

### Pre-Task Checklist
Before starting any task, verify:
1. [ ] spec.md scope unchanged
2. [ ] Task dependencies in `tasks.md` are satisfied
3. [ ] The task's red test exists and its failing output is saved

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Red test, then fix, then green, in the order `tasks.md` gives |
| TASK-SCOPE | Edit only the files the task names; `runtime/bots-tui` is the crate half's |
| TASK-VERIFY | Run the task's Verify command and read output and exit status |
| TASK-DOC | Update `tasks.md` when a task closes |

### Status Reporting
Each report names the task id, the state (Done, In Progress, Blocked) and the command output that shows it.

### Blocked Task Protocol
A blocked task is marked `[B]` with its blocker named. After three failed fixes for one symptom, work stops and the coordinator is told, with options and a recommendation.

---

## L3: ARCHITECTURE DECISION RECORD

The decisions are in `decision-record.md`: ADR-001 session titles, ADR-002 the alias, ADR-003 the per-bot `AGENTS.md` and ADR-004 memory.

---
