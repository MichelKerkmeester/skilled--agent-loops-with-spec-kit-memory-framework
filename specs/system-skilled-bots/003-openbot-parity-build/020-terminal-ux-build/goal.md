---
title: "Goal: Phase 20: terminal-ux-build"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "terminal ux build goal"
  - "packet goal"
  - "durable directive"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build"
    last_updated_at: "2026-12-04T14:00:00Z"
    last_updated_by: "020-012-crate-move"
    recent_action: "Added child 012, the crate move of Q109 and Q134"
    next_safe_action: "Run child 001 from its tasks.md T000 once D2 holds"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-parent-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 20: terminal-ux-build

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Build the 28 TX rows of 016.006, then 008 captures screens, 009 redesigns the look, 010 restructures the code, 011 builds a desktop-grade look and 012 moves the crate into the skill.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | All 28 `TX-` rows 016.006 passed, one child per surface. |
| D2 | 020 waits for 016 with 006 and every 018 unit merged, except 008's before set. |
| D3 | Key-changing rows wait for 001's approved key map. A struck row is dropped by amending this goal. |
| D4 | One crate unit at a time: 019.003 (or escape clause), 020.010 cut 1, 020.009, 020.002 to 020.007, 020.010 cut 2, 020.011, 020.012. |
| D5 | DeepSeek Flash max workers, at most 8 at once, one change per brief. |
| D6 | One medium review per child (Opus 5.5 since Q127), a narrow re-review per fix. |
| D7 | Each lift pins one Codex or Orca commit, adds no dependency and is named in `THIRD_PARTY_NOTICES.md`. |
| D8 | Each changed behaviour gets a pty or snapshot test, the crate gate stays green via `suite-lock.sh` and the playbook holds 88 (Q130). No row lets a bot start, queue, schedule or answer another bot. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-key-map-delta | `001-key-map-delta/goal.md` |
| 002-status-signals | `002-status-signals/goal.md` |
| 003-composer-editing | `003-composer-editing/goal.md` |
| 004-navigation-and-help | `004-navigation-and-help/goal.md` |
| 005-rendering-and-theme | `005-rendering-and-theme/goal.md` |
| 006-history-and-search | `006-history-and-search/goal.md` |
| 007-composer-extras | `007-composer-extras/goal.md` |
| 008-screen-captures | `008-screen-captures/goal.md` |
| 009-visual-redesign | `009-visual-redesign/goal.md` |
| 010-ui-architecture | `010-ui-architecture/goal.md` |
| 011-desktop-grade-look | `011-desktop-grade-look/goal.md` |
| 012-crate-move | `012-crate-move/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build --recursive --strict` prints `RESULT: PASSED`.
- [ ] `cd specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build && ls -d [0-9][0-9][0-9]-*/ | rg -c . && cat 0*/spec.md | rg -o '^\| TX-[0-9]{2} \|' | sort | uniq -c | rg -c '^ *1 '` prints `12` then `28`.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] `for r in $(cat specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/0*/spec.md | rg -o -r '$1' '^\| TX-([0-9]{2}) \|' | rg -v '^21$'); do rg -q "fn tx_${r}_" .skilled/skills/system-skilled-bots/runtime/bots-tui/tests || echo "no test for TX-$r"; done` prints nothing.
- [ ] `rg -o 'codex-rs/tui/src/(notifications/osc|bottom_pane/paste_burst|external_editor)\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md | sort -u | rg -c .` prints `3`.
- [ ] `rg -l '\| Unmet \|' -g acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` prints nothing.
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
| Goal authored | Done | `check-goal.cjs` prints `RESULT: PASSED` and `goal.cjs packet` prints `packet_budget=ok` |
| Seven children planned | Done | Each child holds spec, plan, tasks, acceptance criteria, goal and implementation summary |
| Child 008 added | Done | Q070 to Q074. The binding table names `008-screen-captures/goal.md`, criterion 2 now prints `8` then `28` and the objective names the screen captures. `goal.cjs packet` prints `packet_durable_chars=4000` and `packet_budget=ok` |
| Children 009 and 010 added | Done | Q075 to Q078 and Q082 to Q085. The binding table names `009-visual-redesign/goal.md`. The coordinator added the row for `010-ui-architecture/goal.md` when that child merged, since strict validation refuses a row whose goal is not in the packet. Criterion 2 prints `10` then `28`, D4 holds the crate order and the objective names both children |
| Child 011 added | Done | Q116, Q127 and Q130. The binding table names `011-desktop-grade-look/goal.md`, the objective names the eleventh child, D4 ends with 020.011, D6 names Opus 5.5 medium reviews since Q127, D8 reads 88 and criterion 2 prints `11` then `28`. `goal.cjs packet` prints `packet_durable_chars=4000` and `packet_budget=ok` |
| Worker cap raised | Done | Q133: the operator asked for more DeepSeek parallelism, so D5 allows at most 8 workers at once (was 4). File-disjoint briefs only, full suites still through the suite lock |
| Child 012 added | Done | Q109 and Q134: the crate moves from `.skilled/crates/bots-tui/` under the skill's `runtime/` once 011 has merged. The binding table names `012-crate-move/goal.md`, the objective names the twelfth child, D4 ends with 020.012, criterion 2 prints `12` then `28` and criterion 4 reads the crate's tests at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests`. `goal.cjs packet` prints `packet_durable_chars=4000` and `packet_budget=ok` |
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| Every decision is the coordinator's | The operator was asleep (Q058). AUTO-DECISIONs 1 to 7 and the plan decisions PD-1 to PD-22 are revisable in the morning |
| Serial crate | No file-disjoint grouping of four to seven children exists, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15 (PD-1) |
| Criterion 4 skips TX-21 | TX-21 changes no crate file. 002's own acceptance row checks its harness edit |
| Round 1 plan review amend | The Fable 5.2 medium review of `44aa930a6cd` asked for twelve fixes. D2 and D4 now carry the whole-unit wait on 019.003 with its two escape clauses (PD-15), D3 says a struck row is dropped by amending this goal (PD-17) and D7 says each lift is an adapted port pinned to one Codex commit (PD-14). To fit 4,000 characters the objective drops "terminal UX", D1 reads "rows 016.006 passed", D3 drops "The 16", D4 drops "closed" and "number", D6 reads "stops it" and D8 names the crate's `tests/` folder. No choice was lost and no criterion was removed. The slice measures 3,999 |
| Budget cuts for the 008 add | D3 names 001's key map in place of its path, D7 reads "keeps its notice", D8 drops the crate's `tests/` folder, D1 reads "none it rejected", the objective drops "them", D3 drops "(last line Met)", which criterion 3 checks, and the objective reads "first, operator-approved" and "each screen". The slice measures 4,000. No choice changed and no criterion was removed |
| 008 carve-out in D2 | The plan review found D2 contradicted 008's before set starting now. D2 now excepts it (Q071). To hold the budget D4 drops "in order", the objective drops "terminal" and "reviewed" and D6 reads "per fix". The slice measures 3,998. No choice changed and no criterion was removed |
| Budget cuts for the 009 and 010 add | The binding row for 009, the objective and D4's order took the slice over 4,000 characters. The objective drops "the" and "so the app works closer to Claude Code", D1 drops "none it rejected", D3 drops "No-key children wait for D2 alone", which no longer held once 002 waits for 009, D4 reads "or an escape clause", D5 names the three DeepSeek executors without the model ids, which the children carry, D6 is one sentence, and D7 names Codex or Orca, since 009 lifts Orca parts. No choice changed and no criterion was removed |
| Budget cuts for the 011 add | The 011 row, the objective, D4 and D6 took the slice to 4,074 characters. The objective names children 008 to 011 by number in place of eighth to eleventh, reads "key map first" and "captures screens", D2 drops "(Q071)", D3 reads "wait for 001's approved key map", D4 reads "or escape clause", D5 drops the executor names, which the children carry, and D7 reads "is named in" in place of "keeps its notice and names its source in". The slice measures 4,000. No choice changed and no criterion was removed |
| Budget cuts for the 012 add | The 012 row, the objective, D4 and criterion 4's longer crate path took the slice to 4,105 characters. The objective drops "in seven children", "key map first and operator-approved", which D3 holds, and "before and after", which 008's goal holds. D6 drops "(Fable before)", D7 reads "pins one" in place of "is pinned to one", D8 reads "via" in place of "through" and criterion 6 reads "prints nothing" in place of a zero count, the same check. The slice measures 4,000. No choice changed and no criterion was removed |
<!-- /ANCHOR:log -->
