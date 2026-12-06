---
title: "Goal: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0"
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
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment"
    last_updated_at: "2026-12-06T10:00:00Z"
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
# Goal: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Make the Aside browser mode and the browser hub describe and prefer Aside as build 2.26.1206.512 behaves.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Every claim about Aside comes from the installed help, `aside guide` or a recorded probe on 2.26.1206.512. A claim from Aside's web docs alone is labeled as documented and unprobed. |
| D2 | Hub order is Aside, then Bladebro, then Chrome DevTools. Chrome-only work (raw CDP, Lighthouse, performance traces, HAR export, the user's own Chrome) stays on Chrome DevTools. |
| D3 | Delegated work runs through cli-pi with DeepSeek flash at max effort on the llmgateway provider. No Claude subagent is used. |
| D4 | Work happens in worktree `worktrees/658-aside-2-0-alignment`. Nothing is pushed or merged without the operator's go-ahead. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING
<!-- FILL: List each child phase and its goal path. Name the precedence rule. GOOD: 001 and 002. Decisions here outrank child detail. WEAK: Children are bound. -->

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-aside-mode-v2-refresh | `001-aside-mode-v2-refresh/goal.md` |
| 002-aside-catalog-and-playbook-v2 | `002-aside-catalog-and-playbook-v2/goal.md` |
| 003-hub-routing-aside-first | `003-hub-routing-aside-first/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
<!-- /ANCHOR:binding -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `rg -c "^version: 2.0.0.0" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints 1
- [x] `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exits 0 and its output names browser_profiles, repl, memory_search and exec
- [x] `rg -l "1\.26\.626\.1517" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md .skilled/skills/mcp-browser-use/SKILL.md` prints nothing
- [x] `rg -c "session-control|memory-and-history|site-skills|sub-profiles|remote-hosts" .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` prints 5 or more
- [x] `rg -c "Aside comes before Bladebro. Bladebro comes before Chrome DevTools" .skilled/skills/mcp-browser-use/SKILL.md` prints 1
- [x] A hub-router replay of "run a Lighthouse audit on this page" selects mcp-chrome-devtools
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/mcp/mcp-browser-use/002-aside-2-0-alignment --recursive --strict` prints RESULT: PASSED for the parent and its 3 children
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
| Packet scaffolded, live probes recorded | Done | `001-aside-mode-v2-refresh/scratch/probes/` |
| Phase 001 mode refresh | Done | Mode SKILL.md at version 2.0.0.0. doctor.sh exited 0 and named browser_profiles, repl, memory_search and exec |
| Phase 002 catalog and playbook | Done | Catalog root names the five new entries 6 times. Catalog and playbook validators printed 0 violations |
| Phase 003 hub routing | Done | Tie-break sentence found once. The Lighthouse replay printed route:mcp-chrome-devtools. parent-skill-check printed OK with 0 warnings |

### Deviations and findings

| Item | Note |
|------|------|
| `recommend-level.sh` did not recommend phases (phase score 30) | The operator chose three phases at setup, so the packet is phased |
<!-- /ANCHOR:log -->
