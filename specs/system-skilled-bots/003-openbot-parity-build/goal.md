---
title: "Goal: Build OpenBot parity for skilled bots"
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
    packet_pointer: "system-skilled-bots/003-openbot-parity-build"
    last_updated_at: "2026-11-25T20:00:00Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "w2-000-goals-parent"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Build OpenBot parity for skilled bots

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give skilled bots the human surface and small records OpenBot has and it lacks, proven by operator scenarios, aligned with its docs, closed by a deep review with no open P0 or P1, researched for improvements, documented in install and user guides, improved by the 57 ranked research rows and a guided setup, audited for RAM and CPU with approved fixes built, and given a terminal UI/UX closer to Claude Code.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Only `spec.md` is authored at the parent. Plan, tasks, checklist and decisions live in the phases. |
| D2 | A phase starts once each phase in its BUILD ORCHESTRATION Waits for cell has passed `validate.sh --strict` and merged. A file two phases write has one owner at a time, in that order. |
| D3 | One owner per shared record fixes its shape. |
| D4 | The state root stays owner-only: no shared-host 0770 mode, and 011 lands only an `owner`/`members` roster. |
| D5 | Each MIT or Apache-2.0 lift keeps its notice and `THIRD_PARTY_NOTICES.md` names its source path. |
| D6 | The desktop app, the research skip list and a browser computer per bot stay out of scope. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001 | `001-activity-and-actor/goal.md` |
| 002 | `002-routine-layer/goal.md` |
| 003 | `003-terminal-screen/goal.md` |
| 004 | `004-computer-exposure/goal.md` |
| 005 | `005-memory/goal.md` |
| 006 | `006-approval-grants/goal.md` |
| 007 | `007-per-bot-apps/goal.md` |
| 008 | `008-vault/goal.md` |
| 009 | `009-skills/goal.md` |
| 010 | `010-conversations/goal.md` |
| 011 | `011-messaging-channels/goal.md` |
| 012 | `012-folder-architecture/goal.md` |
| 013 | `013-manual-testing-scenarios/goal.md` |
| 014 | `014-skilled-and-doc-alignment/goal.md` |
| 015 | `015-deep-review/goal.md` |
| 016 | `016-improvement-research/goal.md` |
| 017 | `017-user-and-install-guides/goal.md` |
| 018 | `018-improvements-build/goal.md` |
| 019 | `019-performance-audit/goal.md` |
| 020 | `020-terminal-ux-build/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `for d in "" /018-improvements-build; do bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build$d --recursive --strict; done` prints `RESULT: PASSED` for the parent, every child and every child of 018.
- [ ] `cd specs/system-skilled-bots/003-openbot-parity-build && ls -d [0-9][0-9][0-9]-*/ | rg -c . && rg -c '^\| [0-9]+ \| `[0-9]{3}-' spec.md && rg -c '^\| [0-9]{3} \| `cli-' spec.md && ls -d 018-*/[0-9][0-9][0-9]-*/ | rg -c .` prints 20 three times, then 19.
- [ ] `cd .skilled/skills/system-skilled-bots/runtime && npm test` exits 0.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=88` and `violations=0`.
- [ ] `rg -l '\| Unmet \|' -g acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build | rg -c --include-zero .` prints `0`.
- [ ] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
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
| Parent goal authored | Done | `node .skilled/hooks/goal/bin/goal.cjs packet specs/system-skilled-bots/003-openbot-parity-build --workspace "$PWD"` reports `packet_budget=ok` |
| Fourteen binding rows | Done | The binding-row count below printed 14 |
| Child goals authored | Done | Every phase holds its own `goal.md`, and `check-goal.cjs` passes on this parent and on `003-terminal-screen` |
| Final plan gap F-032 closed and plan ready for green light | Done | validate.sh --strict --recursive prints RESULT: PASSED 15 of 15 at d686cfdad8f |
| Build orchestration written and D2 amended | Done | `spec.md` BUILD ORCHESTRATION holds 16 waves for the 27 units. D2 now gates a phase on the phases it depends on rather than on the phase before it by number. `goal.cjs packet` reports `packet_durable_chars=3928` and `packet_budget=ok` |
| Folder architecture phase added and the closing phases renumbered, operator decisions of 2026-11-28 | Done | `012-folder-architecture` joins the binding table, the scenario, alignment and review phases moved to 013, 014 and 015 through `relocate.mjs`, and criteria 1 to 3 now count fifteen children. Criterion 6 reads `015-deep-review`. The operator resets the session goal from the new chat slice |
| Vibe made primary in the plan, operator decision of 2026-11-27 | Done | `spec.md` EXTERNAL ORCHESTRATION holds 14 phase rows on `cli-mistral-vibe` at `deepseek-flash` and `max (fixed)`, and the ladder runs Vibe, then `cli-pi`, then the rest. BUILD ORCHESTRATION gains a Vibe dispatch section. No decision or criterion changed, so the durable slice needs no resend |
| Improvement research phase added, operator decision Q035 of 2026-11-29 | Done | `016-improvement-research` joins the binding table, criteria 1 to 3 count sixteen children and criterion 7 reads 016's findings registry and `research.md`. `goal.cjs packet` reports `packet_durable_chars=3995` and `packet_budget=ok`. The operator resends the session goal from the new chat slice |
| User and install guides phase added, operator decision Q037 of 2026-11-29 | Done | `017-user-and-install-guides` joins the binding table, criteria 1 and 2 count seventeen, the two map-row criteria are one and criterion 7 reads 017's acceptance rows. `goal.cjs packet` reports `packet_durable_chars=3998` and `packet_budget=ok`. The operator resends the session goal from the new chat slice |
| Improvement research split into two fan-out runs, operator decision Q038 of 2026-11-29 | Done | `016-improvement-research` is now a phase parent with children 001, 002 and 003. Criterion 6 reads both research children's merged registries, which must print `15,20`, and child 003's peer review. Criterion 1 now reads "every child" in place of "seventeen children" and the objective drops the word "further", both to hold the budget. The recursive run validates the seventeen direct children only, so 016's three nested children validate through 016's own `--recursive --strict` run. `goal.cjs packet` reports `packet_durable_chars=4000` and `packet_budget=ok`. The operator resends the session goal from the new chat slice |
| Improvements build added and the closed phases folded into one ledger check, operator decisions Q039 to Q042 of 2026-11-29 | Done | `018-improvements-build` joins the binding table, and criterion 2 counts eighteen phases and nineteen children of 018. Criterion 1 also validates 018 with its children, because a recursive run stops at direct children. Criteria 5, 6 and 7, written for 015, 016 and 017, give way to criterion 5, which fails while any `acceptance-criteria.md` in the packet holds an `Unmet` row, and criterion 6 runs the crate tests. Phases 001 to 017 are closed: none holds an `Unmet` row at `d90d0bcfd1f`. The operator resends the session goal from the new chat slice. `goal.cjs packet` prints `packet_durable_chars=3863` and `packet_budget=ok` |
| D2 amended for the parallel build of 018, operator decisions Q045 and Q046 | Done | A phase now waits only for the phases whose behaviour it needs, and a shared file has one owner at a time in the BUILD ORCHESTRATION order. W22 to W34 become W22 to W26. `goal.cjs packet` prints `packet_durable_chars=3929` and `packet_budget=ok`. The operator resends the session goal from the new chat slice |
| 018 parallel build, session 1ed3ca5d | 7 of 19 merged | 003 abbbca6e780, 005 84336640200, 006 34b46ecb852 pushed; Q46-Q49 recorded; Unmet files 12; 004 Z3 brief queued in unit-018-004-z3.md |
| 018 build 004, 007, 008 merged; 010-013, 018 open | in progress | ea2b1897df2, Unmet 9 |
| 018 build 018, 009, 010 merged; 011, 012, 013, 014, 019 open | in progress | c794be3a0e7, Unmet 6 |
| Performance audit phase added, operator decision Q054 of 2026-12-01 | Done | `019-performance-audit` joins the binding table as a phase parent with three children, criterion 2 now prints 19 three times and then 19, and the objective names the RAM and CPU audit and its approved fixes. `goal.cjs packet` prints `packet_durable_chars=3998` and `packet_budget=ok`. The operator resends the session goal from the new chat slice |
| Terminal UX build phase added, operator request of 2026-12-01 (Q058) | Done | `020-terminal-ux-build` joins the binding table as a phase parent with seven children, criterion 2 now prints 20 three times and then 19, and the objective names the terminal UI and UX build. `goal.cjs packet` prints `packet_durable_chars=3992` and `packet_budget=ok`. The coordinator resends the session goal from the new chat slice |
| Criteria 4 and 6 amended, Q130 and Q109/Q134 | Done | Criterion 4 reads `scenarios=88` since the UI/UX scenarios lane (Q130). Criterion 6's `--manifest-path` follows the crate into `.skilled/skills/system-skilled-bots/runtime/bots-tui/` (020.012). D1, D2, D3 and D5 lost words that restated their choice, to keep the slice within 4,000 characters |

**Binding-row count.** It counts the numbered phase folders of the parent.

```bash
find specs/system-skilled-bots/003-openbot-parity-build -mindepth 1 -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l
```

### Deviations and findings

| Item | Note |
|------|------|
| Child goals absent | The binding table names each child's `goal.md` because the phase-parent contract requires that target. The files do not exist yet, so `validate.sh --strict` reports `SPEC_DOC_SUFFICIENCY` with 14 `SPECDOC_SUFFICIENCY_006` errors, one per row. |
| The one open rule | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build --strict` prints `RESULT: FAILED` on that rule alone. Every other rule passes, `check-goal.cjs` prints `RESULT: PASSED (5/5 checks)`, and `goal.cjs packet` reports `packet_budget=ok`. |
| The fix, outside this goal's write scope | Author the fourteen child goals, one `/create:goal specs/system-skilled-bots/003-openbot-parity-build/<NNN-slug> child` run each. The validator names the same fix in its own message. |
| 009 waits for 008 | 009's draft check calls 008's `collectAllKnownSecrets` (`009-skills/plan.md:152`, `009-skills/spec.md:206`), so the phase map's 009 row now names 008. The row for 004 names 001, yet 004's plan reads only `evidence.branch`, which exists today (`004-computer-exposure/plan.md:90`). That row is left as it is, because the two phases share `runner.ts` and run in that order anyway. |
| Budget cuts for the phase add | The slice stood at 3991 of 4000 characters. To fit the new binding row, the objective clause and criterion 7, each binding Phase cell now holds the three-digit number its target already carries, criterion 3 drops its trailing gloss, criterion 6 reads `findingsBySeverity` once and D1 to D4 lose filler words with every choice kept. No criterion was removed. Phase-add asks that unrelated rows stay as they are, and the label cut is the one exception, made because no other cut in the budget order freed enough characters |
| Three criteria replaced, none left unchecked | 015's `0 0` registry check stays in the goals of 015, 016 and 017. 016's iteration and verdict checks stay in 016's goal. 017's thirteen rows are read by criterion 5. The cut order allows removing parent text that restates a child's goal, and these three did |
| Criterion 2 ends in `19`, and the objective names a guided setup | Q040 added `017-architecture-map` and Q041 the two setup children to 018. 016's fourth child (Q042) is not a top-level phase, so the first three counts stay `18` |
| Budget cuts for the 019 add | The new binding row and objective clause took the slice to 4,026 characters. By the cut order, D2 drops the word `spec.md` before BUILD ORCHESTRATION, D3 splits into two short sentences and D5 reads "each lift's source path", and the objective drops one "then". No choice changed and no criterion was removed |
| Criterion 1 does not list 019 | A recursive run stops at direct children, as the 016 row above records. 019's own goal criterion 1 runs its recursive strict validation, and criterion 5 here fails while any 019 acceptance file holds an `Unmet` row |
| Budget cuts for the 020 add | The new binding row and objective clause took the slice to 4,044 characters. By the cut order the objective drops "the", trades "this runtime" for "it", "an operator scenario corpus" for "operator scenarios" and "one deep review that leaves" for "a deep review with", and drops "building", "then" and "its". D1 trades its semicolon and "folders" for a full stop and "phases", D2 drops "section's", D3 reads "Others", D4 trades "the minimal" for "an", D5 reads "Each" and "its source path". No choice changed and no criterion was removed. The 020 plan review then restored "only" in D2 and "the research skip list" in D6, because each carried a decision, and the slice measures 3,999 |
| Criterion 1 does not list 020 | As for 019, a recursive run stops at direct children. 020's own goal criterion 1 runs its recursive strict validation, and criterion 5 here fails while any 020 acceptance file holds an `Unmet` row |
<!-- /ANCHOR:log -->
