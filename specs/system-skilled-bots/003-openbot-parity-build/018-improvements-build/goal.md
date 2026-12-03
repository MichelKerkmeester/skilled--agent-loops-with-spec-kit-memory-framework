---
title: "Goal: Phase 18: improvements-build"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build"
    last_updated_at: "2026-11-29T20:00:00Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 18: improvements-build

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the 016 synthesis's 57 ranked rows and a guided setup as themed phases, and leave both guides describing the result.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No child builds before parent phase 017 merges, nor a screen child before 016.004's key map is approved. |
| D2 | The build goal's D1 to D6 bind each child. |
| D3 | A bot run never starts, queues, schedules or answers a run, and is refused each new write verb. |
| D4 | Builds run on DeepSeek flash max via Vibe, `cli-devin` or `cli-pi`. GPT only via `cli-codex`. |
| D5 | Fable 5.2 medium (Opus 5.5 high if out, Q049) reviews each child before merge and each fix commit, with a test that fails when reverted. A changed connection updates the architecture map in that commit. |
| D6 | New JSON fields are additive: `PAYLOAD_CONTRACT` stays 1 and `schemaVersion` stays `'2'`. |
| D7 | The playbook keeps 58 scenarios. |
| D8 | 016's guide checks replace parent phase 017's on merge. |
| D9 | By Q040, IO-31 builds an always-expiring bot-plus-kind grant and WF-06 closes `Waived`. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001 | `001-trust-gates/goal.md` |
| 002 | `002-cli-clarity/goal.md` |
| 003 | `003-screen-fixes/goal.md` |
| 004 | `004-routine-clock/goal.md` |
| 005 | `005-recipe-gallery/goal.md` |
| 006 | `006-declared-workflows/goal.md` |
| 007 | `007-channel-health/goal.md` |
| 008 | `008-record-provenance/goal.md` |
| 009 | `009-screen-commands/goal.md` |
| 010 | `010-event-intake/goal.md` |
| 011 | `011-declared-chain/goal.md` |
| 012 | `012-channel-messages/goal.md` |
| 013 | `013-grants-and-skills/goal.md` |
| 014 | `014-trigger-extensions/goal.md` |
| 015 | `015-create-mode-rename/goal.md` |
| 016 | `016-guide-refresh/goal.md` |
| 017 | `017-architecture-map/goal.md` |
| 018 | `018-channel-setup/goal.md` |
| 019 | `019-first-run-setup/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build --recursive --strict` prints `RESULT: PASSED` for 018 and each child.
- [ ] `cd specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build && ls -d [0-9][0-9][0-9]-*/ | rg -c .; rg -l '\| Unmet \|' -g acceptance-criteria.md . | rg -c --include-zero .; cat 0*/spec.md | rg -o '^\| (IO|WF)-[0-9]{2} \|' | sort | uniq -c | rg -c '^ *1 '` prints `19`, `0` and `57`.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck && cargo test --locked --manifest-path ../../../crates/bots-tui/Cargo.toml` exits 0.
- [ ] `bash -c 'for v in "run x" drain "intake listen x" "workflow approve x" setup; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- [ ] `cd .skilled/skills && V=sk-doc/scripts/validate_document.py G=system-skilled-bots && python3 $V $G/INSTALL-GUIDE.md --type install_guide && python3 $V $G/USER-GUIDE.md --type readme && python3 sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $G/*-GUIDE.md` exits 0.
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
| Goal authored | Done | `check-goal.cjs` on this folder prints `RESULT: PASSED (5/5 checks)` and `goal.cjs packet` reports `packet_budget=ok` |
| Nineteen children planned | Done | Each child holds spec, plan, tasks, acceptance criteria, goal and implementation summary, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` passes |
| Build | Pending | Nothing is built at `d90d0bcfd1f`. Criterion 2 prints `19`, then the count of children still holding `Unmet` rows, then `57`. Criterion 4 prints `2`, because `intake`, `workflow` and `setup` are unknown verbs today |

### Deviations and findings

| Item | Note |
|------|------|
| D9 is amended by Q040 | The 018 plan read "IO-31 and WF-06 open on a recorded operator answer. A no closes their rows `Waived`." The operator answered both on 2026-11-29 |
| Binding row 015 names `015-create-mode-rename` | The 018 plan named `015-workflow-mode`, a fifth hub mode the operator did not want |
| `grants revoke x` stays out of criterion 4 | With it the slice measured 4,190 characters once the two new binding rows were in, over the 4,000 limit. Child 013's own criterion holds it |
| Criterion 5 drops the `rg -c 'bots intake listen'` tail | Child 016's goal criterion 3 already checks that the user guide names `bots intake listen` |
| D1 names parent phase 017 and drops its merge target | A bare `017` could be read as `017-architecture-map`, and the slice had no room for `into system-skilled-bots` |
| D5 carries the kept-current rule | Q040: a child that changes a connection updates the architecture map in the same commit |
| The objective names a guided setup, D9 drops its restatement of child 015 and criterion 4 adds `setup` and prints `5` | Q041 and the setup plan's goal edits. `"channel setup x"` stays in child 018's own criterion, because adding it here measured 4,009 |
| D1 also waits for 016.004's approved key map | Q042: the screen children 001, 003, 009 and 013 build to the Claude Code parity key map |
| D1, D3, D4, D5, D8 and criterion 1 shortened, keeping each choice | With every Q041 and Q042 edit the slice measured 4,048. The cut order of `sk-create-goal`'s budget rules allows shorter decision prose. The final slice measures 3,997 |
| D4 and D5 amended by Q049, 2026-11-30 | D4 names the executor pool the operator widened to `cli-devin` and `cli-pi` (Vibe out of budget); a failed brief is retried on another executor, per the unit brief. D5 lets Opus 5.5 high stand in for Fable 5.2 medium when Fable is out of usage, and each child's review criterion accepts either row. The slice measured 4,005 with the retry clause, so it moved here |
| Criterion 5 exits 0 today, before the refresh | It is a regression gate for the guides' classes. Criterion 2's zero-`Unmet` count and child 016's own criteria prove the refresh. A `rg -q 'bots setup'` tail does not fit, because the slice measures 3,997 |
<!-- /ANCHOR:log -->
