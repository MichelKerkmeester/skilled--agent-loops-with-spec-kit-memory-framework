---
title: "Goal: Phase 2: menu-and-failure-draft"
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
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/002-menu-and-failure-draft"
    last_updated_at: "2026-12-08T09:15:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Nothing left to run"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-menu-and-failure-draft"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 2: menu-and-failure-draft

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Let an operator reach any waiting question or key from the command menu by its initials, and turn a failed run into an unsent question to its bot with one key.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The runtime, the `bots` CLI, every JSON payload and `runtime/lib/ui-window.ts` stay as they are. |
| D2 | Each waiting item gets one `answer` entry in the command menu. The entries follow the attention order of the waiting items, after the menu's commands and before its keys. Choosing one lands on that item in the Inbox and sends nothing. |
| D3 | An `answer` entry arms Enter only when the typed letters start a word of its bot's shown name. A word of its question still lists the entry, but only an arrow key arms it. |
| D4 | An initials match ranks below every contiguous match and arms nothing for Enter. Only an arrow key arms it, as for every near match. |
| D5 | On the Activity tab, `a` reads the selected row. On the other tabs, it reads the shown bot's last run. The key is bound only while a failed run of a chat bot is in reach. |
| D6 | The draft reads `Run <run id> failed: <reason>. What went wrong?`, with the run's detail in parentheses after the reason when the run carries one. |
| D7 | Nothing sends without Enter. A draft already in the composer is set aside as `Ctrl+S` would set it aside. When a draft is already set aside, the composer is left as it was and a notice says so. |
| D8 | A test that fails under load is fixed at its real cause. A wall-clock wait waits on the condition it needs, and no test bound is raised without a stated reason. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `cargo test --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml 2>&1 | grep -E '^test result|FAILED|panicked'` prints 16 `test result: ok` lines and no `FAILED` or `panicked` line, on each of three consecutive runs.
- [x] `cargo clippy --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings` exits 0 with no warning.
- [x] `bash .skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh` exits 0 with no `still failing:` line.
- [x] `rg -c 'answer' .skilled/skills/system-skilled-bots/USER-GUIDE.md .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md .skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md .skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` prints a count above zero for each of the four files.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

The evidence is the result recorded in the phase's acceptance criteria and implementation summary, observed on 2026-12-08. No command was run again for this goal.

| Item | State | Evidence |
|------|-------|----------|
| Menu lists one `answer` entry per waiting item (AC-001) | Done | `acceptance-criteria.md` AC-001: `--lib attention_tests` printed `test result: ok. 20 passed; 0 failed`, test at `attention_tests.rs:698`. |
| Choosing an `answer` entry lands on its item, nothing sent (AC-002) | Done | AC-002: the same `attention_tests` run, test at `attention_tests.rs:748`. |
| Initials match ranks after contiguous matches and arms nothing (AC-003) | Done | AC-003: `--test render_keys` printed `test result: ok. 129 passed; 0 failed`, tests at `render_keys.rs:4978` and `render_keys.rs:5038`. |
| Every matched letter draws bold (AC-004) | Done | AC-004: `--lib palette_panel` printed `test result: ok. 6 passed; 0 failed`, test at `palette_panel.rs:345`. |
| `a` opens an unsent failure draft (AC-005) | Done | AC-005: the same `attention_tests` run, tests at `attention_tests.rs:858` and `attention_tests.rs:887`. |
| Existing draft is set aside or left in place (AC-006) | Done | AC-006: the same `attention_tests` run, test at `attention_tests.rs:910`. |
| `a ask` shows only while a failed chat-bot run is in reach (AC-007) | Done | AC-007: `attention_tests.rs:858` and `attention_tests.rs:887`, and `--test render_keys` passed at `render_keys.rs:5054`. |
| Crate suite, clippy and frames pass (AC-008) | Done | AC-008 and the Verification table in `implementation-summary.md`: three runs each printed 16 `test result: ok` lines, library `640 passed; 0 failed`. Clippy exit 0. `write-frames.sh` exit 0 with no `still failing:` line. |
| Playbook validates (AC-009) | Done | AC-009: the validator printed `PASS ... scenarios=165 ... violations=0 warnings=0`, exit 0. |
| `answer` arms Enter only on a word of the bot's name (AC-010) | Done | AC-010: `--lib a_question_word` printed `test result: ok. 1 passed; 0 failed`, test at `attention_tests.rs:783`. The test failed with the answer arm removed. |
| Four skill documents describe the change (AC-011) | Done | AC-011: `rg -c` counted `answer` on 7, 5, 1 and 3 lines in the four files. The `a` key and first-letters matching appear in each. |
| Load-sensitive tests are fixed at their cause (AC-012) | Done | AC-012 and `implementation-summary.md`: the start-up sweep runs on a thread at `src/lib.rs:433`. The waits sit at `pty_smoke.rs:3050` and `pty_smoke.rs:3160`. The refresh fallback is at `src/cli/mod.rs:345`. Two and three copies each printed `test result: ok. 37 passed; 0 failed`. |

### Deviations and findings

| Item | Note |
|------|------|
| Bound raised for the refresh fallback case | `pf_06_refresh_timeout_still_reads_the_inbox` now keeps the suite's 10-second read deadline, up from 1 second, so the case takes about 10 seconds. The stated reason is that the one read that must answer can miss a 1-second bound under load (`implementation-summary.md`, Key Decisions). |
| Two sibling timing checks remain | `read_past_timeout_is_killed` asserts under 1.9 seconds, and `pf_06_refresh_timeout_fails_every_surface` asserts under 2.9 seconds. Neither failed in the recorded runs, and a slow machine can still trip them (`implementation-summary.md`, Known Limitations). |
| Test folders left in the temp directory | The user temp folder held 466,440 entries, and the crate's tests leave `bots-tui-*` folders behind. The start-up sweep no longer holds back the first frame, but it still lists that folder on each start (`implementation-summary.md`, Known Limitations). |
<!-- /ANCHOR:log -->
