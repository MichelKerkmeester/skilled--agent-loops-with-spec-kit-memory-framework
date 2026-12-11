---
title: "Cycles: Bots refinement research open work loop"
description: "One row per refinement cycle, with its review area, executors, findings, fixes, held work, commits and gate results."
trigger_phrases:
  - "bots refinement cycles"
  - "bots open work loop cycles"
importance_tier: "normal"
contextType: "implementation"
---
# Cycles: Bots refinement research open work loop

The six-area rotation is runtime logic and CLI commands, docs against the code, slash commands and assets, CLI UX, tests, then terminal app UI and UX.

---

## 1. CYCLE LOG

| Cycle | Area | Executors and outcome | Findings (P0/P1/P2) | Fixed | Held | Commits | Gates |
|-------|------|-----------------------|---------------------|-------|------|---------|-------|
| 01 | 1. Runtime logic and CLI commands: request lifecycle, CLI verbs, state root | Review: 2 DeepSeek Flash max reviewers via cli-mistral-vibe (scratch/cycle1-a.md, scratch/cycle1-b.md), both finished. Fixes: 2 DeepSeek workers, verified by the orchestrator | 0/2/1 | P1: a finished requeued resume kept its quarantine copy, so a later answer ran it again after retention pruned done/ (`request-queue.ts` finishRequest drops both copies). P1: before any install the CLI dropped a shell `SKILLED_BOTS_STATE_ROOT` pin (`installer.ts` jobEnv fallback keeps it). Each new test fails without its fix | P2 follow-up: a standing-grant answer killed between its writes wedges the bot until `bots answer <item> approve`. Observations: `seenMarkerDays: null` doc edge, relative pin ignored silently, dash-led free text needs `--`, empty drain creates state folders, `key in defaults` matches prototype names | d449701e6a4 | vitest 103 files 1956 passed, cargo unchanged, hook leg 34 passed |
| 02 | 2. Docs against the code: ARCHITECTURE, SKILL, README, USER-GUIDE, INSTALL-GUIDE, mode references | Review: 2 DeepSeek Flash max reviewers via cli-mistral-vibe (scratch/cycle2-a.md, scratch/cycle2-b.md). Fixes: 2 DeepSeek workers, verified by the orchestrator | 0/6/17 | ARCHITECTURE.md: 152 of 665 file:line citations re-aimed, counts corrected (67 lib files, 16 checker modules, module-graph rows), child-write-bar table fixed. INSTALL-GUIDE.md: thirteen setup steps with the font step, retention row corrected (no refused null, adds doneRequestsPerIdentity). USAGE and USER-GUIDE document a bare -- before dash-led text. bot-definition.md names the workflow-chain prefix | P2 follow-up: three citations the review marked ok still read loosely (ARCHITECTURE.md:82 cites the ui early exit, two more noted in the worker log). | 5ca8df512e9 | vitest 103 files 1956 passed, anchor scan 651 anchors with 0 on a blank or brace line, cargo unchanged |
| 03 | 3. Slash commands and assets: /bots and /doctor:bots routes, YAML, presentations, mirrors | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe (scratch/cycle3.md). Fixes: GPT Luna refused twice at the quota boundary, so DeepSeek applied them, verified by the orchestrator, which added the command metadata hint | 0/2/3 | P1: schedule routes now pass --repo to every verb. P1: the schedule template reports the hold line only when the CLI printed one. P2: channel setup --check exit 1 with steps left reads STATUS=OK. P2: --explain in the status usage line and command metadata. P2: a Cancelled result block in each presentation | P2 follow-up: the schedule YAMLs still say a first install is held disabled in a sentence the template no longer relies on. Claude command mirrors are symlinks, so no drift | 0ee2ec01742 | vitest 103 files 1956 passed, command-assets drift test included |
| 04 | 4. CLI UX: refusals, exit codes, setup prompts, help text | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe, running the CLI in a throwaway state root (scratch/cycle4.md). Fixes: GPT Luna max fast via cli-codex; its sandbox could not run vitest, so the orchestrator ran the suite | 0/1/4 | P1: an unresolved runner names the fix that works, not --repo. P2: the run refusal for a linked worktree prints the full sentence. P2: a declined setup step says nothing changed. P2: the roster refusal names the roster add command. P2: a missing BOT.md is definition-missing from every verb | None open. Exit codes unchanged | 58937005fb4 | vitest 103 files 1959 passed, 3 new tests |
| 05 | 5. Tests: vitest and bots-tui suites, the reported flaky case | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe, 5 repeat cargo runs plus TERM-controlled runs (scratch/cycle5.md). Fixes: the orchestrator, two small test edits | 0/2/3 | P1, fixed: tx_15 and tx_26 failed under TERM=dumb because the pty spawn helpers inherited TERM; both helpers now pin TERM=xterm-256color, and the full pty_smoke binary passes 38/38 under TERM=dumb and with TERM unset. P1, not reproduced: pf_01 failing on every full run with TERM unset; the orchestrator's own runs passed 38/38, so it stays an observation the TERM pin may also cover. P2, fixed: the definition-unreadable arm now has a test | P2 follow-ups: the linked-worktree refusal sentence is asserted only on a hand-built outcome (cli-run.vitest.ts:49); the quarantine cleanup in finishRequest is asserted only from answer.vitest.ts | 3f2d1d5faa8 | definition.vitest 26 passed; pty_smoke 38/38 under two TERM values; fmt and clippy clean |
| 06 | 6. Terminal app UI and UX: bots-ui driven in tmux at 120x40, 80x24, 60x20 and below the floor | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe (scratch/cycle6.md). Fixes: GPT Luna max fast via cli-codex; its sandbox could not run the full suite, so the orchestrator ran it, caught a phone-width regression from the help-key fix and fixed it | 0/5/5 | P1: a failed status read now shows the error on Activity, Inbox and Routines, not Loading. P1: the help key keeps its place in a narrow Chat bar, and the send key ranks with it so it stays at phone width. P1: the Activity fold counts two-line rows, so a failed row no longer falls off at 60x20. P1: the too-small line picks a form that fits and keeps Ctrl+D exit. P1: the Chat welcome no longer says there are no bots when the status read failed. P2: an empty Inbox bar no longer offers open and select | P2 follow-ups: the Routines row and three guide lines disagree on the drawn form; the help panel has no title; the grant lines print a local time the guide does not describe; the overlay status line claim. First rotation done with fixes in every cycle, so a second rotation starts | 72ce3f1559b | bots-tui cargo test 1323 passed 0 failed; fmt and clippy -D warnings clean; write-frames.sh synced the packet frame copy |
| 07 | 1. Runtime logic and CLI commands, second pass: changes since the build, crash and concurrency states | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe (scratch/cycle7.md). Fixes: the orchestrator | 0/1/2 | P1, fixed: a setup walk that wrote bots/config.json and then stopped printed nothing changed, a regression from cycle 4; the line is gone and the setup-waiting line carries the outcome, as the guide documents. P2, fixed: the guide and the playbook now quote the new roster refusal | P2 follow-up: finishRequest removes a quarantined request and its reason file in two deletions, so a death between them leaves a stale quarantine row. Observation for the operator: carrying the identity pin into jobs, against ADR-006. P0+P1 fell from 2 in cycle 01 to 1 | 08f953739d5 | vitest 103 files 1959 passed |
| 08 | 2. Docs against the code, second pass: every doc line on what cycles 03 to 07 changed, plus the cycle 06 terminal follow-ups | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe (scratch/cycle8.md). Fixes: GPT Luna max fast via cli-codex, docs only; the orchestrator spot-checked the too-small forms against too_small.rs | 0/5/6 | P1, fixed: the Routines row, the help panel title, the grant expiry clock and form, and the overlay status values now match what the screen draws, in the guide and the feature catalog. P2, fixed: the grant confirm line, the three too-small forms, the footer order with Enter send, the roster refusal at USER-GUIDE.md:2760, the mockup note on truncation and the working row second line | Observation: state/help.rs computes a help title nothing draws; remove it or draw it is a design call. P0+P1 fell from 6 in cycle 02 to 5 | ee1fef0ee59 | catalog validator PASS; playbook validator PASS; crate and packet mockups.md byte-identical |
| 09 | 3. Slash commands and assets, second pass: every route against the CLI as cycles 04 to 07 left it | Review: 1 DeepSeek Flash max reviewer via cli-mistral-vibe (scratch/cycle9.md). Fixes: GPT Luna max fast via cli-codex; the code persona declined command files, so the markdown persona applied them | 0/2/2 | P1, fixed: /bots:run stop that exits 4 because no run is in flight ends STATUS=OK. P1, fixed: /bots:run passes --skilled-tree on run and drain and /bots:schedule on install, so the routes can use the remedy the worktree refusal names; argument hints and metadata match | P2 follow-ups: none beyond the two metadata hints now fixed; the schedule hold sentence on the install path that prints no hold stays open | ebbdea8280a | vitest 103 files 1959 passed |

---

## 2. SCENARIO RESULTS

The current live-check report confirms drain and forget. The create and channel-listen results below use orchestrator-supplied evidence because the report file does not include those checks.

| Scenario | Command | Output | Verdict |
|----------|---------|--------|------The four live checks were run from scratch/live-check-report.md; scratch/live-check-report.round1.md keeps the first round, which was blocked by the missing node_modules.

---|
| Drain with one request left | `/bots:run drain` | CLI exit 1. stderr: “bots: 1 request(s) remain in the watched folder for the next pass”. Route: `STATUS=OK`. | PASS |
| Reject an invalid bot id | `/bots:create ../x` | `STATUS=FAIL ERROR="Invalid bot id: ../x"`. Git status was clean and no `bots/` directory was created. | PASS |
| Refuse a forget request | `/bots:run forget request` | `STATUS=FAIL` named `bots remember --forget <entry-id>`. Before and after `bots remember --list` outputs were unchanged. | PASS |
| Refuse channel listen through run | `/bots:run channel listen telegram` | `STATUS=FAIL` before the channel verb ran. | PASS |
| BOT-153 chat to a busy bot waits | `bots chat` to a busy bot, then `bots drain` | Waiting notice, exit 6, the later drain ran the message (roles human,bot) | PASS |
| BOT-103 failure notices | bots-ui with `--bell-failed` | One OSC 9 per new waiting item and one per failed run | PASS, composer row text fixed |
| BOT-200 stop notice at the fatigue threshold (new scenario `worktree-and-delivery/fatigue-stop-notice.md`) | named fatigue test | Second failure notice sent to the channel, bot disabled, one fatigue item open | PASS |
| BOT-195 failed intake note (new scenario `status-and-inbox/intake-failure-note.md`) | `bots status` with a failing intake job | The intake note line appears | PASS |
| BOT-023 needs-you rows include delivery | `bots status`, `status --json`, `bots inbox` | Same item id in all three, `delivery slack:queued`, JSON parses | PASS |
| BOT-196 done-folder retention (new scenario `status-and-inbox/done-request-retention.md`) | named retention test | Keeps the newest files, deletes the oldest, leaves claimed, seen and quarantine alone | PASS |
| BOT-197 quarantined answer re-queued (new scenario `manual-run/quarantined-resume-requeued.md`) | `bots answer` after a quarantined resume | Resume queued once, a later answer reports duplicate | PASS |
| BOT-198 command assets match the CLI (new scenario `hub-routing/command-assets-match-cli.md`) | `npx vitest run tests/command-assets.vitest.ts` | Two-way comparison passes | PASS |
| BOT-025 commit hook refusal line | commits in a scratch repo with the hook leg | One request per commit, none from a marked or switched-off commit, one refusal line | PASS, two step texts fixed |
| BOT-199 quarantine cause line (new scenario `terminal-screen/quarantine-cause-line.md`) | bots-ui chat send whose request is quarantined | Notice shows the quarantine cause | PASS |
| BOT-100 answer draft kept and waiting count | bots-ui Inbox answer flow in tmux | Draft kept per item, count drops while an answer is pending | PASS, turn 4 text fixed |
| BOT-089 resend key scoped to its conversation | bots-ui Chat, failed send then switch conversation | Draft and resend key stay off the other conversation | PASS, three step texts fixed |
| BOT-085 PgUp and PgDn while typing | bots-ui Chat in tmux | Pages scroll and the draft is kept | PASS |
| BOT-067 Alt+T over Inbox | bots-ui Inbox, Alt+T | Theme list opens and Inbox stays active | PASS |
| BOT-075 narrow status row | bots-ui resized narrow | Speaker dropped first, cause stays readable | PASS |
| BOT-064 parked run and per-tab read label | bots-ui tabs in tmux | Parked run counts as waiting, each tab shows its own read time | PASS, park line text fixed |
| channel-link-and-reply turn 2, text changed in cycle 07 | `bots channel link telegram --repo <scratch repo>` with no roster, throwaway state root | `bots: channel-roster-missing: add an owner first: run bots channel roster add <name> --role owner`, `exit=4` | PASS |
| chat-switch-bot too-small forms, text changed in cycle 08 | `bots-ui` in tmux, resized to 50x7, 23x7 and 22x7, then `Ctrl+D` | `Too small 50x7 · needs 24x8 · Ctrl+D exit`; `Too small · Ctrl+D exit`; `Ctrl+D exit`; the screen exited on `Ctrl+D` | PASS |
| Chat conversation end to end | `bots chat` twice in one conversation and the Chat tab | Both replies land in the same conversation, transcript JSON reads back | PASS |

Full command output for every row is in `scratch/stage3-cli-report.md`, `scratch/stage3-cli-rerun-report.md` and `scratch/stage3-tui-report.md`. Every FAIL those reports list was scenario text, not behavior, and the five texts are corrected.

## 3. EXECUTOR SWITCHES

| When | From | To | Reason |
|------|------|----|--------|
| Stage 3 terminal scenarios | GPT Luna | DeepSeek Flash max via cli-mistral-vibe | The codex sandbox blocks the local sockets tmux needs |
| Stage 3 blocked CLI scenarios | GPT Luna | DeepSeek Flash max via cli-mistral-vibe | The codex sandbox blocked vitest temp files and terminal scenarios |
| From the scenario text fixes | GPT Luna | DeepSeek Flash max via cli-mistral-vibe | ChatGPT usage limit until 23:05, operator chose DeepSeek until the reset |
| Cycle 03 fixes | GPT Luna | DeepSeek Flash max via cli-mistral-vibe | Two Luna runs at 23:04 and 23:05 were refused at the quota boundary |
| Cycle 04 onward | DeepSeek Flash max | GPT Luna max fast via cli-codex | The quota reset, so fixes returned to Luna and reviews stayed on DeepSeek for runs the codex sandbox blocks |

---

## 4. STOP

| Cycle | Area | Executors and outcome | Findings (P0/P1/P2) | Fixed | Held | Commits | Gates |
|-------|------|-----------------------|---------------------|-------|------|---------|-------|
| STOP | No-progress stop after cycle 09 | Cycle 09 found 2 P0+P1 on the slash command area, the same as cycle 03, so D6 asked the operator, who chose to fix both and stop (decision-record.md Q002) | 9 cycles: 0 P0, 26 P1 | Every P1 in cycles 01 to 09 fixed and verified | Follow-ups: a standing-grant answer killed between its writes wedges the bot; finishRequest removes a quarantined request and its reason file in two deletions; three loose ARCHITECTURE citations; the schedule YAMLs still assert a hold on the install path that prints none; state/help.rs computes a help title nothing draws; the linked-worktree refusal sentence is asserted only on a hand-built outcome; the finishRequest quarantine cleanup is asserted only from answer.vitest.ts; pf_01 reported failing with TERM unset was not reproduced; carrying the identity pin into jobs waits on the operator against ADR-006 | ebbdea8280a, f127298f474, 96989f6fd98 | vitest 104 files 1961 passed; bots-tui cargo test 1323 passed 0 failed; fmt and clippy -D warnings clean; post-commit-leg 34 passed; trigger index --check exit 0; router replay bots runs to status, bots run my-bot to execution |
