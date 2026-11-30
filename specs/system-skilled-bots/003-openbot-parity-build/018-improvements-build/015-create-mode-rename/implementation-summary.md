---
title: "Implementation Summary"
description: "Planned state of phase 15: nothing is built yet."
trigger_phrases:
  - "create mode rename implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-29T18:41:10Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-015-create-mode-rename"
      parent_session_id: null
    completion_pct: 0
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
| **Spec Folder** | 015-create-mode-rename |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

Base: aa8a3bbb01632a351542679ab3e8eaecd16d610b

### Phase 15: create-mode-rename

The hub's authoring mode gets the name an operator reaches for: `/bots:create`. The rename is clean with no alias left, so the command, the `bots-create/` packet and every reference carry the new name, and no fifth hub mode is built.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/bots/author.md` to `create.md`, `.skilled/commands/bots/assets/bots-author-auto.yaml`, `bots-author-confirm.yaml` and `bots-author-presentation.txt` to `bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, and `.skilled/skills/system-skilled-bots/bots-author/` to `bots-create/` with its `SKILL.md`, `README.md`, `ROUTER.md`, `references/bot-definition.md` and `changelog/v1.0.0.0.md` | Planned | The command, its three assets and the packet folder take the new name |
| `.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json`, `graph-metadata.json` and `leaf-manifest.json` | Planned | The mode id, the router and the hub's own metadata |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `feature-catalog/definition/bot-definition-contract.md`, `feature-catalog/hub-routing/four-mode-hub-routing.md`, `manual-testing-playbook/bot-authoring/author-and-check-bot.md`, `manual-testing-playbook/hub-routing/author-new-bot.md`, the current entries of `.skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md` and `.skilled/skills/system-skilled-bots/bots-create/changelog/v1.0.0.0.md`, `.skilled/commands/doctor/bots.md` with `doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml` and `doctor-bots-presentation.txt`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/scripts/README.md`, `.skilled/commands/README.txt`, `.skilled/skills/README.txt`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` and `USER-GUIDE.md` | Planned | Every page that names the mode, its command or its packet |
| `.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl`, `command-routing-baseline.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json`, `scoring-compatibility.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/skill_advisor.py`, `.skilled/skills/system-skill-advisor/runtime/lib/command-attach.ts` and `.skilled/skills/system-skill-advisor/runtime/lib/scorer/projection.ts` | Planned | The advisor corpus, the bridges and the scorer |
| `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json`, the compiled routes, `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json`, `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json` | Planned | The canary fixture, the compiled routes and the retrieval fixtures |
| `.codex/prompts/bots-author.md`, `.pi/prompts/bots-author.md`, `.dsh/prompts/bots-author.md` and `.vibe/prompts/bots-author.md` | Planned | The four prompt mirrors become `bots-create.md` through their sync scripts |
| `.claude/commands/bots/author.md`, `.cursor/commands/bots-author.md`, `.dsh/skills/bots-author` and `.vibe/skills/bots-author` | Planned | The four symlink mirrors take the `bots-create` name through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs` |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/decision-record.md` and `scratch/rename-inventory.txt` | Planned | The ADR-001 record and the rename inventory T001 writes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The child is written fresh as `015-create-mode-rename` | Operator answers of 2026-11-29: "Author is a bad name maybe rename it", "/bots:create (Recommended)" and "Clean rename (Recommended)" (Q040) |
| 2 | The WF-12 prompt check stays in 005, and 015 routes the plain create prompt only | `compiled-route.cjs` prints `"action":"defer"` for the WF-12 prompt today, and 015 builds before 005 adds the aliases |
| 3 | The clean-rename check drops `package.json` and `spec-kit-docs.json` and adds a file-name check | On `ba5e43cfd1b` the task's pattern also matched npm `author` fields and a spec-kit `owner` value, and four prompt mirrors hold the old name in their file names only |
| 4 | Mirrors and bridges are checked by their `--check` scripts as well as `/doctor:runtime-mirrors` | The doctor command runs interactively, and `derive-command-bridges.cjs` reads only `--check` (`usage: derive-command-bridges.cjs [--check]`) |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| No fifth hub mode, and WF-06 closes `Waived` | Q040 answered the rename instead, and this folder's `decision-record.md` mirrors it as ADR-001 |
| A clean rename to `create` with no alias | The mode id, the command `/bots:create`, its three assets and the `bots-create/` packet folder all take the new name, with no alias left behind |
| Folders and files move by `git mv` | Their history follows them |
| Changelog history stays as written and the current entry takes the name | `v1.0.0.0.md` is the only entry in `.skilled/skills/system-skilled-bots/changelog/` and in `bots-create/changelog/`, so both take it, frontmatter trigger phrases included, because the retrieval fixtures derive phrases from them |
| Generated files come from their own generators | The leaf manifest, the command bridges, the routing baseline, the compiled routes, the runtime mirrors, the trigger index and the retrieval fixtures each have a generator, so a hand edit is never the source |
| The guides get a mechanical name change only | No playbook scenario is added or removed, so the playbook stays at 58 |
| The WF-12 prompt check stays in 005 | The hub router answers `"action":"defer"` for it until 005 adds the workflow aliases, so 015 routes the plain create prompt only |
| `bots.cjs` is never written, and the `'author'` failure class stays | `bots.cjs` names no mode, only `runtime/lib/README.md` names the packet path, and the `'author'` failure class in `runner.ts`, `dispatch.ts` and `run-record.ts` means the bot's author |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. The rename checks fail today. Criteria 5 and 6, AC-008 and AC-011 are regression gates that pass today. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 2 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W20 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **The rename inventory counts are pinned to `ba5e43cfd1b`.** The clean-rename check lists 46 files and 11 file names at that commit, and REQ-002 asks for at least 46. T001 re-lists them on the merged code, and that inventory would confirm the floor still holds.
<!-- /ANCHOR:limitations -->

---

