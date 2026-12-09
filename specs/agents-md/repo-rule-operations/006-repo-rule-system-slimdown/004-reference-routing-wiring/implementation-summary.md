---
title: "Implementation Summary"
description: "The seven moved rules now load with the intents their skills route, instead of sitting unrouted in skill folders, and none still reads as a repo rule."
trigger_phrases:
  - "reference routing wiring implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring"
    last_updated_at: "2026-12-09T13:30:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Wired the moved references into their skills' routing and wrote patch changelog entries"
    next_safe_action: "Repin Barter onto the pushed main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "repo-rule-slimdown-2026-12-09"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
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
| **Spec Folder** | 004-reference-routing-wiring |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The seven rules phase 1 moved now load when their owning skill routes the matching work. Before this, no router named them, and sk-code's sync check listed four of them as orphans.

### Phase 4: reference-routing-wiring

A code task now gets the discipline that fits it. Implementation loads scope discipline and restraint, debugging loads root cause, and verification loads evidence and proof. A finish in sk-git loads the blast-radius guidance, and parent-hub work in sk-create-skill loads hub routing. The CLI hub's map takes only packet-qualified paths, so its SKILL.md now tells you to read the delegation reference before any dispatch. Each reference reads as its skill's own and points back to `AGENTS.md` for precedence.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/sk-code/ROUTER.md` | Modified | Four references in their intents and in the shared controls |
| `.skilled/skills/sk-code/SKILL.md`, `README.md`, `shared/README.md` | Modified | List the four references |
| `.skilled/skills/cli-external-orchestration/SKILL.md`, `README.md` | Modified | ALWAYS rule and rows for the delegation reference |
| `.skilled/skills/sk-git/ROUTER.md`, `SKILL.md`, `README.md` | Modified | FINISH loads blast-radius |
| `.skilled/skills/sk-doc/ROUTER.md`, `sk-create-skill/ROUTER.md`, `manual-testing-playbook/token-cost-baseline/max-load.md` | Modified | PARENT_HUB and full-inventory lists |
| Six moved references | Modified | Framing line, heading and version |
| Four changelog entries and `v4.3.0.0.md` | Created / Modified | Patch entries and their links |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The orphan check gave the baseline. Each router change was followed by its hub check, then the full suite and the leaf-manifest freshness checks ran from the final state. The changelog entries came from `/create:changelog` through the `@markdown` agent. The work was committed on main and pushed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Load each reference with the intent whose workflow doc already links it | It keeps the added load to work that already asks for that discipline |
| Reach the delegation reference through the CLI hub's docs, not its map | That map holds only packet-qualified paths, and `child-dispatch-preamble.md` already works this way |
| No new destructive-actions intent in sk-git | FINISH covers merge, push and release, and a new intent would change scoring |
| New patch entries instead of edited ones | The changelog contract never overwrites a component entry |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `verify-router-sync.cjs` | PASS, `router-sync: 5/5 checks passed`, was 4/5 |
| `parent-skill-check.cjs` on three hubs | PASS, 0 warnings each |
| `node --test` router, leaf and hub suites | PASS, 152 pass, 0 fail |
| `generate-leaf-manifest.cjs --check` on four skills | PASS, OK each |
| sk-doc playbook validator | PASS, exit 0 |
| Shape gate on five changelog files | PASS, exit 0 each |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The CLI hub's router never loads the delegation reference.** An agent reaches it through the hub's SKILL.md rule. Routing it would need a shared-controls list in that hub.
2. **Barter still carries the old rules.** Its repin and rule move follow as their own change.
<!-- /ANCHOR:limitations -->
