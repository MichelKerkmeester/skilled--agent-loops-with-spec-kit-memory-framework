---
title: "Goal: Phase 1: aside-mode-v2-refresh"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "aside mode v2 refresh goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/001-aside-mode-v2-refresh"
    last_updated_at: "2026-12-06T09:29:49Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "aside-2-0-alignment"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 1: aside-mode-v2-refresh

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Make the core files of the mcp-aside-devtools mode describe Aside as build 2.26.1206.512 behaves.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The installed help, `aside guide` and the recorded probes are the sources. Aside's web docs are cited only where no local source exists. |
| D2 | Dated benchmark reports and earlier changelog entries stay as written. |
| D3 | No Computer Use session runs and no Aside setting is changed by this phase. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `rg -c "^version: 2.0.0.0" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints 1
- [x] `rg -c -- "--session <id>" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints nothing and `rg -c "aside session resume" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints 1 or more
- [x] `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exits 0 and its output names browser_profiles, repl, memory_search and exec
- [x] `bash -n .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh` exits 0 and `rg -c "Linux" .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh` prints 1 or more
- [x] `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` and `.skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md` exist
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/mcp/mcp-browser-use/002-aside-2-0-alignment/001-aside-mode-v2-refresh --strict` prints RESULT: PASSED
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Phase opened | Done | Worktree 658 created on 2026-12-06 |
| Mode core files rewritten for 2.x | Done | `scripts/doctor.sh` exited 0 and printed four `Discovered tool:` lines |
| README, install guide, examples and server READMEs | Done | `rg -l '1\.26\.626\.1517'` over those paths printed nothing |
| Release note | Done | `check_changelog_shape.py` printed `PASS` for `changelog/v2.0.0.0.md` |
| Command check | Done | `scratch/probes/command-check.sh` printed `checked=39 missing=0` |
| Phase closed | Done | validate.sh --strict printed RESULT: PASSED after the review fixes |

### Deviations and findings

| Item | Note |
|------|------|
| Review route | The workflow asks for a review agent. The operator ruled out Claude agents, so the review ran through cli-pi on DeepSeek flash with the review persona inlined. It covered the six shell scripts and returned REQUESTED_CHANGES with one P1 and six P2 findings. Each was confirmed in the file and fixed: a prompt that starts with a dash is refused, exit 2 is named as invalid usage, the installer accepts `sha256sum`, and the command check fails on an empty extraction. The P1 predates this phase. One model reviewed, so this is one opinion on the scripts. |
| Handshake example | `examples/mcp-handshake-probe.sh` still expected one `repl` tool. It now checks the four default tools and printed its PASS line live. |
| T016 command | Its ripgrep exclusions matched nothing below the search root. They now start with `**/`. |
| Skill description | The new description ran past the 130-character target. It was cut to fit and `quick_validate.py` prints no warning. |
| README version | `README.md` was raised to 2.0.0.0 by hand so it states the same version as `SKILL.md`. |
| Adjacent, not changed | `mcp-servers/aside-cli/README.md` line 35 says the official installer honors `ASIDE_CLI_BASE_URL`. That is true of the installer. The packaged wrapper refuses the variable, which `INSTALL-GUIDE.md` says and this file does not. |
| Adjacent, not changed | The hub `SKILL.md` capability table and tie-break still describe the earlier Aside. Phase 003 owns both. |
<!-- /ANCHOR:log -->
