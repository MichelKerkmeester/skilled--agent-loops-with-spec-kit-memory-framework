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

**Pass 2**: The operator reopened this child on 2026-11-30 and chose scope B, "B) Folders and mode ids". Each mode packet folder and its mode id take one `skilled-bot-` name: `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`. The `/bots:*` commands stay. ADR-002 records it, and `scratch/pass-2-plan.md` holds the inventory and the scope options.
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

Pass 2, captured on 2026-11-30 at `8081b58630f`:

```text
$ node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode+'='+m.packet).join(' '))"
create=bots-create run=bots-run schedule=bots-schedule status=bots-status
$ node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a new bot that summarizes my inbox"
{"hubId":"system-skilled-bots","action":"route","selectionKind":"single","targets":[{"backendKind":"template-scaffold","packetId":"bots-create","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"create"}],...}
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
| D9 | Amends D2 and D7. Pass 2 renames each packet folder and its mode id to one name, with no alias: `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status` (ADR-002) |
| D10 | The `/bots:*` commands, their command files and assets, the prompt mirrors, the command links and the `command-bots-*` advisor ids stay |
| D11 | Amends D4. Each packet's only changelog entry takes the rename, trigger phrases included |
| D12 | The generators run in pass 1's order: leaf manifest, bridges, activation manifest refresh, `compiled-route-sync.cjs` and its finalize, routing baseline after the sync, the seven mirror syncs, trigger index |
| D13 | Protected strings never change: the `bashAllowlist`, the `bots.cjs` verbs and record fields, the alias phrases, `bots/<id>/BOT.md`, `bots-tui`, the canary case-id labels, the `ROUTER.md` intent keys and the `redirectFrom` test fixture. A mode id changes only as a machine value or a backticked id in a mode context |
| D14 | Spec history and the stale authored `compiled/*.json` under `specs/sk-doc/z_archive/` stay as written. 005, 006, 014 and the 018 parent take the new packet path in path and name text only |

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
| `.skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` and `command-routing-baseline.json` | Modify | The advisor corpus names `/bots:create` (REQ-007) |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json` | Modify | Generated by its own generator, never a hand edit (D5) |
| `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/scoring-compatibility.json`, `runtime/scripts/skill_advisor.py`, `runtime/lib/command-attach.ts` and `runtime/lib/scorer/projection.ts` | Modify | The advisor sources name the mode (REQ-007) |
| `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json` | Modify | The canary fixture names the mode (REQ-007) |
| The compiled routes | Modify | Generated by `compiled-route-sync.cjs`, never a hand edit (D5, REQ-009) |
| `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Modify | The manifest names the packet folder (REQ-005) |
| `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `runtime/cli/retrieval/fixtures/corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json` | Modify | Generated from the changelog phrases, never a hand edit (D4, D5) |
| `.codex/prompts/bots-create.md`, `.pi/prompts/bots-create.md`, `.dsh/prompts/bots-create.md` and `.vibe/prompts/bots-create.md` | Move | The runtime mirrors take the new name through their sync scripts (D5, REQ-009) |
| `.claude/commands/bots/create.md`, `.cursor/commands/bots-create.md`, `.dsh/skills/bots-create` and `.vibe/skills/bots-create` | Move | The symlink mirrors take the new name through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs` (D5, REQ-009) |
| `decision-record.md` | Create | ADR-001 records that no fifth hub mode is built (D1) |
| `scratch/rename-inventory.txt` | Create | T001's rename inventory on the merged code (REQ-002) |
| `$SK/bots-create/`, `bots-run/`, `bots-schedule/` and `bots-status/` | Move | Pass 2: to `skilled-bot-creation/`, `skilled-bot-execution/`, `skilled-bot-scheduling/` and `skilled-bot-status/` by `git mv` (D9, D3) |
| `$SK/mode-registry.json`, `hub-router.json`, `command-metadata.json`, `description.json`, `graph-metadata.json`, `SKILL.md`, `ROUTER.md` and each packet's `SKILL.md`, `README.md`, `ROUTER.md` and `changelog/v1.0.0.0.md` | Modify | Pass 2: the packet names and the mode ids (D9, D11, REQ-012) |
| The command files and assets under `.skilled/commands/bots/` and `/doctor:bots` | Modify | Pass 2: the packet paths inside only, no file renamed (D10) |
| The docs, the playbook, the feature catalog, `ARCHITECTURE.md`, `assets/architecture-map.html`, the three `bots-tui` READMEs, `runtime/tests/cli-run.vitest.ts`, `durable-directory-manifest.json` and the authored canary under `specs/sk-doc/z_archive/` | Modify | Pass 2: the packet names and the backticked mode ids (REQ-013) |
| `.dsh/skills/bots-*` and `.vibe/skills/bots-*` | Move | Pass 2: to the new names by `git mv`, then their sync scripts (REQ-014) |
| The leaf manifest, the bridges, `command-attach.ts`'s generated block, the activation manifest, the served canary, the routing baseline, the trigger index and the retrieval fixtures | Modify | Pass 2: from their generators (D5, D12) |
| The plans of 005, 006 and 014 and the 018 parent `spec.md` | Modify | Pass 2: the packet path text only (D14, REQ-018) |
| `scratch/pass-2-plan.md` and `scratch/pass-2-inventory.txt` | Create | The pass 2 plan and its inventory (REQ-011) |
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
| REQ-007 | Rename | The advisor corpus names `/bots:create`, the bridges match the commands and the routing slice holds after the baseline is recaptured | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 |
| REQ-008 | Rename | The hub passes its own check | V-008 in `acceptance-criteria.md` prints `1` |
| REQ-009 | Rename | The runtime mirrors and the compiled routes carry the new name with no drift | The mirror check, V-009 of `acceptance-criteria.md`, prints nothing, and `/doctor:runtime-mirrors` reports every surface in sync |
| REQ-010 | Rename | Both guides still pass their classes after the name change | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0 |

| REQ-011 | Rename 2 | T008 lists every live file that names a mode packet on the base | `rg -c . $F/scratch/pass-2-inventory.txt` prints at least `79` |
| REQ-012 | Rename 2 | Each packet folder and its mode id carry one new name | V-017 in `acceptance-criteria.md` prints the mapped line and V-018 prints `4` |
| REQ-013 | Rename 2 | No live file outside a changelog names an old packet or an old mode id, and no folder or link holds an old packet name | V-014 and V-019 in `acceptance-criteria.md` print nothing |
| REQ-014 | Rename 2 | The DeepSeek Harness and Vibe skill links carry the new names, and the command surfaces stay | V-015 exits 0 and V-009 prints nothing |
| REQ-015 | Rename 2 | A plain create request routes to the new packet and mode | V-016 prints `1` |
| REQ-016 | Rename 2 | Nothing pass 1 built regresses | AC-003's `ls` exits 0, AC-007's checks pass, V-008 prints `1`, `npm test` passes 829 of 829 and `npm run typecheck` exits 0 |
| REQ-017 | Rename 2 | The playbook and both guides still pass | 58 scenarios with 0 violations, and both guide validators exit 0 |
| REQ-018 | Rename 2 | The Draft siblings name the new packet path | V-020 in `acceptance-criteria.md` prints nothing |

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
- **SC-008**: Pass 2: each packet folder and its mode id carry one `skilled-bot-` name, no live file names an old packet or mode id, the create prompt routes to `skilled-bot-creation` and nothing pass 1 built regresses.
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
