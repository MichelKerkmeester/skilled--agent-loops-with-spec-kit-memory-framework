---
title: "Feature Specification: Phase 15: create-mode-rename"
description: "Rename the hub's author mode to `create` cleanly, so `/bots:create`, the `bots-create/` packet and every reference carry the new name with no alias left, and close WF-06 `Waived` because no fifth hub mode is built."
trigger_phrases:
  - "create mode rename"
  - "phase 15 create mode rename"
  - "create mode clean rename"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 15: create-mode-rename

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 15 of 19 |
| **Predecessor** | `014-trigger-extensions` |
| **Successor** | `016-guide-refresh` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 15** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: The hub's authoring mode gets the name an operator reaches for: `/bots:create`. The rename is clean, with no alias, and WF-06's fifth hub mode is not built. **Row:** WF-06, closed `Waived` against Q040.

**Dependencies**:
- 018.017, the architecture map, which builds first and shows every connection this child adds, and 017 merged, because the two guides exist and name the mode.

**Deliverables**:
- The command file, its three assets and the packet folder, moved by `git mv` so their history follows them.
- The hub's own files: `mode-registry.json`, `hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json`, `graph-metadata.json` and the generated `leaf-manifest.json`.
- The prose: the feature catalog pages, the two playbook pages, the two current changelog entries, `/doctor:bots` and its assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides.
- The advisor sources: `command-prompts.jsonl`, `command-routing-baseline.json`, `command-bridges.generated.json`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts` and `scorer/projection.ts`.
- The fixtures and generated files: the compiled-routing canary fixture, the compiled routes, the durable directory manifest, the trigger index and the retrieval fixtures.
- The four runtime mirrors and the four symlink mirrors `.claude/commands/bots/create.md`, `.cursor/commands/bots-create.md`, `.dsh/skills/bots-create` and `.vibe/skills/bots-create`, renamed through their sync scripts.
- The architecture files: `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html`, where the mode, its command and its folder are renamed like every other file.
- `decision-record.md` with ADR-001 and `scratch/rename-inventory.txt`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The hub's authoring mode is named `author`, so an operator who wants to create a bot does not reach for the name the hub offers. WF-06 asked for a fifth hub mode `workflow` whose Bash allowlist holds only the check verb, and the operator answered with a clean rename instead. Until the rename lands, every later child would write a path that is renamed in flight.

### Purpose
Rename the hub's author mode to `create` cleanly, so `/bots:create`, the `bots-create/` packet and every reference carry the new name with no alias left, and close WF-06 `Waived` because no fifth hub mode is built.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"
author run schedule status
$ rg -l 'bots:author|bots-author' .skilled | rg -c .
45
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-06: A fifth hub mode `workflow` whose Bash allowlist holds only the check verb

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-06 | A fifth hub mode `workflow` whose Bash allowlist holds only the check verb | Medium | M | 44 |

### Decisions

| D | Decision |
|---|---|
| D1 | No fifth hub mode is built. WF-06 closes `Waived` against Q040, which this folder's `decision-record.md` mirrors as ADR-001 |
| D2 | The author mode becomes `create` by a clean rename with no alias: mode id `create`, command `/bots:create`, command file `.skilled/commands/bots/create.md` with `bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, and packet folder `$SK/bots-create/` |
| D3 | Folders and files move by `git mv`, so their history follows them |
| D4 | Changelog history entries stay as written. A changelog's current entry takes the name change. `v1.0.0.0.md` is the only entry in `$SK/changelog/` and in `bots-create/changelog/`, so both take it, frontmatter trigger phrases included, because the retrieval fixtures derive phrases from them |
| D5 | Generated files come from their own generators, never a hand edit: the leaf manifest, the command bridges, the routing baseline, the compiled routes, the runtime mirrors, the trigger index and the retrieval fixtures |
| D6 | The guides get a mechanical name change only. No playbook scenario is added or removed, so the playbook stays at 58 |
| D7 | The WF-12 prompt check stays in 005. The hub router answers `"action":"defer"` for it until 005 adds the workflow aliases, so 015 routes the plain create prompt only |
| D8 | `bots.cjs` names no mode, so 015 never writes it. In `runtime/lib` only `README.md` names the packet path. The `'author'` failure class in `runner.ts`, `dispatch.ts` and `run-record.ts` means the bot's author and stays |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- No fifth hub mode is built (D1).
- Changelog history entries stay as written (D4).
- No playbook scenario is added or removed (D6).
- The WF-12 prompt check stays in 005 (D7).
- `bots.cjs` names no mode, so 015 never writes it (D8).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/bots/create.md` | Move | The command file takes the new name by `git mv`, so its history follows (D2, D3) |
| `.skilled/commands/bots/assets/bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt` | Move | The command's three assets take the new name by `git mv` (D2, D3) |
| `.skilled/skills/system-skilled-bots/bots-create/` with `SKILL.md`, `README.md`, `ROUTER.md`, `references/bot-definition.md` and `changelog/v1.0.0.0.md` | Move | The packet folder takes the new name by `git mv` (D2, D3). `references/bot-definition.md` also has its two mode references renamed |
| `.skilled/skills/system-skilled-bots/mode-registry.json` | Modify | The mode id becomes `create` (D2, REQ-004) |
| `.skilled/skills/system-skilled-bots/hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json` | Modify | The hub's own files name the mode (REQ-004, REQ-008) |
| `.skilled/skills/system-skilled-bots/leaf-manifest.json` | Modify | Generated by its own generator, never a hand edit (D5) |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `feature-catalog/definition/bot-definition-contract.md` and `feature-catalog/hub-routing/four-mode-hub-routing.md` | Modify | The catalog pages name the mode (REQ-005) |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/author-and-check-bot.md` and `manual-testing-playbook/hub-routing/author-new-bot.md` | Modify | The playbook pages name the mode, with no scenario added or removed (D6) |
| `README.md` (repository root) | Modify | The skill list and the command list name `/bots:create` and `bots-create` (REQ-005) |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md`, `bots-status/references/terminal-screen.md` and `feature-catalog/definition/definition-checker.md` | Modify | The prose that names the mode, with no scenario added or removed (D6, REQ-005) |
| `.skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md` and `.skilled/skills/system-skilled-bots/bots-create/changelog/v1.0.0.0.md` | Modify | The current entry takes the name change, frontmatter trigger phrases included (D4) |
| `.skilled/commands/doctor/bots.md` with `doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml` and `doctor-bots-presentation.txt` | Modify | The doctor command names the mode (REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/scripts/README.md`, `.skilled/commands/README.txt` and `.skilled/skills/README.txt` | Modify | The indexes name the packet path (D8) |
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` and `USER-GUIDE.md` | Modify | A mechanical name change only (D6, REQ-010) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | The mode, its command and its folder are renamed like every other file |
| `.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` and `command-routing-baseline.json` | Modify | The advisor corpus names `/bots:create` (REQ-007) |
| `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json` | Modify | Generated by its own generator, never a hand edit (D5) |
| `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/scoring-compatibility.json`, `runtime/scripts/skill_advisor.py`, `runtime/lib/command-attach.ts` and `runtime/lib/scorer/projection.ts` | Modify | The advisor sources name the mode (REQ-007) |
| `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json` | Modify | The canary fixture names the mode (REQ-007) |
| The compiled routes | Modify | Generated by `compiled-route-sync.cjs`, never a hand edit (D5, REQ-009) |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Modify | The manifest names the packet folder (REQ-005) |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `runtime/cli/retrieval/fixtures/corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json` | Modify | Generated from the changelog phrases, never a hand edit (D4, D5) |
| `.codex/prompts/bots-create.md`, `.pi/prompts/bots-create.md`, `.dsh/prompts/bots-create.md` and `.vibe/prompts/bots-create.md` | Move | The runtime mirrors take the new name through their sync scripts (D5, REQ-009) |
| `.claude/commands/bots/create.md`, `.cursor/commands/bots-create.md`, `.dsh/skills/bots-create` and `.vibe/skills/bots-create` | Move | The symlink mirrors take the new name through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs` (D5, REQ-009) |
| `decision-record.md` | Create | ADR-001 records that no fifth hub mode is built (D1) |
| `scratch/rename-inventory.txt` | Create | T001's rename inventory on the merged code (REQ-002) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-06 | No fifth hub mode is built, so the registry keeps four modes. The row closes `Waived` against Q040 | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints `4`. This is a regression guard that passes today and must still pass. |
| REQ-002 | Rename | T001 lists every file that names the mode on the merged code | `rg -c . $F/scratch/rename-inventory.txt` prints at least `46` |
| REQ-003 | Rename | The command is `/bots:create` with its three assets | `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt` exits 0 |
| REQ-004 | Rename | The mode id is `create` and the packet folder is `bots-create/` | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0 |
| REQ-005 | Rename | No file outside a changelog names the old mode, and no file name holds `bots-author` | The clean-rename check, V-005 of `acceptance-criteria.md`, prints nothing |
| REQ-006 | Rename | A plain create request routes to the mode | V-006 in `acceptance-criteria.md` prints `1` |
| REQ-007 | Rename | The advisor corpus names `/bots:create`, the bridges match the commands and the routing slice holds after the baseline is recaptured | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, and `cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 |
| REQ-008 | Rename | The hub passes its own check | V-008 in `acceptance-criteria.md` prints `1` |
| REQ-009 | Rename | The runtime mirrors and the compiled routes carry the new name with no drift | The mirror check, V-009 of `acceptance-criteria.md`, prints nothing, and `/doctor:runtime-mirrors` reports every surface in sync |
| REQ-010 | Rename | Both guides still pass their classes after the name change | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0 |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The clean-rename check prints nothing, so no file outside a changelog names the old mode and no file name holds the old name. Both architecture files are under `.skilled`, so the clean-rename check already covers them.
- **SC-002**: The registry holds four modes with `create` first, and the command, its three assets and the packet `SKILL.md` all exist.
- **SC-003**: A plain create request routes to the `create` mode.
- **SC-004**: The advisor corpus names `/bots:create`, the bridges match the commands, the routing slice holds and the hub passes its own check.
- **SC-005**: The runtime mirrors and the compiled routes carry the new name with no drift.
- **SC-006**: The playbook still passes with 58 scenarios and no violation, and both guides still pass their classes.
- **SC-007**: The review records a pass with no open failure, strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017, the architecture map, which builds first and shows every connection this child adds, and 017 merged, because the two guides exist and name the mode | The rename would have no guides to change, and REQ-010 would have nothing to validate | 015 runs first in W20 and waits for 017 to merge before T001 lists the files |
| Risk | Runtime mirrors and compiled routes | High | Run the four prompt-mirror `--check` scripts, `node .skilled/bin/compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` after each |
| Risk | A Vibe worker invents a line or flag | Med | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | A changelog phrase keeps the old name | High | The retrieval fixtures derive phrases from changelog frontmatter, so a missed current entry leaves the old name in `phrase-variants.json` and the clean-rename check fails. 015 D4 renames the current entries' phrases |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: the rename adds no runtime path, so the 018 plan holds no performance limit.

### Security
- **NFR-S01**: N/A: the rename changes no credential, bind or permission, so the 018 plan holds no security limit.

### Reliability
- **NFR-R01**: The playbook stays at 58 scenarios and no scenario is added or removed (D6).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: the clean-rename check prints nothing when no file outside a changelog names the old mode and no file name holds it (REQ-005).
- Maximum input: the rename inventory lists at least 46 files on the merged code (REQ-002).
- Failure path: a mirror or compiled-route script that is out of sync prints `drift <script>`, and its `--check` form exits 1 (REQ-009).
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 22/25 | About 46 files across the hub, the advisor, the fixtures, the mirrors and the guides, one M row at about 300 lines |
| Risk | 20/25 | A clean rename with no alias, `git mv` history, generated files and the changelog phrase trap |
| Research | 4/20 | T001 re-lists the files on the merged code, and the check is pinned on `ba5e43cfd1b` |
| **Total** | **46/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---
