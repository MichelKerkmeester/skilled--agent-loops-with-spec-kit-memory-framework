---
title: "Implementation Plan: Phase 4: channel-history-system"
description: "Give the four network chat transports a stored conversation on the terminal chat's append path, render it in the drain just before the run, and add reset, delete, prune and search to bots chat, each behaviour test-first."
trigger_phrases:
  - "channel history system plan"
  - "render at dispatch plan"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: channel-history-system

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (Node, ESM) for the runtime; CommonJS for `.skilled/bin/bots.cjs` |
| **Framework** | None; the bots runtime's own modules |
| **Storage** | Append-only JSON Lines files under `<state root>/<identity>/conversations/` |
| **Testing** | Vitest (`npm test` in the bots runtime), `npm run typecheck`, the playbook validator |

### Overview
The four network transports take the terminal's path: check, append the human line, enqueue with a conversation id, and the drain appends the reply. The drain then renders the block from the file just before the run, so every chat run sees the replies that landed before its dispatch. Each step starts with a test that fails today.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented (`spec.md` sections 2 and 3)
- [x] Success criteria measurable (`spec.md` section 5)
- [ ] Dependencies identified and met: `git merge-base --is-ancestor <003 merge sha> HEAD` exits 0 in the lane worktree

### Definition of Done
- [ ] All acceptance criteria met except the review row
- [ ] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0, through `suite-lock.sh`
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`
- [ ] Docs updated (spec/plan/tasks, ARCHITECTURE, USER-GUIDE, feature catalog)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Append-only log, render at dispatch.

### Key Components
- **`runtime/lib/conversation.ts`**: owns the id, the file, the render and now the channel key, the dispatch render, remove and search. No new module: every new function sits beside the ones it uses.
- **The four network transports**: call the existing `prepareHumanMessage` and `appendMessage`, and enqueue with `conversationId`. Without the append nothing is stored, which is today's fault.
- **`runtime/lib/request-drain.ts`**: renders the block before `run(...)` and keeps its existing `appendReply`.
- **`.skilled/bin/bots.cjs`**: the operator's verbs over the same files.

### Data Flow
An inbound chat message is checked, appended to `conversations/<id>.jsonl` and queued as a request that names the conversation and, through its idempotency key, the message. When the drain takes the request it reads the file, renders the block with that message last, runs the bot and appends the reply. The reply is delivered to the chat, into the same thread when there is one.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup confirms 003 is merged and captures the test baseline. Implementation writes the red test per transport, then the render, the transports, the verbs and the isolation tests. Verification runs the suites, the scenarios twice each through a pi-worker, and the docs.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each behaviour gets a vitest case that fails first, with the red output kept in `evidence/`. The transport cases drive each transport's local stand-in, as `runtime/tests/channel-transports.vitest.ts:1453-1509` already does for one Telegram message, and assert the second message's block. The scripted test conversations follow BOT-087 and BOT-088 and run under Q146's rules.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

None new. `node:crypto` provides the hash for the conversation id.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a chat run regresses or a transport refuses messages it accepted before. Revert the lane's merge commit on `system-skilled-bots`. Requests already queued still carry their send-time block, so they run as before, and conversation files written meanwhile stay readable and are listed.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/conversation.ts` | Owns file, render, list | update | conversation vitest |
| Four network transports | Render one line, store nothing | update | channel-transports vitest per transport |
| `runtime/lib/channel-terminal.ts` | Renders at send | update | existing terminal cases stay green |
| `runtime/lib/request-drain.ts` | Passes the send-time prompt, appends the reply | update | drain order test |
| `runtime/lib/dispatch.ts` | Cuts a conversation block from its oldest line | unchanged | dispatch vitest stays green |
| `runtime/lib/runner.ts` | Marks a request with `conversationId` as cuttable | unchanged | channel requests now take that path; covered by the transport tests |
| `.skilled/bin/bots.cjs` | `chat` verb | update | cli-chat vitest |
| `bots-tui` chat screen | Reads `--transcript` and `--list --json` | not a consumer of the new flags; shapes unchanged | cli-chat golden tests |

Required inventories:
- Same-class producers: `rg -n 'renderChannelBlock\(' .skilled/skills/system-skilled-bots/runtime/lib` lists the four transports.
- Consumers of changed symbols: `rg -n 'conversationId|renderConversationBlock|listConversations' .skilled --glob '*.ts' --glob '*.cjs' --glob '*.md'`.
- Matrix axes: transport (5) by chat kind (direct, group, thread where it exists) by state (empty, populated, reset).
- Algorithm invariant: a rendered block holds messages of exactly one file, ends with the request's message and holds no human message sent after it.
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | 003 merged | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Close and review |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
conversation.ts (key, render, remove, search)
        │
        ├──► request-drain.ts (render at dispatch)
        │            │
        ├──► four transports + terminal ──► test conversations
        │
        └──► bots.cjs verbs ──► playbook scenarios ──► docs
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| `conversation.ts` functions | None | Key, render, remove, search | All others |
| Drain render | `conversation.ts` | Dispatch-time block | Transport tests |
| Transports | `conversation.ts`, drain | Stored chats | Test conversations |
| CLI verbs | `conversation.ts` | Operator reads and removes | Scenarios, docs |
<!-- /ANCHOR:dependency-graph -->

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **`conversation.ts` key and render with tests** - about half a day - CRITICAL
2. **Drain render and the four transports** - about a day - CRITICAL
3. **External scenario runs through pi-worker** - about half a day - CRITICAL

**Total Critical Path**: about two days.

**Parallel Opportunities**:
- The CLI verbs and the transports can be built at once after step 1, on disjoint files.
- Docs and playbook scenarios can be written while the transports are built.
<!-- /ANCHOR:critical-path -->

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Red evidence | One failing case per transport saved under `evidence/` | Implementation start |
| M2 | History works | The Measured Behavior command prints `appendMessage=1` for all four; the suite is green | Implementation end |
| M3 | Verified | Every scenario has a stub and an external PASS row in `evidence/scenario-runs.md` | Verification end |
<!-- /ANCHOR:milestones -->

## AI Execution Protocol

### Pre-Task Checklist
Before starting any task, verify:
1. [ ] spec.md scope unchanged and `decision-record.md` has no ADR the task contradicts
2. [ ] `003-runtime-faults` is merged into the lane base
3. [ ] Task dependencies in `tasks.md` are satisfied
4. [ ] The task's red test exists and its failing output is saved

### Execution Rules
| Rule | Description |
|------|-------------|
| TASK-SEQ | Red test, then fix, then green, in the order `tasks.md` gives |
| TASK-SCOPE | Edit only the files the task names; other lanes' files are never touched |
| TASK-VERIFY | Run the task's Verify command and read output and exit status |
| TASK-DOC | Update `tasks.md` and `goal.md` section 4 when a task closes |

### Status Reporting
Each report names the task id, the state (Done, In Progress, Blocked) and the command output that shows it.

### Blocked Task Protocol
A blocked task is marked `[B]` with its blocker named in `goal.md` section 4. After three failed fixes for one symptom, work stops and the coordinator is told, with options and a recommendation.

---

## L3: ARCHITECTURE DECISION RECORD

The decisions live in `decision-record.md`: ADR-001 conversation key, ADR-002 storage, ADR-003 render at dispatch, ADR-004 the cut, ADR-005 memory, ADR-006 reset, ADR-007 retention and deletion, ADR-008 listing and search, ADR-009 group chats, ADR-010 isolation, ADR-011 the reference ledger.

---
