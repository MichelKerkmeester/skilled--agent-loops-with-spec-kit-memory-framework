---
title: "Implementation Plan: Phase 15: create-mode-rename"
description: "Built in three build waves on Vibe `deepseek-flash` at max: W1 lists the rename inventory with one worker, W2 moves the command, its assets and the packet folder and rewrites the hub, the advisor and the prose with three, then W3 runs the generators with one before the tail verifies."
trigger_phrases:
  - "create mode rename plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 15: create-mode-rename

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown skill, command and guide files under `.skilled/skills/system-skilled-bots` and `.skilled/commands`, plus the advisor's TypeScript and Python sources under `.skilled/skills/system-skilled-advisor/runtime`, plus JSON registries, fixtures and generated files. No `bots.cjs` and no crate file is in this child's Files list |
| **Framework** | None: the hub's own JSON registries and markdown pages, with every generated file written by its own generator (D5) |
| **Storage** | None: no D row names a file under the bots state root. The state this child changes is the hub's registries and the generated fixtures, which are repository files |
| **Testing** | vitest in the advisor runtime for `command-routing-slice`, the `--check` forms of the seven mirror sync scripts, `derive-command-bridges.cjs` and `compiled-route-sync.cjs`, plus the two document validators. No cargo test, because no crate file is in this child's Files list |

### Overview
The hub's authoring mode gets the name an operator reaches for, `/bots:create`, by a clean rename with no alias, and WF-06's fifth hub mode is not built, so the row closes `Waived` against Q040. The command file, its three assets and the `bots-create/` packet folder move by `git mv` so their history follows them, and the hub's registries, the advisor sources, the prose and the four runtime mirrors take the new name. Every generated file comes from its own generator, and the clean-rename check proves that no file outside a changelog names the old mode and no file name holds it.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit in "Depends on" has merged into `system-skilled-bots`
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] The clean-rename check prints nothing, so no file outside a changelog names the old mode and no file name holds it
- [ ] The registry holds four modes with `create` first, and the command, its three assets and the packet `SKILL.md` all exist
- [ ] A plain create request routes to the `create` mode
- [ ] The advisor corpus names `/bots:create`, the bridges match the commands, the routing slice holds and the hub passes its own check
- [ ] The runtime mirrors and the compiled routes carry the new name with no drift
- [ ] The playbook still passes with 58 scenarios and no violation, and both guides still pass their classes
- [ ] One Fable medium review records a pass with no open failure, strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Clean rename, no alias

### Key Components
- **`.skilled/commands/bots/create.md`**: the command file, moved from `author.md` by `git mv` so its history follows it (D2, D3).
- **`.skilled/commands/bots/assets/bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`**: the command's three assets, moved by `git mv` (D2, D3).
- **`.skilled/skills/system-skilled-bots/bots-create/`**: the packet folder with its `SKILL.md`, `README.md`, `ROUTER.md`, `references/bot-definition.md` and `changelog/v1.0.0.0.md`, moved by `git mv` (D2, D3).
- **`.skilled/skills/system-skilled-bots/mode-registry.json`**: holds the mode id, which becomes `create` (D2, REQ-004).
- **`.skilled/skills/system-skilled-bots/hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json`**: the hub's own files, which name the mode and must pass the hub's own check (REQ-004, REQ-008).
- **`.skilled/skills/system-skilled-bots/leaf-manifest.json`**: written by `generate-leaf-manifest.cjs`, never by hand (D5).
- **`.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html`**: the mode, its command and its folder are renamed here like every other file, and the rename connection's tag moves from `[planned: create-mode-rename]` to `[built: create-mode-rename]` (D2, REQ-005).
- **The prose: the three feature catalog pages, the two playbook pages, the two current changelog entries, `/doctor:bots` with its three assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides**: name the mode and the packet path, with no scenario added or removed (D4, D6, REQ-005, REQ-010).
- **The advisor sources `command-prompts.jsonl`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts`, `scorer/projection.ts` and the compiled-routing canary fixture**: name `/bots:create` in the corpus and in the scorer (REQ-007).
- **The generated advisor and routing files: `command-bridges.generated.json`, `command-routing-baseline.json`, the compiled routes, the trigger index and the retrieval fixtures**: each comes from its own generator, never a hand edit (D5, REQ-007, REQ-009).
- **The four runtime mirrors `.codex/prompts/bots-create.md`, `.pi/prompts/bots-create.md`, `.dsh/prompts/bots-create.md` and `.vibe/prompts/bots-create.md`**: renamed through their sync scripts (D5, REQ-009).
- **The four symlink mirrors `.claude/commands/bots/create.md`, `.cursor/commands/bots-create.md`, `.dsh/skills/bots-create` and `.vibe/skills/bots-create`**: renamed through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs` (D5, REQ-009).
- **`decision-record.md` and `scratch/rename-inventory.txt`**: ADR-001 records that no fifth hub mode is built, and the inventory is T001's measured file list (D1, REQ-002).

### Data Flow
T001 runs the clean-rename check on the merged code and writes its output to `scratch/rename-inventory.txt`, so the file list is measured rather than assumed (REQ-002). The command file, its three assets and the `bots-create/` packet folder then move by `git mv`, so their history follows them, and the hub's registries take the mode id `create` (D2, D3). The advisor sources, the prose and the two current changelog entries take the new name, and the changelog frontmatter phrases carry it because the retrieval fixtures derive their phrases from them (D4). Every generated file is then written by its own generator, in the order W3 names, and the clean-rename check and the mirror check prove that no old name and no drift remain (D5, REQ-005, REQ-009).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/mode-registry.json` | Producer: owns the mode id and the four-mode list | update | REQ-001 and REQ-004: the registry prints `4` and `create run schedule status` |
| `.skilled/commands/bots/create.md` and its three assets | Producer: the command file and its three assets, moved by `git mv` | update | REQ-003: `ls` on the four paths exits 0 |
| `.skilled/skills/system-skilled-bots/bots-create/` | Producer: the packet folder, moved by `git mv` with its `SKILL.md`, `README.md`, `ROUTER.md`, `references/bot-definition.md` and `changelog/v1.0.0.0.md` | update | REQ-004: `ls $SK/bots-create/SKILL.md` exits 0 |
| `.skilled/skills/system-skilled-bots/hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json` | Producer: the hub's own files name the mode | update | REQ-008: V-008 in `acceptance-criteria.md` prints `1` |
| The advisor sources `command-prompts.jsonl`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts` and `scorer/projection.ts` | Producer: the corpus and the scorer name `/bots:create` | update | REQ-007: the corpus prints `3`, `derive-command-bridges.cjs --check` exits 0 and the routing slice exits 0 |
| The generated files: `leaf-manifest.json`, `command-bridges.generated.json`, `command-routing-baseline.json`, the compiled routes, the four runtime mirrors, the four symlink mirrors, the trigger index and the retrieval fixtures | Producer: each is written by its own generator, never a hand edit | update | REQ-005, REQ-007 and REQ-009: the clean-rename check and the mirror check print nothing |
| The prose: the three feature catalog pages, the two playbook pages, the two current changelog entries, `/doctor:bots` and its assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides | Producer: the pages name the mode and the packet path | update | REQ-005 and REQ-010: the clean-rename check prints nothing and both guides validate |
| `.skilled/bin/compiled-route.cjs` | Consumer: reads the compiled routes and answers the plain create prompt | unchanged | REQ-006: the prompt prints `"workflowMode":"create"` |
| `.skilled/bin/bots.cjs` | Not a consumer: it names no mode, so 015 never writes it (D8) | unchanged | REQ-005 covers the whole tree, and no `bots.cjs` line is in this child's Files list |
| `.skilled/crates/bots-tui` | Not a consumer: the rename touches no screen, key map or frame | unchanged | No crate file is in this child's Files list |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/` | Consumer: the contract pages quote the command and the mode id | unchanged | No contract page is in this child's Files list, and the rename changes no JSON field |

Required inventories:
- Same-class producers: `rg -n -e 'bots:author' -e 'bots-author' -e '"author"' .skilled/skills/system-skilled-bots .skilled/commands --glob '!**/changelog/**'` lists every producer line that names the old mode, and T001 writes the same list to `scratch/rename-inventory.txt`.
- Consumers of changed symbols: `rg -n -e 'workflowMode' -e 'bots-create' .skilled/skills/system-skilled-bots/mode-registry.json .skilled/skills/system-skilled-bots/hub-router.json .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl --glob '*.json' --glob '*.jsonl'`.
- Matrix axes: the surface (command, assets, packet folder, hub registries, advisor sources, prose, generated files, mirrors), the name form (`bots:author`, `bots-author`, `"author"`) and the file kind (changelog history entry, current entry, generated file). The required rows are REQ-001 to REQ-010.
- Algorithm invariant: no file outside a changelog names the old mode and no file name holds `bots-author`, and every generated file is written by its own generator rather than by hand. The adversarial cases are a changelog history entry that keeps the old name, a current changelog entry whose frontmatter phrase keeps it and a prompt mirror whose file name holds it.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 the rename inventory on the merged code: run the clean-rename check and write its output to `scratch/rename-inventory.txt` | REQ-002 |
| W2 | 3 | T002 the `git mv` of the command file, its assets and `bots-author/`, then the registry, router, `command-metadata.json`, hub `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json`, and the mode, its command and its folder renamed in `ARCHITECTURE.md` and `assets/architecture-map.html`. T003 the advisor sources: `command-prompts.jsonl`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts`, `scorer/projection.ts` and the compiled-routing canary fixture. T004 the prose: feature catalog, playbook pages, the two changelog entries, `/doctor:bots` and its assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides | REQ-003, REQ-004 |
| W3 | 1 | T005 the generators, in order: `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --write $SK`, `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs`, `node .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/capture-command-routing-baseline.mjs --write`, `node .skilled/bin/compiled-route-sync.cjs`, the seven mirror sync scripts without `--check`, and `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs` | REQ-005 to REQ-010 |
| W4 to W6 | 1 | Z2, Z3, Z4 | Tail verifies |

There is no Z1: the rename is itself the surface sync, and REQ-005 proves it.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Proves |
|-----|-----------|-----------|--------|
| REQ-001 | No test: the check reads the registry | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints `4` | No fifth hub mode is built, so the registry keeps four modes. This is a regression guard that passes today and must still pass. |
| REQ-002 | No test: the check counts the inventory | `rg -c . $F/scratch/rename-inventory.txt` prints at least `46` | T001 lists every file that names the mode on the merged code |
| REQ-003 | No test: the check lists the command and its assets | `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt` exits 0 | The command is `/bots:create` with its three assets |
| REQ-004 | No test: the check reads the registry and the packet folder | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0 | The mode id is `create` and the packet folder is `bots-create/` |
| REQ-005 | No test: the check is the clean-rename check | The clean-rename check below prints nothing | No file outside a changelog names the old mode, and no file name holds `bots-author` |
| REQ-006 | No test: the check runs the compiled route | V-006 in `acceptance-criteria.md` prints `1` | A plain create request routes to the mode |
| REQ-007 | `.skilled/skills/system-skilled-advisor/runtime/tests/command-routing-slice.vitest.ts` | The whole file: `npx vitest run tests/command-routing-slice.vitest.ts` exits 0 | The advisor corpus names `/bots:create`, the bridges match the commands and the routing slice holds after the baseline is recaptured |
| REQ-008 | No test: the check runs the hub's own check | V-008 in `acceptance-criteria.md` prints `1` | The hub passes its own check |
| REQ-009 | No test: the check is the mirror check | The mirror check below prints nothing | The runtime mirrors and the compiled routes carry the new name with no drift |
| REQ-010 | No test: the check runs the two document validators | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0 | Both guides still pass their classes after the name change |

The clean-rename check (REQ-005) and the mirror check (REQ-009), written out from the repository root:

```bash
rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'
```

```bash
for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'
```

Whole-gate checks the goal names:

- ``rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'`` prints nothing.
- `node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.length,m.map(x=>x.workflowMode).join(' '))"` prints `4 create run schedule status`, and `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt .skilled/skills/system-skilled-bots/bots-create/SKILL.md` exits 0.
- `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'` prints `1`.
- `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, `(cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots | rg -c '^OK: parent-skill-check'` prints `1`.
- `for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'` prints nothing. This is a regression guard that passes today and must still pass.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md --type install_guide && python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/USER-GUIDE.md --type readme` exits 0.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints nothing, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 merged into `system-skilled-bots` | Internal | Yellow | Supplies the architecture map, which builds first and shows every connection this child adds. The child cannot start until it merges |
| 017 merged into `system-skilled-bots` | Internal | Green | Supplies the merged 017 state, where the two guides exist and name the mode. The child cannot start until it merges, and REQ-010 would have nothing to validate |
| `npm` in `$RT` | Tool | Green | The runtime suite and the type check cannot run, and the advisor's routing slice needs `npx vitest` |
| `node` for the generators and `.skilled/bin/compiled-route.cjs` | Tool | Green | The leaf manifest, the bridges, the baseline, the compiled routes, the mirrors and the trigger index cannot be regenerated, and the REQ-006 route check cannot run |

`cargo` is not needed: no crate file is in this child's Files list.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a mirror, compiled-route or guide check that fails after the rename.
- **Procedure**: Revert this child's commits in reverse order, newest first. The revert is safe because each move is a `git mv` that the reverse `git mv` undoes with its history (D3), and every generated file comes from its own generator and regenerates from the reverted sources (D5). The rename adds no JSON field, so 018 D6's additive rule is not exercised.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
017 merged ──► 018.017 (W19) ──► 018.015 (W20) ──► 018.005, 018.016
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.017 | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| 017 | 016, which merged before it (018 D1) | 018.015 and every later 018 child |
| 018.015 (this child) | 018.017 and 017 merged | 018.005, 018.019 and 018.016 |
| 018.005 | 018.017, 017 merged and 018.015 | 018.006 and 018.019 |
| 018.016 | 018.001 to 018.015 and 018.017 to 018.019, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---
