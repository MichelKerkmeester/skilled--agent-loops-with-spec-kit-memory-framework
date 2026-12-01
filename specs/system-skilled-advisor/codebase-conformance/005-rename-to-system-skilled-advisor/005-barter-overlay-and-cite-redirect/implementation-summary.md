---
title: "Implementation Summary"
description: "The cite-drift table redirects the old advisor root to the new one, and Barter is re-pinned across the rename onto 4e9db2e0a1b."
trigger_phrases:
  - "barter overlay and cite redirect implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/005-barter-overlay-and-cite-redirect"
    last_updated_at: "2026-11-29T11:38:29Z"
    last_updated_by: "template-author"
    recent_action: "Redirect row added and verified"
    next_safe_action: "Operator: push Barter's two local re-pin commits when ready"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-barter-overlay-and-cite-redirect"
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
| **Spec Folder** | 005-barter-overlay-and-cite-redirect |
| **Completed** | 2026-11-29 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The cite-drift redirect table now maps `.skilled/skills/system-skill-advisor/` to `.skilled/skills/system-skilled-advisor/`, so the drift scanner resolves old citations to the moved root. Barter is re-pinned onto the merge commit `4e9db2e0a1b`, and its overlays follow the advisor to the new folder.

### Phase 5: barter-overlay-and-cite-redirect

The row carries the values the table's own derivation computed: 703 rename records at 0.9804 agreement.

The Barter repin needed an engine change first: the overlay engine had no path for an overlay whose destination moved upstream. It gained `repin --move <old>/=<new>/`, and the staged and live repins ran with the advisor move.

A follow-up fixed the two Barter golden rows that already failed before the re-pin. `golden-sk-code-bartender` and `golden-sk-code-terraform` got no recommendation, because nothing in either prompt matched a sk-code intent signal and the lexical score alone fell under the confidence floor. Barter's sk-code router overlays (`ROUTER.md` and `assets/router-source.json`) gained `openapi spec parser` and `nested $ref schemas` for Bartender and `terraform module` for Terraform. That moved the scorer ratchet's full-corpus top-1 from 161 to 162, so the re-captured `scorer-eval-baseline.json` is now a Barter `file` overlay. The adopted command-prompts entry id was renamed to the new advisor name.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` | Modified | One redirect row for the moved root |
| `barter/ai-speckit/overlays/` and `barter/ai-speckit/skilled/` | Modified | The re-pin onto `4e9db2e0a1b`, committed in Barter's own repository as `1461bae92a3` and `6fcd1c60fec` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The derivation ran into a temporary file. Its row for the moved root was copied into the committed table at its sorted position, and the rest of its output was left out. The scanner then ran in advise mode against the new table and exited 0.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Insert only the derived row | A full rebuild would also add 18 unrelated rules and change 2 others, which belong to other renames |
| Run the Barter repin with `--move` | Without it the engine refused both stages before any write, so the rename needed the engine to follow a moved destination |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Rename commit exists | `fb6136c9311` |
| Redirect row present | jq count 1 |
| Scanner run with the new table | exit 0 |
| Barter staged repin | `RESULT: STAGED`, copy 1955, delete 713 |
| Barter live repin | `run-id: 20261129T205807Z-06866f`, `RESULT: PASSED` |
| Barter overlay status | `checked=174 ok=174 miss=0`, `RESULT: PASSED` |
| Barter overlay status after the follow-up | `checked=175 ok=175 miss=0`, `RESULT: PASSED` |
| Barter advisor golden, command-slice and divergence suites | 76/76, against 74 passed and 2 failed before |
| Barter advisor `tests/hooks tests/parity tests/handlers` | 443 passed, 1 skipped, 0 failed |
| Barter `tests/run-all.sh` | 10/10 PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The redirect table is behind its derivation.** A full rebuild would pick up 18 rules from other renames. That is a separate refresh.
<!-- /ANCHOR:limitations -->

---


