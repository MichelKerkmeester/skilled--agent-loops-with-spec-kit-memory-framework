---
title: "Goal: Phase 19.3: improvements-build"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "improvements build goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-003-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 19.3: improvements-build

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the RAM and CPU rows the operator approved from the 002 ranking, each with its own test and each shown better than 002's re-measure past the noise margin by the same harness case, with 001's baseline kept beside it, as child 003 of phase 19.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It opens only after 002 closes with `Final verdict: PASS` and an `Approved rows:` line, and after 018.012, 018.013, 018.014, 018.019 and the 018.009 follow-up have merged, so it shares no file with a unit in flight. This timing is the coordinator's reading of Q054. |
| D2 | It builds only the rows on 002's `Approved rows:` line. `Approved rows: none` closes it through `ADR-001` with its row-bound acceptance rows `Waived`. |
| D3 | Each row's gain is shown against 001's baseline and 002's re-measure with the same harness case, at least 3 runs, and its Verdict reads `better` only when the after median beats the re-measure median in the metric's direction by more than the larger max-minus-min spread of the two sets, at 1-minute loads within 2.0 of each other. When the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head in a detached worktree beside the after run, and records both under `### Verdicts`. The re-run is the command sequence `tasks.md` T004 spells out: a detached worktree of 002's recorded head with every ignored `node_modules` folder linked, for a screen case the release build under the lock, `rerun-n` there and `after-n` here back to back, both reported, then the worktree removed. If the two loads still differ by more than 2.0 after a second attempt, that row's Verdict reads `waived` in the Approved rows table and under `### Verdicts`, against an ADR in `decision-record.md` that names its id and records both loads. ADR-001 to ADR-003 amend it. |
| D4 | No test or measurement calls the real `launchctl`, `brew`, network or keychain. Every full suite, soak and release build runs through `suite-lock.sh`. |
| D5 | Vibe `deepseek-flash` workers build it, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D6 | One Fable 5.2 medium review reads the phase diff before merge, or Opus 5.5 high when Fable is out (Q049). A changed connection updates the architecture map in the same commit. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `rg -c '^\| PF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md` prints the same number as `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){6} (better|waived) \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md` and as `rg '^Approved rows: ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md | rg -o 'PF-[0-9]{2}' | rg -c .`.
- [x] `for r in $(rg -o -r '$1' '^\| (PF-[0-9]{2}) ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md); do rg -q -e "describe\\('$r " -e "fn pf_${r#PF-}_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || rg -q "^## ADR-[0-9]{3}: $r is reverted\$" specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/decision-record.md || echo "no test for $r"; done` prints nothing.
- [x] `bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD/.skilled/skills/system-skilled-bots/runtime" npm test && (cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck) && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [x] `bash -c 'W=$(mktemp -d) && mkdir -p $W/home $W/state $W/root && git init -q $W/repo && git -C $W/repo -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m seed && rg -c "^bots: child-write-refused" <(for v in "run x" drain "intake listen x" "workflow approve x" setup; do HOME=$W/home XDG_STATE_HOME=$W/state SKILLED_BOTS_STATE_ROOT=$W/root SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v --repo $W/repo </dev/null 2>&1; done)'` prints `5`.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [x] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/evidence/review.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build` prints `RESULT: PASSED` |
| Close | Done | Every criterion was run at the close on 2026-12-03. Criterion 1 prints 12, 12 and 12, criterion 2 prints nothing, criterion 3 exits 0 with 1614 npm tests and every crate binary passing, criterion 4 prints 5, criterion 5 prints PASS with scenarios=58 and violations=0, criterion 6 prints 8 and no fail row, and criterion 7 prints RESULT: PASSED with no Unmet row |

### Deviations and findings

| Item | Note |
|------|------|
| Criteria merge acceptance rows | Criterion 1 carries AC-002 and AC-004, 2 is AC-003, 3 is AC-005, 4 is AC-006, 5 is AC-007, 6 is AC-008 and 7 is AC-009. AC-001, the open gates, rides in D1, because the goal sits at its seven-criterion cap |
| No row known at plan time | Criterion 1 counts against 002's approval line, so it holds for any approved set. With `Approved rows: none` the rows close `Waived` per D2 |
| D3's verdict basis | The coordinator's amendment after review, not the operator's: a row reads `better` only against 002's re-measure past the noise margin, with 001's baseline kept beside it |
| D3's load path | The coordinator's amendment after the second review: when the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head beside the after run, so every row has a path to a verdict |
| D3 for PF-07 and PF-09 | Q081 approved the change: their cases live in a harness copy read on `4cde0025d48` and on the after head, and PF-07 ends `waived` by its stop rule. `ADR-001` |
| PF-06 scored on `treeCpuMs` | Read from the `ui-idle` jsonl lines, with `inbox` as the first argument of the refresh call. `ADR-002` |
| Further-fall bars | PF-04, PF-08, PF-11 and PF-13 are read against the leading row's own reading and PF-12 and PF-15 by their first check. `ADR-003` |
| Reviewers | T010's re-reviews run on Opus 5.5 medium by the operator rule of 2026-12-02 evening, Z2 stays Fable 5.2 medium. `ADR-004` |
| Plan | T000 to T002 done, twelve tasks T101 to T112, seeds corrected in `plan.md` |
| Waived verdict | The coordinator's ruling after the fourth review: a row whose loads still differ after a second attempt reads `waived`, so criterion 1 counts `(better\|waived)` |
| PF-15 built | The coordinator's ruling of 2026-12-03 builds the row by markers. `ADR-005` |
| PF-07 waived | The seedcheck ratio is 1.63, at most 2, so the row ends by its stop rule with no product change and its pinning test. A quiet second reading follows with T004. `ADR-006` |
| PF-08 empty check | AUTO-DECISION, operator asleep: the scheduled pass resolves the bot context again for its empty check, so it reads the folders the drain would read, and a refused context still runs the drain and keeps its refusal line |
| PF-06 command hints | AUTO-DECISION, operator asleep: the `/bots:status` argument hint and its `command-metadata.json` row stay as they are, because `--with` is the screen's read form and not one an operator types |
| PF-06 usage line | The one added usage line reaches `--help` and the usage errors, so 16 of the 109 captured calls differ by that line alone. Every JSON document and exit code is the same |
| PF-06 fixture escape | The orchestrator replaced the fixture's JSON escape by one awk pass by hand, three lines, since the shell substitution took 0.8 s per call on bash 3.2 |
| PF-11 second split | Not taken. In the `pf11` reading `installer.vitest.ts` takes 0.327 to 0.390 of each run's wall and no file passes 0.52, so it does not set the wall and T104's condition does not hold |
| Readings | T013 and T004 ran 02:20 to 07:41 on 2026-12-03 in detached worktrees of each named commit, one case at a time. Verdicts: PF-01, PF-03, PF-04, PF-06, PF-08, PF-13 and PF-15 `better`, PF-07 `waived`, PF-02, PF-09, PF-11 and PF-12 `not better`. Those four wait on the coordinator's word, since the operator approved them |
| PF-07 quiet reading | `seedcheck-2` on `4cde0025d48` gives 198 / 134 = 1.48, at most 2, so `ADR-006` stands |
| Coordinator load window | The coordinator raised the load between 06:50 and 07:02. Every case with a run in that window (`after` `npm-suite`, `cargo-suite`, `chain-file` and the first vault pair) was taken again as a back-to-back pair on `4cde0025d48` and the head |
| AUTO-DECISION, quiet seedcheck name | The second reading is named `seedcheck-2`, so its runs do not merge into the first reading's report |
| AUTO-DECISION, crate prebuild | `cargo test --no-run` runs under the lock in a fresh detached worktree before its `cargo-suite` runs, so the first run does not count a cold build |
| Docs by hand | The orchestrator wrote the readings into the docs by hand, because a worker brief carrying every number would take longer than the edits |
| Not-better rows | The operator handed PF-02, PF-09, PF-11 and PF-12 to the Z2 reviewer, whose ruling binds: PF-02 and PF-12 kept and waived, PF-09 and PF-11 reverted. `ADR-007` to `ADR-010` |
| Reverted rows and criterion 2 | The tests of PF-09 and PF-11 left with their code. Resolved by the coordinator's amendment of criterion 2 below: a row whose ADR heading reads `is reverted` counts as covered, so `ADR-008` and `ADR-009` cover PF-11 and PF-09 |
| Z2 fixes | The CLI's light loads are held by a module log test, the closure test walks the drain and listener entries, a timed-out refresh reads the inbox alone, a landed write brings the next poll in to five seconds, and the PF-12 and PF-13 tests watch the loop and the wait themselves. Each test was seen failing with its change reverted |
| Settling reading | The suite read 306099.3 before the PF-11 revert and 383135.5 after it, inside a margin of 90816.7. Resolved by the Fable Z2 ruling `PF-11 after the settling reading`: the shared Vitest results cache made `runner.vitest.ts` start 88 to 117 s late in the reverted runs, so the reading is not a wall verdict, and the revert stands on its ground that the split showed no gain. `ADR-008` |
| Real state root touched | One probe of `bots status --json` ran without a temp state root at 08:13 on 2026-12-03. It opened the real `status.sqlite`, whose content and time stayed the same, and only its folder's time moved. Every later probe and test ran in a temp world |
| Coordinator amendment, criterion 2 | Rows reverted by the operator-delegated ruling (`ADR-008`, `ADR-009`) are accepted by their ADR heading, through the alternative added to criterion 2, AC-003 and T005. A kept and waived row (PF-02, PF-12) still needs its test, since its heading reads `is kept and waived`. The amended command prints nothing |
<!-- /ANCHOR:log -->
