---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering. Read specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md first: it holds the key questions, the read-first list and the five-part recommendation bar.
- Started: 2026-12-09T21:42:30Z
- Status: COMPLETE
- Iteration: 9 of 9
- Session ID: fanout-b-commands-opencode-1796852386393-t3stxt
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Frontier node F-1-002 (depth 1, scope .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/mode-registry.json, .skilled/commands/bots/): Does every bots CLI verb have one owning mode, command path and tool grant, and do the auto and confirm command assets agree with the CLI and with each other? Covers plan Q1, Q16 and Q17. | - | 1.00 | 4 | complete |
| 2 | Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots docs, feature-catalog, manual-testing-playbook, runtime/tests, bots-tui/tests): Which facts disagree across USER-GUIDE, ARCHITECTURE, mode references, the feature catalog and the playbook, and which tests lean on the clock or leave live paths with no automated stand-in? Covers plan Q15, Q19 and Q20. | - | 1.00 | 3 | complete |
| 3 | Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots docs, feature-catalog, manual-testing-playbook, runtime/tests, bots-tui/tests): Which facts disagree across USER-GUIDE, ARCHITECTURE, mode references, the feature catalog and the playbook, and which tests lean on the clock or leave live paths with no automated stand-in? Covers plan Q15, Q19 and Q20. | - | 1.00 | 4 | complete |
| 4 | Frontier node F-2-006 (depth 2, scope .skilled/skills/system-skilled-bots/mode-registry.json, .skilled/commands/bots/, .skilled/bin/bots.cjs): Do the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or can one mode's route run another mode's mutating verb with no refusal? | - | 1.00 | 2 | complete |
| 5 | Frontier node F-2-007 (depth 2, scope .skilled/commands/bots/create.md, .skilled/commands/doctor/bots.md, .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts, setup-steps.ts, scripts/bot-check.cjs): Can a new operator get from /bots:create through /doctor:bots to a first run without a refusal that names no remedy or an interruption that cannot resume? | - | 1.00 | 2 | complete |
| 6 | Command metadata against the command tree: the advisor-facing command-metadata.json entries compared with the four routers' frontmatter, their workflows and the read-only mirror check (Q16's remaining copy) | - | 1.00 | 2 | complete |
| 7 | Broadening pass: the /bots:run chat and remember input forms against the CLI's documented forms, and whether a read or maintenance request can be executed as a send or an append | - | 1.00 | 1 | complete |
| 8 | Broadening pass: the /bots:run exit-code map against each verb's real return paths, starting with drain, whose exit 1 means requests remain rather than a run failure | - | 1.00 | 1 | complete |
| 9 | Final broadening pass before synthesis: the /bots:run success template against the CLI stdout that carries the chat reply, run outcome, enqueue id and answer resume line | - | 1.00 | 1 | complete |

- iterationsCompleted: 9
- keyFindings: 20
- openQuestions: 0
- resolvedQuestions: 4

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 4/4
- [x] Does every bots CLI verb have one owning mode, command path and tool grant, and do the auto and confirm command assets agree with the CLI and with each other? Covers plan Q1, Q16 and Q17.
- [x] Which facts disagree across USER-GUIDE, ARCHITECTURE, mode references, the feature catalog and the playbook, and which tests lean on the clock or leave live paths with no automated stand-in? Covers plan Q15, Q19 and Q20.
- [x] Do the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or can one mode's route run another mode's mutating verb with no refusal?
- [x] Can a new operator get from /bots:create through /doctor:bots to a first run without a refusal that names no remedy or an interruption that cannot resume?

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 0
- None

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- score sparkline: ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
- Last 3 ratios: 1.00 -> 1.00 -> 1.00
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 1.00
- coverageBySources: {"code":143,"other":56}
- WARNING event: novelty_signal_inert metric=newInfoRatio run=9 window=3 sparkline=▄▄▄ — newInfoRatio held flat at 1 across 3 iterations — the novelty signal is uninformative, so convergence and "not exhausted" claims derived from it are untrustworthy.
- Advisory event: trend_flatline metric=score run=9 window=3 sparkline=▄▄▄

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- A fifth `/bots:*` command for the unowned verbs. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890], and the gap is a mapping omission, not a new workflow. (iteration 1)
- Comparing auto and confirm assets step by step for a divergence found none: after normalizing the execution mode, each pair differs only by its checkpoint block and the CANCELLED output line. The flag check against `parseArgs` found every flag used by the four workflows is accepted for its verb (`--as`, `--source`, `--key`, `--message`, `--full-access`, `--port`, `--team`, `--repo`, `--json`, `--all`, `--explain`) [SOURCE: .skilled/bin/bots.cjs:622-760]. Q16's asset-parity half is clean; the failure is the missing grammar, not a divergence between the two files. (iteration 1)
- Narrowing the frontmatter `Bash` grant. ADR-005 held that question for the operator and showed the runtimes read the grammar differently [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-460]; the registry allowlist is the declared surface and is enough for this finding. (iteration 1)
- Treating `bots setup` and `bots ui` as gaps. Decision 13 keeps setup commandless and the status route names the screen deliberately [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892] [SOURCE: .skilled/commands/bots/status.md:21]. (iteration 1)
- A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape. (iteration 2)
- A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree. (iteration 2)
- Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there. (iteration 2)
- Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449]. (iteration 2)
- Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation. (iteration 2)
- Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it. (iteration 2)
- `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding. (iteration 3)
- `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding. (iteration 3)
- `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation. (iteration 3)
- Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49]. (iteration 3)
- Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names. (iteration 3)
- Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns. (iteration 3)
- `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue. (iteration 4)
- A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern. (iteration 4)
- Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change. (iteration 4)
- Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation. (iteration 4)
- The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding. (iteration 4)
- A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction. (iteration 5)
- Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it. (iteration 5)
- Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path. (iteration 5)
- The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there. (iteration 5)
- The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates. (iteration 5)
- Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller. (iteration 6)
- Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier. (iteration 6)
- The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further. (iteration 6)
- The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean. (iteration 6)
- Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable. (iteration 7)
- Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all. (iteration 7)
- The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation. (iteration 7)
- The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one. (iteration 7)
- `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected. (iteration 8)
- Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it. (iteration 8)
- One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix. (iteration 8)
- The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found. (iteration 8)
- A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain. (iteration 9)
- Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step. (iteration 9)
- Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all. (iteration 9)
- The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field. (iteration 9)
- The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template. (iteration 9)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:frontier -->
## 6B. FRONTIER
- Frontier size: 4 nodes (0 open, 0 active, 4 answered, 0 exhausted, 0 blocked, 0 abstained)
- Pruned nodes: 0
- Revisits: 1
- Budget depth1: 3 of 4.5 iterations spent
- Budget depth2: 2 of 4.65 iterations spent
- Budget depth3: 0 of 4 iterations spent

<!-- /ANCHOR:frontier -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
