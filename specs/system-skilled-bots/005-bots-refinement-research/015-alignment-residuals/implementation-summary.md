---
title: "Implementation Summary"
description: "A person's new answer now reaches a grant-answered run, retention and the quarantine list are tighter, bots grants list routes without moving any other routing result, and the local alignment battery now checks Rust changes."
trigger_phrases:
  - "bots alignment residuals implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/015-alignment-residuals"
    last_updated_at: "2026-12-12T09:30:00Z"
    last_updated_by: "claude"
    recent_action: "Fixed the five runtime findings, the trailing list verb in the scorer and the Rust surface"
    next_safe_action: "Push and merge once the operator gives the go-ahead"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/answer.ts"
      - ".skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts"
      - ".skilled/skills/system-skilled-bots/runtime/lib/status-index.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "4f6a06d2-2153-4731-a807-4f2a7910af92"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "P2-2: store a person's new words over a grant's answer (operator choice)"
      - "Fix the shared scorer rather than the bots vocabulary (operator choice)"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 015-alignment-residuals |
| **Completed** | 2026-12-12 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The three items phase 014 left with a reason are fixed. A person's new answer to a grant-answered item now reaches the resumed run. `bots grants list` routes to the bots hub, and no other routing result moved. A Rust change now fires the crate's cargo gates in the local alignment battery.

### Five runtime fixes

- **P2-1**: `runBot` lost a branch that mapped a mismatch refusal. Context resolution honours a job's pin and never reports a mismatch, so the branch could not run. The shell guard still owns that refusal.
- **P2-2**: a standing grant can answer an item whose resume then goes missing. An answer with different words now replaces the grant's words before the resume is queued, and drops the grant id. The same words keep the grant's answer and only queue the resume.
- **P2-3**: a request queued again from quarantine shows only in its live folder, not in the quarantine groups as well.
- **P2-4**: retention removes a planned done file only when it is a plain file whose resolved folder is its own identity's `requests/done`, the check run folders already passed.
- **P2-5**: a done folder at or under its bound is listed but not parsed.

### The trailing list verb

Both `bots grants list` and `list the bots grants` scored 0.614, yet the first came out at confidence 0.25. The read-only floor fires on `list` anywhere in the prompt. The lift for a skill's own multi-word signal only accepted a leading verb. It now accepts a closing one too. A verb mid-prompt and a one-word signal still keep the floor.

### Rust in the alignment battery

Surface S17 fires on `.rs`, `Cargo.toml` and `Cargo.lock` changes. It runs the bots-tui crate's `cargo fmt --check`, `cargo clippy` and `cargo test`, each matched to its step in the `bots-tui` CI job. Lane A reviews it. The map is the operator's gitignored local file, so this part reaches only this machine and is not in the commit.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`, `answer.ts`, `request-queue.ts`, `status-index.ts` | Modified | The five fixes |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts`, `request-queue.vitest.ts`, `status-index.vitest.ts` | Modified | One test per changed behaviour |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts` | Modified | Closing verb lifts the skill's own signal |
| `.skilled/skills/system-skilled-advisor/runtime/tests/scorer/route-gates.vitest.ts`, the regression dataset | Modified | Gate test and an end-to-end case |
| `.skilled/skills/system-skilled-advisor/SKILL.md`, `changelog/v2.1.3.0.md`, `.skilled/changelog/skilled/v4.2.2.0.md` | Modified / Created | Version 2.1.3.0 and release notes |
| `.skilled/commands/assets/local-skilled-alignment/surface-map.yaml` (local, gitignored) | Modified | Surface S17 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each finding was reproduced on origin/main before any edit. The advisor's vitest suite, scorer eval and regression suite were captured before the scorer changed, then rerun and compared metric by metric. Each runtime test was run against main's unfixed files to show it fails, then against the fix. The S17 rows were planned and run on a range that touches Rust, and planned on a range that does not.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Store new words over a grant's answer (P2-2) | The operator chose it. No run has read the grant's words yet, so the person's words are the ones that should reach it |
| Fix the shared scorer, not the bots vocabulary | The operator chose it. The cause was the gate, so a vocabulary patch would have treated one prompt only |
| Accept the verb only at the edges of the prompt | A verb in the middle often belongs to a longer request, so the floor still holds there |
| Keep P2-1's refusal detail as the resolved reason | The callers read the cause. Changing the detail would change output for no finding |
| Name the one crate in S17 rather than add a battery mode | The repository holds one crate, and the battery's per-package mode reads `package.json` only |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Bots `npm run typecheck` | Exit 0 |
| Bots `npx vitest run --no-coverage` | 1975 passed in 104 files, against 1972 before the three new tests |
| New runtime tests on main's unfixed files | The P2-2, P2-3 and P2-4 tests fail, and the same-words test passes |
| Advisor `npm run typecheck` | Exit 0 |
| Advisor `npx vitest run` | 3593 passed, 4 skipped, against 3591 before the two new gate tests |
| `capture-scorer-eval-baseline.mjs` | Every metric equals its baseline: 161/196, 49/63, 21/24, unknown 14, gold-none false fire 5. The miss list is identical |
| `skill_advisor_regression.py` | 88/88, against 86/86 before the added case |
| `advisor_recommend` after the rebuild | `bots grants list` 0.8676, `bots grants show` 0.8439, `bots routines list` 0.9427, all `system-skilled-bots`. `bots list` and `grants list` abstain |
| `run-battery.cjs --surfaces S17` on a Rust range | `fired=S17 pass=3 fail=0`. A range with no Rust plans 0 rows |
| `quality-gate.cjs` and `check-comment-hygiene.sh` on the nine changed TypeScript files | 0 findings, exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **S17 names one crate.** A second Rust crate needs its own rows until the battery can find crates by `Cargo.toml`.
2. **The surface map change is local.** It lives in the operator's gitignored alignment command, so another machine does not get S17.
<!-- /ANCHOR:limitations -->

---
