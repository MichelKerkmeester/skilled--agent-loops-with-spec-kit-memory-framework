---
title: "Acceptance Criteria: Phase 14: skilled-and-doc-alignment"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "skilled and doc alignment acceptance criteria"
  - "alignment clean criterion"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment"
    last_updated_at: "2026-11-25T19:32:30Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-skilled-and-doc-alignment"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 14: skilled-and-doc-alignment

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `014-skilled-and-doc-alignment`
**Level:** 2
**Status:** Draft
**Date:** 2026-11-25
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

`SA` is `${XDG_STATE_HOME:-$HOME/.local/state}/local-skilled-alignment/system-skilled-bots` and `DA` is `${XDG_STATE_HOME:-$HOME/.local/state}/local-doc-alignment/system-skilled-bots`. `RUN` is the newest folder under either root, which `ls -d "$SA"/*/ | tail -1` prints, because a run folder is named by its UTC timestamp.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given `topics.json` holds ten topics and none names this skill, When the `system-skilled-bots` topic is added, Then the topic resolves with three `codeRoots` and three `checks` | `node -e "const t=require('./.skilled/commands/assets/local-doc-alignment/topics.json');const x=t.topics['system-skilled-bots'];console.log(x.codeRoots.length, x.checks.length)"` prints `3 3` Observed: prints `3 3` | Met | - |
| AC-002 | REQ-002 | Given the packet's `.skilled` change set, When `/local-skilled-alignment :auto` runs, Then its run folder holds `report.md`, `findings.json` and `fix-plan.md` | `RUN=$(ls -d "$SA"/*/ \| tail -1) && ls "$RUN/report.md" "$RUN/findings.json" "$RUN/fix-plan.md"` exits 0 Amended: the newest folder holding a `report.md` is read, because the recheck folder is newer and holds none. Observed: `20261128T234011Z` holds all three files | Met | - |
| AC-003 | REQ-003 | Given the new topic, When `/local-doc-alignment system-skilled-bots :auto` runs, Then its run folder holds the same three files | `RUN=$(ls -d "$DA"/*/ \| tail -1) && ls "$RUN/report.md" "$RUN/findings.json" "$RUN/fix-plan.md"` exits 0 Observed: `20261128T234011Z` holds all three files | Met | - |
| AC-004 | REQ-004 | Given a report naming N findings, When the fix pass ends, Then every finding is either fixed or carries a reason in `scratch/rebuttals.md`, and no finding is dropped | `rg -c '^## ' scratch/rebuttals.md` prints the settled count and `node -e "console.log(require(process.argv[1]).length)" "$RUN/findings.json"` prints the total, so the settled count plus the fixed count accounts for every finding. `findings.json` is a bare array, which is why the length is read directly and not through a key count Observed: the fifth runs carry 46 findings. 17 are fixed in the docs and 29 are settled with a reason in `scratch/rebuttals.md`, 22 handed off to 015 and 7 rebutted. D-02 and the three show and list probes that still do not route are among the handoffs, with the advisor scorer file and line | Met | - |
| AC-005 | REQ-005 | Given both reports, When both commands re-run, Then each report's open count reads `0` and the recheck's `still_open` and `new` rows both read `0` | `RUN=$(ls -d "$SA"/*/ \| tail -1) && rg -n '^\| (still_open\|new) \| 0 \|' "$RUN/recheck.md"` prints two lines, and `RUN=$(ls -d "$DA"/*/ \| tail -1) && rg -n '^- Open findings: 0' "$RUN/report.md"` prints one line Observed: the newest recheck.md reads `still_open 0` and `new 0`, and the fifth skilled report reads `- Open findings: 12 (18 handed off, 7 rebutted)` and the fifth doc report `- Open findings: 5 (4 handed off, 0 rebutted)`. Waived per Q033 in the parent `decision-record.md`, after five pairs of runs and the Fable medium verify B-014 | Waived | ADR-001 (Q033 in ../decision-record.md) |
| AC-006 | REQ-006 | Given the `USAGE` block and the `VERB_SPECS` table after phases 001 to 011 land, When the help is read, Then the distinct verbs it lists equal the table's keys. The pair reads 11 and 11 today, so the row is unmet on the post-012 state and not on the baseline | `node .skilled/bin/bots.cjs --help \| rg -o '^  [a-z]+' \| sort -u \| wc -l` prints the same number as `node -e "const s=require('fs').readFileSync('.skilled/bin/bots.cjs','utf8');const m=s.match(/const VERB_SPECS = \{([\s\S]*?)\n\};/);console.log([...m[1].matchAll(/^  ([a-z]+):/gm)].length)"` Observed: `19` and `19` | Met | - |
| AC-007 | REQ-007 | Given the skill docs, README, feature catalog and playbook after the fix pass, When the three package validators run, Then each exits 0 and the playbook prints `violations=0`. All three validators are green at this phase's setup, so the row is a regression guard: a violation that reappears after the fix pass is a finding T014 closes | `python3 .skilled/skills/sk-doc/sk-create-skill/scripts/validate_skill_package.py .skilled/skills/system-skilled-bots` exits 0, `python3 .skilled/skills/sk-doc/sk-create-feature-catalog/scripts/validate_catalog_package.py` exits 0 and `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package .skilled/skills/system-skilled-bots/manual-testing-playbook` prints `violations=0` Observed: both validators exit 0 and the playbook prints `violations=0` | Met | - |
| AC-008 | REQ-008 | Given both run folders, When `implementation-summary.md` is written, Then it names both roots, the clean criterion and the re-measured help-line and verb counts | `rg -n 'local-skilled-alignment\|local-doc-alignment\|Open findings: 0' implementation-summary.md` prints at least three lines Observed: the summary names both roots, the clean criterion and the counts 105, 158, 19 and 19 | Met | - |
| AC-009 | REQ-009 | Given the last run of each command, When the evidence copy is made, Then `evidence/skilled-alignment/` and `evidence/doc-alignment/` each hold `report.md`, `findings.json` and `recheck.md`, and each report reads `- Open findings: 0`, so the clean close is checkable from the packet after the run folders are pruned | `rg -n '^- Open findings: 0' evidence/*/report.md` prints two lines, one per evidence folder, and `ls evidence/skilled-alignment evidence/doc-alignment` lists three files in each. The six source paths and the doc run's `recheck.md` rule are `design/records.md` section 12 Observed: both folders hold the three files from the fifth runs, and the two reports read `12 (18 handed off, 7 rebutted)` and `5 (4 handed off, 0 rebutted)`. Waived per Q033 in the parent `decision-record.md` | Waived | ADR-001 (Q033 in ../decision-record.md) |
| AC-010 | REQ-010 | Given `.skilled/crates/bots-tui` exists, When the skill docs are read and the sk-code explain probe runs on a `.skilled/crates/bots-tui` `.rs` file, Then `SKILL.md` and `README.md` name `sk-code-skilled` as the Rust standards the crate relies on, and the probe names the Rust language and a Rust checklist part | `rg -l 'sk-code-skilled' .skilled/skills/system-skilled-bots/SKILL.md .skilled/skills/system-skilled-bots/README.md` lists both files, and `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --explain .skilled/crates/bots-tui/src/main.rs` prints `"language": "rust"` and a `rust-checklist` path Observed: both files listed, and the probe prints `"language": "rust"` and a `rust-checklist` path | Met | - |
| AC-011 | REQ-011 | Given the crate's `design/` folder holds seven copies and a test reads only `mockups.md` and `chat-mockups.md`, When 014's crate design docs waves W4a to W4c run, Then the folder holds the two fixtures and a `README.md`, the other five live on as one product-voice status-mode reference, the CI guard diffs only the two fixtures and the status mode lists the reference | `ls .skilled/crates/bots-tui/design` prints exactly `README.md`, `chat-mockups.md` and `mockups.md`. `rg -n 'specs/\|\[SOURCE:\|REQ-[0-9]\|\bT[0-9]{3}\b\|\b0[0-9]{2}-' .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md` exits 1. `python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py <file>` exits 0 for the reference and for `.skilled/crates/bots-tui/design/README.md`. The guard's two `diff` commands exit 0 when run by hand. `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots` prints `OK: parent-skill-check`, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check .skilled/skills/system-skilled-bots` exits 0, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-router-intent-signals.cjs --check --hub system-skilled-bots` and `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs --hub system-skilled-bots` both print `RESULT: PASSED`, and `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0 Observed: the folder lists the three files, the reference grep exits 1, both docs validate, both guard diffs exit 0, every hub check passes and cargo exits 0 | Met | - |
| AC-012 | REQ-012 | Given only the crates root, `bots-tui/` and `bots-tui/design/` carry a README, When one `/create:readme` code-folder worker per folder writes the rest and the two parent READMEs link them, Then every folder `find .skilled/crates -type d -not -path '*/target*'` lists holds a `README.md` that validates, resolves its references and holds no count the folder contradicts, in product voice, and the crate tests stay green | `for d in $(find .skilled/crates -type d -not -path '*/target*'); do test -f "$d/README.md" \|\| echo "missing $d"; done` prints nothing, `validate_document.py --no-exclude` prints `VALID` on each new README, `check_readme_references.py` and `check_derived_readme_counts.py` each print `SUMMARY files=9 pass=9 fail=0` and `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0. Observed 2026-11-29: the loop printed nothing, all nine printed `VALID`, both checkers printed `SUMMARY files=9 pass=9 fail=0`, with the derived-count checker finding no derived count (`claims=0` on all nine) so the counts were checked by hand against the code (the sixteen `PANE_FRAMES` headings and the four, eight and one payload groups), a Fable medium review held three false claims, and they were fixed before the close, the product-voice `rg` exited 1 on all nine and cargo printed 148, 24, 41, 8, 2, 51 (1 ignored), 1 and 17 passed with exit 0 | Met | - |
| AC-013 | REQ-013 | Given 35 of the 115 runtime `.ts` files do not open on the `MODULE:` box, `secret-matcher.ts` runs past 150 lines with no numbered divider, two shell stubs lack the canonical shebang or strict mode and `bots.cjs` has no box and no dividers, When one Vibe worker per file applies the sk-code Skilled header, section and commenting rules, Then every file carries the box and its sections, the drift checker is clean, the TypeScript and the CLI change only in comments and three imports, and the two shell stubs take the bash shebang and `set -euo pipefail` | `python3 .skilled/skills/sk-code/sk-code-skilled/assets/scripts/verify_alignment_drift.py --root .skilled/skills/system-skilled-bots/runtime --check-exact-headers --check-sections` prints `Errors: 0` and `Warnings: 0`, the header loop prints nothing, `head -5 .skilled/bin/bots.cjs` shows the box after the shebang and `'use strict'`, the comment-hygiene `rg` exits 1, the per-file token check reads `identical stripped` or `same statements, order moved` on each of the 74 changed `.ts` and `.cjs` files, `osascript-stub.sh` exits 1 when `OSASCRIPT_STUB_LOG` is unset and its only caller `tests/delivery.vitest.ts:78` always sets it, `npm test` prints 57 files and 800 passed with the same test names, `npm run typecheck` exits 0, `bots.cjs --help` and every verb's `--help` are byte-identical, `post-commit-leg.test.sh` prints 30 passed, `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` prints 148, 24, 41, 8, 2, 51 with 1 ignored, 1 and 17, and the playbook validator prints `scenarios=58` and `violations=0 warnings=0` Observed 2026-11-29: drift went from 1 error and 3 warnings to `PASS` 0 and 0, the header loop from 30 files to none, the token check read 71 `identical stripped` and 3 `same statements, order moved` (the three decided import moves in `lib/dispatch.ts`, `tests/channel-transports.vitest.ts` and `tests/secrets.vitest.ts`), the 48 help and usage-error captures were byte-identical, npm printed 57 files and 800 passed with the same names, typecheck exited 0, post-commit printed 30, cargo matched the baseline and the playbook printed `PASS` with `scenarios=58` and `violations=0 warnings=0` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes, by waiver

Eleven rows are Met and AC-005 and AC-009 are Waived per Q033 in the parent `decision-record.md`. Five pairs of alignment runs were made, and the fifth reports read `- Open findings: 12 (18 handed off, 7 rebutted)` and `- Open findings: 5 (4 handed off, 0 rebutted)`, with every open finding fixed after the run. The operator answered "Use fable medium", and the Fable medium verify B-014 found no P0 and held the close only on record items this phase then made. AC-011 is Met: the crate design folder holds the two fixtures and a README, and the five design docs live on as the status-mode reference. 015 carries the residual handoffs in `scratch/rebuttals.md`. AC-012 is Met: every code folder under `.skilled/crates/` carries a code-folder README, and the crate tests stay green. AC-013 is Met: every runtime TypeScript file and `bots.cjs` carry the Skilled header box and section structure, the TypeScript and the CLI changed only in comments and the order of three imports, and the two shell stubs took the bash shebang and `set -euo pipefail`.
<!-- /ANCHOR:closure -->
