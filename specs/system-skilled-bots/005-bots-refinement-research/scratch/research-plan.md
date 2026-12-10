# Research plan: skilled-bots refinement research (30 iterations)

Planning input for `/deep:research`. Scope is the `system-skilled-bots` skill only, read at origin/main `df6c66b8245`. Every path below was opened or listed while writing this plan. Paths are relative to the repo root.

Short names used below:

- `SKILL` = `.skilled/skills/system-skilled-bots`
- `LIB` = `.skilled/skills/system-skilled-bots/runtime/lib`
- `TESTS` = `.skilled/skills/system-skilled-bots/runtime/tests`
- `TUI` = `.skilled/skills/system-skilled-bots/runtime/bots-tui`
- `CLI` = `.skilled/bin/bots.cjs`
- `SPECS` = `specs/system-skilled-bots`

Executors must expand these to the full path before reading.

---

## 1. Research topic

Use this string as the `/deep:research` topic (564 characters):

> Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering.

---

## 2. Lenses

| Id | Lens | Purpose |
|----|------|---------|
| L1 | Runtime logic and failure modes | Find a state the runner, queue, drain, answer or chain path can reach that loses work, repeats work or leaves no record. |
| L2 | Scheduling and automations | Check that every trigger (launchd, systemd, git hook, event intake, routines, chains) fires, holds and reports the way the docs say. |
| L3 | Commands, modes and CLI surface | Check that each CLI verb has one owning mode, one command path and a tool grant that matches. |
| L4 | Architecture and module boundaries | Check that the stated boundaries (thin CLI, one writer per concern, deep-loop reuse) still hold in the code. |
| L5 | Terminal screen and chat | Find where the screen shows a wrong or missing state, or forces a round trip to the shell for a daily task. |
| L6 | Docs and contract drift | Find facts stated in several docs that disagree with each other or with the code at HEAD. |
| L7 | Tests and verification gaps | Find behaviour with no test, tests that depend on the clock, and live paths with no automated stand-in. |

---

## 3. Key questions

Ranked by expected value. A star marks the six I rate as the highest-leverage refinements. Each question is answerable from the repo. "Start from" lists the first files to read, not the only ones.

### Q1 (star) L3: Does every CLI verb have one owning mode and command?

The hub has four modes (`mode-registry.json`), but `main` dispatches about 25 verbs, among them `stop`, `runs`, `grants`, `intake`, `secret`, `workflow`, `setup`, `skill`, `remember` and `channel`. List every verb and sub-verb. For each, name the mode that owns it, the command doc that reaches it and whether the mode's `bashAllowlist` permits it. Report verbs with no owner, two owners or a grant mismatch.

Start from: `CLI` (usage block from line 33, `main` at line 3871), `SKILL/mode-registry.json`, `SKILL/hub-router.json`, `SKILL/command-metadata.json`, `.skilled/commands/bots/`, `SKILL/ROUTER.md`.

Lead to verify (a grep of mine, not a finding): `bots secret` matched no file under `.skilled/commands/bots/`, and `bots grants`, `bots intake` and `bots workflow` matched no file under `SKILL/manual-testing-playbook/`.

### Q2 (star) L1: Can the unlocked state rewrites lose data in a realistic overlap?

Cycle 06 held the unlocked read-modify-write of routine state, run records, the registered-roots file and the slot snapshot as P2, on the reasoning that it needs an operator verb inside a sub-millisecond window (`SPECS/004-continuous-improvement/decision-record.md:686`). Check that reasoning against every writer at HEAD: scheduled runs, the drain job, channel listeners, the screen's writes and operator verbs. Count the writers per file. Recommend a lock only if two unattended writers can overlap with no operator involved.

Start from: `LIB/routine-state.ts`, `LIB/run-record.ts`, `LIB/slot-accounting.ts`, `LIB/state-root.ts`, `SPECS/004-continuous-improvement/review/cycle-06`.

### Q3 (star) L1: What stalls a workflow chain, and what is the smallest recovery?

A kill after a chain step is queued and before the progress write stalls the chain, and nothing re-drives it (`SPECS/004-continuous-improvement/implementation-summary.md:183`, item 4). Trace the exact window. Check whether the orphan recovery added later (`LIB/request-drain.ts:162` to `:173`) already covers it. If not, name the smallest sweep and where it runs.

Start from: `LIB/chain.ts`, `LIB/request-drain.ts`, `LIB/workflow.ts`, `TESTS/chain.vitest.ts`.

### Q4 (star) L5: Which chat send outcomes does the screen show wrongly or not at all?

Follow one chat message from the composer to a finished reply: `TUI/src/update/chat.rs` to `TUI/src/cli/write.rs` to `bots chat` in `CLI` (`sendMessage` at line 1465, `deferredNotice` at line 1383) to `LIB/conversation.ts` to the drain. For each outcome (ran, deferred, lost claim, parked as needs-you, stopped, refused, timed out), say what the CLI prints, what the screen draws and whether a test pins it.

Start from: `TUI/src/update/chat.rs`, `TUI/src/cli/write.rs`, `TUI/src/screens/chat.rs`, `CLI`, `LIB/conversation.ts`, `TESTS/cli-chat.vitest.ts`.

### Q5 (star) L4: Is the CLI still thin, and which rules live only in it?

The CLI header and architecture decision 3 call it thin (`CLI` lines 9 to 13, `SKILL/ARCHITECTURE.md:874`). The file is 4,147 lines and holds the chat loop, the channel listen loop, the setup flow and the secret prompt. List each rule that exists only in `CLI` and not in `LIB`. For each, say whether the screen or another caller needs the same rule and so risks a second copy. Recommend a move only where a second copy exists or a test cannot reach the rule.

Start from: `CLI`, `LIB/conversation.ts`, `LIB/channel.ts`, `LIB/first-run-setup.ts`, `TESTS/cli-logic.vitest.ts`, `LIB/README.md`.

### Q6 (star) L1: Which state stores have no size bound?

Decision D5 set retention for index rows, run folders and skipped slots (`SPECS/001-headless-bots-first-build/decision-record.md`, operator decisions table from line 749). Stores added later may have none. For conversations, memory, activity, the channel queue, agent logs, quarantine and the done folder, find the bound, the prune path and who calls it. Report each store that grows without limit under a daily cron bot.

Start from: `LIB/state-root.ts`, `LIB/conversation.ts`, `LIB/memory.ts`, `LIB/activity.ts`, `LIB/channel-queue.ts`, `LIB/repo-config.ts`.

### Q7 L2: Are the GitHub and Linear intake paths half-built?

`SKILL/ARCHITECTURE.md:797` says a GitHub or Linear event is verified and then filtered, because only ClickUp is an event source (`LIB/definition.ts:38`). Decide from the code whether the two adapters are dead weight, a deliberate staging step with a recorded decision, or one small change away from working. Name which.

Start from: `LIB/event-intake.ts`, `LIB/event-adapters.ts`, `LIB/event-poll-clickup.ts`, `LIB/definition.ts`, `TESTS/event-intake.vitest.ts`.

### Q8 L2: Where does the systemd backend differ from launchd?

The installer answers the launchd seam with systemd user units on Linux (`LIB/installer.ts:487` to `:493`, `LIB/systemd-seams.ts` header). For each launchd behaviour the runtime relies on (disable hold across logins, kept-alive jobs, calendar triggers, a missed fire, pinned environment, read-back), say whether the systemd side matches, differs or is untested.

Start from: `LIB/installer.ts`, `LIB/systemd-seams.ts`, `LIB/systemd-render.ts`, `LIB/plist-render.ts`, `LIB/cron-translator.ts`, `TESTS/systemd-backend.vitest.ts`.

### Q9 L1: Does every runner exit path write exactly one record with a distinct cause?

The runner states a fixed gate order and one record per run (`LIB/runner.ts` header, lines 5 to 27). Enumerate every return and throw path in the 2,204-line file. Report any path that writes no record, two records, or a refusal cause an operator cannot tell from another in `bots status`.

Start from: `LIB/runner.ts`, `LIB/run-record.ts`, `LIB/run-control.ts`, `LIB/status.ts`, `TESTS/runner-hardening.vitest.ts`.

### Q10 L1: Are the two held queue questions still open, and do they cause a real failure?

Two items were held as operator questions: a run request sharing a resume's key through another source, and the cross-checkout drain (`SPECS/004-continuous-improvement/implementation-summary.md:150`, `:151` and `:185`). Check HEAD for each. Give the exact command sequence that reproduces a wrong outcome, or say none exists.

Start from: `LIB/request-queue.ts`, `LIB/request-record.ts`, `LIB/request-drain.ts`, `LIB/answer.ts`, `TESTS/request-queue.vitest.ts`.

### Q11 L5: How does the screen survive a CLI it does not match?

The screen reaches bot state only through CLI children with a 10 second read bound (`TUI/src/cli/argv.rs:50`). A prebuilt screen binary can be older or newer than the runtime. Find the version check or handshake, what the screen shows on a payload field it does not know, and whether a test covers skew.

Start from: `TUI/src/cli/read.rs`, `TUI/src/cli/parse.rs`, `TUI/tests/cli_client.rs`, `TESTS/payload-contract.vitest.ts`, `SKILL/scripts/bots-ui-release.cjs`, `.github/workflows/bots-ui-release.yml`.

### Q12 L5: Which daily operator tasks still force a trip to the shell?

List what the screen can do (keys and overlays) against the daily loop: read status, answer an item, chat, stop a run, pause or enable a bot, see why a routine switched off, approve a grant. Report only gaps where the operator must leave the screen for a task the docs present as routine. Do not ask for parity with every verb.

Start from: `TUI/src/keys`, `TUI/src/update/overlay.rs`, `TUI/src/screens`, `SKILL/skilled-bot-status/references/terminal-screen.md`, `TUI/design/chat-mockups.md`.

### Q13 L4: Have the four channel transports drifted from each other?

Telegram, Slack, Signal and WhatsApp each have a module of 890 to 1,080 lines beside shared channel modules. Compare how each handles retry, dedupe, linking, loopback binding and a failed send. Report only behaviour that differs without a stated reason. Check what the conformance test pins and what it leaves to each transport.

Start from: `LIB/channel.ts`, `LIB/channel-telegram.ts`, `LIB/channel-slack.ts`, `LIB/channel-signal.ts`, `LIB/channel-whatsapp.ts`, `TESTS/channel-conformance.vitest.ts`.

### Q14 L4: What deep-loop change would break bots without a failing bots test?

The runtime imports the lease, atomic writes, executor config, the audited spawn and the lifecycle taxonomy from `system-deep-loop` (`LIB/dispatch.ts:22`, `LIB/runner.ts` imports, `LIB/definition.ts:16`). List every imported symbol. For each, say which bots test fails if its contract changes, and whether CI runs the bots suite on a deep-loop change.

Start from: `LIB/dispatch.ts`, `LIB/runner.ts`, `LIB/definition.ts`, `TESTS/import-closure.vitest.ts`, `.github/workflows/bots-runtime.yml`.

### Q15 L6: Which facts are stated in three or more docs and disagree at HEAD?

The same rules appear in `USER-GUIDE.md` (2,863 lines), `ARCHITECTURE.md` (919 lines with line-anchored citations), the mode packet references, the feature catalog and the playbook. Sample ten facts: exit codes, retention defaults, the fatigue threshold (`LIB/routine-state.ts:39`), timeouts, the verb list, job kinds. Report each disagreement. Also check whether anything detects a stale `ARCHITECTURE.md` line anchor, since cycle 02 had to move 134 by script.

Start from: `SKILL/ARCHITECTURE.md`, `SKILL/USER-GUIDE.md`, `SKILL/feature-catalog/feature-catalog.md`, `SKILL/skilled-bot-execution/references/run-queue-and-answer.md`, `SPECS/004-continuous-improvement/cycles.md`.

### Q16 L3: Do the auto and confirm command assets agree with each other and the CLI?

Each of the four commands has an auto YAML, a confirm YAML and a presentation text. Diff each pair for steps or flags present in one and missing in the other. Check each flag against the CLI parser. Also report the state of the held item on narrowing the `Bash` frontmatter grant (`SPECS/004-continuous-improvement/decision-record.md`, ADR-005 from line 415): held, with no new evidence unless you find one.

Start from: `.skilled/commands/bots/assets`, `.skilled/commands/bots/run.md`, `.skilled/commands/bots/schedule.md`, `.skilled/commands/doctor/bots.md`, `CLI` (`parseArgs` at line 622).

### Q17 L3: Where does a new operator fall off between setup, create and check?

Trace the first hour: `bots setup` to `/bots:create` or a recipe to `/doctor:bots` to a first run. Report each refusal with no stated remedy and each step that cannot resume after an interruption. Check whether `bot-check.cjs` and `LIB/definition.ts` parse a `BOT.md` with the same rules or with two sets that can disagree.

Start from: `LIB/first-run-setup.ts`, `LIB/setup-steps.ts`, `SKILL/scripts/setup-bootstrap.cjs`, `SKILL/scripts/bot-check.cjs`, `LIB/definition.ts`, `SKILL/assets/bot-template.txt`.

### Q18 L2: Is the operator told when a routine or trigger stops working?

A routine switches off after ten failed runs (`LIB/routine-state.ts:39`), a bot with an open needs-you item skips its slots, and the post-commit hook swallows every failure (`SKILL/ARCHITECTURE.md` section 5). For each silent stop, find the notice: where it is written, which surface shows it and whether it reaches a channel.

Start from: `LIB/routine.ts`, `LIB/routine-state.ts`, `LIB/slot-accounting.ts`, `LIB/delivery.ts`, `LIB/status.ts`, `.skilled/scripts/git-hooks/post-commit`.

### Q19 L7: Which tests depend on the clock or machine load?

Known cases: the answer lock-wait bound, the intake listener deadline, the claim count in `TESTS/race.vitest.ts` and `child_past_timeout_is_killed` in `TUI/src/data.rs` (line 954 asserts under 1,900 ms). Find the rest by searching for sleeps and elapsed-time assertions. For each, say whether an injected clock already exists nearby that the test could use.

Start from: `TESTS/race.vitest.ts`, `TESTS/lease-refresh-window.vitest.ts`, `TESTS/busy-wait.vitest.ts`, `TUI/src/data.rs`, `TESTS/suite-shape.vitest.ts`.

### Q20 L7: Which live paths have no automated stand-in?

The playbook records real-window screen turns as SKIP with "operator window only". Find every playbook scenario class that has never had an automated or recorded PASS: a real launchd fire, a live channel, a real terminal. For each, say whether an existing harness (`TUI/tests/pty_smoke.rs`, `TUI/tests/end_to_end.rs`) could cover part of it cheaply.

Start from: `SKILL/manual-testing-playbook/manual-testing-playbook.md`, `SKILL/benchmark/reports`, `TUI/tests/pty_smoke.rs`, `TUI/tests/end_to_end.rs`, `TUI/tests/README.md`.

---

## 4. Frontier seeds

Depth-1 seeds for expansive depth mode.

| Id | Seed | Scope |
|----|------|-------|
| S1 | State-file write integrity | Every read-modify-write under the state root, its writers and whether it is atomic, locked or neither. |
| S2 | Queue lifecycle edges | Inbox, claimed, done, deferred and quarantine moves, plus retry, recovery and resume keys. |
| S3 | Verb ownership map | Every CLI verb mapped to mode, command, tool grant, guide section, catalog entry and playbook scenario. |
| S4 | Trigger silence | Each trigger that can stop firing without an operator-visible notice. |
| S5 | Scheduler backend parity | launchd and systemd behaviour compared job kind by job kind. |
| S6 | Chat turn state machine | Every state a chat turn can be in, on the CLI and on the screen, and the transitions between them. |
| S7 | Screen and CLI contract | The payloads the screen reads, version skew, timeouts and what a failed read looks like. |
| S8 | State growth and retention | Every store under the state root, its bound and its prune path. |
| S9 | Cross-skill seams | What bots imports from deep-loop, sk-git and sk-code, and what guards each import. |
| S10 | Doc fact duplication | Facts stated in several docs, and which doc is the source for each. |

---

## 5. Lineage split proposal

Thirty iterations across three lineages. No question or seed is shared.

| Lineage | Theme | Iterations | Questions | Seeds |
|---------|-------|-----------|-----------|-------|
| A | Runtime, queue, scheduling and automation | 12 | Q2, Q3, Q6, Q7, Q8, Q9, Q10, Q18 | S1, S2, S4, S5, S8 |
| B | Commands, modes, docs and tests | 9 | Q1, Q15, Q16, Q17, Q19, Q20 | S3, S10 |
| C | Screen, chat and architecture | 9 | Q4, Q5, Q11, Q12, Q13, Q14 | S6, S7, S9 |

Notes for the orchestrator:

- Lineage A has the most questions and the largest files, so it gets the most iterations. If one lineage runs on GPT Luna, give it A: these questions need whole-file tracing of `runner.ts`, `request-drain.ts` and `installer.ts`.
- Lineage C reads Rust. Tell it the screen is a Rust crate under `TUI/src` and the CLI is CommonJS in one file.
- Give each lineage the "read first" list below as its first iteration, so it knows what is settled before it proposes anything.

Read first, every lineage (one iteration):

1. `SPECS/004-continuous-improvement/cycles.md` (what the six cycles fixed, held and rejected)
2. `SPECS/004-continuous-improvement/implementation-summary.md` from line 183 (known limitations)
3. `SKILL/ARCHITECTURE.md` from line 874 (the 17 architecture decisions)
4. `SPECS/001-headless-bots-first-build/decision-record.md` from line 749 (operator decisions D1 to D13)
5. `SPECS/003-openbot-parity-build/decision-record.md` from line 33 (the operator decision table; long, so search it by keyword for the topic in hand)

Lineage A also reads `SPECS/004-continuous-improvement/002-reference-repo-review/research/research.md`. Lineage C also reads `SPECS/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` and `SPECS/003-openbot-parity-build/019-performance-audit/002-synthesis/decision-record.md`. These hold earlier ranked recommendations, so a lineage must not present one of them as new.

---

## 6. No-overengineering lens

A finding counts as a recommendation only if it carries all five parts:

1. **The concrete failure.** A sequence of commands, events or kills that ends in a wrong, lost, repeated or invisible outcome. "Could be cleaner" is not a failure.
2. **The evidence.** At least one `path:line` at HEAD that the executor opened. Two when the claim is a mismatch between files.
3. **Why the current design is not enough.** Name the guard that should have caught it and why it does not.
4. **The smallest change.** One file or one function where possible. State what is left alone.
5. **The history check.** One line saying the item is not in a decision record, not fixed by a 004 cycle and not already ranked in earlier research, or naming the new evidence that justifies reopening it.

A finding with parts missing is recorded as an observation, not a recommendation.

Reject these patterns:

- A new abstraction, layer, plugin point or config key that no present failure needs.
- A lock, daemon, database or queue process where files and renames already hold, with no shown overlap. Architecture decision 4 is "the queue is files and renames".
- Splitting a large file because it is large. Size alone is not a failure.
- Merging similar code across two instances. Four transports can be a pattern, but only report behaviour that differs.
- Screen features for parity with every CLI verb.
- Performance claims with no measurement. Cite the 019 audit numbers or leave it out.
- A test per branch. A new test must fail for one real reason no current test catches.
- Doc rewrites for style. Only a fact that disagrees with the code or another doc counts.
- "Best practice" with no named failure in this repo.

Rank what survives by: severity of the failure, how likely an unattended bot hits it, and the size of the change.

---

## 7. Non-goals and out of scope

- Other skills. A seam counts only where bots code imports or calls it: `system-deep-loop` runtime, sk-git worktree naming, sk-code repository identity, `/doctor:bots`.
- Reopening a closed decision without new evidence. That covers the 17 decisions in `SKILL/ARCHITECTURE.md` section 7, D1 to D13 in the 001 record, the operator decisions in the 003 record and ADR-001 to ADR-008 in the 004 record.
- Anything a 004 cycle already fixed, as listed in the Fixed column of `SPECS/004-continuous-improvement/cycles.md`.
- Items the 004 cycles rejected as documented design: chain resume, the workflow check filter, the keychain exit code, intake port bounds, setup help order, the seen marker after a failed inbox rename and the quarantine of a claim whose drain died.
- Visual redesign of the screen. The chat redesign closed in `SPECS/004-continuous-improvement/004-chat-ux-redesign`.
- New channels, new executors or new event providers, beyond deciding the fate of the GitHub and Linear paths in Q7.
- Running tests, builds or live bots. The research reads code and records.
- Editing any file. The output is findings only.
- The reference clones under `SPECS/context`. They were reviewed in 002-reference-repo-review.

---

## 8. Known context

- The hub has four modes with one command each, all `metadata` routed, and holds no per-mode logic (`SKILL/SKILL.md`, `SKILL/mode-registry.json:23`).
- The CLI describes itself as thin and is 4,147 lines, with `main` at line 3871 dispatching about 25 verbs (`CLI` lines 9 to 13 and 3871 to 4111).
- The runtime library is 67 TypeScript files run through `tsx` with no build step. The largest are `runner.ts` (2,204 lines) and `installer.ts` (2,046) (`LIB`, `SKILL/ARCHITECTURE.md:874` decision 3).
- The screen is a Rust crate that reaches bot state only through CLI children, with a 10 second read bound (`TUI/src/cli/argv.rs:42` to `:50`, architecture decision 9). Its import table and look rules are held by `TUI/tests/architecture.rs`.
- The runner fixes its gate order, writes exactly one record per run and parks a question instead of waiting for a person (`LIB/runner.ts` lines 5 to 27).
- Settled: no bot starts, queues, schedules or answers a run of any bot, and the queue is files and renames with no queue process (`SKILL/ARCHITECTURE.md:874`, decisions 1 and 4).
- Settled: a bot with an open needs-you item has its scheduled, queued and hand-typed runs held (D9 and D13, `SPECS/001-headless-bots-first-build/decision-record.md` from line 749).
- Settled: retention is 1,000 index rows per identity, 200 run folders per bot and 100 skipped slots, configurable (D5, same table).
- Held, not fixed: unlocked rewrites of routine state, run records, registered roots and the slot snapshot (`SPECS/004-continuous-improvement/decision-record.md:686`). `LIB/routine-state.ts` has no lock at HEAD (my grep for "lock" found none).
- Held, not fixed: a kill inside a chain follow stalls the chain, a run request can share a resume's key, and several tests lean on the clock (`SPECS/004-continuous-improvement/implementation-summary.md:183`).
- Fixed in cycle 06: a chain moves on before its finished step leaves `claimed/`, a lost orphan quarantine move no longer ends the pass, and a failed enqueue tmp write is a named refusal (`SPECS/004-continuous-improvement/cycles.md`, row 06).
- Added after cycle 06: opt-in orphan recovery, at most two per request in 24 hours, for a bot whose definition sets `recovery` (`LIB/request-drain.ts:162` to `:173`). It was the top logic pick of the reference repo review.
- Only ClickUp is an event source. GitHub and Linear events are verified and then filtered (`LIB/definition.ts:38`, `SKILL/ARCHITECTURE.md:797`).
- Linux is served by answering the launchd seam with systemd user units, and the job document is still a property list (`LIB/systemd-seams.ts` header, `LIB/installer.ts:487` to `:493`).
- Earlier improvement research exists and must be read before proposing: six children under `SPECS/003-openbot-parity-build/016-improvement-research`, the performance audit under `019-performance-audit` and the 21-repo review under `SPECS/004-continuous-improvement/002-reference-repo-review`.
