---
title: "Implementation Plan: Phase 8: docs-and-router"
description: "Plan for three documentation edits under system-skilled-bots: one quarantine paragraph in USER-GUIDE.md, three router phrases removed from ROUTER.md, and the ARCHITECTURE.md line 82 anchors re-pointed to the current bots.cjs lines."
trigger_phrases:
  - "docs and router plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 8: docs-and-router

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, plus `bots.cjs` read by line number only |
| **Framework** | N/A |
| **Storage** | N/A |
| **Testing** | An `rg` pass over both router files, an anchor check on line 82, a `git diff` check on `hub-router.json`, and `validate.sh --strict` |

### Overview
The change edits three Markdown files under the system-skilled-bots root, plus one sentence in the scheduling mode contract, and no code. It removes three phrases from the STATUS keyword list in `ROUTER.md`, and it leaves `hub-router.json` alone, because the live router builds its vocabulary from that JSON file and `ROUTER.md` only copies it by hand. It re-points the 12 distinct `bots.cjs` lines that `ARCHITECTURE.md` line 82 cites. It adds one recovery paragraph after the guide's troubleshooting table, which lands after phase 004's runtime fix. It also adds the O7 approval sentence to `skilled-bot-scheduling/SKILL.md`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json || echo none` prints `none`
- [ ] The line 82 anchor check in T004 prints the 17 anchors listed in section 3
- [ ] The O7 check in T012 prints the line 62 match in the scheduling mode contract
- [ ] The C13 paragraph lands after phase 004's runtime fix, and T009 checks it against 004's landed test
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Three-file documentation edit, plus one sentence in a fourth file under the same root.

### Key Components
- **USER-GUIDE.md troubleshooting table**: the operator's guide to each line the CLI prints. The quarantine row sits at line 2782, and the table ends at line 2784. The new paragraph goes after that table.
- **skilled-bot-scheduling/SKILL.md ALWAYS rules**: line 62 reads "Confirm before an install, because it writes and loads a launchd agent." It sits under `### ALWAYS` at line 58. The `:auto` schedule workflow in `.skilled/commands/bots/assets/bots-schedule-auto.yaml` declares `approvals: none` at line 13 and `mutates_workspace: false` at line 18. The O7 sentence aligns line 62 with the `:auto` workflow. The YAML is not edited.
- **ROUTER.md STATUS projection**: a copy of the keyword lists in `hub-router.json`, kept by hand and read by no code. The live router builds its vocabulary from `hub-router.json`, through `registry-compiler.cjs` and `router.cjs` under `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/`.
- **ARCHITECTURE.md line 82**: the paragraph that maps `main` in `bots.cjs`, its four bars, its early returns and its refusals. A reader who follows it lands on the lines listed below.

### Decisions and Reasons

- **C20: delete the three phrases from `ROUTER.md`, and do not add them to `hub-router.json`.** The live router reads `hub-router.json` alone, so the three phrases never routed, and deleting them moves no route. Adding "bots runs" to the status vocabulary would double-route it. The scorer counts a plain keyword whenever it appears inside the prompt (`router.cjs:28-31`), so the run mode's "bots run" also matches "bots runs", and both modes would score 4. Both are within the `ambiguityDelta` of 1, so both route. "list bot runs" already reaches the status mode through "bot runs" (score 4). Adding "bot run history" would move a live route from defer to status, which is a routing change and needs its own check.
- **The "bots runs" misroute stays as it is.** The scorer sends "bots runs" to the run mode today. `USER-GUIDE.md` lines 848 and 851 document `bots runs` as a read verb, so the misroute is a real defect. Fixing it needs a `hub-router.json` change and a route check, so it becomes a follow-up item.
- **Wording: "after the four bars and before the other child refusals".** The four bars run before `parseArgs` at line 3896. The early returns run after the parse, and the remember, chat and status refusals run after the early returns. "Before the refusals" was wrong about that order. "Other" marks the refusals that come after the early returns, since the bars are refusals too.
- **Routing check.** This change leaves `hub-router.json` unchanged, so no advisor rebuild is needed. If a follow-up changes that file, run `/doctor:skill-advisor` for system-skilled-bots, documented in `.skilled/commands/doctor/skill-advisor.md`, and read its router reach findings.
- **C13: the paragraph describes the recovery, and it lands after phase 004's runtime fix.** Before that fix, `bots answer` returns `duplicate` for an item that already holds its resume request id (`answer.ts:528` to `530`), and the item keeps that id after the first send (`answer.ts:551` to `552`). Removing the seen marker does not change that answer. The other route, `bots enqueue <bot> --source <name> --key <item id>`, queues a `run` request, and its prompt defaults to empty (`bots.cjs:919` to `927`), so the stored answer is not sent again. Phase 004's fix lets `bots answer` queue a fresh resume when the item's earlier resume request sits in quarantine, removing that request's seen marker first. The item keeps its resume request id, so the bot's other runs are not held. After that change, answering the item again queues a fresh resume. The operator decided this on 2026-12-10, which supersedes the state-only default recorded in `spec.md` section 7 for the paragraph text. T009 checks the paragraph against 004's landed behaviour.

  The guide paragraph, to be placed after the table end at line 2784:

  > A quarantined request leaves one line, `<request-id> quarantined: <reason>`. The request moves to `requests/quarantine/` under the identity's state folder, and a `.reason.json` file beside it records the reason and any detail. Read the reason, then fix the cause it names, which is the request or the bot. Then answer the item again with `bots answer <item-id>`. Because the earlier resume sits in quarantine, the answer queues a fresh resume, which `bots drain` runs. To find the seen marker for one request, run `grep -l <request id>` over the `requests/seen/` folder of the identity, because each marker records its request id.

- **O7: one sentence in the scheduling mode contract, and the YAML stays as it is.** The scheduling mode says "Confirm before an install" at line 62, and the `:auto` workflow sets `approvals: none` at line 13. The operator chose that `:auto` skips the confirm. The planned sentence for line 62 is: "Confirm before an install run under `:confirm`, because it writes and loads a launchd agent, and choosing `:auto` is the approval that skips that confirm." The phrase `is the approval` appears once in the file, on line 62, after the edit. The `mutatesWorkspace: false` label in `mode-registry.json` is out of this sentence and stays as a follow-up.

### Citation Check (re-opened on the current tree, 2026-12-10)

| Claim | Cited at | Found at now | Result |
|-------|----------|--------------|--------|
| Quarantine row | `USER-GUIDE.md:2782` | Line 2782, inside the troubleshooting table, which runs from 2709 to 2784 | Match |
| Table end and FAQ heading | Not cited | Last table row at 2784, `## 11. FAQ` at 2788 | Insert after 2784 |
| `quarantineRequest` | `LIB/request-queue.ts:681-695` | `runtime/lib/request-queue.ts` 681 to 698, move into `quarantine/` at 695 | Match, the function runs longer than cited |
| Reason file | Not cited | `reasonFile` at 673 to 675, suffix `.reason.json` at 83 | New fact for the paragraph |
| ADR procedure | `decision-record.md:190-191` | Procedure at 191, cost at 190 | Match |
| Seen marker name | ADR text | `request-queue.ts:212` writes `eventDigest(request.workflowId, request.idempotencyKey)`, which `request-record.ts:158-159` hashes as the workflow id, a NUL byte and the key. A resume keys on its item id at `request-record.ts:253-254` | Match |
| Identity key | ADR text | `identity.ts:105-107`, `encodeURIComponent(identity.toLowerCase())` | Match |
| Answer after quarantine | Synthesis says `bots answer` prints `duplicate` | `answer.ts:528-530` returns `duplicate` when `resumeRequestId` is set, and `answer.ts:551-552` sets it after the first send | Match, and the mechanism is new |
| Status phrases | `ROUTER.md:54` | Line 54 | Match |
| Phrases in the hub file | Not cited | `bots run` at `hub-router.json:62` and `bot runs` at `hub-router.json:74`, with no hit for the three phrases | Confirms the phrases are ROUTER-only |
| Architecture line | `ARCHITECTURE.md:82` | Line 82 | Match, but all 14 anchors on it drifted |
| O7 mode line | `SKILL/skilled-bot-scheduling/SKILL.md:62` | Line 62, `- Confirm before an install, because it writes and loads a launchd agent.` | Match |
| O7 YAML lines | `CMD/bots-schedule-auto.yaml:13` and `:18` | Line 13 is `approvals: none`. Line 18 is `mutates_workspace: false`, not `approvals` | Match for line 13. Line 18 holds the mutation flag, and the O7 item cites it as a second marker |
| C13 phase 004 fix | `004` plan, decision D1 | The answer path re-queues a resume whose earlier request sits in quarantine, after removing its seen marker | Matches. Checked again in T009 |
| Early exits | `CLI:3909-3915` | `bots.cjs` lines 3909, 3911, 3913, 3914 and 3915 | Match |
| Verb count | "25 verbs" | 25 entries in `VERB_SPECS`, lines 275 to 301 | Match |
| `bots runs` verb | Not cited | `USER-GUIDE.md` lines 848 and 851 | A real read verb, which is the reason for the misroute finding |

#### Anchor map for ARCHITECTURE.md line 82

The old anchors now sit on other code. `bots.cjs:2397` is a doc comment above `setupVerb`, `bots.cjs:2092` sits in an options list, `bots.cjs:3728` sits inside `uiOpenWindow`, which starts at 3708, and `bots.cjs:2460` sits inside `setupVerb`, which starts at 2406. The table below maps each sentence to the lines that hold its code.

| Sentence on line 82 | Old anchors | New anchors | What the new line holds |
|---------------------|-------------|-------------|-------------------------|
| `main` loads the runtime and dispatches | `bots.cjs:3690` | `bots.cjs:3976` | `await loadRuntime()` in `main` |
| `bots ui`, `bots setup`, `bots workflow check`, `bots channel` and `bots intake` leave early | `bots.cjs:3728`, `:3730`, `:3733` | `bots.cjs:3909`, `:3911`, `:3913`, `:3914`, `:3915` | The five early returns, in that verb order |
| After the four bars, before the other child refusals | None | `bots.cjs:3922` | The first child refusal after the early returns, in the remember block |
| The setup, intake, workflow and grants bars run before the parse | `bots.cjs:3692`, `:3698`, `:3704`, `:3710` | `bots.cjs:3873`, `:3879`, `:3885`, `:3891`, and the parse at `:3896` | The four bar calls and `parseArgs` in `main` |
| The screen reads no bot state | `bots.cjs:2397`, `:2406` | `bots.cjs:3909` | The `ui` early return, with its comment above it |
| The channel group carries its own refusal | `bots.cjs:2397`, `:2406` | `bots.cjs:2497`, `:2511` | `runChannelVerb` and its channel refusal |
| `setupBarRefusal` scans the words ahead of the parser | `bots.cjs:2092` | `bots.cjs:2197` | `function setupBarRefusal(argv, env)` |
| `main` calls it first | `bots.cjs:3692` | `bots.cjs:3873` | The setup bar call |
| `runChannelVerb` calls it before its own parse | `bots.cjs:2397` | `bots.cjs:2502` | The call sits before the parse at 2504 |
| `runSetupVerb` calls it before its own parse | `bots.cjs:2460` | `bots.cjs:2565` | The call sits before the parse at 2567 |

After the change, line 82 carries 17 distinct anchors: 2197, 2497, 2502, 2511, 2565, 3873, 3879, 3885, 3891, 3896, 3909, 3911, 3913, 3914, 3915, 3922 and 3976. The current `bots.cjs` lines for each one appear in the Measured Behavior block of `spec.md`.

#### Anchor shift recorded at build time

The table above was read on the planning tree. When build phase 008 ran, `bots.cjs` had moved by two lines: an uncommitted screen change added two lines inside `sendMessage` above line 2197, so every anchor below that point shifted by two and every anchor above it stayed put. Each edit was re-found by its content, as T001 asks. The numbers in the "New anchors" column are therefore the planning snapshot, and the shipped numbers are the snapshot plus 2: 2199, 2499, 2504, 2513, 2567, 3875, 3881, 3887, 3893, 3898, 3911, 3913, 3915, 3916, 3917, 3924 and 3978. Each shipped number was read back on the build tree and holds the code its sentence names.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup re-finds every cited line by content in the three files and the scheduling mode contract, records any shift in section 3, and records the three open-question decisions in `spec.md` section 7.
Implementation removes the three phrases from `ROUTER.md` line 54, re-points the line 82 anchors and wording in `ARCHITECTURE.md`, and replaces the line 62 ALWAYS rule in the scheduling mode contract with the O7 sentence. It adds the guide paragraph after the troubleshooting table only once phase 004's runtime fix has landed.
Verification runs the phrase check over both router files, the line 82 anchor check, the O7 line check, the `hub-router.json` diff check, and `validate.sh --strict` on this packet.

Follow the ordered tasks in `tasks.md`, which owns the phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Four checks prove the change. The O7 check is T012 in `tasks.md`, which prints the line 62 match in the scheduling mode contract. The C13 check is T009, which reads 004's landed test before the paragraph is final. The first is `rg -n -F -e 'bots runs' -e 'bot run history' -e 'list bot runs' .skilled/skills/system-skilled-bots/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json || echo none`. Today it matches line 54 of `ROUTER.md`, and after the change it prints `none`. The second is `sed -n 82p .skilled/skills/system-skilled-bots/ARCHITECTURE.md | rg -o 'bots\.cjs:[0-9]+' | sort -u`, which prints the 17 anchors in section 3 after the change. No routing check runs, because `hub-router.json` is unchanged.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`rg`, `sed`, `sort` and a read-only `git diff`. No new package is needed. Phase 007 edits the same two files at other lines, so every line number in this plan is a snapshot from the current tree. Phase 004 must land its runtime fix before the C13 paragraph is written, because the paragraph describes the recovery that fix makes possible.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a verify command in `tasks.md` prints something other than its expected output, or the operator rejects the C20 or O7 choice. Revert the implementation commit with `git revert <sha>`, which touches only the three doc files and the scheduling mode contract. No runtime file and no `hub-router.json` change is involved, so no compiled route needs a rebuild.
<!-- /ANCHOR:rollback -->
