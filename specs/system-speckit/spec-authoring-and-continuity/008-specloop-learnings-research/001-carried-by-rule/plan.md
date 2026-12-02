---
title: "Implementation Plan: Phase 1: carried-by-rule"
description: "Adds a warn-tier DECISION_CARRIED_BY validator rule: a Node helper parses the operator-decisions table and resolves each Carried by referent, and a shell wrapper maps its verdicts to RULE_STATUS. Proven by a fixture vitest suite and a strict run over a packet with 8 unlinked rows."
trigger_phrases:
  - "carried by rule plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: carried-by-rule

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash rule wrapper, Node ESM helper (`.mjs`, no build step) |
| **Framework** | The spec-kit validation orchestrator, which runs registry rules through `run_check` |
| **Storage** | None; the rule reads packet docs only |
| **Testing** | Vitest, `cli` project of `.skilled/skills/system-spec-kit/vitest.config.ts` |

Sources for this context: the orchestrator reads `validator-registry.json` on every run, so a new row needs no build (`runtime/lib/validation/orchestrator.ts:266-270`); it sources the rule and calls `run_check "$folder" "$level"` (`orchestrator.ts:156-166`); a non-zero exit or a status of `error` maps to error whatever the severity (`orchestrator.ts:330-341`, `:416-418`). Rule tests load `rules/*.sh` and `.mjs` from source, not from `dist/`.

### Overview
Add one rule pair beside the existing ones: `check-decision-carried-by-helper.mjs` reads the `operator-decisions` table of the packet's `decision-record.md` and prints one verdict line per row; `check-decision-carried-by.sh` turns those lines into a `warn` or `pass`. Register it at `warn`, document it, and prove it with a fixture suite plus a strict run on the measured packet, which must still end `RESULT: PASSED` while naming its 8 unlinked rows.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] From `.skilled/skills/system-spec-kit/`, `npx vitest run runtime/cli/tests/decision-carried-by-rule.vitest.ts runtime/cli/tests/validator-registry-doc-count.vitest.ts runtime/cli/tests/validate-runs-every-registry-rule.vitest.ts runtime/cli/tests/validate-help-lists-every-rule.vitest.ts runtime/cli/tests/validator-git-fsmonitor.vitest.ts --config vitest.config.ts` prints `Test Files  5 passed (5)`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Shell rule plus Node helper, the same split as `check-source-tags.sh` and `check-source-tags-helper.mjs`.

### Key Components
- **`runtime/cli/rules/check-decision-carried-by-helper.mjs`**: takes the packet folder, finds the repository root by walking up to a `.git` entry (a directory or a worktree's file), so it makes no `git` call that `validator-git-fsmonitor.vitest.ts` would have to clear. It reads `decision-record.md`, skips fenced lines, finds the `operator-decisions` anchor and the `Carried by` column by header name, splits cells on unescaped pipes (the writer escapes `|` as `\|` in `escapeCell`, `runtime/lib/continuity/decision-record-writer.ts:214-221`), and classifies each Q row. It exports its pure functions so the test can call them, as `check-source-tags-helper.mjs` does. It carries its own small splitter because the escape-aware `splitTableCells` in `runtime/lib/continuity/decision-table-matcher.ts:216` is not exported, and exporting it would put a shared module's contract and a `dist/` build in the path of a rule that has neither today.
- **`runtime/cli/rules/check-decision-carried-by.sh`**: `run_check` calls the helper and reads its lines. Any unresolved row sets `RULE_STATUS=warn` with one `RULE_DETAILS` line per row. A helper failure also warns, never errors, because REQ-006 forbids error at any mode.

Helper output, one record per line, tab-separated:

| Record | Fields | Meaning |
|--------|--------|---------|
| `SKIP` | reason | No decision record, no `operator-decisions` anchor, or no Q rows |
| `ROW` | id, verdict, referent | Verdict is `resolved`, `unlinked`, `no-referent` or `unresolved`; for `unresolved` the referent field names the first token that did not resolve |
| `CHECKED` | count | Rows read |

Referent tokens and where each one resolves:

| Token | Resolves when |
|-------|---------------|
| `T###` (whole token) | `tasks.md` has a line matching `^- \[[ xB]\] T###\b` |
| `REQ-###`, `SC-###` | `spec.md` has a line starting `\| REQ-### \|` or `- **SC-###**` |
| `AC-###` | `acceptance-criteria.md` has a line starting `\| AC-### \|` |
| `ADR-###` | `decision-record.md` has an `ADR-###` heading or an `ANCHOR:adr-###` marker |
| path ending in a doc or code extension, or holding a `/` | the file exists relative to the packet folder, else to the repository root, after stripping `:line`, `::anchor` or `#anchor` |
| the cell `Not linked to a requirement yet.` | never; verdict `unlinked` |

A row resolves only when it has at least one token and every token resolves. In a phase parent, an id token missing from the parent's docs is also looked up in each direct `[0-9][0-9][0-9]-*` child folder.

### Data Flow
`validate.sh` runs the orchestrator, which sources `check-decision-carried-by.sh` and calls `run_check <folder> <level>`. The wrapper runs `node check-decision-carried-by-helper.mjs <folder>`, reads the `SKIP`, `ROW` and `CHECKED` lines, and sets `RULE_STATUS`, `RULE_MESSAGE`, `RULE_DETAILS` and `RULE_REMEDIATION`, which the orchestrator prints as a `warn` or `pass` entry.

### Restraint pass
- Building nothing fails: the measured strict run on a packet with 8 unlinked rows ends `RESULT: PASSED` with 0 decision-record rules.
- Extending `SPEC_DOC_INTEGRITY` in place fails: it is error-tier, so the 221 cells with neither an id nor a path and the 32 unlinked markers in the measured corpus would fail strict runs.
- A shell-only rule fails phase 2: the worklist must read the same verdicts from a CLI, and logic inside a sourced rule cannot be called from one. The helper is the one new module; no flag, cutoff, template change or new dependency is added.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup re-runs the measured strict validation and reads the writer's row format. Implementation adds the helper, the wrapper, the registry row and the docs. Verification runs the new vitest suite and the four registry-coupled suites, then a strict run on the measured packet that must end `RESULT: PASSED` with a `DECISION_CARRIED_BY` warning naming 8 rows.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`runtime/cli/tests/decision-carried-by-rule.vitest.ts` builds throwaway packets with `mkdtempSync`, the way `measured-behavior-rule.vitest.ts:49-66` does, and runs the rule with `bash -c 'source "$1"; run_check "$2" 1; ...'`, printing status, message and details as `check-source-tags.vitest.ts:274-284` does. One fixture per verdict covers REQ-001 to REQ-010: no record, the unlinked marker, a task that exists and one that does not, a doc path with `::anchor` and `:line`, a missing path, a prose-only cell, a requirement id, an escaped pipe, an extra column, and a phase parent whose task lives in a child. The helper's line protocol is asserted by spawning `node` on a two-row fixture. A final assertion checks the registry row's severity is `warn` and that no fixture produced a status other than `pass` or `warn`.

The registry-coupled suites must also pass unchanged: `validator-registry-doc-count`, `validate-runs-every-registry-rule`, `validate-help-lists-every-rule` and `validator-git-fsmonitor`. `test-validation-system.cjs:1159-1212` checks that each `rules/*.sh` row has its file and a `run_check()`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`bash` and `node`, both already required by `validate.sh`. No new package.

| Depends on | Why | Contract that must not break |
|------------|-----|------------------------------|
| `formatDecisionRow` in `runtime/lib/continuity/decision-record-writer.ts:218-221` | Writes the rows the helper reads | Carried by is the last cell and pipes are escaped as `\|` |
| `validator-registry.json` | Lists the rule | Every "N-rule registry" claim must equal its length (`validator-registry-doc-count.vitest.ts`) |
| `run_check` contract in `runtime/cli/rules/README.md` | The orchestrator calls it | `run_check` returns 0 and reports only through `RULE_*` |

Docs this phase updates, under `.skilled/skills/system-spec-kit/`: `references/validation/validation-rules.md` (summary row and section), `README.md` lines 44 and 189 (42 becomes 43), `SKILL.md` (one line beside the measured-behavior warning), `runtime/cli/rules/README.md` (the helper list), `references/validation/decision-format.md` (one sentence after the `operator-decisions` line), and a feature-catalog entry with its playbook scenario, following the `measured-behavior-block.md` pair.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the rule reports `error`, fails any registry-coupled suite, or slows `validate.sh` on a large phase parent. Revert the one commit, or remove the registry row alone: the orchestrator runs only rows the registry lists, so the two rule files then sit unused.
<!-- /ANCHOR:rollback -->

---
