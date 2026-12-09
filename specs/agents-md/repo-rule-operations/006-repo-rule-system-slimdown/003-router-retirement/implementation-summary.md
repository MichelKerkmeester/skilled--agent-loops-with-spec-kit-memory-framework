---
title: "Implementation Summary: Phase 3: router-retirement"
description: "REPO RULES.md and Gate 5 are gone. The doctor engines, the repo-rule skill, its checker and CI no longer load, create or check a router, and a consumer that still has one is told to delete it."
trigger_phrases:
  - "router retirement implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/003-router-retirement"
    last_updated_at: "2026-12-09T10:30:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Router and Gate 5 retired, doctor and repo-rule tooling rescoped, all suites green"
    next_safe_action: "Operator decides whether to commit the worktree and merge it to main"
    blockers: []
    key_files:
      - "AGENTS.md"
      - ".skilled/commands/doctor/scripts/agents-md-check.cjs"
      - ".skilled/commands/doctor/scripts/agents-md-embed.cjs"
      - ".skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs"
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
| **Spec Folder** | 003-router-retirement |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A session no longer has a router to open before its first write. `REPO RULES.md` is deleted, `AGENTS.md` has no Gate 5, and nothing in the shipped tree creates, loads or checks a router.

### Phase 3: router-retirement

`/doctor:agents-md check` row A11 now reports whether a retired router survives. Absent is a pass, and present is a finding that tells the operator to delete it, because its rows point at rules that moved and at a gate that is gone. The embed engine lost `--create-router` and its router rows, so a plan never composes, names or deletes the file. It stays on the write allowlist only so a restore of an older run still works. `sk-create-repo-rule` now authors, revises and retires reply rules and keeps their cards in sync. An action rule is sent to the references of the skill that owns the action.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `REPO RULES.md` | Deleted | The router |
| `AGENTS.md`, `check-rule-copies.js` | Modified | Gate 5, its anchor and three router mentions removed, Gate 6 keeps its number |
| `.skilled/commands/doctor/assets/agents-md-manifest.json`, `agents-md-manifest.cjs` | Modified | No gate-5 section, no router pins, no `router_file`, no router rows, 43 sections and 29 pins |
| `.skilled/commands/doctor/scripts/agents-md-check.cjs`, `agents-md-embed.cjs` and their tests | Modified | Retired-router A11, no router composition |
| Doctor docs, YAML assets, presentation, `symlink-manifest.json`, playbooks, `overlays.md` | Modified | Router flag, target and link removed |
| `.skilled/skills/sk-doc/sk-create-repo-rule/**`, `/create:repo-rule` and sk-doc hub metadata | Modified, Deleted | Reply rules and cards only. Router template and router-bootstrap scenario deleted |
| `.github/workflows/repo-rules-corpus.yml`, `spec-kit-check.yml`, six `markdown` agents, root docs | Modified | No router path filter or mention |
| Command bridges, skill graph, trigger index | Regenerated | Generated copies match the edited sources |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The manifest check and the source check were recorded first. `AGENTS.md` and the doctor engines were edited in this session. Two workers then handled the repo-rule skill and the mention sweep in parallel, in separate file sets. Their reports were checked by rerunning the corpus checker, the pytest suites, the cite-drift test and the playbook validator. Every doctor `*.test.cjs` file, `run-all.sh`, the baseline battery and the advisor bridge tests ran against the final tree.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Gate 6 keeps its number | Older packets cite Gate 5 for the router. Renumbering would make those citations point at the reply rules |
| A11 reports a surviving router and never deletes it | The router in a consumer is that repository's file, and the parent spec leaves removal to its operator |
| `REPO RULES.md` stays on the embed allowlist | A restore replays the paths an older apply recorded, and refusing one would strand that backup |
| `manifest.json` drops `router_file` and `derived.repo_rules` | Nothing reads them once the router is gone, and a key nobody refreshes drifts |
| RRD-002 now proposes an answer-first rule | Under the rescoped test 1, its old proposal was an action rule, so it no longer tested the existing-owner refusal it exists for |
| The overlay suite keeps `REPO RULES.md` as a fixture name | It stands for any upstream root file. Renaming it to a file the fixture also creates broke three cases |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `agents-md-check.cjs --source` | PASS, `STATUS=OK rows=12 findings=0 unknown=0` |
| `agents-md-manifest.cjs --check` | PASS, `43 sections, 29 pins`, budget 15,323 of 16,384 bytes |
| `check-rule-copies.js` | PASS, 20 delivery-prefix anchors |
| Every doctor `*.test.cjs` and `run-all.sh` | PASS, no file failing, `7 suite(s) passed, 0 failed` |
| `route-validate.sh` | PASS, 32 routes, 11 warnings, the same as the primary checkout |
| `check-repo-rules.cjs`, `build-rule-cards.cjs --check` | PASS, `7/7 checks` and `0 card problems` |
| Repo-rule and routing-shape pytest, cite-drift node test | PASS, 69 and 67 |
| Repo-rule playbook validator | PASS, 15 scenarios, `violations=0` |
| Advisor bridge and transcript vitest | PASS, 370 tests |
| Baseline battery | Unchanged. `ci-skill-root-metadata` still fails only on the stale `system-skilled-doctor` leaf-aliases, as it did before phase 1 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Consumers keep their router until they delete it.** A11 reports it, and nothing removes it automatically.
2. **Release history still holds the Gate 5 bodies.** `agents-md-manifest.json` keeps them so the check can still tell a released body from a locally edited one in a consumer on an older release.
3. **The sk-doc worker refreshed one archived manifest copy.** The compiled-route guard printed that fix for `specs/sk-doc/z_archive/.../sk-doc/manifest.json`, so that file is in the diff too.
<!-- /ANCHOR:limitations -->

---
