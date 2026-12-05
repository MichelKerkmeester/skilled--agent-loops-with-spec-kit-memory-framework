---
title: "Decision Record: Build OpenBot parity for skilled bots from the 002 research: activity, routines, terminal screen, workspace, memory, approvals, apps, vault, skills and chat"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "003-openbot-parity-build operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build"
    last_updated_at: "2026-11-28T12:00:00.000Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Recorded operator decisions"
    next_safe_action: "Review the recorded operator decisions"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "decision-record-writer"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: Build OpenBot parity for skilled bots from the 002 research: activity, routines, terminal screen, workspace, memory, approvals, apps, vault, skills and chat

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Both key maps are approved: the terminal key map in 003/001 AC-007 and the 010/001 design/key-map-delta.md. | Not stated. | None | 003-terminal-screen, 010-conversations |
| Q002 | Decisions D5 and D6 are tightened rather than kept as taken. | Not stated. | None | spec.md decisions D5 and D6 |
| Q003 | Before choosing scope cuts, the operator asked for more detail on items 3 and 4, the members roster half and the Linux secret store group. | Not stated. | None | spec.md scope |
| Q004 | Delete the stray untracked files and keep the 012 manual testing scenarios. | Not stated. | None | 013-manual-testing-scenarios |
| Q005 | D5 tightens in whichever way gives the best UX without adding memory or disk use. | Not stated. | None | spec.md D5, 007-per-bot-apps |
| Q006 | D6 tightens by sandboxing each bot child. | Not stated. | None | spec.md D6 |
| Q007 | Keep the members half of the channel roster, so anyone listed in members can answer from a channel. | Not stated. | None | 011-messaging-channels |
| Q008 | Cut none of scope item 4: the Linux secret-tool store, BOTS_UI_BIN and the next-open restore all stay. | Not stated. | None | 008-vault, 003-terminal-screen, 007-per-bot-apps |
| Q009 | D5 tightens by opt-in: a shared bot with no worktree must declare apps: repository, and its record says repository rather than []. | Not stated. | None | spec.md D5, 007-per-bot-apps |
| Q010 | The fatigue streak skips a refusal with no failure class and keeps counting, so a bot with a precheck still switches off after ten failed runs. | Under the old rule a precheck skip ended the streak, so such a bot rarely reached ten. | REQ-006 as first written | 002-routine-layer REQ-006, AC-006 |
| Q011 | Remove the lifted rakazo placeholder guard, its `secret-placeholder` refusal, the placeholder half of AC-010 and its notice. Keep `secret-empty`. | Its strings are rakazo's own development defaults that nobody here will type, and Node's `crypto.timingSafeEqual` covers the compare. | 008 REQ-010 as first written | 008-vault REQ-010, AC-010, T013, contracts/refusals.md |
| Q012 | Accept that the skills budget fits about one skill per bot, and record the name-and-description tier as the later way out. | A new phase for a name list costs more than the limit hurts a small team today. | None | 009-skills spec.md |
| Q013 | Apply the 307 literal amendment-map edits with a script instead of Vibe runs. | Every edit was already exact old and new text, so a model would only copy it and could drift. | None | scratch/amendment-map.json |
| Q014 | Update the shipped manual testing playbook in the same pass, so its memory, vault and skills scenarios match the amended plan. | The scenarios describe unbuilt features, and left alone they would test the old plan. | None | .skilled/skills/system-skilled-bots/manual-testing-playbook |
| Q015 | A Slack approval with an option label over 75 characters goes out in numbered text form, and a typed number answers it. | Otherwise that prompt could not be answered from Slack at all. | The rule that a typed Slack line is always chat | 011-messaging-channels |
| Q016 | Every phase is dispatched to cli-mistral-vibe with deepseek-flash at its fixed max thinking, and cli-pi becomes the first fallback. No build starts. | The operator chose DeepSeek Flash at max through Vibe for the build. | The cli-pi primary rows of the executor table | spec.md EXTERNAL ORCHESTRATION and BUILD ORCHESTRATION |
| Q017 | Keep the 16-wave build schedule rather than early starts or split integration units. | The operator chose the planned schedule over a plan rewrite. | None | spec.md BUILD ORCHESTRATION |
| Q018 | No cap on live Vibe workers: each unit runs as many as its tasks on disjoint files allow, and no two workers write one file. | The operator wants as many Vibe workers at once as the plan allows. | The 10-worker global cap in BUILD ORCHESTRATION | spec.md BUILD ORCHESTRATION Orchestrator loop |
| Q019 | The folder architecture phase takes number 012, and the scenario, alignment and review phases shift to 013, 014 and 015. | The operator chose the renumber over a 015 folder whose number would not match the order it runs in. | The 012, 013 and 014 numbers of the three closing phases | spec.md PHASE DOCUMENTATION MAP and BUILD ORCHESTRATION, goal.md criteria 1 to 3 |
| Q020 | The folder architecture phase covers all of `.skilled` the build touched: the system-skilled-bots skill, `.skilled/crates/bots-tui`, `.skilled/bin/bots.cjs` and the deep-loop executor audit files. | The operator chose the widest of the three offered scopes, so the pass reaches the crate, the CLI and the audit files as well as the skill tree. | None | 012-folder-architecture spec.md In Scope, REQ-001 and REQ-004 |
| Q021 | The parent goal is amended to fifteen phases, and the operator resets the session goal from the new chat slice. | The new phase needs its own binding row and criteria that count it, and folding it into 013 was offered and not chosen. | goal.md criteria 1 to 3 at fourteen children | goal.md binding table and criteria 1 to 3 |
| Q022 | Phase 013 executes all 58 bots scenarios, BOT-001 to BOT-025 as a regression check on the rewritten runtime, plus DLR-002, DLR-023 and DLR-064, the system-deep-loop scenarios that cover `executor-audit.ts`. | Phases 001 to 011 rewrote the runtime the first 25 scenarios drive and 007 and 008 changed `executor-audit.ts`. The goal's playbook criterion checks only the package format. | 013's execution of the 33 new scenarios alone | 013-manual-testing-scenarios REQ-005, REQ-014, AC-005, AC-014, AC-015 and goal D8 |
| Q023 | The Rust crate moves from the repository root to `.skilled/crates/bots-tui/`, under `.skilled` and outside the skill. | The operator asked to keep it in the skill if possible, or else under `.skilled`. It cannot sit in the skill, because `parent-skill-check.cjs` lines 118 to 122 allow no `crates` folder at a hub root and the skill walkers would crawl its build output. | 003-terminal-screen goal D1 as first written, which put the crate at the repository root | 003-terminal-screen goal D1, 003-terminal-screen/002-architecture-and-contracts REQ-001 |
| Q024 | Phase 012 gains a README task, a requirement and an acceptance row. `.skilled/crates/`, `.skilled/crates/bots-tui/`, each new folder 012's move map lands and each folder the build created get a `README.md` authored through `/create:readme` that says what belongs in the folder and what does not. | The operator asked on 2026-11-28 for every unique folder to explain what is supposed to be in it. The task runs after the move tasks and before the final gate rerun, because the move map creates folders that do not exist until the moves land. | None | 012-folder-architecture REQ-012, T010, AC-012, CHK-043 and goal criterion 7 |
| Q025 | Strategy A, the backlog review of the merged work, starts now and runs one review at a time. Each slice goes to one Fable 5.2 medium `review` agent that reads a detached review worktree pinned at `d0b90c9b6a9`. Strategy B, one Fable 5.2 medium review of a multi-child phase once its last child merges, joins the same one-at-a-time queue. Findings land in the gitignored store `.skilled/skills/.state/openbot-build/review/`. A suggestion carries no severity and never counts toward 015's gate. | The operator chose on 2026-11-28 to start the interim review now but one review at a time, not the three at once the review strategy proposed. | None | `015-deep-review/tasks.md` T009, which bridged the review store's findings into `015-deep-review/review/deep-review-findings-registry.json`, and commit `af1bd55fa6e` |
| Q026 | A confirmed P0 from an interim review, re-run by the top orchestrator, holds 013 until a follow-up fix unit of the owning phase merges. A P1 or lower never holds anything, and an inferred P0 holds nothing. This hold is a gate beside goal.md D2, approved by the operator. | The operator chose on 2026-11-28 to hold 013 until a confirmed P0 is fixed. 013 records one run of all 58 scenarios, and a run on a runtime with a known P0 files failures that 015 must then seed, fix and re-run. 012 changes no behavior, so holding 012 would buy nothing. | None | The top orchestrator's entry check before 013 opens. goal.md D2 keeps its wording |
| Q027 | 015's documents are not amended for intake. When 015 opens, the top orchestrator's task message tells T009 to read `findings.jsonl` and add every verified, unfixed row that no lineage already reported to `openFindings` as `active` at its severity, with `source` `review`. The rule adds findings and removes none. | The operator chose on 2026-11-28 the bridge at triage over a fourth seeded source, so 015's seeded intake stays at its three inputs and the closing gate can only get stricter. | None | `015-deep-review/tasks.md` T009 and `015-deep-review/review/deep-review-findings-registry.json`. No other 015 document changed |
| Q028 | 015 reviews and may fix `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` and `.github/workflows/bots-runtime.yml`. Both are lines in `review/fanout-review-scope.txt`, they form fix group O and the diff filter admits them with the `executor-audit` and `dispatch-receipts` suites. A fix to the executor audit reruns those suites and a fix to the workflow reruns `check-gate-inputs.sh`. | The operator chose on 2026-11-28 to amend 015. Phases 007 and 008 changed the executor audit and phase 003 and the crate move changed the workflow, yet neither file sat in 015's scope list or its diff filter, so 015 as written could neither review nor fix them. | 015's scope list and diff filter as first written | 015-deep-review spec.md (Phase Context, Scope Boundary, In Scope, Files to Change), plan.md (section 8.4, FIX ADDENDUM), tasks.md (T012, T014, T019, Wave 0, group O, CHK-FIX-005), acceptance-criteria.md (AC-002, AC-009), goal.md criterion 7 and its log, design/records.md sections 2 and 12 and the config golden |
| Q029 | Review finding RB-039 is a P0. A vault value that holds a quote or a backslash leaks unredacted into a JSON-log executor's decoded answer, because the post-run scan in `runner.ts` `scanForms` builds no JSON-escaped form of the value. Per Q026 it holds 013 until a follow-up fix unit of phase 008 merges. | The operator answered on 2026-11-28 to fix it before 013. A leaked secret in a conversation file is the one failure the vault exists to prevent. | RB-039's P1 severity in the review store | A follow-up fix unit of 008-vault and the top orchestrator's entry check before 013 opens |
| Q030 | Phase 012 fixes the CI design guard inside its own scope. The guard step in `.github/workflows/bots-runtime.yml` excludes `chat-mockups.md` from its first `diff -r`, diffs `010-conversations/001-chat-ux-and-pane-map/design/mockups.md` against the crate's `design/chat-mockups.md` and the push filter names that design folder. | The guard failed before 012 opened, because commit `44216a6ad13` added the chat copy without teaching the guard about it. The operator chose a named amendment to 012 over a supersede record that would send the fix to the deep review. | 012's scope line that let it touch the workflow only for a path a move changes | 012-folder-architecture REQ-007, Files to Change, T008, AC-007 and implementation-summary.md |
| Q031 | Review finding RB-069 is a P0. The child bar in `bots.cjs` refused only `answer`, `enable` and `skill`, so a bot child could still run `chat`, `run`, `schedule install` and `uninstall`, `resume`, `disable`, `pause`, `enqueue`, `drain` and `status --unregister` or `--rebuild`. A manual run and a reinstall both write the definition approval that `enable` is barred for. Per Q026 it holds 013 until a follow-up fix unit of phase 001 merges. | The operator answered on 2026-11-28 to fix it before 013. A child that edited its own BOT.md could reinstall the bot and so approve its own drift. | RB-069's P1 severity in the review store | A follow-up fix unit of 001-activity-and-actor, which fixed it by refusing every write verb and write form for a bot child, and the top orchestrator's entry check before 013 opens |
| Q032 | The crate's design folder keeps only the two frame fixtures the tests read, `mockups.md` and `chat-mockups.md`, beside a `README.md`. The five design docs no code or test reads leave the crate for one product-voice status-mode reference, `bots-status/references/terminal-screen.md`, and the CI guard keeps only the two fixture diffs. The spec-folder design files stay unchanged as the build's history. | The operator asked whether `.skilled/crates/bots-tui/design/` needed a proper template or should become a skill reference, asked what the files are for, was told that only the two mockup files are read by anything and the other five are byte copies of packet design docs a CI step keeps equal, and accepted the recommendation. | The crate's seven-file design copy and the guard's lines for the five files | 014-skilled-and-doc-alignment REQ-011, AC-011, T026 to T031, CHK-052 to CHK-057 and goal D7 |
| Q033 | The 014 clean criterion is waived, and a Fable medium single-pass verify decides the close instead of more rounds of alignment runs. | The criterion stayed unmet after five pairs of runs, with skilled and doc counts of 52 and 42, 35 and 26, 28 and 9, 28 and 14, then 37 and 9, and every open finding of the fifth runs was fixed after the run. The verify B-014 found no P0 and held the close only on record items 014 then made. | The 014 clean criterion `- Open findings: 0` for the fifth runs | 014-skilled-and-doc-alignment AC-005, AC-009, T017, T018, T021 and goal criteria 2 and 4, with the residual handoffs carried by 015 |
| Q034 | 015's review is checked by Claude Fable at medium effort. A Fable medium single-pass verifier reads every P0 and P1 once before any fix worker is dispatched, and a Fable medium reviewer reads each fix commit once before its ledger row reads `pass`, while the five CLI review lineages and the Vibe fix workers stay as planned. 015's D1 accepts a 014 row `Met` or `Waived` by a recorded decision. | The operator's standing order of 2026-11-28 keeps Fable medium for reviews of the build's work beside the Vibe DeepSeek Flash implementer swarm and rules out a Fable deep loop. 014 closed with AC-005 and AC-009 `Waived` under Q033, which 015's D1 as written could not accept. Store rows still reach 015 through the bridge at triage, because the operator re-confirmed Q027 on 2026-11-29. | 015's D1 wording that accepted `Met` only | 015-deep-review goal D11 and the amended D1, REQ-001, REQ-013, AC-001, AC-013, AC-014, T001, T020, T021, CHK-024, CHK-025, plan.md §8.7 and design/records.md sections 6 and 13 |
| Q035 | Phase 016 joins the packet: one `/deep:research:auto` of exactly five iterations on the native executor, each dispatched by the top orchestrator from its Claude Code session as the `@deep-research` agent on model `fable` (Fable 5.2) at effort `medium`, with `--stop-policy=max-iterations`, started only after 015 has merged into `system-skilled-bots`. It reads the OpenBot source, the web on comparable bot, agent-scheduler and terminal UI tools and the 013 run results with the 015 review findings, and it writes one ranked `research/research.md` of further app UI, UX and skilled-bots logic improvements, each with evidence and a phase-shaped plan seed. It builds nothing. | The operator asked on 2026-11-29 for a deep research phase that runs five Fable 5.2 medium iterations once the plan is perfected, then answered four questions on its timing, output, stop rule and sources. Building any plan seed is a later phase the operator approves. The operator then chose native dispatch over `cli-claude-code`, so no recursion-guard switch or permission mode applies. The operator confirmed that Q034 keeps binding 015, where Fable verifies and reviews but never runs a lineage, and that 016 runs Fable research iterations at the operator's explicit request. | goal.md criteria 1 to 3 at fifteen children | goal.md objective, binding table and criteria 1 to 3 and 7, spec.md PHASE DOCUMENTATION MAP and EXTERNAL ORCHESTRATION and 016-improvement-research goal D1 to D6 |
| Q036 | Phase 015's fix surface widens to the skill advisor's scorer. Review findings F015 to F019, bot status, chat and schedule requests that routed to no skill, are fixed in the scorer: the list and show explainer floor lifts only when the matched intent signal contains the skill's id noun, and a declared phrase matches with one hyphenated name inserted before its last word. `advisor_validate` stays identical to its baseline and the advisor suite holds its baseline count. The fixes are `fusion.ts` and `lanes/explicit.ts` in commits `3db14710b27` and `2104eda012d` and the vocabulary commit `5302bfbd13f`. | F015 to F019 are P1 advisor scorer defects, and the review cannot close a P1 it is not allowed to fix. The operator chose "Widen 015 to the scorer" over "Defer to a scorer phase" and "Downgrade to P2". | 015-deep-review goal D5, which kept the fix pass on the surfaces the review named | 015-deep-review implementation-summary, tasks.md T014 and AC-009, and the advisor runtime files `fusion.ts` and `lanes/explicit.ts` |
| Q037 | Phase 017 joins the packet: an `INSTALL-GUIDE.md` and a task-led `USER-GUIDE.md` at the root of `.skilled/skills/system-skilled-bots/`, linked from the skill `README.md` and `SKILL.md`. It is a separate phase that builds after 016's research run. Fable plans it, Vibe writes its spec docs and Vibe workers write the guides. | The operator asked on 2026-11-29 for a user and install guide with great UX on how to use the bots, the terminal app, the messaging clients and loops and workflows, then answered questions on its place, its timing, who plans and builds it and its shape. | goal.md criteria 1 to 3 at sixteen children, as two map-row criteria | goal.md objective, D1, D2 and D5 wording, binding table and criteria 1, 2, 6 and 7, spec.md PHASE DOCUMENTATION MAP, EXTERNAL ORCHESTRATION and BUILD ORCHESTRATION and 017-user-and-install-guides goal D1 to D13 |
| Q038 | Phase 016 becomes a phase parent with three children. 001 keeps the app, UX and bot logic research as one expansive `/deep:research:auto` fan-out of 15 iterations: 5 on Fable 5.2 medium through `cli-claude-code` with `--sandbox-mode=danger-full-access` and 10 on Vibe `deepseek-flash` at max. 002 researches workflow triggers and authoring, with a ClickUp code review status loop as the worked case, over 20: 15 on Vibe and 5 on Fable. Both run `--depth-mode=expansive` and `--stop-policy=max-iterations`, and a dropped Vibe lineage re-runs first on Vibe's `deepseek-flash`, then on `llmgateway/deepseek-v4.1-flash-1017` through `cli-pi`. 003 holds the Fable 5.2 high synthesis across all 35 iterations and a peer review by a fresh Opus high agent, with one revision pass when the review raises findings. Nothing runs until 015 merges. | The operator was told that a ClickUp code review status loop needs hand-written glue today, because the runtime has no external-event trigger, no multi-bot workflow file and no create-workflow command. The operator asked for 20 research iterations on it and 10 more Vibe iterations beside the first 5 Fable ones, then chose the split and the Fable lane through AskUserQuestion. A native lineage is refused in a fan-out, so Fable runs through `cli-claude-code`. The synthesis and review sit in child 003 because the phase rule keeps tasks and acceptance rows in children. Vibe's roster is closed to the gateway id, so the named fallback runs through `cli-pi`. | Q035's "Exactly 5" and "Native, Fable medium", and goal.md criterion 6 as written for one 016 run | goal.md objective wording and criteria 1 and 6, spec.md PHASE DOCUMENTATION MAP, EXTERNAL ORCHESTRATION and BUILD ORCHESTRATION and 016-improvement-research with its goal D1 to D9 and children 001 to 003 |
| Q039 | Phase 018 joins the packet as a phase parent, `018-improvements-build`, with sixteen themed children that build all 57 ranked rows of 016's synthesis in value order. The packet is extended, not replaced. The parent goal keeps every binding row, replaces its three criteria for 015, 016 and 017 with one check that no acceptance row in the packet reads `Unmet`, and nests the new work under 018's own goal. Phase 017 builds now against today's code and 018's last child refreshes both guides. Fable 5.2 high plans, Vibe writes the spec docs and builds, and Fable 5.2 medium reviews. | The operator asked on 2026-11-29 to recreate the goal from all new phases the final synthesis leads to, then answered four questions through AskUserQuestion. The parent goal stood at 4,000 of 4,000 characters with 7 of 7 criteria, so one more binding row could not fit. `check-goal.cjs` fails a parent that lacks a binding row for a direct child, so the rows stay and the criteria change. | goal.md criteria 5, 6 and 7 as written for 015, 016 and 017, criterion 1's single run and criterion 2 at 17 | goal.md objective, binding table and criteria 1, 2, 5 and 6, spec.md PHASE DOCUMENTATION MAP, EXTERNAL ORCHESTRATION and BUILD ORCHESTRATION, and 018-improvements-build with its goal D1 to D9 and children 001 to 016 |
| Q040 | The 018 plan's three questions and the architecture child. WF-06 gets no fifth hub mode and closes `Waived`, while child 015, `015-create-mode-rename`, renames the author mode, its command, assets and folder to `create` by a clean rename with no alias. IO-31 builds a grant of one bot and one action kind that always expires, with a 24-hour cap as the orchestrator's revisable default. The key-map delta child 009 builds is approved as listed. 018's goal D9 records both. Then 018 gains a seventeenth child, `017-architecture-map`, which builds first: Fable 5.2 high writes `ARCHITECTURE.md` with ASCII diagrams and one HTML system map, a fresh Opus high agent reviews every claimed connection, and every later child keeps both current. | The 018 plan opened IO-31 and WF-06 on a recorded operator answer and asked for approval of 009's key-map delta. The operator answered all three through AskUserQuestion on 2026-11-29, then asked for an architecture document of the whole system and answered three more questions on its place, its writer and its diagrams. | The 018 plan's `015-workflow-mode` and the conditional `Waived` branches of WF-06 and IO-31. `006-approval-grants/spec.md:204` for the grant scope | 018-improvements-build goal D5 and D9, and children 009, 013, 015 and 017 |
| Q041 | Two setup children join 018: `018-channel-setup`, a guided `bots channel setup <channel>` that installs host tools after a typed yes, ships the app configs, walks the secrets, the probe and the link and installs the listener, daemon and tunnel jobs, and `019-first-run-setup`, a guided `bots setup` with a check form, an undo and a pointer from `/doctor:install`. Fable 5.2 high planned both. `--remove` undoes only what setup installed, with a yes per tool. The commit trigger sets the key and prints `/doctor:git setup`. `--check` is refused inside a bot run. Setup never runs the first bot. The terminal app is built from source after a yes. Both the `daemon:signal` and `tunnel:whatsapp` jobs are installed, a named tunnel is recommended and a quick tunnel or the operator's own URL is allowed with a warning. `identity` is written only when no remote resolves. | The operator asked on 2026-11-29 for every messaging client and the whole system to arrive as preinstalled and configured as possible, then answered the placement, depth and planner questions and the setup plan's nine open decisions through AskUserQuestion. | The 018 goal's sixteen-phase objective and criterion 4 at four verbs | 018-improvements-build goal objective, binding table and criteria 2 and 4, children 016, 017, 018 and 019, and spec.md BUILD ORCHESTRATION W32 to W34 |
| Q042 | The terminal app follows Claude Code's interaction model as closely as it can. A new research child, `016-improvement-research/004-claude-code-ui-parity`, reviews the current terminal design and runs five Fable 5.2 medium iterations, then writes an interaction spec and a key map that the operator approves. The screen children 001, 003, 009 and 013 depend on that approved key map and build to the spec. 013's grant becomes an option in a numbered approval prompt, for example `2. Approve and don't ask again for <kind> from <bot> until <time>`, with no letter key. 009's own key-map delta is kept as a record and superseded by the parity key map. | The operator asked on 2026-11-29 for numbered choices like Claude Code's question prompt and for the terminal app to mimic Claude Code closely, then answered three questions on where the research lives, who runs it and how it is approved. | 009's `design/key-map-delta.md` as the screen's key map, and the open question of a letter key for 013's grant | 016-improvement-research with its fourth child, 018-improvements-build goal D1, and children 001, 003, 009, 013 and 017 |
| Q043 | 018.001 trust-gates and 018.002 cli-clarity resume, lifting the operator's 2026-11-30 'Stay paused' hold. 001 restarts from integration HEAD `91571882eb4` in WT 605. 002 keeps its green commits in WT 604 and takes that HEAD by merge. The two run at once on disjoint code files, 002 holds before its surface sync until 001 merges, and they merge in wave order, 001 then 002. | Every remaining 018 child waits behind W20 and W21, so the goal's Unmet criterion cannot move while both are paused. The operator answered through AskUserQuestion on 2026-11-30. | The 2026-11-30 pause of 018.001 and 018.002 | 018-improvements-build children 001 and 002, spec.md BUILD ORCHESTRATION W20 and W21 |
| Q044 | A chat request that tries to start a run and is refused by the roster gets a start-specific reply ending "so no run was started.", not M14. M14 stays for answers, and a host with no roster gets the existing no-roster reply on a run start too. | 018.001's Fable review found that M14 told a refused run starter "the answer was not recorded", and that a host with no roster sent M14 instead of its own reply. The code matched D1 as written, so the fix amends D1. The operator answered through AskUserQuestion on 2026-11-30. | 018.001 D1's use of M14 for a refused run start | 018-improvements-build/001-trust-gates spec.md D1, its tests and the reply catalogue |
| Q045 | Two ways to more parallel work in the 018 build. Each unit spreads its file-disjoint tasks across three DeepSeek V4.1 Flash max executors, Vibe, cli-devin and cli-pi, through tested launchers. Across children, a Fable 5.2 high planner sorts every dependency of the 13 waiting children into behavioural, file-order or doc-only and proposes a parallel wave plan. That plan changes nothing until the operator approves it as a D2 amendment, and the current chain keeps building meanwhile. | The operator asked to "increase parallel if possible" and to use cli-devin or cli-pi DeepSeek Flash max as needed, then chose "Analyze, then re-plan" through AskUserQuestion on 2026-11-30. The 13 waiting children form a strict dependency chain, and D2 binds the build to the plan's waves. | None yet. A later approval would amend D2 and the dependency rows | Commit `af09008e711`, and the `Parallel units from W22` section of `spec.md` that the approval added, and the executor pool section of the unit brief |
| Q046 | The 018 build runs in parallel. D2 now reads: a phase starts only after each phase in its BUILD ORCHESTRATION Waits for cell has passed strict validation and merged, and a file two phases write has one owner at a time in that section's order. The 13 serial waves W22 to W34 become five opening waves: W22 006, 004, 007 and 008; W23 009 and 018; W24 010 to 013; W25 014 and 019; W26 016, last. 018.018 moves ahead of 009 to 014 as the first owner of `state-root.ts`, `installer.ts`, `plist-render.ts` and `label.ts` after 007. Live workers are capped at 15. W22 opens at once, and tasks on files 018.003 holds are parked until it merges. | A Fable 5.2 high planner found that 21 of the 33 dependency rows on unmerged children were file order, not behaviour. An Opus high peer review checked all 153 edits by exact match and added 8 fixes and 19 corrections. The operator answered four AskUserQuestion questions on 2026-11-30: 'Approve, peer-review first', 'Move 018 up', '15' and 'Open now, park held files'. | D2's wave-order clause, the 018 BUILD ORCHESTRATION waves W22 to W34, the 10-worker cap and the file-order dependency rows of the 13 children | goal.md D2, spec.md and 018-improvements-build/spec.md BUILD ORCHESTRATION, and the dependency rows of 004, 006 to 014, 016, 018 and 019 |
| Q047 | 018.004 keeps D1's local-only inbox notice with a new inbox item kind, `failure-notice`, that holds no bot, names the bot and the failure reason, and can be dismissed. 018.004 gains `needs-you.ts` and `answer.ts` for that kind. 018.008, which also edits `needs-you.ts`, takes 004's change after 004 merges, since both edits add to lists. | The only inbox kind a bot raises today is a decision, and an open decision holds the bot, so a decision notice would stop a local-only bot after its first failure. The two proposal kinds already hold nothing, so a third non-holding kind fits the existing rule. The operator chose 'New notice kind' over amending D1 or moving the notice to the activity feed. | 018.004 D1's inbox notice, held by the unit at its surface stop | 018.004 files to change (`needs-you.ts`, `answer.ts`), and the needs-you owner order for 018.008 |
| Q048 | 018.007 keeps the group link warning latent: groups stay refused before pairing, as today, and the warning is wired end to end, with the transports passing `isGroup` and queueing the warning after the link reply, so it fires the day a group link is allowed. AC-004 reads that pairing returns the warning. | The pre-review found REQ-004 and D3 contradict each other: D3's trigger, a link completed from a group, cannot happen under D3's own 'no pairing rule changes', because every transport drops a group's code before pairing. The operator chose 'Keep latent, wire it' over allowing group links or dropping the warning. | 018.007 REQ-004, AC-004 and D3 | 018.007 acceptance-criteria.md AC-004 and the four chat transports |
| Q049 | When Fable 5.2 is out of usage, Opus 5.5 high takes every review Fable held in the 018 build: pre-reviews, Z2 reviews and re-reviews. Its evidence row reads `opus \| high`, and every 018 child's review criterion accepts a `fable \| medium` or an `opus \| high` pass row. | The operator expects Fable usage to run out soon. Each 018 child goal greps its review evidence for a `fable \| medium \| pass` row, so a stand-in review would fail every close without the wider criterion. | 018 D5, the parent's Parallel units Review rule, and the review criterion in each 018 child goal | 018 `goal.md` D5 and D4, the parent `spec.md` Review bullet, the goals of 010 to 014, 016, 018 and 019 now; 004 to 009 at their own close |
| Q050 | 018.010's D4 is amended: the seen marker is the replay defence for ClickUp only, whose event name and id both come from the signed body. GitHub's and Linear's delivery id and event name are unsigned headers, so the GitHub marker stops an honest redelivery and nothing more, and Linear's 60-second signed timestamp bounds its window. `github` may not join `EVENT_SOURCES` until its dedupe key includes a digest of the signed body. | 018.010's pre-review found D4's claim false for GitHub: anyone holding one signed delivery could resend it under a fresh delivery id. GitHub's docs confirm an honest redelivery keeps the same `X-GitHub-Delivery`. Nothing runs today, because only `clickup` is an event source. | 018.010 D4 and ADR-001 | `018-improvements-build/010-event-intake/spec.md` D4 and Out of Scope, its `goal.md` and `plan.md`, and the first two architecture decisions in `018-improvements-build/010-event-intake/decision-record.md` |
| Q051 | A confirmed skill proposal whose name already exists under `.skilled/skills/` is refused with `skill-exists` before anything is written. The item stays open, so a reject still settles it. Bots can only add new skills, and changing an existing skill stays a manual edit. | 018.013's pre-review reproduced a confirm overwriting `sk-code/SKILL.md` with no copy kept, while the question read only "Propose skill sk-code?". | 018.013 D1 and its install path | 018.013 `decision-record.md`, `skill-proposal.ts` `readDraft` and `answerItem`'s refusal list |
| Q052 | Each installed event-intake job binds its own port. `bots schedule install intake:<provider> --port <n>` records `port` in the install record and passes it to `bots intake listen`; a plain reinstall keeps the recorded port and a job with none takes 47800. A port outside 1024 to 65535, or `--port` on any other id, is refused `intake-port-invalid`. A port another installed intake job holds, or the Signal daemon's 8080 or the WhatsApp listener's 8787, is refused `intake-port-taken`, naming the holder. | 018.010's Z2 review found every installed intake job bound the fixed port 47800, so a second one on the same machine failed with EADDRINUSE and launchd restarted it every 60 seconds. The operator chose 'Port per install now' over documenting the one-job limit or carrying it to 016. The reserved 8080 and 8787 refusal followed from the r2 review, which found the clash check blind to the hub's own fixed-port jobs. | 018.010's install path and its intake job kind | 018.010 `installer.ts` (`intakePortHolder`, the reserved ports), `plist-render.ts`, `bots.cjs` `--port` parsing, `contracts/records.md` `port`, `contracts/refusals.md` both refusals, `schedule-lifecycle.md` |
| Q053 | 018.014 builds the real ClickUp poll fetcher now and wires the poll to its cron start in its T004 and surface turn, tested only against fixtures. The ClickUp token is a vault name, never in argv or a plist. WF-17 then works end to end on the ClickUp API facts P1 to P4, which stay unconfirmed because the build may not call the network. | 018.014 built the poll reconcile leg with an injected fetch, and no task in its plan built the real fetcher or the job that runs the poll on its cron schedule, so in production nothing would poll. The operator chose "Build fetcher in 014 now" over shipping the leg and carrying the fetcher, and over a separate fetcher unit that would change the build's phase count. | None | 018.014 T004 and its surface turn |
| Q054 | Phase 019, `019-performance-audit`, joins the packet as a phase parent with three children. 001 measures a baseline over four surfaces with its own harness, then runs one two-lineage `/deep:research:auto` fan-out: Vibe `deepseek-flash` at max for 12 iterations beside Fable 5.2 (`claude-fable-5-2`) at `high` for 1 through `cli-claude-code`. 002 re-measures on the head 003 builds from and ranks the findings by value and cost, each with evidence and a plan seed. 003 builds the ranked rows the operator approves. The four surfaces are the Node runtime and CLI, the long-lived jobs, the `bots-ui` screen and the test suites. The audit and the research start now on the integration head. Two choices are the coordinator's and revisable: the 12 Vibe iterations, three per surface, and 003 opening only after every 018 code unit (012, 013, 014, 019 and the 009 follow-up) has merged. | Seven orphaned `bots-ui` processes from a review's pty tests held about 90% CPU each for 5.5 hours and pushed the load to about 15, which made the npm suite's two-drain chain case take 49 s against 28 s and its cleanup hook time out. The full npm suite takes about 180 s wall and 2300 s summed test time. No phase had measured RAM or CPU. | None | 019 `spec.md` and `goal.md` and its three children, the parent `spec.md` map, orchestration and Waits for rows, and the parent `goal.md` binding row, objective and count criterion |
| Q055 | The `bots-ui` hang-up spin is fixed now as a post-merge amendment to 018.009, REQ-023 and AC-028, built in WT 632. The main loop in `app.rs` waits with `recv_timeout` and then checks the signal flag, so closing the terminal window or tab, or dropping an SSH session, ends the process instead of leaving it spinning. | A probe confirmed a P1 bug in the merged screen: the process kept one core at 100% after its terminal went away and ignored kill, because the main loop waited with no timeout while crossterm's read loop spun on the dead terminal. The one-function fix exited in about 0.25 s in every case the probe tried, and no open unit's scope covered the file. The operator chose "009 follow-up now (Recommended)" over folding it into 013's crate turn or recording it only. | None | 018.009 REQ-023 and AC-028, built in WT 632 |
| Q056 | The chain two-drain test in 011's `chain.vitest.ts` is fixed now as a post-merge follow-up to 018.011 and keeps its 8 rounds. Its cleanup runs after each round, the case timeout rises to 180 s and its followers are killed when the case is aborted. | The test failed 3 of the locked npm runs of 2026-12-01. A probe found a test defect, not a product bug: one synchronous cleanup hook deleted about 2,700 temp files and took over 10 s when other processes flushed to disk. Deleting after each round passed 5 of 5 under load, but the case then took up to 108 s of its 120 s budget under heavy load, and its followers kept spinning after an abort. The operator chose "011 follow-up, keep 8 rounds (Recommended)" over cutting to 4 rounds or leaving it to 019's build. | None | Commit `e2e280de03a`, the follow-up to 018.011, and `019-performance-audit/001-measure-and-audit/goal.md` D7, which re-measures the case |
| Q057 | Child 006, `016-improvement-research/006-terminal-ux-research`, joins 016 as a research-only child on bringing the terminal app's UI and UX closer to Claude Code and to the best terminal UIs in the context repos and online. It runs one `/deep:research:auto` fan-out of two lineages, Vibe `deepseek-flash` at max for 10 iterations beside Opus 5.5 (`claude-opus-5-5`) at `medium` for 5 through `cli-claude-code`, and one Fable 5.2 medium peer review that loops through fixes until `Final verdict: PASS`. Three choices are the coordinator's AUTO-DECISIONs, taken while the operator was asleep and revisable: the home as a 016 child, the 10 and 5 iteration split and the Fable review. | The operator asked on 2026-12-01 for an extra DeepSeek Flash and Opus medium research run on the terminal app's UI and UX, then said not to stop to ask. The run ranked 28 `TX-` rows and its review passed after two re-checks. | None | 016 `goal.md` criterion 5, and child 006's `spec.md` AD-1 to AD-6 |
| Q058 | Phase 020, `020-terminal-ux-build`, joins the packet as a phase parent with seven children that build all 28 `TX-` rows of 016.006 and none of its Rejected table. 001 writes the key-map delta for the 16 key-changing rows and stops for the operator's approval, and 002 to 007 build the rows by surface. 020 waits for 016 with 006 merged and for every 018 code unit merged, and takes each crate file it shares with 019.003 after 019.003. Every choice is a coordinator AUTO-DECISION, taken while the operator was asleep and revisable in the morning: the home, the grouping, the key-map gate, the order, the executors with Fable-only reviews, the lift notices and the test proof with the playbook kept at 58 scenarios. | The operator asked on 2026-12-01 for a phase that implements the improvements the terminal UX research found, and said not to stop to ask. 016 is read-only on the product by its D1, so the build needs a phase of its own. | None | 020 `spec.md` and `goal.md` and its seven children, the parent `spec.md` map, orchestration and Waits for rows, and the parent `goal.md` binding row, objective and count criterion |
| Q059 | The 019.001 measurement and research ran in a numbered sk-git worktree cut from `system-skilled-bots`. | sk-git asks for the workspace before any branch work, and the operator chose "Create a git worktree (Recommended)" on 2026-12-01. A separate worktree kept the heavy measurement runs off the integration checkout. | Work on current branch | `019-performance-audit/001-measure-and-audit`, built in worktree 635 |
| Q060 | The three remote branches other than `main` and `system-skilled-bots` were deleted. They were the dependabot pi-cache-optimizer branch, which closed PR #120, `worktrees/592-rename-system-skilled-advisor` and `worktrees/599-rename-skilled-advisor-spec-track`. | All three were already in main, and the operator chose "Delete all 3 (Recommended)" on 2026-12-01. | None | Merge commit `811950ffaf9`, which recorded it. It is repository housekeeping, so no packet task carries it |
| Q061 | A grant on kind `other` is refused with `grant-kind-too-wide`. | Kind `other` matches any question no named kind covers, so a grant on it would answer questions nobody meant to approve. The operator chose "Refuse grants on 'other'" on 2026-12-01. | None | `018-improvements-build/013-grants-and-skills` ADR-001 |
| Q062 | A grant answers a question only when exactly one kind matches it. | A question that matches two kinds names more than one action, and a grant for one of them must not approve the other. The operator chose "Exactly one kind (Recommended)" on 2026-12-01. | None | 013 ADR-001 |
| Q063 | The words `order`, `transfer`, `charge`, `upgrade` and `release` still classify a question's kind but never answer it by grant. | These words can name an action with a cost or a lasting effect, so a standing grant should not approve them. The operator chose "Exclude them from grants (Recommended)" on 2026-12-01. | None | 013 ADR-001 |
| Q064 | 013 adds noun forms, doubled consonants, y to ied and irregular pasts to its word matching, and the remaining gap is treated as a P1 that 013 must close. | A pay grant still approved a question that also asked to delete a customer account, because the word list missed "deletion". The operator chose "Fix, treat it as P1" on 2026-12-01 at about 21:20. The coordinator then ended the open-set chase with an exact "Definition of a form" in 013 ADR-001. That definition is a coordinator AUTO-DECISION, not an operator answer. | Fix, accept the rest (Recommended) and Grants: declared kind only | 013 ADR-001 |
| Q065 | A second action named by a word outside the lists is a documented residual. It is in the USER-GUIDE grants paragraph and 013 ADR-001, and grants stay opt-in per bot and kind. | 013 passed round 8 against the exact definition of a form, and an independent implementation agreed with the code on 850,016 inputs. No word list can close the last gap. The operator chose "Accept it, documented (Recommended)" on 2026-12-02 at 06:05. | Declared kind only and Grants off by default | 013 ADR-001 and USER-GUIDE.md section 4.3 |
| Q066 | 019.002's ranking is reviewed by a fresh Fable 5.2 medium agent, not Opus 5.5 high. Its goal D4 and criterion 4 are amended to match when 019.002 opens. | 019.002's goal named a fresh Opus high reviewer, which contradicts the standing order "Only review with fable from here on out". The operator chose "Fable medium, amend goal (Recommended)" on 2026-12-02 at about 08:00. | The fresh `opus-high` reviewer in 019.002 D4 | `019-performance-audit/002-synthesis/goal.md` D4 and its review criterion |
| Q067 | The eight finished worktrees are removed after their gitignored worker runs and research working files are archived in the coordinator's state folder. Their branches stay. | All eight were merged and clean, and the ignored files held the only copy of the worker transcripts. The operator chose "Archive, then remove (Recommended)" on 2026-12-02. | None | The merged worktree heads `407263db4c6`, `45cfc0534e6`, `860fe9c448c`, `0b9b8be6877`, `8a0ae6095f9`, `3abf4b3be87`, `301fedb30be` and `28e866b5f69` |
| Q068 | The untracked leftover of the old advisor folder in the integration worktree is deleted. | The advisor moved to its new name, so nothing tracked reads the old folder's build output or database. The operator chose "Delete it (Recommended)" on 2026-12-02. | None | Commit `fb6136c9311`, the move to the new advisor name |
| Q069 | The three items carried for the guide refresh that fall outside 018.016's D1 are fixed by the coordinator on the integration branch: the Carried by referents in this record, 013's review notes for rounds 4 to 8, and the `cli-ui.vitest.ts` isolation defect once 018.019 merges. | 018.016's D1 limits it to the two guides, the inventory file and its own folder. The operator chose "Coordinator fixes on 549" on 2026-12-02. | None | `018-improvements-build/013-grants-and-skills/evidence/review.md` and the Q013 to Q060 rows of this record |
| Q070 | The screen-capture work is child 008 of phase 020, `020-terminal-ux-build/008-screen-captures`, not a new top-level packet and not an 018 child. | A new top-level phase would break the parent goal's count of 20 phases and an 018 child its count of 19. The operator chose "C) Child 008 of 020" on 2026-12-02 over the recommended new packet 004. | New packet 004 | `020-terminal-ux-build/008-screen-captures/spec.md` D1 and the 020 `spec.md` phase map row 8 |
| Q071 | The screens are captured twice: a before set now, before any 020 crate change, and an after set once 020.007 has merged. | The 020 build changes the key map and adds a help overlay, markdown replies and history search, so one set alone would lose one of the two states. The operator chose "Now, and again after 020 (Recommended)" on 2026-12-02. | None | `020-terminal-ux-build/008-screen-captures/spec.md` D1 and its waits |
| Q072 | The screens are captured both ways: emulation runs the real `bots-ui` binary in tmux on fixture data in a temporary state root and renders each frame to PNG, and a real Terminal window is shot as well. | The operator asked for screenshots "through computer use or emulation" and chose "Both" on 2026-12-02 over the recommended emulation alone. | Emulation via tmux alone | `020-terminal-ux-build/008-screen-captures/spec.md` D3 |
| Q073 | The real-window part uses the `screencapture` fallback: one Terminal.app window attached to the same tmux session and shot by its window id, with keys sent through tmux. | Computer-use tools were not connected in the session. The operator chose "screencapture fallback (Recommended)" on 2026-12-02. | Computer use for the real-window part | `020-terminal-ux-build/008-screen-captures/spec.md` D3 and D9 |
| Q074 | The 020.008 work runs in a numbered sk-git worktree cut from `system-skilled-bots`. | sk-git asks for the workspace before any branch work. The operator chose "A) Create a git worktree (Recommended)" on 2026-12-02. | Work on current branch | `020-terminal-ux-build/008-screen-captures`, built in worktree 638 |
| Q075 | The terminal app's look is fixed by a visual redesign child, `020-terminal-ux-build/009-visual-redesign`, not folded into 020.005 and not left as planned. | The planned 020 build is mostly behaviour, and only 020.005 changes the look, with no row for layout, framing, palette, header, tab bar or footer. The operator asked while reading the 020.008 before shots and chose "Add a visual redesign child (Recommended)" on 2026-12-02. | Fold it into 020.005 and Keep 020 as planned | `020-terminal-ux-build/009-visual-redesign/spec.md` D1 and the 020 `spec.md` phase map row 9 |
| Q076 | The redesign covers all four areas: layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing. | The operator ticked all four in one multi-select question on 2026-12-02, which scopes the redesign. | None | `009-visual-redesign/spec.md` D1 and `design/visual-spec.md` sections 6 to 9 |
| Q077 | The redesign builds first among the 020 crate children, after 019.003 and before 020.002. | It touches the same view files as 020.002 to 020.007. The operator chose "First, after 019.003 (Recommended)" on 2026-12-02. Q084 later puts 020.010 cut 1 before it. | Last, after 020.007 and Right after 020.005 | `009-visual-redesign/spec.md` D3 and the 020 `spec.md` PD-1 |
| Q078 | The 020.009 work runs in a numbered sk-git worktree cut from `system-skilled-bots`. | sk-git asks for the workspace before any branch work. The operator chose "A) Create a git worktree (Recommended)" on 2026-12-02. | Work on current branch | `020-terminal-ux-build/009-visual-redesign`, built in worktree 639 |
| Q079 | The 15 lines the 020.008 real-window runs wrote into the operator's `~/.zsh_history` are removed, after a backup to `~/.zsh_history.bak-bots-cap`. | The before-set review r2 found 15 `window-bots-cap-` lines the capture harness had written. The coordinator asked, and the operator chose "Remove them (Recommended)" on 2026-12-02 at 13:36. The file went from 555 to 540 lines. | Leave them | `020-terminal-ux-build/008-screen-captures`, whose window launcher now writes no history line, and the operator's home folder outside the repository |
| Q080 | The 163 `bots-cap` lines the capture harness left in Terminal's per-session history files under `~/.zsh_sessions/`, and the empty `.historynew` files it made, are removed, after a backup to `~/.zsh_sessions.bak-bots-cap.tgz`. | Asked while the 020.008 before set closed, with `~/.zsh_history` already clean. The operator chose "Remove them (Recommended)" on 2026-12-02 at 14:04. | Leave them | `020-terminal-ux-build/008-screen-captures` and the operator's home folder outside the repository |
| Q081 | 019.003 builds twelve of the thirteen ranked rows: every row except PF-05. Building PF-07 and PF-09 also approves the change to 019.003's D3 they need. | The performance ranking passed its review with `Final verdict: PASS`. The operator ticked the rows on 2026-12-02 in four multi-select questions. Q075 to Q080 are held for decisions of 020.008 and 020.009 not yet recorded. | PF-05, left unticked | `019-performance-audit/002-synthesis/research/research.md` Operator approval |
| Q082 | The 020.009 design is approved, and the approve guard of OX-06 (DV-42) is folded into VR-10: `y` approves only when the approval panel shows the ask. This one guard amends the unit's no-key-change limit. `keys.rs` is not edited, and 020.001's key map reads the guard as already made. | The operator saw eight before and after pairs and chose "Approve, fold guard in" on 2026-12-03 at 06:03. | Approve (Recommended) and Not yet | `009-visual-redesign/design/visual-spec.md` approval record and DV-42, and `spec.md` VR-10 and D2 |
| Q083 | The 020.010 design is approved with the readable Rust style sheet, `src/style/sheet.rs`, and not the plain JSON style file. | The operator chose "Approve, Rust sheet (Recommended)" on 2026-12-03 at 06:03. | Approve, JSON style file and Not yet | The 020 `spec.md` phase map row 10, and section 5 and the approval record of 020.010's design once that child merges |
| Q084 | 020.010 cut 1 builds before 020.009, so the crate order is 019.003, then 020.010 cut 1, then 020.009, then 020.002 to 020.007, then 020.010 cut 2. | The redesign then restyles the app through the sheet and the components instead of drawing the same views twice. The operator chose "010 cut 1 first (Recommended)" on 2026-12-03 at 06:03. | 009 build first | The 020 `spec.md` PD-1 and the 003 `spec.md` BUILD ORCHESTRATION rows for 020.009 and 020.010 |
| Q085 | 020.010 cut 2, the split of `state.rs`, `keys.rs` and `cli.rs`, builds after 020.007. | Built after the TX rows, cut 2 reads `state.rs` once in its last shape and no TX row has to translate its paths. The operator chose "After 020.007 (Recommended)" on 2026-12-03 at 06:03. | Straight after 020.009 | The 020 `spec.md` PD-1, and section 12.3 of 020.010's design once that child merges |
| Q086 | The typing rows of the 020.001 key-map delta are approved: TX-02, TX-05, TX-06, TX-11, TX-13, TX-15, TX-27, TX-28 and PH-03 build as section 1 of the delta writes them. | The coordinator asked question 1 of the delta's approval question as written. The operator chose "Approve" on 2026-12-03 at about 08:30. No row is struck. | Strike | `020-terminal-ux-build/001-key-map-delta/design/key-map.md` sections 1 and 7 |
| Q087 | The reading rows of the 020.001 key-map delta are approved: TX-12, TX-16, TX-17, TX-18 and TX-19 build. K1 is decided: on the Chat tab, with search results open after a drill, `Esc` closes the search first and only then returns to the drill origin. | The coordinator asked question 2 as written. The operator chose "Approve, search Esc first" on 2026-12-03 at about 08:30. No row is struck. | Approve, drill Esc first and Strike | `020-terminal-ux-build/001-key-map-delta/design/key-map.md` sections 1, 3 and 7 |
| Q088 | The navigation rows of the 020.001 key-map delta are approved: PH-01, TX-03, TX-24 and TX-26 build. | The coordinator asked question 3 as written. The operator chose "Approve" on 2026-12-03 at about 08:30. No row is struck. | Strike | `020-terminal-ux-build/001-key-map-delta/design/key-map.md` sections 1 and 7 |
| Q089 | The footer rows of the 020.001 key-map delta are approved: PH-02 and PH-05 build, and a prompt keeps opening with no chosen reply, so 020.001's ADR-006 stands. | The coordinator asked question 4 as written. The operator chose "Approve" on 2026-12-03 at about 08:30. No row is struck. | Approve, open on first reply and Strike | `020-terminal-ux-build/001-key-map-delta/design/key-map.md` sections 5, 6 and 7, and `020-terminal-ux-build/001-key-map-delta/decision-record.md` |
| Q090 | Every set under `.skilled/skills/system-skilled-bots/assets/screenshots/` gets `desktop/` and `mobile/` subfolders. A capture goes in `mobile/` when its grid is a phone grid, otherwise in `desktop/`. The 94 current captures move to `terminal-screen/desktop/emulated/` and `terminal-screen/desktop/window/`, 020.009's phone after set fills `terminal-screen/mobile/` and 020.010's gallery writes `components/desktop/` and `components/mobile/`. Research and review logs keep their old paths. | The operator asked on 2026-12-03 for the screenshots to be split into mobile and desktop subfolders. The coordinator stated this reading in the workspace question and the operator chose "A) Create a git worktree (Recommended)" on 2026-12-03, which approves the reading. 020.008 carries it as an operator amendment. | Work on current branch | `020-terminal-ux-build/008-screen-captures/decision-record.md` ADR-001, its D2 and T014, 020.009's VR-19 and 020.010's REQ-009, built in worktree 645 |
| Q091 | 020.009's no-key-change rule compares `src/keys.rs` only above its test module, so the one keys test that pins the page distance moves from 15 to 17 rows and from 4 to 2, while every binding stays as it is. | VR-02 makes the screen body two rows taller, so PageDown and PageUp move two rows further, and the unit's rule forbade any edit to `src/keys.rs`. The coordinator asked, and the operator chose "Update the one test (Recommended)" on 2026-12-03. | Keep the old page size and Pause the build | `020-terminal-ux-build/009-visual-redesign/spec.md` D2 and REQ-009, built in worktree 639 |
| Q092 | The 020.009 redesign moves toward Orca, the terminal app the operator works in, and takes note of Orca's mobile app, so the first mockups were not approved and the design was redone. | Asked to approve the first 020.009 mockups, the operator answered under Other on 2026-12-02 at 16:07: "Can we have it look more like ORCA.dev the current clli app were wroking in", then added "Also take not of their mobile cli app". | Approve (Recommended), Approve with changes and Rework the design | `020-terminal-ux-build/009-visual-redesign/spec.md` D1 and SC-001 |
| Q093 | One expansive deep-research fan-out reads Orca, desktop and mobile, and looks for further UI and UX gains in other terminal apps, preferably OpenBot-style ones, over four lineages: Luna xhigh fast on `cli-codex`, DeepSeek Flash max on `cli-mistral-vibe`, SWE-2 on `cli-devin` and Opus medium. | The operator asked on 2026-12-02 at 16:08: "do deep research on it using luna xhigh fast cli codex, deepseek flash max cli vibe, SWE 2 cli devin, opus medium". Asked whether to run it, the operator answered under Other at 16:16: "expanded research mode, and not only how orca looks but also finding further ui/ux improvements by researching / finding terminal cli apps, preferably openbot style termina lapps". | B) Step through setup and C) No loop, one pass. The answer widened the topic of A) Run it | `020-terminal-ux-build/009-visual-redesign/research/`, whose 20 ranked OX rows the design reads |
| Q094 | The Opus medium lineage of that research runs as a fourth lineage from inside Claude Code, with `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` set for that one run. | The runner refuses a Claude lineage started from inside Claude Code. The coordinator asked, and the operator chose "Allow the switch (Recommended)" on 2026-12-02 at 16:23. | Opus writes the synthesis and Leave Opus out | The `opus` lineage of `020-terminal-ux-build/009-visual-redesign/research/fanout-config.json` |
| Q095 | Orca's open-source desktop and mobile app are checked out in full into the context repos at the pin the research cites, and the redesign may use literal UI and UX parts of Orca, including Orca bots, under the MIT notice. The Orca name and logo are not read as included. | The operator said on 2026-12-02 at 18:42: "yo orca is opensource we should download the opensource desktop and mobile app and place in context", then "and use literal ui/ux parts of it, including orca bots". No question was asked. It replaced the coordinator's own research limit that no Orca artwork or wording is copied. | None | `020-terminal-ux-build/009-visual-redesign/spec.md` D10 and REQ-016, and the Orca section of `THIRD_PARTY_NOTICES.md` |
| Q096 | No Claude Opus sub-agent runs at max, extra high or high effort. Sub-agents are Opus medium or Fable medium, mainly Opus medium, with Fable only for important review, and the rule carries into later sessions through each handover. | The operator said on 2026-12-02 at 18:49: "btw never use claude opus max, extra high or high in this session as sub agents", then "only opus medium or fable medium sub-agents are allowed, mainly opus medium. fable only for improtant review" and at 18:50 "also next sessions if handing over". No question was asked. Agents running at Opus max or high were stopped and sent again at medium. | None | The coordinator's unit brief and every handover note, and 019.002's ranking writer, moved to Opus medium by `019-performance-audit/002-synthesis/decision-record.md` ADR-002 |
| Q097 | DeepSeek Flash max agent swarms stay the first choice for most implementation and context-heavy work. | The operator said on 2026-12-02 at 18:59: "We still prefer deepseek flash max agent swarm for most implementation and context heavy work". No question was asked. | None | The coordinator's unit brief and every unit task file written after it |
| Q098 | The terminal app works seamlessly when opened as a terminal in the Orca mobile app. | The operator said on 2026-12-02 at 19:17: "Our app should also work seamlessly when opened as terminal in orca mobile app". No question was asked. | None | `020-terminal-ux-build/009-visual-redesign/spec.md` D1, VR-16 and REQ-018, and the phone table of `020-terminal-ux-build/001-key-map-delta/spec.md` |
| Q099 | App screenshots are saved inside the skill folder, not only in a spec scratch folder. | The operator said on 2026-12-02 at 22:20: "Be sure we save the app screenshots inside skill folder and gnot just some spec scratch", with "Check last session conversation end part so you Know what i asked". No question was asked. The coordinator read the end of the previous session's transcript and found no request missed. | None | `.skilled/skills/system-skilled-bots/assets/screenshots/`, and `020-terminal-ux-build/008-screen-captures/spec.md` D2 and REQ-007, which carry it as an operator amendment |
| Q100 | Until 06:00 on 2026-12-03 the build goes on without asking the operator. Ordinary choices take the recommended option and are logged as AUTO-DECISIONs. The 020.009 design approval and any irreversible step are not inferred from it. | The operator said on 2026-12-02 at 23:20: "Im going to sleep untill 06;00 comtinue autonomously and dont stop waiting for me answering questions". No question was asked. The reading is the coordinator's. | None | The night's AUTO-DECISIONs, among them the home of 020.010 (Q101). The 020.009 and 020.010 approvals waited for 06:03 (Q082 to Q085) |
| Q101 | A dedicated child, `020-terminal-ux-build/010-ui-architecture`, researches and builds a terminal app that is easy to style, with a proper component library of its visual parts and clear file names, folder structure and component and logic architecture. Its home as a 020 child, worktree 643 and a research run of five Vibe and five `cli-pi` DeepSeek iterations were AUTO-DECISIONs under Q100. | The operator asked on 2026-12-02 at 23:26: "Ps we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app", and said that if HTML and CSS are not literally relevant a dedicated phase should still research and optimize it. No question was asked. | None | `020-terminal-ux-build/010-ui-architecture/spec.md` and the 020 `spec.md` phase map row 10. Its design approval is Q083 to Q085 |
| Q102 | The final-close doc lane starts now beside the 020.009 build, and the 020.009 build also runs more workers at once: up to 4 on separate write sets, with `sheet.rs`, `look.rs`, the golden and `keys.rs` each kept to one writer at a time, under a load cap of 9. | The coordinator asked whether to start the final-close doc work alongside the 020.009 build. The operator chose "Also more crate workers" on 2026-12-03 at 17:01, which the coordinator's ledger logs as about 16:50. | Start doc lane now (Recommended) and Keep it serial | The coordinator's `unit-final-close-docs-task.md` and the worker limits of the `020-terminal-ux-build/009-visual-redesign` build in worktree 639 |
| Q103 | The second 020.009 design was not approved. All screenshots are recaptured, and a deep review of 10 iterations on Luna max fast through `cli-codex` and SWE-2 max through `cli-devin` runs first. The mascot of frame M29, VR-18, is left out. | Asked to approve the second set of 020.009 mockups (options Approve (Recommended), Approve with changes and Not yet), the operator answered under Other on 2026-12-02 at 20:47: "Make sure all screenshots are recaptured and we first do 10 iters of deep review using luna max fast and swe 2 max cli devin and cli codex". In the same question set the operator chose "Leave it out (Recommended)" for the mascot. This row comes after Q101 in number only: the answer came before Q099. | Approve (Recommended), Approve with changes and Not yet. For the mascot: Include it | `020-terminal-ux-build/009-visual-redesign/review/` and its archived first run, and `020-terminal-ux-build/009-visual-redesign/spec.md` VR-18 and D11 |
| Q104 | The type, the conversation text and the rest of the 020.009 look move closer to Claude Code, because the design still read as vibe-coded. | The operator said on 2026-12-02 at 22:17: "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded". No question was asked. The design was redone as its third version. This row comes after Q101 in number only: the request came before Q099. | None | `020-terminal-ux-build/009-visual-redesign/spec.md` SC-001 and its objective, and `020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md` |
| Q105 | The 020.009 build reaches `system-skilled-bots` once per committed wave of rows, not once after its review. After each wave the coordinator merges the worktree head, runs the crate tests, fmt, clippy and strict validation, and pushes. The Fable review still covers the whole build diff before the unit closes, and its fixes land as follow-up merges. Committed build rows are never amended or rebased. | The operator said on 2026-12-03 at about 17:45: "make sure we commit push frequently to skilled bots branch". The coordinator asked how the build should reach the branch more often, and the operator chose "Merge each wave, review after (Recommended)". This amends the 020 BUILD ORCHESTRATION row's "review before it merges" for 020.009. | Keep review-first merging and Merge every single row | `020-terminal-ux-build/009-visual-redesign`, first applied in merge `9f5bab0efb6` |
| Q106 | The operator's real phone check (020.009 T021, REQ-020, AC-020) does not block the unit. 020.009 closes with AC-020 read as Waived, citing this row, and the build order goes on to 020.002 without waiting for it. The operator may still run T021 at any time and log the result in the unit's implementation summary. | The operator said on 2026-12-03 at about 18:00: "continuje, real phone check is not a blocker". No question was asked. | Hold the unit until T021 runs | `020-terminal-ux-build/009-visual-redesign` REQ-020, AC-020 and T021 |
| Q107 | The terminal screenshots drop the `emulated` subfolder: every shot in `terminal-screen/desktop/emulated/` moves to `terminal-screen/desktop/`, and every live reference follows. There is no `desktop/window/` folder any more: the real-window shots that 020.008's after set retakes go in `terminal-screen/desktop/` with a `window-` filename prefix. Amends Q090 for the desktop set. | The operator said on 2026-12-03 at about 20:50: "Vtw in screenshots / desktop is a emilated folder but just ungroup that so it sits in root of desktop". No question was asked. The `window-` prefix is the coordinator's default, stated to the operator with an invitation to change it. | Keep `desktop/emulated/` and `desktop/window/` (Q090) | 020.009's fix round 2 in worktree 639, 020.008's capture docs, and the skill's screenshot `index.md` |
| Q108 | A new child `020-terminal-ux-build/011-desktop-grade-look` researches how to make the terminal app look like a dedicated desktop app, like the context repos and Warp, while it stays a terminal app. It then writes a design for the operator to approve, and builds it. The research is one `/deep:research` fan-out of 12 DeepSeek flash max iterations through `cli-pi`, then a Fable 5.2 medium synthesis peer-reviewed by Opus medium. The research and design write only the child's own folder, so they may run beside the crate builds. The build joins the crate order after 020.010 cut 2. As a 020 child it leaves the goal's phase counts unchanged. | The operator asked on 2026-12-03 at about 20:55: "Also add new phase that research on how to upgrade the ui ux of the terminal app in a way that it looks more like a dedicated desktop app visually like the repo's in context whilst still being a terminal, kinda like warp also". The coordinator asked three questions. The operator chose "020.011 child (Recommended)", "DeepSeek x12 + Fable synth (Recommended)" and "Research, design and build". | Epic phase 021, which would amend goal criterion 2, or a separate packet. DeepSeek x20 + Fable x5, or DeepSeek x6 quick. Research and mockups only, or research and design only | `020-terminal-ux-build/011-desktop-grade-look`, the 020 `spec.md` phase map and PD-1 crate order |
| Q109 | The `bots-tui` crate moves from `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, as its own new 020 child that runs after the last crate unit (020.011's build) merges. The child keeps cargo's `target/` out of what the skill tools walk, rewrites every live path (CI, `bots.cjs`, `.gitignore`, the crate docs and tests) and amends goal criterion 6's `--manifest-path`, which the operator's choice approves. Until then the crate stays where it is. | The operator asked on 2026-12-03 at about 22:00: "Btw why does the crates folder not live inside skill folder Makes more sense to me". The coordinator explained the hub-root folder allowlist (`parent-skill-check.cjs:119`) and the build-output reason, and asked. The operator chose "Move last, under runtime/ (Recommended)". | Keep it in `.skilled/crates`. Move last into a new `crates/` folder by widening the hub-root allowlist | A new child after 020.011 in `020-terminal-ux-build`, the epic `goal.md` criterion 6, and `.skilled/crates/README.md` |
| Q110 | From about 22:15 on 2026-12-03 until the operator wakes at 07:00 on 2026-12-04, the build runs on its own. The coordinator asks nothing: at each decision it takes the recommended option, records it as an AUTO-DECISION citing this row, and keeps going until the goal is perfected or 07:00. Questions that matter are saved in the state folder's `questions-for-0700.md` and asked after 07:00. Something unsafe or irreversible is parked as one of those questions, not done. The order is carried in every handoff note until then. | The operator said: "I will go to sleep now continue autonomously and dont wait for me to answer questions always keep going as recommended until perfected or untill 07:00 when i wake up save important questions for me untill than Make sure this is persisted across in session handover". No question was asked. | Pause at each question until 07:00 | Every unit worked overnight, the live handoff note and every later one, and the state folder's `questions-for-0700.md` |
| Q111 | An overnight improvement loop runs beside the 020 units until 07:00 on 2026-12-04: research, review, fix and test cycles on the skill's logic, UX, docs and commands, through DeepSeek flash max, GLM 5.3 flash max, Luna xhigh fast and SWE-2 max. It lives in its own packet, `specs/system-skilled-bots/004-continuous-improvement`, outside this epic, so the goal's counts do not move. | The operator said on 2026-12-04 at about 00:20: "Keep doing deepseek flash max or glm 5.3 cli vibe, llmgatewY or opencode go and luna xhigh fast xli codex research runs and implementation runs on logic, ui, ux, documentation, comnands etc. And xontiniuosly iterate l, review, test etc untill 0700 Dont iust stop with current phases", then "Glm 5.3 flash max btw not normal one" and "Also swe 2 max cli devin". The packet location was an AUTO-DECISION under Q110. | A child under this epic | Cycles 01 to 06 in `004-continuous-improvement/cycles.md`, each merged into `system-skilled-bots` after its gate |
| Q112 | At most three Claude sub-agents run at once, one per lane. Parallelism comes from CLI workers, up to six per lane on separate files under a load cap of 9. | The operator said on 2026-12-04 at about 00:30: "With a lot of parallel just kepp it easy oh amount of coaude agents". No question was asked. | None | The coordinator's dispatches from that point on |
| Q113 | One read-only fetch of the public Apache-2.0 Codex files `codex-rs/tui/src/notifications/osc.rs` (TX-01) and `codex-rs/tui/src/bottom_pane/paste_burst.rs` (TX-10), with Codex's `NOTICE` and `LICENSE`, at the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, so both rows are ported as their D8s state. The fetch ran once on 2026-12-04, and the copies sit in the state folder's `codex-lift-7fbe0a8/`. | Asked after waking (questions #18 and #20), the operator chose "Allow one read-only fetch (Recommended)" on 2026-12-04 at about 06:50. | Write both fresh and amend D8; strike both rows | `020-terminal-ux-build/002-status-signals` TX-01 and `003-composer-editing` TX-10, each in a follow-up round with a Fable re-review |
| Q114 | 020.002's ADR-002 (only the chat working line spins), ADR-003 (a piped screen draws Mono with bold and dim kept) and ADR-004 (the fast tick follows only a send) are ratified. | Asked (question #19), the operator chose "Confirm all three (Recommended)" on 2026-12-04 at about 06:50. | Reverse one or more | `020-terminal-ux-build/002-status-signals/decision-record.md`; AC-002 and AC-004 drop their awaiting-ratification note |
| Q115 | The bots queue contract stays as built: a drain serves every request queued under its identity, with `target.path` documented as provenance only, and resume keys stay bare item ids, with the CLI refusal covering the producer-owned sources. | Asked (questions #16 and #17), the operator chose "Keep both as is (Recommended)" on 2026-12-04 at about 06:50. | Fix both; fix the resume key only | `specs/system-skilled-bots/004-continuous-improvement` cycle 01 records |
| Q116 | The 020.011 desktop-grade look design is approved as it stands, all sixteen DL rows with the Warp-style composer and Chat blocks, and the choices taken under Q110 that it rests on are ratified: the OSC 11 background query with a dark fallback, fills without borders, chrome on the top bar only for now, links for `http` and `https` URLs only, `--ascii` dropping the surfaces, a macOS Terminal hand check only if it cannot touch the operator's windows, the mouse staying with 020.004, the Warp rows in, and surfaces derived from a reported background. The up to 200 ms later first frame on a terminal that never answers the query is accepted and measured with the 019 harness. The real-window check of AC-011 runs at build time. The build follows the Fable 5.2 high plan in the state folder's `plan-020-011-fable.md` and keeps 020.011 last in the crate queue, after 020.010 cut 2. | Asked (questions #1 to #8, #11 and #12, after the operator saw the recommendations in chat and asked Fable 5.2 high to plan them), the operator chose "Approve as it stands (Recommended)", "Ratify all (Recommended)", "Accept, measure it (Recommended)" and "Do it at build time" on 2026-12-04 at about 07:30. | Approve without DL-15 and DL-16; revise; skip the query; shorten it to 100 ms; probe now; waive AC-011 | `020-terminal-ux-build/011-desktop-grade-look`: its approval line and build stage |
| Q117 | The `bots-tui` crate's `Cargo.toml` licence field reads `"MIT AND Apache-2.0"`, because the crate now holds Apache-2.0 files ported from Codex (TX-01, then TX-10). The freeze on `Cargo.toml` in the 020 units covers dependencies, not this metadata field. | A Fable narrow check of the TX-01 port found the field still read `"MIT"`. Asked, the operator chose "Set \"MIT AND Apache-2.0\" (Recommended)" on 2026-12-04 at about 08:10. | Leave `"MIT"` and record a known gap | `020-terminal-ux-build/002-status-signals` REQ-011 and its fix round; `.skilled/crates/bots-tui/Cargo.toml` |
| Q118 | Four 020 crate questions are ruled. The list row click under `--mouse` is built in 020.004 once each screen exports where it draws its rows, which clears its AC-006 and AC-011 (#27). The Chat tab `d` from the approved key map is built in 020.004 with its own requirement and a red-first test (#26). `d` keeps opening a list row's detail below 100 columns, as drawn, and the key map line is corrected to 100 (#28, 020.004 ADR-002 confirmed). The 020.002 status line leads with a failure whenever a failed run finished in the same window, reversing 020.002 ADR-008 (#21). | Asked through AskUserQuestion, the operator chose "Build it in 020.004 (Recommended)", "Build in 020.004 (Recommended)", "Keep 100 (Recommended)" and "Lead with the failure (Recommended)" on 2026-12-04 at about 09:45. | Move the row click or the Chat `d` to a later child, or drop either; move the threshold to 120; keep read order | `020-terminal-ux-build/004-navigation-and-help` and `002-status-signals` follow-up rounds; `001-key-map-delta/design/key-map.md` |
| Q119 | Two 020.005 theme choices taken by the build stand. Above 16 colours quiet text uses the greys 241 (`#636363`) on light and 248 (`#a8a8a8`) on dark, while at 16 colours PD-5's Black and Gray hold, so quiet text stays visibly quieter (#29, 020.005 ADR-003 confirmed). `Esc` in the theme list restores the theme that was active when the list opened, not the launch theme (#30, 020.005 ADR-005 confirmed). | Asked through AskUserQuestion, the operator chose "Keep the greys (Recommended)" and "Restore the opening theme (Recommended)" on 2026-12-04 at about 10:30. | PD-5 colours at every depth; restore the launch theme | `020-terminal-ux-build/005-rendering-and-theme` ADR-003 and ADR-005 |
| Q120 | 020.007 TX-15 gets its lift source the way TX-01 and TX-10 did: one read-only fetch of the public, Apache-2.0 Codex file `codex-rs/tui/src/external_editor.rs` at the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, kept in the state folder's `codex-lift-7fbe0a8/` with sha256 `63d4c7a0e989ba14a9b8b4ad95185214cf8bce5feca0f12b10522b944b34cad7`. The port keeps its notice (D5) and replaces the source's `tokio`, `tempfile`, `thiserror`, `color_eyre` and `codex_protocol` uses with std, as PD-14 allows no new dependency. | Asked through AskUserQuestion, the operator chose "Allow one read-only fetch (Recommended)" on 2026-12-04 at about 10:40. The fetch ran once and printed 316 lines. | Write TX-15 fresh and amend D8; hold TX-15 | `020-terminal-ux-build/007-composer-extras` D8 and REQ-005 |
| Q121 | A failure on the 020.002 finished-run line holds the line for its full five-second window: a later Activity read in which runs only finished well adds to the `+N` count and does not replace it, while a newer failure may. Built in the 020.005 fix round as its own row under 020.002's records. | Asked (question #31, raised by the Q118 round's ADR-012), the operator chose "Hold the failure 5 s (Recommended)" on 2026-12-04 at about 11:20. | Keep ADR-012 as built | `020-terminal-ux-build/002-status-signals` ADR-012 |
| Q122 | The terminal app takes mouse clicks on its interface controls, "just like claude code": footer key hints, menus and lists (command menu, theme list, help close, bot picker), ask choices (always through the key's confirm step) and chat controls (composer focus and caret, docked fields, queued line). Mouse capture is on by default and `--no-mouse` turns it off; help and the guides name Shift-drag or Option-drag for selecting text. 020.004 is reopened to build it, as it owns the mouse (Q116). | The operator wrote "the terminal app should support mouse clicks on interface buttons", "not only keys" and "just like claude code", then chose all four control groups, "On by default, --no-mouse (Recommended)" and "Reopen 020.004 (Recommended)" on 2026-12-04 at about 11:30. | Keep opt-in `--mouse`; a new 020.012 child; fold into 020.011 | `020-terminal-ux-build/004-navigation-and-help`, the state folder's `unit-020-004-mouse-task.md` |
| Q123 | Start-up is made easy: the app opens on the Chat tab with the composer focused, and while the transcript is empty a centred welcome block names the bot, the last run and the main keys, each a click target. It is drawn as a filled panel without the mockup's border, per the visual spec's no-box rule (P5, Q116), and the operator was told so. Built in the reopened 020.004 round with Q122. | The operator wrote "just pressing enter should open chat or something ... initial start up should be easy ... add a helper hero in center ... with keys and some instrucitons", then chose "Chat first + welcome (Recommended)" from a mockup and "With the mouse round in 020.004 (Recommended)" on 2026-12-04 at about 11:35. | Activity with a hero and Enter to chat; remember the last tab; build in 020.011 | `020-terminal-ux-build/004-navigation-and-help` |
| Q124 | A Fable 5.2 high review diagnoses the obstructed chat input and plans how the chat area and start-up come closer to Orca, Claude Code and Warp. For this review alone Fable may read public sources on the web read-only and names every URL; nothing is copied into the crate without a later lift decision. Fable 5.2 high is the operator's explicit choice, outside the standing Opus-medium or Fable-medium rule. | The operator wrote "chat input is obstructed and not properly visible ... we obviously didnt mimic orca opensource repo, claude code or warp enough" and "ask fable 5.2 high", then chose "Allow read-only web (Recommended)" on 2026-12-04 at about 11:45. | Local sources only | the state folder's `review-chat-input-and-startup-fable-high.md` |
| Q125 | The Fable 5.2 high review's four questions are ruled. The Chat composer is drawn in every Chat state that has a bot, held with its reason where the bot cannot be chatted with, which amends the approved mockups C1 and C12 (built in the 020.005 fix round with the readable refusal and the composer-surroundings test). The screen shows and chats with this repository's bots only, from a checkout identity the runtime adds to the status payload. The 020.004 welcome block is drawn as centred text, and a new 020.011 row DL-17 raises it onto the surface fill. The typing footer becomes one line, `Enter send · Ctrl+J new line · Esc leave · ? every key`, with the editing keys moved to help, which amends the approved key map's footer lines. P5 stays as it is. | The review found the input is not drawn while a read loads or fails and that `hello` belongs to a scratch repository that no longer exists. Asked, the operator chose "Always draw the input (Recommended)", "Only this repository's (Recommended)", "Text now, fill in 011 (Recommended)" and "Shorten to one line (Recommended)" on 2026-12-04 at about 12:15. | Keep no input and stop offering Enter; list other repositories in a group; add a fill to the sheet now; keep both footer lines | the state folder's `review-chat-input-and-startup-fable-high.md`; `020-terminal-ux-build/005-rendering-and-theme`, `004-navigation-and-help`, `011-desktop-grade-look` |
| Q126 | On a short terminal an open panel (the chat fields panel, the command menu, help) never covers the chat input: it docks above the input, takes only the rows left and pages or cuts its content below that, as the always-drawn input of Q125 requires. The held input's footer stops offering `Enter type`. Built in the reopened 020.004 round. | Asked (question #32, from 020.005 ADR-009), the operator chose "Input stays, panel shrinks (Recommended)" on 2026-12-04 at about 13:00. | Let a panel cover the resting input while open | `020-terminal-ux-build/005-rendering-and-theme` ADR-009; `004-navigation-and-help` |
| Q127 | No more Fable agents from 2026-12-04 about 13:30. Reviews and re-reviews of the remaining 020 units run on Opus 5.5 medium, the only Claude sub-agent still allowed, and the review criteria that demand a `fable | medium` row (the 020 goal's D5 and the review REQ and AC rows of 004 reopened, 006, 007, 008, 010 and 011) are amended to also accept `opus | medium`, each amendment citing this row. As a trial, GLM 5.3 flash at max through cli-pi on llmgateway and SWE-2 max through cli-devin, both read-only, reviewed the already-judged 020.005 fix round, to compare with Fable's result before any of them is relied on. | The operator wrote "no more fable agents fro mhere", chose "Opus medium reviews (Recommended)", then wrote "usage is running out", "try what would happen if we do a GLM 5.3 high or max review through llmgateway", "glm 5.3 max flash" and "or swe 2 max cli devin" on 2026-12-04 at about 13:30. | Codex or GPT through cli-codex; an Opus medium and Codex pair | each remaining 020 unit's goal and acceptance file; the state folder's `unit-brief.md` |
| Q128 | With the chat input focused at start-up, every typed character is text, as in Claude Code: a message may begin with `1` to `4`, and tabs switch with `Alt+1` to `Alt+4`, a tab click, or `Esc` then the digit. The runtime records the bot last chatted with per repository in its owner-only state, and start-up opens Chat on it, else the only bot, else the first. The text-selection modifier named in help is settled by one read-only check of each terminal's public docs, and help names only what they confirm. | Asked (questions #33 and #34, from 020.004 ADR-012 and ADR-015), the operator chose "Typing always types (Recommended)", "Record and reuse last bot (Recommended)" and "One read-only docs check (Recommended)" on 2026-12-04 at about 13:40. | Digits switch tabs on an empty draft; only or first bot; generic wording; the operator tests in Orca | `020-terminal-ux-build/004-navigation-and-help` rows 6 and 7, ADR-012, ADR-015 |
| Q129 | The terminal app takes Claude Code's in-app selection set, as its fullscreen docs describe it (https://code.claude.com/docs/en/fullscreen, read 2026-12-04): drag to select in the transcript and panels, double-click a word, path or URL, triple-click a line, copy on release through the local clipboard tool or OSC 52 over SSH with a toast, `Ctrl+Shift+C`, a `Jump to bottom` button, and Cmd-click (Ctrl-click off macOS) opening `http` and `https` links. Help also names the native-selection keys the same docs give: `Fn` on Terminal.app, `Option` on iTerm2, `Shift` elsewhere, which settles question #33. Built in 020.004 as round 2B, after round 2A. | The coordinator read Claude Code's fullscreen docs for the #33 check and found the in-app set. Asked, the operator chose "Add it, in 020.004 (Recommended)" on 2026-12-04 at about 13:55. | A later 020 child after 011; native selection only | the state folder's `unit-020-004-mouse-r2a-task.md` and `unit-020-004-mouse-r2b-task.md` |
| Q130 | The terminal app's UI/UX gets full testing coverage in a separate lane: an Opus medium agent with llmgateway workers (DeepSeek V4.1 Flash and GLM 5.3 Flash through cli-pi) writes playbook scenarios for every screen, state, key and click, scripted chat conversation scenarios, seeded fixture conversations and live bot conversation scenarios run only in a scratch state root. The scenarios join the `system-skilled-bots` playbook, so goal criterion 4's `scenarios=58` and the forward-looking count checks of the open 020 units are amended to the new count once it is known; historical evidence rows keep their count. The published screenshots are refreshed now and after each remaining crate unit merges, with 008's after set as the final full set after 011. | The operator wrote "Make sure screenshots get updated" and "let seperate opus make sure, he can use external agents as workers, through llmgateway ideally, that all this app ui/ux gets proper testing scenarios and conversations", then chose "Add to skill playbook, amend goal" and all three meanings of conversations on 2026-12-04 at about 15:50. | A separate playbook package; replacing scenarios within the 58; refreshing screenshots only in 008's after set | the state folder's `unit-uiux-scenarios-task.md` and `unit-screenshots-refresh-task.md`; a new child of `specs/system-skilled-bots/004-continuous-improvement/` |
| Q131 | Two 020.007 questions. #35: a queued line stays exactly as typed, so D10 holds and a click on it only focuses the composer; nothing takes it back into the draft. #36: a click on a tab switches the tab even while the composer has focus, keeping the unsent draft as `Alt+1..4` does, which Q128 already lists among the ways tabs switch. The #36 change is built in the 020.007 fix round, the crate's current owner. | The 020.007 builder raised both from its row 0 and ADR-002 and ADR-006. Asked, the operator chose "Keep as typed (Recommended)" and "Switch, keep draft (Recommended)" on 2026-12-04 at about 17:45. | Taking the queued line back on a click or on `Up` with an empty draft, amending D10; leaving tab clicks inert while typing | the state folder's `questions-for-0700.md` #35 and #36; `020-terminal-ux-build/007-composer-extras/decision-record.md` ADR-002 and ADR-006 |
| Q132 | The `@` file list caps what it shows, not what it reads: the lister reads every path (still under the two-second `git ls-files` limit or the four-level walk), narrows them by the typed text, and draws at most 200 matches, so any file in the folder can be found by typing its name. This reads 020.007's D9 cap of 200 as a display cap and amends D9's wording. Built as a follow-up row of 020.007 before the crate passes to 020.010 cut 2. | The Opus medium Z2 review of 020.007 (P2-5) found a file past the first 200 listed paths could not be found, and the fix round left the choice to the operator in ADR-004. Asked, the operator chose "Cap the matches (Recommended)" on 2026-12-04 at about 18:40. | Keeping the cap before narrowing, as D9 was written | the state folder's `review-020-007-z2-r1.md` P2-5; `020-terminal-ux-build/007-composer-extras/decision-record.md` ADR-004 |
| Q133 | The 020 build runs more DeepSeek Flash max workers at once: the 020 goal's D5 cap rises from 4 to 8, one change per brief, never two live workers on one file, and every full suite still runs through `suite-lock.sh`. The cut 2 orchestrator fans out its steps on separate files, and the 020.011 build plans its waves for the wider cap. | The operator wrote "Increase parallelism if possible with deepseeks" on 2026-12-04 at about 20:45. The coordinator set 8, not unlimited, because parallel full suites pushed the machine load to 12 to 15 on 2026-11-30 and made timing tests fail falsely. | Unlimited workers; keeping 4 | the state folder's `unit-brief.md` and `unit-020-010-task.md`; `020-terminal-ux-build/goal.md` D5 |
| Q134 | The crate moves from `.skilled/crates/bots-tui/` under the skill's `runtime/` (Q109) right after the 020.011 review and its fixes, before 008's after set, which does not depend on the path. Goal criterion 6's path is amended in the same change. A separate Opus review of reference repos for agent-loop logic and terminal UI/UX runs beside the build as `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/`, outside this epic so its frozen child count stays 20. | The operator wrote "Btw i still see a crated folder inside skilled Instead of inside the skill" and asked for "fresh opus" to review a list of repos into the context folder, then chose "Right after 011 review (Recommended)" and "C) New child of 004 (Recommended)" on 2026-12-05. | Moving the crate before the 011 review; the review as a new top-level packet or skipped docs | the state folder's ledger |
| Q135 | One fresh Fable 5.2 high review of the reference repos runs beside the Opus one and gives final recommendations in four parts: Logic, Terminal App UX, Terminal App Visual UI and Other. This is a one-off exception to Q127, scoped to that review; build reviews stay on Opus medium. | The operator wrote "ask fresh fable 5.2 high to review it too and give final recommendations split into Logic, Terminal App UX, Termianl App visual UI, and 'other' not fitting these categories" on 2026-12-05. | Opus only, per Q127 | `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/fable-review.md` |
| Q136 | 020.011's AC-011 real-window check closes as Waived: ADR-007 is confirmed, because agents may not drive the operator's own terminal windows. The check stays as a step the operator runs when opening the app, and the screenshot harness and the computed contrast cover the drawn colours. | The Opus medium Z2 of 020.011 found ADR-007 still awaiting confirmation. Asked, the operator chose "Confirm the waiver (Recommended)" on 2026-12-05. | AC-011 back to Pending until the operator runs it | `020-terminal-ux-build/011-desktop-grade-look/decision-record.md` ADR-007; the state folder's `review-020-011-z2-r1.md` |
| Q137 | 020.008's seven real-window shots close as Waived: its ADR-002 is accepted, because agents may not drive the operator's own Terminal windows. The 103 emulated desktop shots, the 16 phone shots and the sheets cover the screens, and the operator may take real-window shots by hand. | The 008 after-set close recorded ADR-002 as Proposed. Asked, the operator chose "Waive them (Recommended)" on 2026-12-05. | AC-009 open until the operator takes the shots | `020-terminal-ux-build/008-screen-captures/decision-record.md` ADR-002 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_01VoK4UXMyJHezxSNJUsGBDW:0 -->

Question:
```text
Status: the parity build plan is finished. It is pushed at 036026f5d89 and all 15 folders pass strict validation. None of my workers are running. Before the build starts, do you approve the two key maps, the terminal key map (003/001 AC-007) and the 010/001 design/key-map-delta.md?
```

Options:
```text
Approve both (Recommended)
Approve terminal only
Review first
```

Answer:
```text
Approve both (Recommended)
```

### Q002
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_01VoK4UXMyJHezxSNJUsGBDW:1 -->

Question:
```text
While you said not to ask, I took the recommended default for decisions D1 to D11 and A1 to A7. D5 and D6 accept a small leftover security risk, which the review flagged. Do they stand?
```

Options:
```text
Keep all as taken (Recommended)
Tighten D5 and D6
Review all first
```

Answer:
```text
Tighten D5 and D6
```

### Q003
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_01VoK4UXMyJHezxSNJUsGBDW:2 -->

Question:
```text
The review proposed scope cuts that I kept in scope. Which of them should be cut?
```

Options:
```text
Cut nothing (Recommended)
WhatsApp and Signal later
Members roster half
Linux secret store and more
```

Answer:
```text
need more info on 3 and 4
```

### Q004
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_01VoK4UXMyJHezxSNJUsGBDW:3 -->

Question:
```text
Two sets of untracked files are in the worktree. What should happen to them?
```

Options:
```text
Delete stray, keep 012 (Recommended)
Delete both
Keep both for now
```

Answer:
```text
Delete stray, keep 012 (Recommended)
```

### Q005
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_017XsFkv5jbALWmf1nx3RKFt:0 -->

Question:
```text
D5 today: a bot run with no worktree of its own (a shared run) can't get a narrowed apps list. The project's MCP config files pin the full .utcp_config.json, so its child sees every app while the record says posture.apps: []. How should D5 tighten?
```

Options:
```text
Opt in and record truth (Recommended)
Refuse all shared runs
Narrow per executor
```

Answer:
```text
we need best ux without bloating memory or disk space
```

### Q006
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_017XsFkv5jbALWmf1nx3RKFt:1 -->

Question:
```text
D6 today: every bot child runs as your OS user, so any child can read any secret, whether from a 0600 value file or by calling the security tool on the keychain. A grant only decides which secret is injected. How should D6 tighten?
```

Options:
```text
Sandbox each child (Recommended)
Separate OS user
Keep, and warn louder
```

Answer:
```text
Sandbox each child (Recommended)
```

### Q007
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_017XsFkv5jbALWmf1nx3RKFt:2 -->

Question:
```text
Scope item 3, the members roster half: phase 011/003 lets a channel answer come from the owner or from anyone listed in members of operators.json, and adds bots channel roster add, remove and list. Cutting the members half keeps only the owner. Only you could answer from a phone, and the roster verbs shrink to setting the owner. Cut it?
```

Options:
```text
Keep members (Recommended)
Cut members
```

Answer:
```text
Keep members (Recommended)
```

### Q008
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_017XsFkv5jbALWmf1nx3RKFt:3 -->

Question:
```text
Scope item 4 is three small pieces. Linux secret-tool: 008 stores secrets in the Linux Secret Service, else a 0600 file. BOTS_UI_BIN: a test-only variable letting the bots ui verb's tests use a stub instead of building the Rust screen. 007 next-open restore: if a run is killed before it puts the worktree's own .utcp_config.json back, the next open of that tree restores it. Which should be cut?
```

Options:
```text
Cut none (Recommended)
Cut Linux secret-tool
Cut BOTS_UI_BIN
Cut next-open restore
```

Answer:
```text
Cut none (Recommended)
```

### Q009
<!-- source: claude:833af0cc-38d5-498d-8268-a1869252b4d2:toolu_0158bJFugqyGdUrGQU6sco6H:1 -->

Question:
```text
For the parked bots plan: D5 tightens with shared bots opting in. A bot with no worktree must declare apps: repository on purpose, and its record says repository rather than []. No extra memory or disk. Does that work?
```

Options:
```text
Yes, opt in (Recommended)
Explain more first
```

Answer:
```text
Yes, opt in (Recommended)
```

### Q010
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S9fFsfTVVtSrHJpnXKg2Db:1 -->

Question:
```text
002 fatigue rule: should the failure streak skip "nothing to do" refusals and keep counting, so a bot with a precheck still switches off after ten failures? This overrides a choice REQ-006 made on purpose.
```

Options:
```text
Yes, change the rule (Recommended)
No, keep REQ-006
```

Answer:
```text
Yes, change the rule (Recommended)
```

### Q011
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S9fFsfTVVtSrHJpnXKg2Db:2 -->

Question:
```text
008: should the lifted rakazo placeholder guard be removed? Its strings are rakazo's own development defaults that nobody here will type.
```

Options:
```text
Remove it (Recommended)
Keep one literal
```

Answer:
```text
Remove it (Recommended)
```

### Q012
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S9fFsfTVVtSrHJpnXKg2Db:3 -->

Question:
```text
009 skills budget: the 20,480-byte total fits about one skill per bot in practice. What should the plan do?
```

Options:
```text
Accept one skill per bot (Recommended)
Plan a name-list phase
```

Answer:
```text
Accept one skill per bot (Recommended)
```

### Q013
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S4J1FvB2n5XLqXVsXsqnCN:0 -->

Question:
```text
The Opus edit map came back with 307 edits in 110 files, and every one is literal: exact old text, exact new text, each checked unique. So there's no writing left for Vibe to do, only copying. You asked for Vibe for the writing. How should the edits be applied?
```

Options:
```text
Script applies them (Recommended)
Vibe applies them
```

Answer:
```text
Script applies them (Recommended)
```

### Q014
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S4J1FvB2n5XLqXVsXsqnCN:1 -->

Question:
```text
Outside the build plan, the skill's manual testing playbook (.skilled/skills/system-skilled-bots/manual-testing-playbook/) already holds scenarios for the unbuilt memory and vault features: BOT-048 forgets by index, BOT-050 expects the old memory-full line and BOT-053 tests secret-placeholder, plus the root playbook file. They'd contradict the amended plan. Update them in this pass?
```

Options:
```text
Yes, update them too (Recommended)
No, leave them for 012
```

Answer:
```text
Yes, update them too (Recommended)
```

### Q015
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01S4J1FvB2n5XLqXVsXsqnCN:2 -->

Question:
```text
One fix has a knock-on the map made explicit: a Slack approval with an option label over 75 characters goes out in numbered text form, so a typed number in Slack would answer it. The plan said a typed Slack line is always chat. Accept that?
```

Options:
```text
Accept it (Recommended)
Refuse long labels
```

Answer:
```text
Accept it (Recommended)
```

### Q016
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01WEBV1ZgrgpaQdnnfgW1uwN:0 -->

Question:
```text
"Use max cli vibe": for what exactly? The build schedule now names cli-pi (DeepSeek Flash on DevPass) as the primary executor for most phases, and cli-mistral-vibe only as third on the fallback ladder. Vibe runs deepseek-flash at max thinking always.
```

Options:
```text
Make Vibe primary in plan (Recommended)
Amend plan and start build
Only start the build with Vibe
```

Answer:
```text
Make Vibe primary in plan (Recommended)
```

### Q017
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01ACxPZ9uTcZUCByNuqenL6R:0 -->

Question:
```text
How should the build get more Vibe workers running at once? Today the shared files bots.cjs (11 writers) and runner.ts (9 writers) force the runtime units into one per wave.
```

Options:
```text
Early start on own files (Recommended)
Split out integration units
Keep the schedule
```

Answer:
```text
Keep the schedule
```

### Q018
<!-- source: claude:288e5251-49b6-487c-934d-a3aa36385901:toolu_01ACxPZ9uTcZUCByNuqenL6R:1 -->

Question:
```text
What is the most Vibe workers to run at once? Vibe's rate limit above the planned 10 is unknown. A 429 or budget refusal drops that wave to cli-pi as the plan says.
```

Options:
```text
20 (Recommended)
30
As many as possible
```

Answer:
```text
As many as possible
```

### Q019
<!-- source: claude:323f5183-9f0e-4734-beef-642466c5fec9:toolu_01PkuLUcRvEw7wwKbgdGC9V6:0 -->

Question:
```text
Where should the new folder-architecture phase sit in the build order? The folder number doesn't have to match the run order, because the BUILD ORCHESTRATION wave table decides when each phase runs.
```

Options:
```text
015, run before 012 (Recommended)
015, run last after 014
Renumber to 012, shift the rest
```

Answer:
```text
Renumber to 012, shift the rest
```

### Q020
<!-- source: claude:323f5183-9f0e-4734-beef-642466c5fec9:toolu_01PkuLUcRvEw7wwKbgdGC9V6:1 -->

Question:
```text
What should the folder-architecture phase restructure?
```

Options:
```text
The bots skill tree (Recommended)
Skill tree plus spec packet
All of .skilled touched by the build
```

Answer:
```text
All of .skilled touched by the build
```

### Q021
<!-- source: claude:323f5183-9f0e-4734-beef-642466c5fec9:toolu_01PkuLUcRvEw7wwKbgdGC9V6:2 -->

Question:
```text
How should the goal be amended for the 15th phase?
```

Options:
```text
Amend to 15, I'll re-set /goal (Recommended)
Keep 14, fold into 013
```

Answer:
```text
Amend to 15, I'll re-set /goal (Recommended)
```

### Q022
<!-- source: claude:323f5183-9f0e-4734-beef-642466c5fec9:toolu_01AmwtUUyP2Zfg3Euxzkhfjn:0 -->

Question:
```text
Should the scenario phase (013 after the renumber) execute more than the 33 new scenarios? Today it runs only BOT-026 to BOT-058, and the goal's criterion only validates the 58-scenario package's format.
```

Options:
```text
All 58 bots + deep-loop audit (Recommended)
All 58 bots scenarios
Every playbook in .skilled
Keep it at the 33 new
```

Answer:
```text
All 58 bots + deep-loop audit (Recommended)
```

### Q023
<!-- source: operator chat, 2026-11-28, two lines on the crate move -->

Question:
```text
No AskUserQuestion prompt carries this decision. The operator wrote these two lines in chat about moving the Rust crate out of the repository root.
```

Options:
```text
None offered
```

Answer:
```text
keep it in the skill if possible
Or .skilled
```

### Q024
<!-- source: operator chat, 2026-11-28, one line on folder READMEs -->

Question:
```text
No AskUserQuestion prompt carries this decision. The operator wrote this line in chat about the crates folder and the other unique folders.
```

Options:
```text
None offered
```

Answer:
```text
that crates folder, and any other unique folder needs a sk create readme explaining whats supposed to be in there
```

### Q025
<!-- source: operator answer of 2026-11-28, passed in the orchestrator task message. The question below is the task message's paraphrase and the tool-use id was not passed to this record -->

Question:
```text
Start Strategy A, the backlog review of the merged work, now?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Start, but 1 at a time
```

### Q026
<!-- source: operator answer of 2026-11-28, passed in the orchestrator task message. The question below paraphrases review-strategy.md section 10 item 3 and the tool-use id was not passed to this record -->

Question:
```text
May a confirmed P0 from an interim review hold phase 013 until a follow-up fix merges?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Hold 013 until fixed
```

### Q027
<!-- source: operator answer of 2026-11-28, passed in the orchestrator task message. The question below paraphrases review-strategy.md section 10 item 2 and the tool-use id was not passed to this record -->

Question:
```text
How does a review store row reach 015: a bridge at triage or a fourth seeded source?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Bridge at triage
```

### Q028
<!-- source: operator answer of 2026-11-28, passed in the orchestrator task message. The question is quoted from that message, which elided its middle with an ellipsis, and the tool-use id was not passed to this record -->

Question:
```text
The build changed two files that phase 015 neither reviews nor can fix ... How should they be covered?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Amend 015 to include them
```

### Q029
<!-- source: operator answer of 2026-11-28 on review finding RB-039, passed in the orchestrator task message. The question below paraphrases that message and the tool-use id was not passed to this record -->

Question:
```text
Review finding RB-039: a vault value holding a quote or a backslash leaks unredacted into a JSON-log executor's decoded answer. What severity and when is it fixed?
```

Options:
```text
Not passed to this record
```

Answer:
```text
P0: fix it before 013
```

### Q030
<!-- source: operator answer of 2026-11-28 on the 012 design guard LOGIC-SYNC, passed in the orchestrator task message. The question below paraphrases that message and the tool-use id was not passed to this record -->

Question:
```text
The CI design guard already failed when 012 opened, on design/chat-mockups.md. Fix it inside 012 or route the fix to 015?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Fix it inside 012 (Recommended)
```

### Q031
<!-- source: operator answer of 2026-11-28 on review finding RB-069, passed in the orchestrator task message. The question below paraphrases that message and the tool-use id was not passed to this record. A 001 follow-up unit fixed it -->

Question:
```text
Review finding RB-069: the child bar leaves chat, run, schedule install and uninstall, resume, disable, pause, enqueue, drain and status --unregister or --rebuild open to a bot child, and a manual run or a reinstall writes the definition approval. What severity and when is it fixed?
```

Options:
```text
Not passed to this record
```

Answer:
```text
P0: fix before 013 (Recommended)
```

### Q032
<!-- source: operator answers of 2026-11-28 on the crate design folder, passed in the orchestrator task message. The question below paraphrases that exchange, the two answers are quoted in the order given and the tool-use ids were not passed to this record. 014-skilled-and-doc-alignment carries it as REQ-011 -->

Question:
```text
.skilled/crates/bots-tui/design/ holds seven byte copies of packet design docs, and only mockups.md and chat-mockups.md are read by the frame tests. Recommended: keep those two as test fixtures with a README, move the other five into one status-mode skill reference in product voice and trim the CI guard to the two fixtures. Proceed?
```

Options:
```text
Not passed to this record
```

Answer:
```text
What is their use actually?
Do as recced for those docs
```

### Q033
<!-- source: operator answer of 2026-11-29 on the 014 clean criterion, passed in the orchestrator task message. The question below paraphrases that message and the tool-use id was not passed to this record. Outcome: the Fable medium single-pass verify B-014 ran read-only on 36b6042430e and found 17 of the 18 fifth-run open findings fixed and D-02 partly fixed, with no P0 and one P1 on the D-02 record, and its close verdict held only on record items 014 then made. 014-skilled-and-doc-alignment carries it as AC-005 and AC-009 Waived, and 015 carries the residual handoffs -->

Question:
```text
The 014 clean criterion is unmet after five pairs of alignment runs. The skilled and doc finding counts were 52 and 42, 35 and 26, 28 and 9, 28 and 14, then 37 and 9, and the fifth reports read 13 and 5 open, all fixed after the run. More rounds, or a different close?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Use fable medium
```

### Q034
<!-- source: operator answers of 2026-11-28 on Fable reviews and of 2026-11-29 on the 014 clean criterion, passed in the orchestrator task message. The question below paraphrases that exchange, the answers are quoted in the order given and the tool-use ids were not passed to this record. 015-deep-review carries it as goal D11 and the amended D1 -->

Question:
```text
How is 015's review checked?
```

Options:
```text
Not passed to this record
```

Answer:
```text
make sure we keep using fable mediums for reviews of stuff
alongside cli vibe deepseek flash max implementer swarm
Nah fable doesnt do actual deep loops
Use fable medium
```

The operator re-confirmed Q027 on 2026-11-29 through AskUserQuestion, choosing "Keep Q027: bridge", so review-store rows reach 015 through the top orchestrator's bridge at triage and Q034 adds no 015 intake.

### Q035
<!-- source: operator request and four AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The questions below paraphrase that exchange, the answers are quoted in the order given and the tool-use ids and option lists were not passed to this record. 016-improvement-research carries it -->

Question:
```text
Request: add a deep research phase 016 and run five Fable 5.2 medium iterations once the plan is perfected. When do the iterations run, what does the phase deliver, how many iterations run and which sources does the research read?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Add a deep research phase 016 than when perfected we run 5 fable 5.2 medium research iterstions to find further app ui ux and general skilled bots logic improvement opportunities
After 015 closes
Ranked report + plan seeds
Exactly 5
```

The sources question offered three sources and the operator chose all three. The first is the OpenBot source used in the parity research. The second is web search on comparable bot, agent-scheduler and terminal UI tools. The third is 013's run results with 015's review findings. The option labels were not passed to this record, so this sentence names them rather than quoting them.

The operator answered three follow-up questions on 2026-11-29 through AskUserQuestion. On the executor the answer was "Native, Fable medium". On 016's D1 wording it was "Use the new wording". On Q034's scope it was "Yes, 016 overrides there".

### Q036
<!-- source: AskUserQuestion answer of 2026-11-29, passed in the orchestrator task message. The question below paraphrases the one asked, and the three option labels and the chosen answer are quoted as given. 015-deep-review carries it -->

Question:
```text
Review findings F015 to F019 are bot status, chat and schedule requests that route to no skill, and the cause is the skill advisor's scorer, outside 015's fix surface. What happens to them?
```

Options:
```text
Widen 015 to the scorer
Defer to a scorer phase
Downgrade to P2
```

Answer:
```text
Widen 015 to the scorer
```

The operator answered through AskUserQuestion on 2026-11-29. 015's fix pass then changed the advisor scorer: the list and show explainer floor lifts only when the matched intent signal contains the skill's id noun, and a declared phrase matches with one hyphenated name inserted before its last word. `advisor_validate` stayed identical to its baseline and the advisor suite stayed at its baseline count. The fixes landed in `fusion.ts` and `lanes/explicit.ts` as `3db14710b27` and `2104eda012d`, with the vocabulary in `5302bfbd13f`. This decision supersedes D5 of 015's goal, which kept the fix pass on the surfaces the review named.

### Q037
<!-- source: operator request, follow-up message and AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The question below paraphrases that exchange. The request, the follow-up message and the chosen answer labels are quoted as given, and the full option lists were not passed to this record -->

Question:
```text
Request: give system skilled bots a user guide and an install guide. Is it a phase of its own, when does it build, who plans and builds it and what shape do the guides take?
```

Options:
```text
017 follow-up or new phase: "Can be seperate phase", then "017, after 016's research"
Planning: "Fable plans, Vibe writes"
Shape: "INSTALL-GUIDE + USER-GUIDE"
```

Answer:
```text
Make sure system skilled bots also has user and install guide. Needs to be great ux regarding how to use it, the terminal app, messaging clients and how to create loops / workflows with it
Can be seperate phase / Let fable advice / plan it / Implement woth cli vibe
017, after 016's research
Fable plans, Vibe writes
```

The placement question was "017 follow-up or new phase". The operator answered it in their own message, "Can be seperate phase", and then chose "017, after 016's research" through AskUserQuestion, so the guides can use what the research finds. The planning question was answered "Fable plans, Vibe writes": Fable plans the phase, Vibe writes its spec docs and Vibe workers write the guides. The shape is the earlier answer "INSTALL-GUIDE + USER-GUIDE", which still stands: two files at the skill root, linked from the skill `README.md` and `SKILL.md`.

### Q038
<!-- source: operator answer and two AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The question below paraphrases the explanation the operator answered. The answer and the two chosen labels are quoted as given, and the full option lists were not passed to this record. 016-improvement-research carries it -->

Question:
```text
A ClickUp "code review" status loop needs hand-written glue today: the runtime has no external-event trigger, no multi-bot workflow file and no create-workflow command. What research follows, how is 016 structured and how does the Fable lane run?
```

Options:
```text
Structure: "016 splits into two children"
Fable lane: "cli-claude-code, Fable medium"
```

Answer:
```text
Add 20 research iters on this of which we do 15 iters with deepseek flash max cli vibe fallback llmgateway cli vine, and 5 iters fable 5.2 medium. Also extend the initial 5 fable iters woth 10 itera by deepseke flash alongside it, let fable 5.2 high do final synthesis when all iters are done than peer reviewed by freh opus high, this will use the expanded deep researh mode
016 splits into two children
cli-claude-code, Fable medium
```

The first answer came in the operator's own message, dated 2026-11-29. The two that follow were chosen through AskUserQuestion on the same day. "016 splits into two children" makes 016 a phase parent: child 001 holds the existing improvement research, child 002 the workflow triggers and authoring research, each runs its own expansive fan-out and the synthesis and review follow both. "cli-claude-code, Fable medium" runs each Fable lineage as `cli-claude-code` on `claude-fable-5-2` at `medium` with `--sandbox-mode=danger-full-access`, in place of Q035's native dispatch. This decision supersedes Q035's "Exactly 5" and "Native, Fable medium".

The operator then answered the fallback question in their own message, dated 2026-11-29:

```text
Cli vine also has that deepseek flash it just doesnt have the number at the end
```

Vibe's `deepseek-flash` is the same DeepSeek Flash model, served by a `mistral`-provider roster row and billed to the Vibe budget, while its LLM Gateway route `deepseek-v4.1-flash-1017` runs only on `cli-pi`. So the fallback has two steps. A failed Vibe lineage is first re-run on `cli-mistral-vibe --model=deepseek-flash`, the same model, which covers a transient failure. Only if that fails too, or if the failure is a Mistral quota or provider error, it is re-run on `cli-pi --model=deepseek-v4.1-flash-1017 --reasoning-effort=max`, the LLM Gateway route. Each step archives the failed lineage first and skips the finished ones.

### Q039
<!-- source: operator request and four AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The question below paraphrases that exchange, the request and the four chosen answers are quoted as given, and the full option lists were not passed to this record. 018-improvements-build carries it -->

Question:
```text
Request: recreate the goal from all new phases the final synthesis leads to. Where do the phases live, what is in scope, when are the guides written and who plans?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Lets recreate a goal based on all new phases we would create based on final synthesis
Leave out completed phases from goal or do more goal nesting. So yes extend
Group all into themed phases
Write 017 now, refresh at the end
Fable high plans
```

The first line is the operator's own message. The four that follow were chosen through AskUserQuestion on the same day, on where the phases live, the scope, the guides and the planner. "So yes extend" keeps the work in this packet. Both halves of the first answer are used: the closed phases leave the parent's criteria and the new work nests under 018. The binding rows stay, because the goal checker fails a parent that lacks one for a direct child.

### Q040
<!-- source: operator answers of 2026-11-29 through AskUserQuestion and one operator message, passed in the orchestrator task message. The questions below paraphrase the 018 plan's three open questions and the architecture request. The answers are quoted as given, and the full option lists were not passed to this record. 018-improvements-build carries it -->

Question:
```text
WF-06: build a fifth hub mode for workflows, or not? IO-31: how wide is a standing grant? Is 009's key-map delta approved? Then: where does an architecture document of the whole system go, who writes it and how are its diagrams drawn?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Author is a bad name maybe rename it
/bots:create (Recommended)
Clean rename (Recommended)
Bot + kind, with expiry
Approve as listed (Recommended)
Add into that we can nvedst in a architecture doc of sorts so that ar hitecture of whole thing and how it connects is properly planned and documented
First 018 step, kept current (Recommended)
Fable high writes, Opus reviews (Recommended)
ASCII and HTML
```

The first three lines answer WF-06: no fifth mode, so WF-06 closes `Waived`, and child 015 renames the author mode to `create` with no alias. "Bot + kind, with expiry" answers IO-31 and overrides `006-approval-grants/spec.md:204`: one bot and one action kind, any target, and every grant expires. The 24-hour cap is the orchestrator's default and is revisable. "Approve as listed (Recommended)" approves 009's key-map delta. The sixth line is the operator's own message, and the three that follow were chosen through AskUserQuestion: the architecture child is 018's first step and every later child keeps it current, Fable 5.2 high writes it and Opus high reviews it, and its diagrams are ASCII and one HTML map. "ASCII and HTML" was the operator's own answer, in place of a Mermaid option.

### Q041
<!-- source: two operator messages and AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The questions below paraphrase the placement, depth and planner questions and the setup plan's open decisions OD-1 to OD-9. The answers are quoted as given, and the full option lists were not passed to this record. 018-channel-setup and 019-first-run-setup carry it -->

Question:
```text
Where does guided setup live, how deep does it go and who plans it? Then the setup plan's nine open decisions: one child or two (OD-1), how the terminal app arrives (OD-2), the Signal daemon job (OD-3), the WhatsApp tunnel (OD-4), what --remove uninstalls (OD-5), git hooks (OD-6), --check inside a bot run (OD-7), when identity is written (OD-8) and whether setup runs the first bot (OD-9).
```

Options:
```text
Not passed to this record
```

Answer:
```text
Make sure all messasging clients are as preinstalled and configured as much as possible
Everything needs to be as pre installed configured as much as possible so liitoe repo user effort is needed
New 018 child
Install tools after a yes
Ship ready app configs
Walk secrets, probe, link
Start the listener job
Fable high plans it
Accept all five (Recommended)
Build from source after a yes (Recommended)
Install both jobs; named tunnel (Recommended)
Only when no remote resolves (Recommended)
```

The first two lines are the operator's own messages. "New 018 child" places setup in 018, the four depth answers set what it does and "Fable high plans it" names the planner. "Accept all five (Recommended)" answers OD-1, OD-5, OD-6, OD-7 and OD-9: two children, `--remove` undoes only what setup installed with a yes per tool, the commit trigger sets the key and prints `/doctor:git setup`, `--check` is refused inside a bot run, and setup never runs the first bot. "Build from source after a yes (Recommended)" answers OD-2. "Install both jobs; named tunnel (Recommended)" answers OD-3 and OD-4: the `daemon:signal` and `tunnel:whatsapp` jobs, a named tunnel recommended, and a quick tunnel or the operator's own URL allowed with a warning. "Only when no remote resolves (Recommended)" answers OD-8.

### Q042
<!-- source: two operator messages and three AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message. The questions below paraphrase where the research lives, who runs it and how it is approved. The answers are quoted as given, and the full option lists were not passed to this record. 016-improvement-research and 018-improvements-build carry it -->

Question:
```text
Should the terminal app use numbered choices like Claude Code's question prompt and mimic Claude Code where it can? Where does the parity research live, who runs it and how is its result approved?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Cant we use 1,2 or 3 like claude code's ststem where it displays ask question tool like ui? Id prefer our terminal app to mimic claude code closely where possible
Maybe we should review all current design app terminal stuff and do 5 nee fable iters focused on researching to get that claude code ui/ux parity
New child of 016 research
Fable 5.2 medium (Recommended)
Spec, review, then your approval (Recommended)
```

The first two lines are the operator's own messages. The three that follow were chosen through AskUserQuestion: the research is a new child of 016, `004-claude-code-ui-parity`, it runs on Fable 5.2 medium, and its interaction spec and key map are reviewed and then approved by the operator. The screen children 001, 003, 009 and 013 wait for that approval. 013's grant becomes a numbered option in the approval prompt, so no letter key is needed.

### Q043
<!-- source: claude:1ed3ca5d-6d97-42c8-b3c2-e789672b340c:toolu_01RPLNxY8inSQCm3bXv4H2Tx:0 -->

Question:
```text
All the remaining OpenBot parity work is in 018: 17 children are still Unmet. Every one of them waits behind 018.001 trust-gates (W20) and 018.002 cli-clarity (W21). You paused both with "Stay paused". 002 has five green commits in WT 604, but its base is bd3433033ee, so it has to take the pass-2 skilled-bot rename before it can merge. Should I resume them?
```

Options:
```text
Resume 001 and 002 (Recommended)
Resume 002 only
Keep both paused
```

Answer:
```text
Resume 001 and 002 (Recommended)
```

### Q044
<!-- source: claude:1ed3ca5d-6d97-42c8-b3c2-e789672b340c AskUserQuestion of 2026-11-30 on the M14 reply -->

Question:
```text
018.001's review found a wording problem in a chat reply. When someone who isn't on the host's roster (owner or members) tries to start a bot run from chat, the run is refused and they get reply M14: "<actor> is not an owner or member of this host's roster, so the answer was not recorded." But nothing was being answered, a run was being started. The same reply also goes out when the host has no roster at all, though answers have their own no-roster reply. The code matches decision D1 as written, so fixing it is a D1 amendment. What should happen?
```

Options:
```text
Start-specific reply (Recommended)
Keep M14 as built
Defer to a later child
```

Answer:
```text
Start-specific reply (Recommended)
```

### Q045
<!-- source: operator message and AskUserQuestion of 2026-11-30 on parallel building -->

Question:
```text
increase parallel if possible, also use cli devin deepseek flash max or cli pi llmgateway deepseek flash max as needed
Can more 018 children build in parallel? The 13 waiting children form a strict chain in their own specs, and frozen D2 binds the build to the plan's waves. What should I do?
```

Options:
```text
Analyze, then re-plan (Recommended)
Pipeline only, no amendment
Keep the chain as is
```

Answer:
```text
Analyze, then re-plan (Recommended)
```

### Q046
<!-- source: four AskUserQuestion answers of 2026-11-30 on the parallel re-plan -->

Question:
```text
Approve the parallel re-plan (new D2, 13 serial waves become 5)? Move 018 ahead of 009 to 014? How many DeepSeek workers at once? When should W22 open?
```

Options:
```text
Approve, peer-review first (Recommended) | Approve as written | Reject, keep the chain
Move 018 up (Recommended) | Keep 018 after 014
10 (Recommended) | 15 | 6
Open now, park held files (Recommended) | Wait for 003's merge
```

Answer:
```text
Approve, peer-review first (Recommended)
Move 018 up (Recommended)
15
Open now, park held files (Recommended)
```

### Q047
<!-- source: AskUserQuestion answer of 2026-11-30 on the 018.004 local-only notice -->

Question:
```text
018.004 routine clock: D1 says 'a local-only bot gets one inbox notice' when it starts failing, since it has no chat to message. The only inbox item that exists today is a decision, and an open decision holds the bot, so using one would stop the bot after its first failure. The inbox already has two kinds that hold nothing (memory and skill proposals). How should 004 keep D1's promise?
```

Options:
```text
New notice kind (Recommended) | Activity feed instead | Drop the clause
```

Answer:
```text
New notice kind (Recommended)
```

### Q048
<!-- source: AskUserQuestion answer of 2026-11-30 on the 018.007 group link warning -->

Question:
```text
018.007 channel health, a plan contradiction: REQ-004 and D3 say a link completed from a group chat prints a warning. But every transport drops a pairing code sent from a group before it reaches pairing, and D3 also says no pairing rule changes. So the warning can never fire. How should 007 handle it?
```

Options:
```text
Keep latent, wire it (Recommended) | Allow group links + warn | Drop the warning
```

Answer:
```text
Keep latent, wire it (Recommended)
```

### Q049
<!-- source: operator chat message of 2026-11-30, not an AskUserQuestion answer -->

Message:
```text
Fable will be out if usage soon, if it happens switch to opus high for those
```

### Q050
<!-- source: AskUserQuestion answer of 2026-12-01 on 018.010's D4 replay claim -->

Question:
```text
Unit 018.010's decision D4 says the webhook seen marker is the replay defence for ClickUp and GitHub. The pre-review found that's false for GitHub and Linear. Their delivery id and event name are unsigned headers, and the HMAC covers only the body. Anyone holding one signed delivery can resend it with a fresh delivery id, and it runs again; GitHub signs no timestamp, so there's no time limit. GitHub's docs confirm an honest redelivery keeps the same id, so honest retries are caught. Today nothing runs, because only `clickup` is an allowed event source. ClickUp is safe because its id comes from the signed body. Which truth should D4 follow?
```

Options:
```text
Amend D4, gate GitHub (Recommended) | Build body-digest key now | Keep D4, note risk only
```

Answer:
```text
Amend D4, gate GitHub (Recommended)
```

### Q051
<!-- source: AskUserQuestion answer of 2026-12-01 on 018.013's skill name clash -->

Question:
```text
Unit 018.013 lets an operator confirm a bot's skill proposal, which then installs `.skilled/skills/<name>/SKILL.md`. The pre-review reproduced a problem: a proposal named after an existing skill, such as `sk-code`, overwrote that skill's SKILL.md with the draft and kept no copy. The question the operator answers just reads "Propose skill sk-code?". What should a confirm do when the name already exists?
```

Options:
```text
Refuse existing names (Recommended) | Ask to replace, keep old
```

Answer:
```text
Refuse existing names (Recommended)
```

### Q052
<!-- source: AskUserQuestion answer of 2026-12-01 on 018.010's fixed intake port -->

Question:
```text
Every installed event-intake job (`bots intake listen`, run by launchd) binds the fixed port 47800. So one machine can run only one installed intake job: a second (ClickUp in another repo, or Linear beside ClickUp) fails with EADDRINUSE and launchd restarts it every 60 seconds. How should 018.010 handle this?
```

Options:
```text
Document the limit (Recommended) | Port per install now | Carry it to 016
```

Answer:
```text
Port per install now
```

### Q053
<!-- source: AskUserQuestion answer of 2026-12-01T11:39:18Z, session 1ed3ca5d, on 018.014's poll fetcher. 018.014 carries it -->

Question:
```text
Unit 018.014 built the intake's poll reconcile leg (WF-17): if a ClickUp status move arrives by webhook and is later found by a poll, the two share one key, so you get one run and one duplicate. But no task in its plan builds the real ClickUp API fetcher or the job that runs the poll on its cron schedule. Today the leg takes the fetch as an injected function, so in production nothing polls yet. The ClickUp API facts it relies on (P1 to P4) are unconfirmed because the build may not call the network. What should 014 do?
```

Options:
```text
Ship the leg, carry fetcher (Recommended): Merge the tested reconcile leg with its injected fetch, state plainly in the docs that no poll runs yet, and record the real fetcher and its cron job as a follow-up once the ClickUp API facts are confirmed. No unverified network code ships.
Build fetcher in 014 now: Add a real ClickUp fetcher (vault-named token, never in argv or plist) and wire the poll to its cron start in 014's T004 and surface turn, tested only against fixtures. WF-17 works end to end, but on unconfirmed API facts and with more work and review before 014 merges.
Fetcher as its own unit: Merge 014 as is, and add a new 018 child phase for the real fetcher and poll job. Changes the build's phase count, which the goal's count criterion (19 children) would then need amending for.
```

Answer:
```text
Build fetcher in 014 now
```

### Q054
<!-- source: operator request and three AskUserQuestion answers of 2026-12-01, passed in the orchestrator task message. The question below paraphrases that exchange. The request and the two chosen labels are quoted as given, and the full option lists were not passed to this record. 019-performance-audit carries it -->

Question:
```text
Request: add a dedicated RAM and CPU performance audit, improvement and research phase. Where does it sit, when does it run and on which executors, and which surfaces does it cover?
```

Chosen (option lists not passed):
```text
Placement: "019 phase parent (Recommended)"
Timing and executors: "Research now, use deepseek flash max alongside 1 fable 5.2 high iter"
Scope: all four surfaces, the option labels not passed to this record
```

Answer:
```text
lets add dedicated ram, cpu perfmance auudit, improvement, research phase
019 phase parent (Recommended)
Research now, use deepseek flash max alongside 1 fable 5.2 high iter
```

The request came in the operator's own message, dated 2026-12-01. The answers that follow were chosen through AskUserQuestion on the same day. "019 phase parent (Recommended)" makes `019-performance-audit` a new phase parent with three children, mirroring the 016 research and 018 build pair: `001-measure-and-audit` builds a baseline measurement harness and runs one `/deep:research:auto`, `002-synthesis` ranks the findings by value and cost with evidence and a plan seed, and `003-improvements-build` builds the ranked rows the operator approves. "Research now, use deepseek flash max alongside 1 fable 5.2 high iter" starts the audit and the research on the integration head without waiting for 018, as one two-lineage fan-out of a Vibe `deepseek-flash` lineage at max thinking beside one Fable 5.2 lineage at `high` for 1 iteration through `cli-claude-code`. Every heavy measurement run goes through `suite-lock.sh`.

The scope question was answered with all four surfaces. The first is the Node runtime and CLI: `bots.cjs` startup, the drain, the runner, status and the request queue. The second is the long-lived jobs: the daemon, the intake listener, tunnels and channel listeners, run against temp state roots and seams only. The third is the `bots-ui` screen: idle CPU, the 100 ms poll interval, redraw cost, memory with large inboxes and hang-up and orphan behaviour. The fourth is the test suites: the npm suite and the cargo suite. The option labels were not passed to this record, so this paragraph names the surfaces rather than quoting them.

Two choices are the coordinator's, not the operator's, and both are revisable. The operator did not give the Vibe iteration count, so the coordinator set 12, three per audited surface. The build child 003 opens only after every 018 code unit has merged (012, 013, 014, 019 and the 009 follow-up), so it never shares a file with a unit in flight. That was the recommended option's build timing, and the operator's answer did not change it. Before ranking, 002 re-measures on the head 003 will build from.

### Q055
<!-- source: AskUserQuestion answer of 2026-12-01 on the bots-ui hang-up spin. 018.009 carries it as a post-merge amendment -->

Question:
```text
A probe confirmed a P1 bug in the merged screen (bots ui). Closing the terminal window or tab, or dropping an SSH session, while it runs leaves the process spinning at 100% of a core. It then ignores kill and only kill -9 stops it. The cause is that the main loop waits with no timeout, so it never sees the hang-up signal while crossterm's read loop spins on the dead terminal. A one-function fix in app.rs (recv_timeout, then check the signal flag) exits in about 0.25 s in every case the probe tried. No open unit's scope covers this file. Where should the fix go?
```

Options:
```text
009 follow-up now (Recommended) | Fold into 013's crate turn | Record only, no fix
```

Answer:
```text
009 follow-up now (Recommended)
```

### Q056
<!-- source: AskUserQuestion answer of 2026-12-01 on the chain two-drain test. 018.011 carries it as a post-merge follow-up -->

Question:
```text
The chain two-drain test (011's chain.vitest.ts) failed 3 of today's locked npm runs. A probe found a test defect, not a product bug. It runs 8 rounds and deletes about 2,700 temp files in one synchronous cleanup hook, which takes over 10 s when other processes flush to disk. Deleting after each round fixes that (5 of 5 under load), but the case then takes up to 108 s of its 120 s budget under heavy load. Its followers also keep spinning when the case is aborted. How should it be fixed?
```

Options:
```text
011 follow-up, keep 8 rounds (Recommended) | 011 follow-up, cut to 4 rounds | Leave it to 019's build
```

Answer:
```text
011 follow-up, keep 8 rounds (Recommended)
```

### Q057
<!-- source: operator request of 2026-12-01, passed in the coordinator's task message while the operator was asleep. No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request. 016-improvement-research/006-terminal-ux-research carries it -->

Question:
```text
Request: an extra DeepSeek Flash and Opus medium research run on bringing the terminal app's UI and UX closer to Claude Code and to the best terminal UIs in the context repos and online. Where does it live, how is it split and who reviews it?
```

Answer:
```text
Add extra deepseek flash / opus medium research run focusing on improving yerminal app ui ix closer to Claude code and the best context repo spps tui's and online found
```

The request came in the operator's own message, dated 2026-12-01. The operator was asleep for everything after it and said not to stop to ask, so the coordinator took three AUTO-DECISIONs, each revisable. Home: a new child 006 of 016, research only like 004 and 005, so nothing is built there. Lineages: 10 iterations on Vibe `deepseek-flash` (label `vibe`) and 5 on Opus 5.5 at `medium` through `cli-claude-code` (label `opus`). Review: one Fable 5.2 medium peer review of the ranked list, per the operator's standing order "Only review with fable from here on out", with a fix pass on REVISE and a re-check until `Final verdict: PASS`. The run ranked 28 rows, and its review ended `Final verdict: PASS` after two re-checks.

### Q058
<!-- source: operator request of 2026-12-01, passed in the coordinator's task message while the operator was asleep. No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request. 020-terminal-ux-build carries it -->

Question:
```text
Request: a phase that implements the improvements the terminal UX research of 016.006 found. Where does it live, what builds, in what order, on which executors and how is it proven?
```

Answer:
```text
+ phase dlfor improvement implementation
```

The request came in the operator's own message, dated 2026-12-01, right after the Q057 request. It is read as: add a build phase that implements the improvements that research found. The operator was asleep and said not to stop to ask, so each choice below is a coordinator AUTO-DECISION, revisable in the morning.

1. Home: a new top-level phase `020-terminal-ux-build`. 016 is read-only on the product by its D1, so the build cannot live there.
2. What builds: every `TX-` row the review passed, all 28, and none of research.md's Rejected table. Rows are grouped into build children by the files and surface they touch, in the 018 style, seven children in all. Each child's `spec.md` lists its `TX-` ids and every row lands in exactly one child.
3. Key map: the 16 rows marked `Key map: changes.` build only after the operator approves the key-map delta. The first child, `001-key-map-delta`, writes the updated `key-map.md` for 020, every changed or new key with its context, its action and the `TX-` row behind it, with a last row `| **Approved** | Unmet |`, and stops at an operator approval handoff. Children whose rows change no key wait for D2 alone, and children with key-map rows also wait for 001's approval.
4. Order (D2): 020 waits for 016 with 006 merged and for every 018 code unit merged (013, 014, 019, 016 and their follow-ups), so it never shares a file with a unit in flight. 019.003 and 020 both write the `bots-tui` crate, so they take each shared file one owner at a time, in BUILD ORCHESTRATION order, 019.003 first. 020's `spec.md` names every file both could write.
5. Executors: each build child runs on Vibe `deepseek-flash` workers with cli-pi then cli-devin as fallback, as every 018 child does. Reviews: one Fable 5.2 medium Z2 per child and narrow Fable re-reviews, the operator's standing order "Only review with fable from here on out".
6. Lifts: every lifted file keeps its MIT or Apache-2.0 notice, and `THIRD_PARTY_NOTICES.md` names each source path (build goal D5).
7. Proof: each child adds pty or snapshot tests in `bots-tui/tests/` for every behaviour it changes, and the crate gate (`cargo test --locked`, fmt and clippy) stays green through `suite-lock.sh`. A row that changes the terminal app's visible behaviour adds or updates a manual testing scenario only if the playbook validator still prints `scenarios=58` afterwards, and otherwise records the gap under Known Limitations in its child's `implementation-summary.md` and in a closing note of 020's parent `spec.md`, because 018.016's sweep has run before 020 starts (PD-13). The playbook count does not change.

The coordinator took further choices while planning, recorded in 020's children and equally revisable. No file-disjoint grouping of four to seven children exists, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15, so the children write the crate one at a time in number order, after 019.003 on the files it names. The research left the flag names, the light palette, the lift targets and the file list source to the build plan, and 020's children fix them: `--theme` and `--mouse`, a light palette on named ANSI colours with no DarkGray, one new module per lifted file, and `git ls-files` in the start directory for the at-sign list.

The Fable 5.2 medium plan review of round 1 (`44aa930a6cd`, revise) found twelve defects. The coordinator settled them as plan decisions PD-14 to PD-22, listed with PD-1 to PD-13 in the one PD table of 020's `spec.md` and equally revisable: each Codex lift is an adapted port pinned to commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` with no new dependency, TX-21's compare is a `measure.mjs` report step, 020's crate children wait for 019.003 closed as a whole unit unless the operator approves no 019 row or 019.003's approved rows name no crate file, a struck delta row does not build, Mono comes before `--theme`, the at-sign list runs `git ls-files` once per open with a two-second limit, `print` updates 004's menu test, TX-07 keeps 019.003's idle tick and every review check accepts only Fable.

### Q059
<!-- source: AskUserQuestion answer of 2026-12-01 on the 019.001 research workspace. 019-performance-audit/001-measure-and-audit carries it -->

Question:
```text
Question text not preserved in this record. The answer below is verbatim, recorded in the coordinator ledger at .skilled/skills/.state/openbot-build/ledger.md.
```

Options:
```text
Create a git worktree (Recommended) | Work on current branch
```

Answer:
```text
Create a git worktree (Recommended)
```

### Q060
<!-- source: AskUserQuestion answer of 2026-12-01 on deleting the remote branches other than main and system-skilled-bots. Only the chosen option was preserved. No packet carries it -->

Question:
```text
Question text not preserved in this record. The answer below is verbatim, recorded in the coordinator ledger at .skilled/skills/.state/openbot-build/ledger.md.
```

Options:
```text
Delete all 3 (Recommended)
```

Answer:
```text
Delete all 3 (Recommended)
```

### Q061
<!-- source: AskUserQuestion answer of 2026-12-01 on grants for kind other. Only the chosen option was preserved. 018-improvements-build/013-grants-and-skills ADR-001 carries it -->

Question:
```text
Question text not preserved in this record. The answer below is verbatim, recorded in the coordinator ledger at .skilled/skills/.state/openbot-build/ledger.md.
```

Options:
```text
Refuse grants on 'other'
```

Answer:
```text
Refuse grants on 'other'
```

### Q062
<!-- source: AskUserQuestion answer of 2026-12-01 on how many kinds a granted question may match. Only the chosen option was preserved. 013 ADR-001 carries it -->

Question:
```text
Question text not preserved in this record. The answer below is verbatim, recorded in the coordinator ledger at .skilled/skills/.state/openbot-build/ledger.md.
```

Options:
```text
Exactly one kind (Recommended)
```

Answer:
```text
Exactly one kind (Recommended)
```

### Q063
<!-- source: AskUserQuestion answer of 2026-12-01 on the words order, transfer, charge, upgrade and release. Only the chosen option was preserved. 013 ADR-001 carries it -->

Question:
```text
Question text not preserved in this record. The answer below is verbatim, recorded in the coordinator ledger at .skilled/skills/.state/openbot-build/ledger.md.
```

Options:
```text
Exclude them from grants (Recommended)
```

Answer:
```text
Exclude them from grants (Recommended)
```

### Q064
<!-- source: AskUserQuestion answer of 2026-12-01 at about 21:20 on the grant word-form gap. 013 ADR-001 carries it -->

Question:
```text
Grants (unit 018.013): a pay grant still approves 'Pay the invoice and proceed with deletion of the customer account?', because 'deletion' is a form the word list misses. The fix adds noun forms (deletion, removal, erasure), doubled consonants (transferring), y→ied (replied) and irregular pasts (paid, sent, bought). That narrows the gap, but any word outside the lists can still slip through. How should 013 close?
```

Options:
```text
Fix, accept the rest (Recommended) | Fix, treat it as P1 | Grants: declared kind only
```

Answer:
```text
Fix, treat it as P1
```

The coordinator then ended the open-set chase with an exact "Definition of a form" in 013 ADR-001. That definition is a coordinator AUTO-DECISION, not an operator answer.

### Q065
<!-- source: AskUserQuestion answer of 2026-12-02 at 06:05 on the last grant gap. 013 ADR-001 and USER-GUIDE.md section 4.3 carry it -->

Question:
```text
018.013 grants passed round 8 against an exact definition of a form: 15 prefixes, the stem rule, the endings, the phrase gap and two word lists. An independent implementation agreed with the code on 850,016 inputs. One gap remains, and no word list can close it: a second action named by a word that is in no list at all. Under a send grant, these are still answered today: renew, deploy, merge, rotate the secrets, log in as, reship. You refused to accept this as a residual earlier. How should 013 close?
```

Options:
```text
Accept it, documented (Recommended) | Declared kind only | Grants off by default
```

Answer:
```text
Accept it, documented (Recommended)
```

### Q066
<!-- source: AskUserQuestion answer of 2026-12-02 at about 08:00 on the 019.002 reviewer. 019.002 goal D4 carries it -->

Question:
```text
Phase 019.002 (the RAM/CPU ranking) has a goal that requires a fresh Opus 5.5 high reviewer to check the Fable-written ranking (its D4 and criterion 4). Your standing order is "Only review with fable from here on out". Which reviewer should 019.002 use?
```

Options:
```text
Fable medium, amend goal (Recommended) | Keep Opus high here | Fable high, amend goal
```

Answer:
```text
Fable medium, amend goal (Recommended)
```

### Q067
<!-- source: AskUserQuestion answer of 2026-12-02 on the finished worktrees -->

Question:
```text
Eight finished worktrees are fully merged and clean: 626, 627, 632, 633, 634, 635, 636 and 637. Removing them also deletes their gitignored worker run logs (about 980 MB in total) plus the research working files in 635 and 636. Nothing else holds a copy of those. What should happen to them at final close?
```

Options:
```text
Archive, then remove (Recommended) | Remove, no archive | Keep them for now
```

Answer:
```text
Archive, then remove (Recommended)
```

### Q068
<!-- source: AskUserQuestion answer of 2026-12-02 on the old advisor leftover -->

Question:
```text
549 still holds an untracked, gitignored leftover of the old advisor at `.skilled/skills/system-skill-advisor/` (2.9 MB, only `runtime/` with `dist/` and `database/`). The advisor was renamed to `system-skilled-advisor`, so nothing tracked points at it. Delete it?
```

Options:
```text
Delete it (Recommended) | Keep it
```

Answer:
```text
Delete it (Recommended)
```

### Q069
<!-- source: AskUserQuestion answer of 2026-12-02 on the items outside 018.016 -->

Question:
```text
Three items carried for the guide refresh fall outside 018.016's goal, which lets it write only the two guides, the inventory file and its own folder. They are the `cli-ui.vitest.ts` test-isolation fix, nine decision-record warnings in the parent and 013's review intro paragraphs. How should they land?
```

Options:
```text
Separate small follow-up (Recommended) | Amend 018.016's goal | Coordinator fixes on 549
```

Answer:
```text
Coordinator fixes on 549
```

### Q070
<!-- source: AskUserQuestion answer of 2026-12-02 on the screen-capture spec folder. 008 spec.md D1 carries it -->

Question:
```text
Where should the screenshot work be documented? Adding a top-level phase to 003-openbot-parity-build would break the goal's count of 20 phases, and adding a child to 018 would break its count of 19.
```

Options:
```text
B) New packet 004 (Recommended) | C) Child 008 of 020 | A) Existing 003-terminal-screen | D) Skip docs
```

Answer:
```text
C) Child 008 of 020
```

### Q071
<!-- source: AskUserQuestion answer of 2026-12-02 on the capture timing. 008 spec.md D1 carries it -->

Question:
```text
The 020 build will change the screen: its key map, a help overlay, markdown replies and history search. When should the screenshots be taken?
```

Options:
```text
Now, and again after 020 (Recommended) | Now only | After 020 only
```

Answer:
```text
Now, and again after 020 (Recommended)
```

### Q072
<!-- source: AskUserQuestion answer of 2026-12-02 on the capture method. 008 spec.md D3 carries it -->

Question:
```text
How should the screens be captured? Computer use drives a real Terminal window on your desktop. Emulation runs the real `bots-ui` binary in a headless terminal (tmux) on fixture data in a temporary state root, then renders each screen to PNG.
```

Options:
```text
Emulation via tmux (Recommended) | Computer use | Both
```

Answer:
```text
Both
```

### Q073
<!-- source: AskUserQuestion answer of 2026-12-02 on the real-window method. 008 spec.md D3 and D9 carry it -->

Question:
```text
Computer-use tools are not connected in this Claude Code session. For the real-window part of "Both", which should I do?
```

Options:
```text
screencapture fallback (Recommended) | Emulation only for now | I'll enable computer use
```

Answer:
```text
screencapture fallback (Recommended)
```

### Q074
<!-- source: AskUserQuestion answer of 2026-12-02 on the 020.008 workspace. Worktree 638 carries it -->

Question:
```text
The 020.008 screen-captures child needs a git workspace: a plan amendment to 020 (a new child folder, phase map and orchestration row), then the capture script and the before set. Where should that work happen?
```

Options:
```text
A) Create a git worktree (Recommended) | B) Work on current branch
```

Answer:
```text
A) Create a git worktree (Recommended)
```

### Q075
<!-- source: AskUserQuestion answer of 2026-12-02 on the visual fix. 020.009 spec.md D1 carries it -->

Question:
```text
The planned 020 terminal UX build is mostly behavior (keys, search, notifications, composer). Only 020.005 changes the look, with markdown, a --theme flag and code colouring. Nothing targets layout, framing, palette, header, tab bar or footer design. How should the 'looks pretty bad' problem be handled?
```

Options:
```text
Add a visual redesign child (Recommended) | Fold it into 020.005 | Keep 020 as planned
```

Answer:
```text
Add a visual redesign child (Recommended)
```

### Q076
<!-- source: AskUserQuestion answer of 2026-12-02 on the worst parts, a multi-select with all four ticked. 020.009 spec.md D1 carries it -->

Question:
```text
Which parts look worst to you? This scopes the redesign. Pick all that apply.
```

Options:
```text
Layout and empty space | Header and tab bar | Footer and key hints | Colour, borders and framing
```

Answer:
```text
Layout and empty space, Header and tab bar, Footer and key hints, Colour, borders and framing
```

### Q077
<!-- source: AskUserQuestion answer of 2026-12-02 on the build order. 020.009 spec.md D3 carries it -->

Question:
```text
The visual redesign touches the same view files as 020.002 to 020.007 (panes, header, tabs, footer, theme). Its design spec can be written now. Where should its build go in the one-at-a-time crate order?
```

Options:
```text
First, after 019.003 (Recommended) | Last, after 020.007 | Right after 020.005
```

Answer:
```text
First, after 019.003 (Recommended)
```

### Q078
<!-- source: AskUserQuestion answer of 2026-12-02 on the 020.009 workspace. Worktree 639 carries it -->

Question:
```text
The redesign child (020.009) needs a git workspace for its plan and design spec, and later its build. Where should that work happen?
```

Options:
```text
A) Create a git worktree (Recommended) | B) Work on current branch
```

Answer:
```text
A) Create a git worktree (Recommended)
```

### Q079
<!-- source: claude:78d373de-0ebd-4af2-8c66-14b19bc02b52:toolu_01WyZE7sPt2TZiU8GoFgChm2:0. Answered 2026-12-02T12:36:39Z, 13:36 local -->

Question:
```text
The screenshot harness's real-window runs wrote 15 lines into your ~/.zsh_history, each of the form `/tmp/bc.XXXX/window-bots-cap-….command ; exit;`. The harness is being fixed so it writes none. Should I remove those 15 lines from your history file?
```

Options:
```text
Remove them (Recommended)
Leave them
```

Answer:
```text
Remove them (Recommended)
```

### Q080
<!-- source: claude:34ea20a1-c9e4-4960-9d1e-0364d001e453:toolu_01NjFD4bx2Fo4WRQv2uFVKmP:0. Answered 2026-12-02T13:04:25Z, 14:04 local -->

Question:
```text
Earlier screenshot runs left 163 'bots-cap' command lines in Terminal's per-session history files under ~/.zsh_sessions/ (43 .historynew files and 15 .history files), plus 7 new empty .historynew files from the latest run. A restored Terminal tab could show them in its up-arrow history. ~/.zsh_history itself is clean (0). What should I do with them?
```

Options:
```text
Remove them (Recommended)
Leave them
```

Answer:
```text
Remove them (Recommended)
```

### Q081
<!-- source: AskUserQuestion answer of 2026-12-02 on the performance rows 019.003 builds. 019.002 research.md carries it -->

Question 1:
```text
Performance rows, part 1 of 4. The ranking of the performance audit passed its Fable review. Which of these four top rows should 019.003 build? PF-01 and PF-02 are small changes, PF-03 and PF-05 are medium. Nothing ticked means none of them.
```

Options 1:
```text
PF-01 screen exits (Recommended) | PF-02 cap test suite (Recommended) | PF-03 load less (Recommended) | PF-05 ship plain JavaScript
```

Answer 1:
```text
PF-01 screen exits (Recommended), PF-02 cap test suite (Recommended), PF-03 load less (Recommended)
```

Question 2:
```text
Performance rows, part 2 of 4. Which of these three High value, medium cost rows should 019.003 build?
```

Options 2:
```text
PF-11 split test file (Recommended) | PF-04 lighter listeners (Recommended) | PF-06 fewer screen reads (Recommended)
```

Answer 2:
```text
PF-11 split test file (Recommended), PF-04 lighter listeners (Recommended), PF-06 fewer screen reads (Recommended)
```

Question 3:
```text
Performance rows, part 3 of 4. Which of these three Low value, small rows should 019.003 build? I recommend leaving all three out, because each gain is tiny.
```

Options 3:
```text
PF-12 one screen timer | PF-15 test sleeps | PF-13 slower poll
```

Answer 3:
```text
PF-12 one screen timer, PF-15 test sleeps, PF-13 slower poll
```

Question 4:
```text
Performance rows, part 4 of 4. Which of these three Low value, medium cost rows should 019.003 build? I recommend none. PF-07 and PF-09 have no case in the baseline, so ticking either also approves a small change to 019.003's rule D3 first.
```

Options 4:
```text
PF-08 early drain exit | PF-07 bound status read | PF-09 read vault once
```

Answer 4:
```text
PF-08 early drain exit, PF-07 bound status read, PF-09 read vault once
```

### Q082
<!-- source: AskUserQuestion answer of 2026-12-03 at 06:03 on the 020.009 approval, sent with the eight before and after pairs. The coordinator recorded the question by its heading only, so the heading stands as the question -->

Question:
```text
020.009 approval.
```

Options:
```text
Approve (Recommended) | Approve, fold guard in | Not yet
```

Answer:
```text
Approve, fold guard in
```

### Q083
<!-- source: AskUserQuestion answer of 2026-12-03 at 06:03 on the 020.010 approval. The coordinator recorded the question by its heading only, so the heading stands as the question -->

Question:
```text
020.010 approval.
```

Options:
```text
Approve, Rust sheet (Recommended) | Approve, JSON style file | Not yet
```

Answer:
```text
Approve, Rust sheet (Recommended)
```

### Q084
<!-- source: AskUserQuestion answer of 2026-12-03 at 06:03 on the build order. The coordinator recorded the question by its heading only, so the heading stands as the question -->

Question:
```text
Build order.
```

Options:
```text
010 cut 1 first (Recommended) | 009 build first
```

Answer:
```text
010 cut 1 first (Recommended)
```

### Q085
<!-- source: AskUserQuestion answer of 2026-12-03 at 06:03 on the place of 020.010 cut 2. The coordinator recorded the question by its heading only, so the heading stands as the question -->

Question:
```text
Cut 2.
```

Options:
```text
After 020.007 (Recommended) | Straight after 020.009
```

Answer:
```text
After 020.007 (Recommended)
```

### Q086
<!-- source: AskUserQuestion answer of 2026-12-03 at about 08:30 on question 1 of the 020.001 key-map delta approval, headed `Typing keys`. The coordinator asked the question of `001-key-map-delta/design/approval-question.md` as written, so its text stands as the question -->

Question:
```text
Approve the typing rows of the key-map delta? TX-02 readline keys (`Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F`, `Alt+D`). TX-05 `Ctrl+R` history search. TX-06 `Enter` queues one line while a reply is out. TX-11 `Shift+Enter` and `Alt+Enter` add a line feed where the terminal reports the modifier. Where it does not they send the draft: `Shift+Enter` in macOS Terminal and in tmux without `extended-keys`, and `Alt+Enter` in a terminal that does not send Option as Meta. A backslash then `Enter` adds a line in every terminal, and `Ctrl+J` stays a new-line key. TX-13 `Ctrl+S` draft stash. TX-15 `Ctrl+G` external editor. TX-27 `Backspace` removes a whole paste chip. TX-28 `@` at a word start opens a file list. PH-03 a draft guard: `Up` and `Down` walk the message history only in an empty composer or an unedited recalled line, so a drag on the phone never replaces typed text. To strike only some rows, choose `Other` and name their ids.
```

Options:
```text
Approve | Strike
```

Answer:
```text
Approve
```

### Q087
<!-- source: AskUserQuestion answer of 2026-12-03 at about 08:30 on question 2 of the 020.001 key-map delta approval, headed `Reading keys`. The coordinator asked the question of `001-key-map-delta/design/approval-question.md` as written, so its text stands as the question -->

Question:
```text
Approve the reading rows? TX-12 `Home` and `End` jump to the first and the newest message on the Chat tab. TX-16 `Ctrl+F` transcript search with `n` and `N`. TX-17 `Alt+T` theme list with live preview. TX-18 `Ctrl+O` full-screen transcript viewer. TX-19 `Alt+H` toggles code highlighting. K1: if TX-16 and the TX-24 row of question 3 both build, which `Esc` acts first on the Chat tab when search results are open after a drill? The first option closes the search first and the second returns to the drill origin first. To strike only some rows, choose `Other`, name their ids and say which `Esc` goes first.
```

Options:
```text
Approve, search Esc first | Approve, drill Esc first | Strike
```

Answer:
```text
Approve, search Esc first
```

### Q088
<!-- source: AskUserQuestion answer of 2026-12-03 at about 08:30 on question 3 of the 020.001 key-map delta approval, headed `Navigation`. The coordinator asked the question of `001-key-map-delta/design/approval-question.md` as written, so its text stands as the question -->

Question:
```text
Approve the navigation rows? PH-01 `Tab` and `Shift+Tab` switch tabs, so the phone switches in 2 taps instead of 5. TX-03 `d` opens a row's detail over the body below 120 columns, and `d` or `Esc` closes it. TX-24 `Esc` returns to the tab and row a drill left. TX-26 under the `--mouse` flag the wheel scrolls and a click selects a tab or a row. On the phone the flag costs the tap that opens the keyboard. To strike only some rows, choose `Other` and name their ids.
```

Options:
```text
Approve | Strike
```

Answer:
```text
Approve
```

### Q089
<!-- source: AskUserQuestion answer of 2026-12-03 at about 08:30 on question 4 of the 020.001 key-map delta approval, headed `Footer`. The coordinator asked the question of `001-key-map-delta/design/approval-question.md` as written, so its text stands as the question -->

Question:
```text
Approve the footer rows? PH-02 new label tiers, so at 46 columns `Enter open`, `Enter type`, `n deny` and `y approve once` stay drawn. PH-05 (OX-13) `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` move to the help panel, so line 1 of Activity reads `Alt+1..4 tabs · Tab cycle · ↑↓ jk select`. Decided in the design and shown here: `Ctrl+C` stays unbound in the new modes, where `Esc` closes (K2). A prompt keeps opening with no chosen reply (PH-04, ADR-006), so a double tap on `Enter` cannot approve and the first reply stays 2 taps. The second option reopens that decision. To strike only PH-02 or only PH-05, choose `Other`, name it and say whether a prompt opens on its first reply.
```

Options:
```text
Approve | Approve, open on first reply | Strike
```

Answer:
```text
Approve
```

### Q090
<!-- source: the operator's request of 2026-12-03 and the AskUserQuestion answer on the 020.008 split workspace, both as the coordinator's task file records them. The task file gives the request and the answer verbatim and the reading in the coordinator's words, so the question below is that reading and not a copy of the question as shown. Worktree 645 carries it -->

Request:
```text
Screenshots should be split into mobile vs desktop subfolders
```

Question:
```text
Every set under .skilled/skills/system-skilled-bots/assets/screenshots/ gets desktop/ and mobile/ subfolders. The 94 current captures, all of them desktop, move to terminal-screen/desktop/emulated/ and terminal-screen/desktop/window/. 020.009's phone-size after shots fill terminal-screen/mobile/. 020.010's component gallery follows the same split. The live docs of 008, 009, 010 and the 020 parent that name those paths are updated. Research and review logs keep their old paths, because they record history. Where should that work happen?
```

Answer:
```text
A) Create a git worktree (Recommended)
```

### Q091
<!-- source: claude:97901a40-0ce7-4c18-9adc-01a9d40dd9f8:toolu_01YRrAvcRyf8jRvhpHNXxGzg:0 -->

Question:
```text
In the 020.009 redesign, VR-02 makes the screen body two rows taller, so PageDown and PageUp now move two rows further per page. No key binding changes. But one test inside src/keys.rs pins the old page distance, and the unit's 'no key change' rule (D2, REQ-009) forbids any edit to src/keys.rs. How should the build go on?
```

Options:
```text
Update the one test (Recommended)
Keep the old page size
Pause the build
```

Answer:
```text
Update the one test (Recommended)
```

### Q092
<!-- source: claude:34ea20a1-c9e4-4960-9d1e-0364d001e453:toolu_01RDztSsnkuBNCJPeJYzsDCB:0. Answered 2026-12-02T15:07:57Z, 16:07 local, under Other. The follow-up line was queued in the same session at 15:08:04Z -->

Question:
```text
Do you approve this redesign of the bots-ui terminal app for building? The images I just sent show before (left) and after (right) for 8 screens: Activity, Inbox detail, Routines, Chat, approval overlay, first run, the 24x8 floor and the help panel. Design review passed; the reviewer's note: cleaner, but on a large terminal with little data the empty space is mostly unchanged.
```

Options:
```text
Approve (Recommended)
Approve with changes
Rework the design
```

Answer:
```text
Can we have it look more like ORCA.dev the current clli app were wroking in
```

Follow-up, typed by the operator right after:
```text
Also take not of their mobile cli app
```

### Q093
<!-- source: claude:34ea20a1-c9e4-4960-9d1e-0364d001e453:toolu_01AW8GLuKnS4N3RW4XpySc2p:0. Answered 2026-12-02T15:16:23Z, 16:16 local, under Other. The request before it was queued in the same session at 15:08:38Z -->

Question:
```text
Run a deep research loop on "How Orca (stablyai/orca, MIT, desktop and mobile app) looks and behaves, and which of it should shape the bots-ui terminal redesign"? Spec folder: 020-terminal-ux-build/009-visual-redesign (this session's packet). You named four executors and no iteration count, so the default of 10 each applies, and a lineage stops earlier when it converges. Type a number under Other to change the count.
```

Options:
```text
A) Run it (Recommended)
B) Step through setup
C) No loop, one pass
```

Answer:
```text
expanded research mode, and not only how orca looks but also finding further ui/ux improvements by researching / finding terminal cli apps, preferably openbot style termina lapps
```

The request that started it, typed by the operator:
```text
do deep research on it using luna xhigh fast cli codex, deepseek flash max cli vibe, SWE 2 cli devin, opus medium
```

### Q094
<!-- source: claude:34ea20a1-c9e4-4960-9d1e-0364d001e453:toolu_01Y2tt846VCEV1xHRcMN4w2z:0. Answered 2026-12-02T15:23:14Z, 16:23 local -->

Question:
```text
How should the Opus medium lineage of the Orca and terminal-app research run? The runner normally refuses a Claude lineage started from inside Claude Code (recursion guard). The other three lineages (Luna xhigh fast, DeepSeek Flash max, SWE-2 Max) start either way, in expansive mode with 10 iterations each and the wider topic you described.
```

Options:
```text
Allow the switch (Recommended)
Opus writes the synthesis
Leave Opus out
```

Answer:
```text
Allow the switch (Recommended)
```

### Q095
<!-- source: claude:998c59e0-2249-4d34-be55-921a3694e1eb, the typed message of 2026-12-02T17:42:17Z (18:42 local) and the line queued at 17:42:29Z. No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: download Orca's open-source desktop and mobile app into the context repos, and use literal UI and UX parts of it, including Orca bots.
```

Answer:
```text
yo orca is opensource we should download the opensource desktop and mobile app and place in context
and use literal ui/ux parts of it, including orca bots
```

### Q096
<!-- source: claude:998c59e0-2249-4d34-be55-921a3694e1eb, the typed message of 2026-12-02T17:49:26Z (18:49 local) and the lines queued at 17:49:45Z and 17:50:00Z. No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: which Claude sub-agents may this session and the next ones use?
```

Answer:
```text
btw never use claude opus max, extra high or high in this session as sub agents
only opus medium or fable medium sub-agents are allowed, mainly opus medium. fable only for improtant review
also next sessions if handing over
```

### Q097
<!-- source: claude:998c59e0-2249-4d34-be55-921a3694e1eb, the typed message of 2026-12-02T17:59:29Z (18:59 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: which workers carry implementation and context-heavy work?
```

Answer:
```text
We still prefer deepseek flash max agent swarm for most implementation and context heavy work
```

### Q098
<!-- source: claude:998c59e0-2249-4d34-be55-921a3694e1eb, the typed message of 2026-12-02T18:17:19Z (19:17 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: where must the terminal app work besides a desktop terminal?
```

Answer:
```text
Our app should also work seamlessly when opened as terminal in orca mobile app
```

### Q099
<!-- source: claude:d1135d11-a942-4fbd-9668-8958cae4a492, the typed messages of 2026-12-02T21:20:31Z and 21:20:32Z (22:20 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: where are the app screenshots kept, and was anything from the last session missed?
```

Answer:
```text
Be sure we save the app screenshots inside skill folder and gnot just some spec scratch
Check last session conversation end part so you
Know what i asked
```

### Q100
<!-- source: claude:d1135d11-a942-4fbd-9668-8958cae4a492, the typed message of 2026-12-02T22:20:54Z (23:20 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: how does the build go on while the operator sleeps?
```

Answer:
```text
Im going to sleep untill 06;00 comtinue autonomously and dont stop waiting for me answering questions
```

### Q101
<!-- source: claude:d1135d11-a942-4fbd-9668-8958cae4a492, the typed message of 2026-12-02T22:26:19Z (23:26 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: make the terminal app easy to style, with a component library and a clear file, folder and component architecture.
```

Answer:
```text
Ps we need it easy to style the html / css of our terminal app, and also have proper component library of visual components used in terminal app

If html / css is not
Literally relevant still create dedicated phase that researchs and optimizes that as much as possible also really clear file names, folder structure and component / logic architecture
```

### Q102
<!-- source: claude:97901a40-0ce7-4c18-9adc-01a9d40dd9f8:toolu_01MuFusrpfPz3fkZGetZQHYJ:0. Answered 2026-12-03T16:01:40Z, 17:01 local -->

Question:
```text
Start the final-close doc work now, alongside the 020.009 build? It would fix the Draft/Pending statuses of phases 001–016 and 018, add the owed decision rows and close the 10 old handoff notes. It touches only spec docs and state files, and leaves the epic map's row 20 and phase 020 alone. The crate units stay one at a time.
```

Options:
```text
Start doc lane now (Recommended)
Keep it serial
Also more crate workers
```

Answer:
```text
Also more crate workers
```

### Q103
<!-- source: claude:4bbb8bb4-6332-4bcc-81a1-32e0a4be5b8f:toolu_01PF8kbSHWpndzL51jfhaP6L:0. Answered 2026-12-02T19:47:59Z, 20:47 local. Two questions in one call; the first was answered under Other -->

Question:
```text
The new terminal look (020.009) is ready to approve: a bots sidebar from 132 columns, a bot page card, one top bar, bottom-docked approvals, Orca's colours and words, and layouts for the Orca phone terminal. I sent three before/after images; all 53 pairs are in /Users/michelkerkmeester/worktrees/public/639-openbot-020-009-visual-redesign/specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/compare.html. The Fable review passed. Known weak points: phone tab switching takes 3 to 5 taps until the key map unit (020.001), and outside Activity the sidebar shows each bot's last result rather than who is working. Approve this design for the build?
```

Options:
```text
Approve (Recommended)
Approve with changes
Not yet
```

Answer:
```text
Make sure all screenshots are recaptured and we first do 10 iters of deep review using luna max fast and swe 2 max cli devin and cli codex
```

Question:
```text
The first-run page can show one of Orca's MIT-licensed mascot portraits beside the setup steps (image 3, frame M29, build row VR-18). It is optional. Include it?
```

Options:
```text
Leave it out (Recommended)
Include it
```

Answer:
```text
Leave it out (Recommended)
```

### Q104
<!-- source: claude:4bbb8bb4-6332-4bcc-81a1-32e0a4be5b8f, the typed message of 2026-12-02T21:17:15Z (22:17 local). No AskUserQuestion was asked, so no option list exists. The question below paraphrases the request -->

Question:
```text
Request: how close to Claude Code do the type and conversation text of the redesign come?
```

Answer:
```text
Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded
```

### Q105

Question:
```text
How should the 020.009 build reach system-skilled-bots more often? Today its rows merge only once, after the Fable review. The 020 rule says each child is reviewed before it merges.
```

Options:
```text
Merge each wave, review after (Recommended) | Keep review-first merging | Merge every single row
```

Answer:
```text
Merge each wave, review after (Recommended)
```

### Q108

Questions and answers:
```text
Where should the new research phase live? -> 020.011 child (Recommended)
How should the research run? -> DeepSeek x12 + Fable synth (Recommended)
What should the phase deliver? -> Research, design and build
Where should the new 020.011 desktop-grade look phase be worked? -> A) Create a git worktree (Recommended)
```

sk-git cut worktree 646 (`worktrees/646-openbot-020-011-desktop-grade-look`) at `115075a478c`.

### Q109

Question:
```text
Should the bots-tui crate move inside the skill folder? It sits in .skilled/crates/ because the skill hub root doesn't allow a crates folder, and so cargo's gigabyte target/ folder stays out of what the skill tools walk. A move touches 251 references in 39 files and goal criterion 6.
```

Options:
```text
Move last, under runtime/ (Recommended) | Keep it in .skilled/crates | Move last, new crates/ folder
```

Answer:
```text
Move last, under runtime/ (Recommended)
```

### Q118
Questions and answers:
```text
#27 list row click (holds 020.004 AC-006 and AC-011) -> Build it in 020.004 (Recommended)
#26 Chat tab d from the approved key map -> Build in 020.004 (Recommended)
#28 d detail threshold, 100 or 120 columns -> Keep 100 (Recommended)
#21 status line when done and failed finish together -> Lead with the failure (Recommended)
```
### Q119
Questions and answers:
```text
#29 quiet-text greys above 16 colours -> Keep the greys (Recommended)
#30 Esc in the theme list -> Restore the opening theme (Recommended)
```
### Q120
Question and answer:
```text
020.007 TX-15 lift source (Codex external_editor.rs at 7fbe0a8) -> Allow one read-only fetch (Recommended)
```
### Q121 to Q124
Questions and answers:
```text
#31 hold a failure for its full 5 s -> Hold the failure 5 s (Recommended)
Clickable controls -> Footer key hints, Menus and lists, Ask choices, Chat controls
Mouse default -> On by default, --no-mouse (Recommended)
Click work placement -> Reopen 020.004 (Recommended)
Start-up -> Chat first + welcome (Recommended)
Start-up placement -> With the mouse round in 020.004 (Recommended)
Fable web read -> Allow read-only web (Recommended)
```
### Q125
Questions and answers:
```text
Chat input in loading and failed states -> Always draw the input (Recommended)
Which bots the app shows -> Only this repository's (Recommended)
Welcome block fill -> Text now, fill in 011 (Recommended)
Typing footer -> Shorten to one line (Recommended)
```
### Q126
Question and answer:
```text
#32 panels on a short body and the chat input -> Input stays, panel shrinks (Recommended)
```
### Q127
Question and answer:
```text
Reviewer after no more Fable -> Opus medium reviews (Recommended)
```
### Q128
Questions and answers:
```text
#34 digits while the input has focus -> Typing always types (Recommended)
#34 which bot Chat opens on -> Record and reuse last bot (Recommended)
#33 text-selection modifier per terminal -> One read-only docs check (Recommended)
```
### Q129
Question and answer:
```text
Claude Code's in-app selection set -> Add it, in 020.004 (Recommended)
```
### Q130
Questions and answers:
```text
Where the UI/UX scenarios live -> Add to skill playbook, amend goal
What conversations means -> Chat conversation scenarios (Recommended), Fixture conversations, Live bot conversations
```
### Q131
Questions and answers:
```text
#35 queued line taken back into the draft -> Keep as typed (Recommended)
#36 tab click while the composer has focus -> Switch, keep draft (Recommended)
```
### Q132
Question and answer:
```text
@ file list cap before or after narrowing -> Cap the matches (Recommended)
```
### Q133
Instruction (chat):
```text
Increase parallelism if possible with deepseeks
```
### Q134
Instruction and answers:
```text
Btw i still see a crated folder inside skilled Instead of inside the skill
Where the reference repo review records findings -> C) New child of 004 (Recommended)
When the crate moves -> Right after 011 review (Recommended)
```
### Q135
Instruction (chat):
```text
ask fresh fable 5.2 high to review it too and give final recommendations split into Logic, Terminal App UX, Termianl App visual UI, and 'other' not fitting these categories
```
### Q136
Question and answer:
```text
AC-011 real-window check -> Confirm the waiver (Recommended)
```
### Q137
Question and answer:
```text
008 real-window shots -> Waive them (Recommended)
```
<!-- /ANCHOR:operator-answers-verbatim -->
