---
title: "Acceptance Criteria: Phase 12: crate-move"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "crate move acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/012-crate-move"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-012-crate-move"
    recent_action: "Met every criterion with observed evidence"
    next_safe_action: "Coordinator merges and amends epic criterion 6"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-012-crate-move"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 12: crate-move

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `020-terminal-ux-build/012-crate-move`
**Level:** 3
**Status:** In Progress
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one. Every command runs from the repository root with `CR=.skilled/skills/system-skilled-bots/runtime/bots-tui` and `L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the rename commit, When its file status is listed, Then every entry is a pure rename and history follows | `git show --name-status --format= 75c52a860a7 \| cut -c1-4 \| sort \| uniq -c` printed `210 R100`, and `git log --follow --oneline -- $CR/src/main.rs` reaches `ba9f30f270e`, the commit that added the crate. Observed 2026-12-05 at `.skilled/bin/bots.cjs:3254` | Met | - |
| AC-002 | REQ-002 | Given the crate at `$CR`, When the crate gate runs, Then it is green | `cargo fmt --check --manifest-path $CR/Cargo.toml` exit 0, `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exit 0 with 1,090 passed, 0 failed, 1 ignored. Observed 2026-12-05 at `.github/workflows/bots-runtime.yml:157` | Met | - |
| AC-003 | REQ-003 | Given the tree outside `specs/`, When the old path is searched, Then nothing names it | `rg -l 'crates/bots-tui' --hidden -g '!**/target/**' -g '!specs/**' .` printed nothing, exit 1. Observed 2026-12-05 at `.gitignore:63` | Met | - |
| AC-004 | REQ-004 | Given the runtime, When its suite and typecheck run through the lock, Then both pass | `bash $L "$PWD/.skilled/skills/system-skilled-bots/runtime" npm test` exit 0, 74 files and 1,654 tests passed. `npm run typecheck` through `$L` exit 0. Observed 2026-12-05 at `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:882` | Met | - |
| AC-005 | REQ-005 | Given the crate and its 2.4 GB `target/` inside the skill, When the routing and hub tools run, Then each passes | `node .skilled/bin/compiled-route-sync.cjs --check` exit 0 (`all 9 hubs resolve`). `generate-router-intent-signals.cjs --check --hub system-skilled-bots` printed `RESULT: PASSED`. `parent-skill-check.cjs .skilled/skills/system-skilled-bots` exit 0 (`all hard invariants passed, 0 warnings`). `derive-command-bridges.cjs --check` exit 0. Observed 2026-12-05 at `.skilled/bin/bots.cjs:3254` | Met | - |
| AC-006 | REQ-005 | Given the same tree, When the doc tools run, Then each passes and the skill check runs to a result | `validate-playbook-package.cjs --package system-skilled-bots` printed `PASS ... scenarios=88 ... violations=0`. `test_readme_manifest.py` printed `manifest=reproducible`. `sk-skill-check.cjs .skilled/skills/system-skilled-bots` ran to `Result: FINDINGS (2)`, both on files this child does not touch, where it had exited 2 with `ENOBUFS` before the packager ignore. `skill_graph_scan` completed with `scannedFiles: 28`. Observed 2026-12-05 at `.skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py:725` | Met | - |
| AC-007 | REQ-005 | Given the packager change, When its regression suite runs, Then it passes with the crate tests | `python3 -m pytest -q .skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` printed `48 passed`, two of them the crate root and build-output tests. Observed 2026-12-05 at `.skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py:816` | Met | - |
| AC-008 | REQ-006 | Given the frame writer and 011's mockups, When they run, Then nothing changes | `bash $CR/design/write-frames.sh` exit 0 and `git status --short` matched its state before the run. `/usr/bin/python3 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/design/mockups/build.py --check` printed `checked=18 stale=0`. Observed 2026-12-05 at `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/write-frames.sh:17` | Met | - |
| AC-009 | REQ-007 | Given the parent records, When the goal and the epic counts are checked, Then they hold | `check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` printed `RESULT: PASSED (5/5 checks)`, `goal.cjs packet` printed `packet_durable_chars=4000` and `packet_budget=ok`, and the epic counts command printed `20`, `20`, `20`, `19`. Observed 2026-12-05 at `specs/system-skilled-bots/003-openbot-parity-build/spec.md:323` | Met | - |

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

**Closeable:** Yes

Every criterion is met. The epic goal's criterion 6 still names the old `--manifest-path` until the coordinator amends it after the merge (Q109).
<!-- /ANCHOR:closure -->
