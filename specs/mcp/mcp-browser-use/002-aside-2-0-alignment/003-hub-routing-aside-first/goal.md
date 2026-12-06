---
title: "Goal: Phase 3: hub-routing-aside-first"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "hub routing aside first goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first"
    last_updated_at: "2026-12-06T09:29:51Z"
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
# Goal: Phase 3: hub-routing-aside-first

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Make the mcp-browser-use hub send generic browser work to Aside first, then Bladebro, then Chrome DevTools.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Raw CDP, Lighthouse, performance traces, HAR export and the user's own Chrome stay on Chrome DevTools. |
| D2 | Availability is a rule the selected mode follows, with `command -v aside` as the first check. The hub router stays a static scorer. |
| D3 | Only the rank of Bladebro and Chrome DevTools changes, not their packets. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `rg -c "Aside comes before Bladebro. Bladebro comes before Chrome DevTools" .skilled/skills/mcp-browser-use/SKILL.md` prints 1
- [x] `rg -c "command -v aside" .skilled/skills/mcp-browser-use/SKILL.md` prints 1 or more
- [x] A hub-router replay of "open this site and check the form" selects mcp-aside-devtools
- [x] A hub-router replay of "run a Lighthouse audit on this page" selects mcp-chrome-devtools
- [x] A hub-router replay of "use aside session resume" selects mcp-aside-devtools
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first --strict` prints RESULT: PASSED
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
| Phase opened | Done | Baseline on `main`: the five Chrome-only prompts route to `mcp-chrome-devtools` and the generic prompt defers. `scratch/replays/baseline-main.out` |
| Hub order and signals | Done | `jq` printed Aside, Bladebro, Chrome DevTools for the router tie-break and the registry mode order |
| Hub documents | Done | `SKILL.md` at 1.2.0.0 holds the tie-break sentence once and `command -v aside` once. `check_changelog_shape.py` printed PASS |
| Mode router | Done | `references/repl-api.md` is mapped and the `SESSION` and `MEMORY` intents exist |
| Gates | Done | `parent-skill-check.cjs .skilled/skills/mcp-browser-use` printed `OK` with 0 warnings. The admission check printed `8 pass, 0 drift`. The sync check printed `all 69 served copies match their authored files` |
| Replays | Done | 22 prompts replayed from the final state, identical to `scratch/replays/replay.out`. The advisor returned `mcp-browser-use` at 0.95 for `use aside session resume` |
| Phase closed | Done | validate.sh --strict printed RESULT: PASSED |

### Deviations and findings

| Item | Note |
|------|------|
| Files outside the spec's list | Seven changes follow mechanically from the listed ones: `.skilled/skills/mcp-browser-use/leaf-manifest.json` was regenerated, the canary fixture and the activation manifest under `.skilled/bin/lib/compiled-routing/` were rebuilt and copied to their authored paths under `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/`, `.skilled/skills/mcp-browser-use/description.json` took the new order, `.skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md` is the entry the version bump requires, and the hub playbook gained scenario MT-014. |
| Generic vocabulary narrowed | An advisor probe showed the first generic phrases captured unrelated work. `web browser`, `check the form`, `browse to`, bare `fill out the form`, bare `fill in the form` and `open this page` were removed. `fill out the form on`, `fill in the form on` and `check the form on` were added. |
| Editor prompt still surfaces the hub | `open this page in the editor and fix the typo` returns `mcp-browser-use` at 0.82 in the advisor, level with `sk-doc`. The hub router defers on it, so no browser mode is selected. No advisor baseline was taken before the change, so it is unknown whether this phase caused it. |
| Baseline taken late | The routing baseline was replayed on `main`, where the hub is unchanged, after the build. It is a true before-state and it was not captured before the first edit. |
| Availability is not tested by the router | The router is a static scorer. The fallback is a rule the Aside mode follows, and no replay can show it. It was read in both `SKILL.md` files and not run on a machine without Aside. |
| Adjacent, not changed | `.skilled/skills/mcp-code-mode/README.md` line 173 lists the hub's modes in the earlier order. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/aside-cli/README.md` line 35 does not say the packaged wrapper refuses `ASIDE_CLI_BASE_URL`. Both sit outside this packet. |
<!-- /ANCHOR:log -->
