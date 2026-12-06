---
title: "Capability report"
description: "Joins each catalog feature's listed tests to a vitest report and a cargo test log and prints one row per feature, where a feature with no passing automated test never reads as a pass."
trigger_phrases:
  - "capability report"
  - "which features have passing tests"
  - "feature test coverage report"
version: 1.0.0.0
---

# Capability report

## 1. OVERVIEW

Joins each catalog feature's listed tests to a vitest report and a cargo test log and prints one row per feature, where a feature with no passing automated test never reads as a pass.

The catalog names each feature's test files and the playbook its manual scenarios, but nothing said which feature has a passing automated test today and which rests on a manual scenario alone. The report answers that from results a run already produced, and it runs no test itself.

---

## 2. HOW IT WORKS

`node .skilled/skills/system-skilled-bots/scripts/capability-report.cjs [--catalog <dir>] [--vitest <report.json>] [--cargo <test.log>] [--json]` reads every feature file under the catalog and the rows of its "Validation And Tests" table. A `.vitest.ts` row is matched to the vitest JSON report by its path, a crate `tests/<name>.rs` row to the cargo log's `Running tests/<name>.rs` block and its `test result:` line, and a `Manual playbook` row is counted as a manual scenario. Fixtures, harnesses and references are not tests and are left out.

A feature reads `pass` only when every automated test it lists passed in the given results, `fail` when one failed and `not run` otherwise: a feature that lists no automated test, or one whose test is absent from the results, never reads as a pass. Each row prints the feature, its verdict, the automated tests that passed out of those listed and the manual scenario count, and a last line counts the verdicts. `--json` prints the same rows with each test's status. The report exits 1 when a feature failed, 0 otherwise, and 2 when the catalog is missing or a results file does not read. The vitest report comes from `npx vitest run --reporter=json --outputFile=<file>` in the runtime, and the cargo log from `cargo test` piped to a file.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/scripts/capability-report.cjs` | Script | Reads the catalog tables and the two result formats and prints the rows |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/capability-report.vitest.ts` | Vitest | Every verdict from a five-feature catalog, no results read as not run, the shipped catalog read and the two input refusals |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/capability-report-rows.md` | Manual playbook | The report over the shipped catalog with a real vitest report and a cargo log |

---

## 4. SOURCE METADATA

- Group: Foundations
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `foundations/capability-report.md`

Related references:
- [../terminal-screen/terminal-screen.md](../terminal-screen/terminal-screen.md) - the crate whose cargo results the report reads
- [state-layout.md](state-layout.md) - the foundations group this entry sits in
