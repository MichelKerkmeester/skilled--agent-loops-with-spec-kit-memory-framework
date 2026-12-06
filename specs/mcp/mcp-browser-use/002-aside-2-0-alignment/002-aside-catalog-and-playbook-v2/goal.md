---
title: "Goal: Phase 2: aside-catalog-and-playbook-v2"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "aside catalog and playbook v2 goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/002-aside-catalog-and-playbook-v2"
    last_updated_at: "2026-12-06T09:29:50Z"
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
# Goal: Phase 2: aside-catalog-and-playbook-v2

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Make the feature catalog and the manual testing playbook of the mcp-aside-devtools mode describe commands and calls that run on Aside 2.26.1206.512.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A new scenario that no probe covered is marked as not yet run. |
| D2 | Hub-level routing scenarios belong to the routing phase. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `rg -c "aside session resume" .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/session-continuation.md` prints 1 or more and `rg -c -- "--session " ` on the same file prints nothing
- [x] `rg -c "page.console.logs" .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md` prints 1 or more
- [x] `ls .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/session-control.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/memory/memory-and-history.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/site-skills.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/sub-profiles.md .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/remote-hosts.md` exits 0
- [x] `rg -c "session-control|memory-and-history|site-skills|sub-profiles|remote-hosts" .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` prints 5 or more
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/mcp/mcp-browser-use/002-aside-2-0-alignment/002-aside-catalog-and-playbook-v2 --strict` prints RESULT: PASSED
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
| Phase opened | Done | Validator baseline: `PASS: 0 violations` and `scenarios=29 ... violations=0` |
| Catalog entries updated and created | Done | 11 updated and 5 created by one cli-pi child each. `validate_catalog_package.py` printed `PASS: 0 violations` |
| Scenarios updated and created | Done | 18 updated and 5 created. `validate-playbook-package.cjs` printed `scenarios=34` and `violations=0` |
| Both roots | Done | The catalog root was rewritten by hand. The playbook root was updated by one child. The link check printed `checked=213 broken=0` |
| Phase closed | Done | validate.sh --strict printed RESULT: PASSED |

### Deviations and findings

| Item | Note |
|------|------|
| About twenty hand corrections | Each child diff was read against the references. The corrections: `browser_profiles` takes no input, `host use` is not an account change, the console read in ASD-018 lacked `await`, two invented triage labels in ASD-025, and the wording six validator rules flagged. |
| Example script claim | Two briefs said `examples/repl-evidence-capture.sh` printed a PASS line for an 84,666-byte PNG. The packet held no record of that run. The script was run again on 2026-12-06. It printed the PASS line with 84,666 bytes. The output is `scratch/probes/repl-evidence-capture.out`. |
| Dated evidence in scenarios | The playbook validator rejects a dated run result inside a scenario. Six lines lost their date and now name the build only. The research record keeps the dates. |
| Mode changelog sentence | `changelog/v2.0.0.0.md` said the catalog and the playbook would move in their own release. They moved in this one, so the sentence now says so. No new mode version was cut. |
| One model wrote the files | DeepSeek flash wrote each file and one reader checked it. The facts were checked against the references. Tone and completeness are one reading. |
| Adjacent, not changed | `.skilled/skills/mcp-code-mode/README.md` line 173 lists the hub's modes as Chrome DevTools, Aside and Bladebro. It is a list, not a rank, and it sits outside this packet. |
<!-- /ANCHOR:log -->
