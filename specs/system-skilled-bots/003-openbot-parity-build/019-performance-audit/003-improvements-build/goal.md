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
    completion_pct: 0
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
| D3 | Each row's gain is shown against 001's baseline and 002's re-measure with the same harness case, at least 3 runs, and its Verdict reads `better` only when the after median beats the re-measure median in the metric's direction by more than the larger max-minus-min spread of the two sets, at 1-minute loads within 2.0 of each other. When the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head in a detached worktree beside the after run, and records both under `### Verdicts`. The re-run, with the variables `tasks.md` exports: from the repository root, `R0=$PWD; T=$(mktemp -d)/base; git worktree add --detach "$T" <002 head> && git -C "$R0" ls-files -o -i --exclude-standard --directory \| rg '(^\|/)node_modules/$' \| while read -r d; do d=${d%/}; [ -d "$T/$(dirname "$d")" ] && ln -s "$R0/$d" "$T/$d"; done`. For a screen case, `bash $L "$T" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. Then, for attempt n, `(cd "$T" && node $H/measure.mjs --case <id> --runs 3 --out "$R0/$C/scratch" --name rerun-n)` and `node $H/measure.mjs --case <id> --runs 3 --out $C/scratch --name after-n` back to back, then `node $H/measure.mjs --report --out $C/scratch` with `--name rerun-n` and with `--name after-n`. The row's Re-measure columns come from `rerun-n.md` and its After columns from `after-n.md`, and finally `git worktree remove --force "$T"`. If the two loads still differ by more than 2.0 after a second attempt, that row's AC-004 entry is Waived against an ADR that records both loads. That ADR also amends criterion 1. |
| D4 | No test or measurement calls the real `launchctl`, `brew`, network or keychain. Every full suite, soak and release build runs through `suite-lock.sh`. |
| D5 | Vibe `deepseek-flash` workers build it, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D6 | One Fable 5.2 medium review reads the phase diff before merge, or Opus 5.5 high when Fable is out (Q049). A changed connection updates the architecture map in the same commit. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `rg -c '^\| PF-[0-9]{2} \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md` prints the same number as `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){6} (better|waived) \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md` and as `rg '^Approved rows: ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/002-synthesis/research/research.md | rg -o 'PF-[0-9]{2}' | rg -c .`.
- [ ] `for r in $(rg -o -r '$1' '^\| (PF-[0-9]{2}) ' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/spec.md); do rg -q -e "describe\\('$r " -e "fn pf_${r#PF-}_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing.
- [ ] `bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD/.skilled/skills/system-skilled-bots/runtime" npm test && (cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck) && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] `bash -c 'W=$(mktemp -d) && mkdir -p $W/home $W/state $W/root && git init -q $W/repo && git -C $W/repo -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m seed && rg -c "^bots: child-write-refused" <(for v in "run x" drain "intake listen x" "workflow approve x" setup; do HOME=$W/home XDG_STATE_HOME=$W/state SKILLED_BOTS_STATE_ROOT=$W/root SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v --repo $W/repo </dev/null 2>&1; done)'` prints `5`.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/evidence/review.md` prints nothing.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build/acceptance-criteria.md` prints nothing.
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

### Deviations and findings

| Item | Note |
|------|------|
| Criteria merge acceptance rows | Criterion 1 carries AC-002 and AC-004, 2 is AC-003, 3 is AC-005, 4 is AC-006, 5 is AC-007, 6 is AC-008 and 7 is AC-009. AC-001, the open gates, rides in D1, because the goal sits at its seven-criterion cap |
| No row known at plan time | Criterion 1 counts against 002's approval line, so it holds for any approved set. With `Approved rows: none` the rows close `Waived` per D2 |
| D3's verdict basis | The coordinator's amendment after review, not the operator's: a row reads `better` only against 002's re-measure past the noise margin, with 001's baseline kept beside it |
| D3's load path | The coordinator's amendment after the second review: when the two loads differ by more than 2.0, T004 re-runs the case on 002's recorded head beside the after run, so every row has a path to a verdict |
| Waived verdict | The coordinator's ruling after the fourth review: a row whose loads still differ after a second attempt reads `waived`, so criterion 1 counts `(better\|waived)` |
<!-- /ANCHOR:log -->
