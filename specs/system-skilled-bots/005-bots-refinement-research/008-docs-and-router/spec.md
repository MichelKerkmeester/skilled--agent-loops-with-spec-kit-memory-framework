---
title: "Feature Specification: Phase 8: docs-and-router"
description: "Plan for the docs and router phase of the bots refinement build: one quarantine recovery paragraph in USER-GUIDE.md (C13), three phrases removed from ROUTER.md and the ARCHITECTURE.md line 82 anchors fixed (C20), and one schedule approval sentence in the scheduling mode SKILL.md (O7). Built on 2026-12-10: the paragraph sits at USER-GUIDE.md line 2786, the router list carries no unused phrase, the 17 anchors hold their code and the approval sentence is at line 62 of the scheduling mode contract."
trigger_phrases:
  - "docs and router"
  - "phase 8 docs and router"
  - "bots quarantine resend paragraph"
  - "bots router run history phrases"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 8: docs-and-router

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 8 of 10 |
| **Predecessor** | 007-commit-hook-trace |
| **Successor** | 009-screen-cues |
| **Handoff Criteria** | The three doc edits and the O7 sentence land, the C13 paragraph lands after phase 004's runtime fix, each verify command in tasks.md prints its expected output, the three open questions in section 7 have a recorded decision, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 8** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification. It is change set F in `research/combined-synthesis.md` section 4, and it covers items C13 and C20 from section 3, plus observation O7 from the same synthesis.

**Scope Boundary**: Documentation only. Three files under `.skilled/skills/system-skilled-bots/` change: `USER-GUIDE.md`, `ROUTER.md` and `ARCHITECTURE.md`. The O7 sentence changes a fourth file under the same root, the scheduling mode contract `skilled-bot-scheduling/SKILL.md`. That edit happens in the implementation pass, because this planning pass may write only inside this folder. No runtime code, no `hub-router.json` and no test changes.

**Dependencies**:
- Set F shares `USER-GUIDE.md` and `ARCHITECTURE.md` with change set E, which phase 007 covers. Line numbers in this packet were read on the current tree, so each edit finds its line by content first.
- The C13 paragraph waits on the phase 004 runtime fix in `../004-notices-status-retention/`. That fix lets `bots answer` queue a fresh resume when the item's earlier resume request sits in quarantine, removing that request's seen marker first, so answering the item again queues a fresh resume. The paragraph lands after that fix and describes the recovery it makes possible, and T009 checks it against 004's landed behaviour.
- C13 decision (operator, 2026-12-10): the paragraph describes the real recovery, not the state only. Section 7 records the same decision.

**Deliverables**:
- One paragraph in `USER-GUIDE.md` after the troubleshooting table, about the quarantine row, which gives the recovery: read the reason, fix the cause, answer the item again.
- Three phrases removed from the STATUS keyword list on `ROUTER.md` line 54.
- The `bots.cjs` anchors on `ARCHITECTURE.md` line 82 re-pointed to the lines that hold the code.
- One sentence in `skilled-bot-scheduling/SKILL.md` that the confirm before an install applies to `:confirm` runs and that choosing `:auto` is the approval (O7).
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots docs leave two gaps. First, a quarantined request shows one line, `<request-id> quarantined: <reason>`, and the troubleshooting table says only to read the reason and fix the request or the bot (`USER-GUIDE.md:2782`). The only written procedure for re-sending a quarantined answer that this read found sits in the 001/005 request pipeline ADR (`specs/system-skilled-bots/001-headless-bots-first-build/005-request-pipeline/decision-record.md:191`), outside the guide. Second, `ROUTER.md:54` lists three status phrases that the live router never reads, and every `bots.cjs` anchor on `ARCHITECTURE.md:82` now points at a line that does not hold the code its sentence describes.

### Purpose
An operator who reads a quarantine line can find the files the queue keeps, and the guide says what to do next: read the reason, fix the cause, and answer the item again. A reader who follows `ARCHITECTURE.md` line 82 lands on the code the sentence describes, and `ROUTER.md` lists only phrases that the router reads.

<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -n -o -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json
.skilled/skills/system-skilled-bots/ROUTER.md:54:bots runs
.skilled/skills/system-skilled-bots/ROUTER.md:54:bot run history
.skilled/skills/system-skilled-bots/ROUTER.md:54:list bot runs

$ rg -n -o -e "^(async )?function (main|setupBarRefusal|runChannelVerb|runSetupVerb|uiOpenWindow)\(" -e "parsed\.verb === '(ui|setup|channel|intake)'\) return [A-Za-z]+" -e "parsed\.verb === 'workflow' && parsed\.args\[0\] === 'check'\) return [A-Za-z]+" -e "if \(writes && isBotChild\(process\.env\)\)" -e "if \(!read && isBotChild\(env\)\)" -e "const (setupBar|intakeBar|workflowBar|grantsBar) = [A-Za-z]+\(argv" -e "const parsed = parseArgs\(argv\)" -e "await loadRuntime\(\)" .skilled/bin/bots.cjs
2197:function setupBarRefusal(
2497:async function runChannelVerb(
2502:const setupBar = setupBarRefusal(argv
2504:const parsed = parseArgs(argv)
2511:if (!read && isBotChild(env))
2520:await loadRuntime()
2560:async function runSetupVerb(
2565:const setupBar = setupBarRefusal(argv
2567:const parsed = parseArgs(argv)
2596:await loadRuntime()
2709:const parsed = parseArgs(argv)
3708:async function uiOpenWindow(
3871:async function main(
3873:const setupBar = setupBarRefusal(argv
3879:const intakeBar = intakeBarRefusal(argv
3885:const workflowBar = workflowBarRefusal(argv
3891:const grantsBar = grantsBarRefusal(argv
3896:const parsed = parseArgs(argv)
3909:parsed.verb === 'ui') return uiVerb
3911:parsed.verb === 'setup') return runSetupVerb
3913:parsed.verb === 'workflow' && parsed.args[0] === 'check') return workflowVerb
3914:parsed.verb === 'channel') return runChannelVerb
3915:parsed.verb === 'intake') return runIntakeVerb
3922:if (writes && isBotChild(process.env))
3976:await loadRuntime()
```

The first command shows the three phrases on `ROUTER.md:54` and none in `hub-router.json`. The second shows the early returns at lines 3909, 3911, 3913, 3914 and 3915, the four bar calls at lines 3873, 3879, 3885 and 3891 with `parseArgs` at 3896, the first child refusal after the early returns at 3922, and `loadRuntime` at 3976. Line 82 of `ARCHITECTURE.md` cites twelve distinct `bots.cjs` lines, and none of the twelve holds the code its sentence describes. The mapping from old to new lines is in `plan.md` section 3.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add one paragraph to `USER-GUIDE.md` after the troubleshooting table. It names the quarantine reason file, the seen marker folder, the `grep -l <request id>` lookup and the recovery: read the reason, fix the cause, then answer the item again, which queues a fresh resume once the phase 004 fix lands.
- Remove the three phrases from the STATUS keyword list on `ROUTER.md` line 54, so the router projection lists only phrases that `hub-router.json` also carries.
- Re-point the `bots.cjs` anchors on `ARCHITECTURE.md` line 82 to the lines that hold the code, and change "before the refusals" to "after the four bars and before the other child refusals".
- Add one sentence to the ALWAYS rules of `skilled-bot-scheduling/SKILL.md` (O7). The confirm before an install applies to `:confirm` runs, and choosing `:auto` is the approval.

### Out of Scope
- Changing `hub-router.json`. Adding "bots runs" to its status vocabulary would tie the status and run modes at 4 each, so the phrase would route to both. Any routing change needs its own route check.
- Fixing the live misroute of "bots runs". The scorer sends it to the run mode today, because "bots run" is a substring of it. The fix belongs in `hub-router.json` with a route check, so it becomes a follow-up item.
- The verb table below `ARCHITECTURE.md` line 82, from line 84 down. Its anchors drifted too, but C20 names line 82 only.
- The runtime change that lets `bots answer` queue a fresh resume when the item's earlier resume request sits in quarantine, removing that request's seen marker first. Phase 004 owns that fix, and this phase only documents the recovery it enables.
- Editing the `:auto` schedule YAML. Its `approvals: none` and `mutates_workspace: false` stay as they are, and the O7 sentence changes the mode text only. The `mutatesWorkspace: false` label in `mode-registry.json` is also unchanged, because it needs its own registry check.
- Running `generate-context.js`, `create.sh` or any git write.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | One paragraph after the troubleshooting table, which ends at line 2784 |
| `.skilled/skills/system-skilled-bots/ROUTER.md` | Modify | Remove `bots runs`, `bot run history` and `list bot runs` from the STATUS keyword list on line 54 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modify | Re-point the 14 anchors on line 82, which are 12 distinct lines, and change the "before the refusals" wording |
| `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md` | Modify, implementation pass only | Replace the ALWAYS rule on line 62 with the one-sentence `:auto` approval text |
| `specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router/` | Modify, planning only | The four packet documents |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The router projection drops `bots runs`, `bot run history` and `list bot runs` from the STATUS keyword list on `ROUTER.md` line 54, so the phrases appear in neither router file. After the change, the T003 verify command finds none of the three phrases in either router file, so it prints `none`. |
| REQ-002 | `hub-router.json` is unchanged, so no live route moves in this phase. | `git diff --quiet HEAD -- .skilled/skills/system-skilled-bots/hub-router.json && echo unchanged` prints `unchanged`. |
| REQ-003 | The `bots.cjs` anchors on `ARCHITECTURE.md` line 82 land on the lines their sentences name, and the line carries 17 distinct anchors. | The anchor check in T004 of tasks.md prints the 17 lines listed in `plan.md` section 3. |
| REQ-004 | The guide paragraph sits after the troubleshooting table and names the reason file, the seen marker folder and the `grep -l` lookup. It gives the recovery: read the reason, fix the cause, answer the item again. It is written only after phase 004's runtime fix lands. | The `requests/seen` text in `USER-GUIDE.md` falls between the table end at line 2784 and the `## 11. FAQ` heading, the `grep -l` lookup sits in the same paragraph, and the paragraph says the answer queues a fresh resume (T005 verify). |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-005 | Line 82 of `ARCHITECTURE.md` says "after the four bars and before the other child refusals" in place of "before the refusals". | The phrase `after the four bars and before the other child refusals` appears once on line 82 (T004 verify). |
| REQ-006 | This packet passes the strict validator. | `validate.sh` on this folder with `--strict` prints `RESULT: PASSED`. |
| REQ-007 | The ALWAYS rule in the scheduling mode contract says the confirm before an install applies to `:confirm` runs and that choosing `:auto` is the approval, so it agrees with the `:auto` schedule workflow (O7). | The phrase `is the approval` appears once in `skilled-bot-scheduling/SKILL.md`, on line 62 (T012 verify). |

<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: One `rg` pass over `ROUTER.md` and `hub-router.json` finds none of the three phrases after the change. This is the C20 observable check.
- **SC-002**: The 17 anchors on `ARCHITECTURE.md` line 82 land on the early returns, the bar calls, the parse, the child refusals and `loadRuntime`, as the sentence says.
- **SC-003**: Every path and formula in the guide paragraph traces to a line cited in `plan.md` section 3, and the paragraph makes no resend claim that the code does not support.
- **SC-004**: `validate.sh` on this folder with `--strict` prints `RESULT: PASSED`.
- **SC-005**: The scheduling mode contract and the `:auto` schedule workflow state the same install approval rule, so a reader of either file gets one answer (O7).
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The phase 004 runtime fix that re-queues a quarantined resume from `bots answer` | REQ-004 and the C13 paragraph wait on it. REQ-001, REQ-003, REQ-005 and REQ-007 do not. | Land the router, anchor and O7 edits first. Write the guide paragraph after 004's fix lands and 004's test shows that answering a quarantined item again queues a fresh resume. |
| Risk | A guide paragraph that gives the ADR's marker removal as the way to resend an answer. Before phase 004, `bots answer` prints `duplicate` once the item holds its resume request id (`answer.ts:528` to `530`), and `bots enqueue --key` queues a run with an empty prompt by default (`bots.cjs:919` to `927`). Removing a marker might also repeat work that a partial run already did, which this read did not check. | High | The paragraph gives the answer as the recovery and names no marker removal. The marker path and the lookup stay as record locations. Check the paragraph against 004's landed test in T009 before the status leaves Draft. |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Open question 1: Which text should the C13 paragraph carry, since `bots answer` prints `duplicate` for a quarantined resume and `bots enqueue --key` queues a run with no answer text? Recommended: the state-only text in `plan.md` section 3, with a follow-up item for the runtime change that lets a quarantined resume be sent again. Decision: the operator chose the runtime fix instead of the recommended state-only text. Phase 004's fix lets `bots answer` queue a fresh resume when the item's earlier resume request sits in quarantine, removing that request's seen marker first, and this paragraph describes that recovery and lands after it.
- Open question 2: Should the verb-table anchors from line 84 down also be fixed in this phase? Recommended: no, as a separate change, because C20 names line 82 only. Decision: no, as a separate change, because C20 names line 82 only, operator accepted the recommended default.
- Open question 3: Should "bots runs" move to the status mode in a follow-up? That needs a `hub-router.json` change and a route check, and the recommended check is `/doctor:skill-advisor` for system-skilled-bots. Recommended: yes, as its own item. Decision: yes, as its own follow-up item, with a `hub-router.json` change and a route check through `/doctor:skill-advisor` for system-skilled-bots, operator accepted the recommended default.
<!-- /ANCHOR:questions -->
