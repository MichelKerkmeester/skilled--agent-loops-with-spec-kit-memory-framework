---
title: "Implementation Summary: 002-capture-guard-and-validators"
description: "Not started. The capture token guard will key on the file name, two path validators will match their siblings, the adopt allowlist will be exported and asserted, a marked-section capture will refuse instead of throwing, and pre-commit will name only a remedy that works."
trigger_phrases:
  - "capture guard and validators implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/002-capture-guard-and-validators"
    last_updated_at: "2026-12-08T19:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Phase planned from the overlay-engine deep review"
    next_safe_action: "Wait for phase 1 to merge, then run /speckit:implement on this folder"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs"
      - ".skilled/skills/system-skilled-doctor/references/overlays.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-005-002-capture-guard-and-validators"
      parent_session_id: null
    completion_pct: 0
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

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-capture-guard-and-validators |
| **Completed** | Not started |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing yet. This phase is planned and starts after phase 1 merges.

### 002-capture-guard-and-validators

A capture will refuse a token-named file by its name, the way a read does, so a checkout under a folder such as `tokenizer-service` can capture again. The other six findings each get a fix and a failing-first test, or for R1-P2-001 a closing probe.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `spec.md`, `plan.md`, `tasks.md` | Created | The phase plan |
| `scratch/token-and-case-probe.test.cjs`, `scratch/state-key-probe.test.cjs`, `scratch/marked-section-repro.test.cjs` | Created | The probes the Measured Behavior block quotes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not started. `tasks.md` holds the ordered steps and the check for each one.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Close R1-P2-001 with evidence and change no code | Both case probes ran with no `escapes the sync root` line, because every `relativeKey` call gets a path built from `ctx.root` |
| Keep three secret-name policies instead of one shared predicate | After the capture guard uses `isTokenName`, reads, captures and adopts differ by design: exact paths, entry scope and an extension allowlist |
| Change the `pre-commit` remedy line, not its filter | Exempting env-named keys would let an unowned change to a vendored file pass `strictWrites` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Planning docs: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` | Run at the end of planning. Phase work not started |
| Probes on the engine at `810f29a2818` | The token-folder capture exits 2, `links` accepts `../escape`, the marked-section capture throws raw, and both case probes print `escapes=false` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Planned, not built.** Every line in `tasks.md` is still open.
2. **A capture given an absolute path in another case than `--root`** prints `refuse: path is not an overlay destination`. It is outside this phase and named in `spec.md` as a follow-up.
<!-- /ANCHOR:limitations -->

---
