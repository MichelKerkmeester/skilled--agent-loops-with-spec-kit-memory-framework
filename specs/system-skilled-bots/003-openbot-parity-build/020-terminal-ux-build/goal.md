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
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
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

**Objective:** Build the 28 reviewed TX rows of the 016.006 terminal UX research in seven children, the key-map delta first and approved by the operator, so the terminal app works closer to Claude Code.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | All 28 `TX-` rows the 016.006 review passed, none from its Rejected table, one child per surface. |
| D2 | 020 waits for 016 with 006 and every 018 unit merged. Shared files take one owner at a time, 019.003 first. |
| D3 | The 16 key-changing rows build only after the operator approves `001-key-map-delta/design/key-map.md`, whose last line reads Met. No-key children wait for D2 alone. |
| D4 | One crate unit at a time, 019.003 first, then 020.002 to 020.007 in number order. |
| D5 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D6 | One Fable 5.2 medium review per child and a narrow re-review per fix commit. A usage limit stops the review. No Opus stand-in. |
| D7 | Every lifted file keeps its MIT or Apache-2.0 notice, and `THIRD_PARTY_NOTICES.md` names each source path. |
| D8 | Each changed behaviour gets a pty or snapshot test in `.skilled/crates/bots-tui/tests/`, the crate gate stays green through `suite-lock.sh`, and the playbook stays at 58. No row lets a bot start, queue, schedule or answer another bot. |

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

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build --recursive --strict` prints `RESULT: PASSED`.
- [ ] `cd specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build && ls -d [0-9][0-9][0-9]-*/ | rg -c . && cat 0*/spec.md | rg -o '^\| TX-[0-9]{2} \|' | sort | uniq -c | rg -c '^ *1 '` prints `7` then `28`.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1`.
- [ ] `for r in $(cat specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/0*/spec.md | rg -o -r '$1' '^\| TX-([0-9]{2}) \|' | rg -v '^21$'); do rg -q "fn tx_${r}_" .skilled/crates/bots-tui/tests || echo "no test for TX-$r"; done` prints nothing.
- [ ] `rg -o 'codex-rs/tui/src/(notifications/osc|bottom_pane/paste_burst|external_editor)\.rs' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md | sort -u | rg -c .` prints `3`.
- [ ] `rg -l '\| Unmet \|' -g acceptance-criteria.md specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build | rg -c --include-zero .` prints `0`.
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
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| Every decision is the coordinator's | The operator was asleep (Q058). AUTO-DECISIONs 1 to 7 and the plan decisions PD-1 to PD-13 are revisable in the morning |
| Serial crate | No file-disjoint grouping of four to seven children exists, because `src/state.rs` is named by 24 of the 28 rows and `src/keys.rs` by 15 (PD-1) |
| Criterion 4 skips TX-21 | TX-21 changes no crate file. 002's own acceptance row checks its harness edit |
<!-- /ANCHOR:log -->
