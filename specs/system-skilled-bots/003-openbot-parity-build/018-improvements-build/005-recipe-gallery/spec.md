---
title: "Feature Specification: Phase 5: recipe-gallery"
description: "Ship five recipes that run on today's runtime, a create route that starts from one, and a gate that keeps every recipe valid."
trigger_phrases:
  - "recipe gallery"
  - "phase 5 recipe gallery"
  - "recipe gallery and create route"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 5: recipe-gallery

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
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 5 of 19 |
| **Predecessor** | `004-routine-clock` |
| **Successor** | `006-declared-workflows` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 5** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Recipes that run on today's runtime, a create route that starts from one, and a gate that keeps them valid. No runtime file changes. Rows: WF-02, WF-04, WF-12, WF-13.

**Dependencies**:
- 018.017, the architecture map, which builds first and shows every connection this child adds.
- 017 merged.
- 018.015, so the command, mode and packet folder are already named `create`.

**Deliverables**:
- New: `$SK/assets/recipes/<name>/BOT.md` and `recipe.json` for `nightly-report`, `commit-reviewer`, `ci-queue-worker`, `review-then-fix` and `artifact-hand-off`, `$SK/assets/recipes/README.md`, `$SK/scripts/recipe-instantiate.cjs` and `$RT/tests/recipe-gate.vitest.ts`.
- Modified skill files: `$SK/feature-catalog/feature-catalog.md`, `$SK/skilled-bot-creation/references/bot-definition.md`, `$SK/skilled-bot-creation/SKILL.md`, `$SK/mode-registry.json`, `hub-router.json` and `command-metadata.json`.
- Modified command files: `.skilled/commands/bots/create.md` and its three assets.
- Advisor files: `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json`.
- Runtime mirrors of the create command.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator has no recipe gallery of BOT.md recipes that run on today's runtime, each a folder with its definitions, a metadata file and an origin comment, indexed from the feature catalog. `/bots:create` takes no recipe input and no per-recipe parameter prompts, and a make-a-workflow request does not route to authoring. Nothing instantiates a shipped recipe and runs the definition checker on the result, so a broken recipe goes unnoticed.

### Purpose
Ship five recipes that run on today's runtime, a create route that starts from one, and a gate that keeps every recipe valid.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -o "\"action\":\"[a-z]+\""
"action":"defer"
$ rg -c "\"expected_command\":\"/bots:author\"" .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl
3
```
After 018.015 merges, T000 takes the second count on `/bots:create` in place of `/bots:author`, and it still prints `3`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-02: Ship a recipe gallery of BOT.md recipes that run on today's runtime (nightly report, commit reviewer, CI-fed queue worker, operator-sequenced review then fix, artifact hand-off), each a folder with its definitions, a metadata file and an origin comment, indexed from the feature catalog
- WF-04: Extend `/bots:create` with a recipe input and per-recipe parameter prompts, ending in a printed list of operator commands instead of running them
- WF-12: Add workflow, loop, recipe and trigger phrases to the author mode's aliases, so a make-a-workflow request routes to authoring
- WF-13: Add a recipe conformance gate that instantiates every shipped recipe and runs the definition checker on the result

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-02 | Ship a recipe gallery of BOT.md recipes that run on today's runtime (nightly report, commit reviewer, CI-fed queue worker, operator-sequenced review then fix, artifact hand-off), each a folder with its definitions, a metadata file and an origin comment, indexed from the feature catalog | High | S | 8 |
| WF-04 | Extend `/bots:create` with a recipe input and per-recipe parameter prompts, ending in a printed list of operator commands instead of running them | High | S | 9 |
| WF-12 | Add workflow, loop, recipe and trigger phrases to the author mode's aliases, so a make-a-workflow request routes to authoring | Medium | S | 25 |
| WF-13 | Add a recipe conformance gate that instantiates every shipped recipe and runs the definition checker on the result | Medium | S | 26 |

### Decisions

| D | Decision |
|---|---|
| D1 | A recipe is copied at creation. No `BOT.md` points at a recipe |
| D2 | `recipe.json` lists parameters as `{name, prompt, required}`. Each `BOT.md` carries an origin comment |
| D3 | `/bots:create` gains one optional recipe input and ends by printing operator commands. It runs none |
| D4 | The gate test lives in `runtime/tests/`, because vitest includes only `tests/**/*.vitest.ts`. This departs from the seed's "under scripts/" |
| D5 | Workflow, loop, recipe and trigger phrases join the create mode's aliases and router class, never the hub-identity class |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- No `BOT.md` points at a recipe (D1)
- The create route runs none of the operator commands it prints (D3)
- The workflow, loop, recipe and trigger phrases never join the hub-identity class (D5)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/assets/recipes/<name>/BOT.md` and `recipe.json` | Create | Five recipe folders exist, each with both files (REQ-001) |
| `.skilled/skills/system-skilled-bots/assets/recipes/README.md` | Create | The gallery index of the five recipes (WF-02) |
| `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` | Create | Instantiates every shipped recipe for the gate (WF-13) |
| `.skilled/skills/system-skilled-bots/runtime/tests/recipe-gate.vitest.ts` | Create | The gate test lives in `runtime/tests/` (D4) |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` | Modify | The gallery is indexed from the feature catalog (WF-02) |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` | Modify | `recipe.json` lists parameters as `{name, prompt, required}` (D2) |
| `.skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md` | Modify | `/bots:create` gains one optional recipe input (D3) |
| `.skilled/skills/system-skilled-bots/mode-registry.json` | Modify | The recipe phrases join the create mode's aliases (D5) |
| `.skilled/skills/system-skilled-bots/hub-router.json` | Modify | The phrases join the create router class (D5) |
| `.skilled/skills/system-skilled-bots/command-metadata.json` | Modify | Records the `--recipe` flag (REQ-004) |
| `.skilled/commands/bots/create.md` | Modify | The create route names the recipe input and a step that prints commands (REQ-004) |
| `.skilled/commands/bots/assets/bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt` | Modify | The auto asset names the recipe input and the printing step (REQ-004) |
| `command-prompts.jsonl`, `command-routing-baseline.json` and `command-bridges.generated.json` | Modify | The advisor corpus holds the new plain row and its baseline is recaptured (REQ-007) |
| Runtime mirrors of the create command | Modify | The mirrors carry the recipe input (D3) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-02 | Five recipe folders exist, each with both files | V-001 in `acceptance-criteria.md` prints `5` |
| REQ-002 | WF-02, WF-13 | Each recipe, filled with its sample parameters, passes `bot-check.cjs` | `vt recipe-gate.vitest.ts WF-13` prints `1` |
| REQ-003 | WF-13 | A recipe with an unknown frontmatter key fails the gate, and the failure names the recipe | `vt recipe-gate.vitest.ts "WF-13 unknown key"` prints `1` |
| REQ-004 | WF-04 | The create route names the recipe input and a step that prints commands | `rg -c 'recipe' .skilled/commands/bots/assets/bots-create-auto.yaml` prints at least `3`, and `rg -c -e '--recipe' $SK/command-metadata.json` prints `1` |
| REQ-005 | WF-04 | One recorded authoring run from `commit-reviewer` writes a `BOT.md` that the checker passes and prints the `bots secret set` and schedule commands | `rg -c -e '^exit=0$' -e 'bots secret set' -e 'bots schedule install' $F/evidence/author-recipe-run.txt` prints at least `3` |
| REQ-006 | WF-12 | The WF-12 prompt routes to create | V-006 in `acceptance-criteria.md` prints `1` |
| REQ-007 | WF-12 | The advisor corpus holds the new plain row and its baseline is recaptured | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Five recipe folders exist, each with both files, and the recipe gate passes for WF-13.
- **SC-002**: The WF-12 prompt routes to create, the advisor corpus holds four `/bots:create` rows and the routing slice test passes.
- **SC-003**: The runtime tests and the type check pass.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: No file under `runtime/lib` or `bots.cjs` changed in the phase diff.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017 | The architecture map, which builds first and shows every connection this child adds | The child waits until 018.017 has merged |
| Dependency | 017 merged | The dependency is unmet, so the child cannot start | The child waits until 017 has merged |
| Dependency | 018.015 | The command, mode and packet folder are not yet named `create` | The child waits until 018.015 has merged |
| Risk | Runtime mirrors and compiled routes | Med | Run the four prompt-mirror scripts (`codex/sync-prompts`, `pi/sync-prompts-pi`, `dsh/sync-prompts-dsh` and `vibe/sync-prompts-vibe` under `.skilled/skills/system-spec-kit/runtime/cli/`), each with `--check`, `node .skilled/bin/compiled-route-sync.cjs --check` and `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` after each |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: this child adds no runtime code, so no timing or throughput limit applies.

### Security
- **NFR-S01**: N/A: this child adds no credential, listener or secret handling.

### Reliability
- **NFR-R01**: N/A: this child adds no service, so no uptime or error-rate target applies.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: REQ-001, a recipe folder with no `recipe.json` leaves the count below `5`.
- Maximum input: REQ-007, the advisor corpus holds four `/bots:create` rows, and a fifth fails the count of `4`.
- Failure path: REQ-003, a recipe with an unknown frontmatter key fails the gate and the failure names the recipe.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 16/25 | About thirty files across the skill tree, the command tree, the advisor corpus and the runtime mirrors, about 360 lines with tests, plus `ARCHITECTURE.md` and `assets/architecture-map.html` when Z5 updates them |
| Risk | 10/25 | No auth, no API change and no breaking change. D4 departs from the seed's file placement |
| Research | 4/20 | No task reads outside the docs first |
| Multi-Agent | 10/15 | Four Vibe workers in W21, three waves |
| Coordination | 8/15 | Three dependencies, 018.017, 017 and 018.015 |
| **Total** | **48/100** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---


