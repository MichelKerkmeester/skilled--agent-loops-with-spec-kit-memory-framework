---
title: "Implementation Summary: Phase 1: action-rules-to-skills"
description: "Seven action rules now live as skill references beside the workflows that apply them, every live pointer names the new path and only the three reply rules remain in the rules folder."
trigger_phrases:
  - "action rules to skills implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills"
    last_updated_at: "2026-12-09T11:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Moved seven rules, retargeted pointers, all checks green"
    next_safe_action: "Implement 002-reply-card-delivery"
    blockers: []
    key_files:
      - ".skilled/skills/sk-code/shared/references/universal/evidence-and-proof.md"
      - "AGENTS.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "repo-rule-slimdown-2026-12-09"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 1: action-rules-to-skills

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 001-action-rules-to-skills |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The seven action rules now sit beside the skill workflows that apply them, so a session that loads sk-code's debug or verify workflow is one link from the rule behind it. Only the three reply rules remain in `.skilled/repo-rules/`.

### Phase 1: action-rules-to-skills

Each moved file is a skill reference now. The rule statement and its firing conditions open the file as `1. OVERVIEW`, and the old sections follow one number higher. Every section reference that the renumber shifted was updated, inside the moved files and in the documents that cite them.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `sk-code/shared/references/universal/{evidence-and-proof,root-cause-and-debugging,prevent-overengineering,scope-discipline}.md` | Moved | Rules the implement, debug and verify workflows apply |
| `sk-git/references/blast-radius.md` | Moved | Reversibility and the stop-for-yes ladder |
| `cli-external-orchestration/shared/references/delegation-and-orchestration.md` | Moved | The orchestrating posture for dispatch |
| `sk-doc/sk-create-skill/references/parent-skill/skill-hub-routing.md` | Moved | What may be claimed about hub wiring |
| `AGENTS.md`, `agents-md-manifest.json` | Modified | Pointers and section numbers retargeted, manifest regenerated |
| Orchestrate agent in six runtime folders | Modified | Delegation pointer retargeted |
| sk-code workflow references, speckit plan and complete assets, the three reply rules, `creation-standards.md` | Modified | Pointers and section numbers retargeted |
| `REPO RULES.md`, `.skilled/repo-rules/README.md` | Modified | The fourteen router rows and seven README rows of the moved rules removed |
| `repo-rules/{seven rules}.md` | Deleted | Root links to the moved files |
| `sk-doc` and `sk-git` leaf manifests, `sk-git/leaf-aliases.json` | Regenerated | The new reference files are enumerated |
| `agents-md-check.test.cjs`, `agents-md-embed.test.cjs` | Modified | Router tests aimed at a row that still exists |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

`git mv` carried each file so history follows it, and `scratch/convert-rule.py` rewrote the header, built the overview, renumbered and shifted the self references. A normalized line comparison against HEAD showed no line missing or added in any of the seven. The routing drift checks, the corpus checker, the AGENTS.md checks and the doctor and sk-doc suites ran from the final state.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Renumber sections and shift every citation | The reference validator requires an overview, and a section 0 or an unnumbered overview leaves warnings |
| Keep the old paths in the manifest history bodies | Doctor matches a consumer's section against those bodies to call it stale-known, so rewriting them would misclassify consumer copies |
| Leave the three synthetic test paths | The tests build their own fixture tree and only use the path as a string |
| Drop the hub-routing intro's router carve-out sentence | It described a section of the router this packet retires |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `validate_document.py` on the seven references | PASS, VALID with 0 issues each |
| `check-repo-rules.cjs` | PASS, `RESULT: PASSED (11/11 checks)` over three rules |
| `agents-md-manifest.cjs --check`, `agents-md-check.cjs --source` | PASS, prefix 16,298 of 16,384 bytes, `STATUS=OK rows=12 findings=0` |
| `check-rule-copies.js` | PASS, all rule invariants present |
| Routing drift: `compiled-route-guard`, leaf manifest freshness, derived freshness, graph freshness | PASS |
| `ci-skill-root-metadata.cjs` | FAIL on `system-skilled-doctor` only, the same failure as the baseline before any change |
| Doctor `agents-md` suites | PASS, 88 of 88 |
| sk-doc script suite | PASS, `all sk-doc script tests passed` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The router still exists.** It lists the three reply rules until phase 3 retires it.
2. **The baseline doctor metadata failure is not fixed here.** `system-skilled-doctor/leaf-aliases.json` is stale on main from separate work, and this packet leaves it alone.
<!-- /ANCHOR:limitations -->

---
