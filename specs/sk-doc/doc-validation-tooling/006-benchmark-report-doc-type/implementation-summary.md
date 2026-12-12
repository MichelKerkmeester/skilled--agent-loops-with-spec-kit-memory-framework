---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "benchmark report doc type implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "sk-doc/doc-validation-tooling/006-benchmark-report-doc-type"
    last_updated_at: "2026-12-12T06:37:37Z"
    last_updated_by: "generate-context"
    recent_action: "Added the hub-report document-type rule and its test"
    next_safe_action: "None, the packet is complete"
    packet_purpose: "Purpose: A Markdown file in a `hub-reports/` folder of a benchmark run folder is typed `benchmark_companion`, so the renderer owns its shape and it validates clean."
    blockers: []
    key_files:
      - ".skilled/skills/sk-doc/shared/scripts/validate_document.py"
      - ".skilled/skills/sk-doc/scripts/tests/test_benchmark_companion_typing.py"
      - ".skilled/skills/sk-doc/shared/assets/template-rules.json"
    session_dedup:
      fingerprint: "sha256:d73f0129734aa69bac7746dfadcd0e0366ab07406d9b7647b2aad369b2257714"
      session_id: "scaffold-006-benchmark-report-doc-type"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-benchmark-report-doc-type |
| **Completed** | 2026-12-12 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

Benchmark hub reports now validate clean. The compiled-routing renderer writes them into `hub-reports/` inside a run folder, one level deeper than the companion rule looked, so all seven fell back to README rules and failed for a missing Overview.

### Benchmark hub reports keep their renderer shape instead of failing README rules

[What this feature does and why it exists. 1-2 paragraphs. Use direct address.
Explain what the user gains, not what files you touched.]

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-doc/shared/scripts/validate_document.py` | Modified | Types hub reports as `benchmark_companion` |
| `.skilled/skills/sk-doc/scripts/tests/test_benchmark_companion_typing.py` | Modified | Regression test for the rule and its edges |
| `.skilled/skills/sk-doc/shared/assets/template-rules.json` | Modified | Type description names hub reports |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The failure was recorded on all seven reports and the suite baselined at 459 first. The rule and test were added, the test was checked against the old validator, which types a hub report `readme`, and the suite and README parity were rerun.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Require the `benchmark/reports/` ancestor as well as the folder name | The playbook run recorder also writes `hub-reports/` folders, and those keep their own type |
| Change the validator, not the reports | The reports are rendered from `report.json` and say not to hand-edit them |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `validate_document.py` on the seven hub reports | PASS, all exit 0 (all exited 1 before) |
| sk-doc Python suite | PASS, 460 passed (baseline 459) |
| README verdict parity | PASS, diff empty |
| sk-code drift guards | 2 errors, both in another packet's `.mts` review probes from 2026-11-29, none in these files |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **A renamed renderer folder would fall back again.** The rule keys on the `hub-reports` name. The new test pins it, so a rename fails the test.
<!-- /ANCHOR:limitations -->

---


