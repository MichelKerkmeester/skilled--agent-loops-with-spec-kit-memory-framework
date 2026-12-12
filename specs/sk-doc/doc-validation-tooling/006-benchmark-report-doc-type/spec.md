---
title: "Feature Specification: Benchmark hub reports keep their renderer shape instead of failing README rules"
description: "The compiled-routing renderer writes one report per hub into hub-reports/ inside a benchmark run folder, and the validator types those reports as README files, so all seven fail for a missing Overview."
trigger_phrases:
  - "benchmark report doc type"
  - "benchmark hub reports keep their renderer shape instead"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Benchmark hub reports keep their renderer shape instead of failing README rules

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-12 |
| **Branch** | `main` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The compiled-routing renderer writes one report per hub into a `hub-reports/` folder inside its benchmark run folder. The validator types companion files only by name, one level below `benchmark/reports/`, so these reports fall back to README rules. All seven hub reports in the 2026-07-21 sweep fail for a missing Overview, and the CLI hub rename alignment run flagged one of them.

### Purpose
A Markdown file in a `hub-reports/` folder of a benchmark run folder is typed `benchmark_companion`, so the renderer owns its shape and it validates clean.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py .skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md
❌ INVALID: .skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md
Document type: readme
Total issues: 3
🚫 Blocking errors (1):
  - [missing_required_section] Missing required section: overview
⚠️ Warnings (2):
  - [render_section_order] The first H2 should be "overview"; found "Coverage".
  - [document_type_fallback] No document type rule matched ...
The other six hub reports in that folder exit 1 the same way.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Add a path rule that types a `.md` file in a `hub-reports/` folder as `benchmark_companion` when its run folder sits below `benchmark/reports/`.
- Add a regression test for both run-folder layouts and for `hub-reports/` folders outside a benchmark run.
- Name hub reports in the `benchmark_companion` description in `template-rules.json`.

### Out of Scope
- Editing the seven reports - they are rendered from `report.json` and say not to hand-edit them
- The playbook run recorder's own `hub-reports/` folders - they sit outside `benchmark/reports/` and keep their current type

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/sk-doc/shared/scripts/validate_document.py` | Modify | Hub-report path rule |
| `.skilled/skills/sk-doc/scripts/tests/test_benchmark_companion_typing.py` | Modify | Regression test |
| `.skilled/skills/sk-doc/shared/assets/template-rules.json` | Modify | Type description names hub reports |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Hub reports in a benchmark run folder are typed `benchmark_companion` | `validate_document.py` exits 0 on all seven hub reports in the 2026-07-21 sweep |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | A `hub-reports/` folder outside a benchmark run keeps its type | The new test asserts a playbook `hub-reports/` file and `benchmark/reports/hub-reports/` are not companions, and the sk-doc suite passes |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: All seven hub reports exit 0 under `validate_document.py`.
- **SC-002**: The sk-doc Python suite passes one more test than its 459 baseline, and README parity stays empty.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The renderer keeps writing hub reports to `<run>/hub-reports/` | A new folder name would fall back to README rules again | The test pins the folder name, so a rename shows up as a failing test |
| Risk | The rule exempts a hand-written doc from section rules | Low | It needs both the `hub-reports` folder name and a `benchmark/reports/` run folder above it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None
<!-- /ANCHOR:questions -->

---


