---
title: "Feature Specification: Phase 17: architecture-map"
description: "Plan and document the architecture of the whole of skilled bots, how every part connects as built and as the 018 children will leave it, in one `ARCHITECTURE.md` with ASCII diagrams and one HTML system map that every later child keeps current."
trigger_phrases:
  - "architecture map"
  - "phase 17 architecture map"
  - "whole system architecture map"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 17: architecture-map

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 17 of 19 |
| **Predecessor** | `016-guide-refresh` |
| **Successor** | `018-channel-setup` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `validate.sh --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 17** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: One place where the whole of skilled bots and how it connects is planned and documented, before any other 018 child builds, and kept current by each of them. **Rows:** MAP-01, MAP-02.

**Dependencies**:
- `017-user-and-install-guides` merged into `system-skilled-bots`, because the two guides and their link lines in `README.md` and `SKILL.md` are the surface it sits beside.
- `016-improvement-research/004-claude-code-ui-parity` merged into `system-skilled-bots`, with its `design/interaction-spec.md` and `design/key-map.md`, because D7 reads both. W19 waits for it.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `.skilled/skills/system-skilled-bots/assets/architecture-map.html`, both new and written by Fable 5.2 high.
- One link line each in `.skilled/skills/system-skilled-bots/README.md` and `.skilled/skills/system-skilled-bots/SKILL.md`, written by Vibe.
- `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/review.md`, the Opus high record, and `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/plan-conflicts.md`, the writer's list.
- Later children's spec docs, only where `plan-conflicts.md` names a conflict, one Vibe brief per file.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator has no single place that shows the whole of skilled bots and how the parts connect. The skill root holds no `ARCHITECTURE.md` with ASCII diagrams of each part as built and as planned, and no standalone HTML system map at `assets/architecture-map.html`. Every later 018 child therefore has no map to keep current.

### Purpose
Plan and document the architecture of the whole of skilled bots, how every part connects as built and as the 018 children will leave it, in one `ARCHITECTURE.md` with ASCII diagrams and one HTML system map that every later child keeps current.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root.

```text
$ ls .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/assets/architecture-map.html
ls: .skilled/skills/system-skilled-bots/ARCHITECTURE.md: No such file or directory
ls: .skilled/skills/system-skilled-bots/assets/architecture-map.html: No such file or directory
$ ls .skilled/skills/system-skilled-bots/runtime/lib/*.ts | wc -l
      51
$ node .skilled/bin/bots.cjs --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u | tr '\n' ' '
activity answer channel chat disable drain enable enqueue inbox pause remember resume routines run schedule secret skill status ui
$ python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-deep-loop/ARCHITECTURE.md --type readme; echo exit=$?
exit=0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- MAP-01: `ARCHITECTURE.md` at the skill root: every part of skilled bots and how the parts connect, with ASCII diagrams in fenced `text` blocks, each part shown as built and as planned
- MAP-02: One standalone HTML system map at `assets/architecture-map.html`, built through the `/design:diagram` workflow

### Architecture coverage

Both files show each part as it is at the merged code and as it will be after the 018 children.

- P01: the `bots` CLI and its verbs
- P02: the runtime library's modules and who calls whom
- P03: the state root and its records, with their owners
- P04: the launchd jobs
- P05: the request queue and the drain
- P06: runs and the runner
- P07: needs-you, answers and the approval ladder
- P08: memory, skills and the vault
- P09: conversations and channels: transports, listeners and the roster
- P10: the terminal app and its CLI boundary
- P11: the hub, its modes, its commands and the advisor routing
- P12: the child-write bar and where it is enforced

The seven planned connections are tagged `[planned: event-intake]` (the intake), `[planned: declared-chain]` (the chain), `[planned: declared-workflows]` (the workflow file), `[planned: grants-and-skills]` (grants), `[planned: record-provenance]` (`bots runs`), `[planned: channel-health]` (the listener jobs) and `[planned: create-mode-rename]` (the `/bots:create` rename).

### Setup connections
- **CLI.** `channel setup` and `setup`. The two-stage start, with `setup-bootstrap.cjs` running before the runtime loads.
- **The bar.** A third enforcement point: the pre-parse check ahead of `main`'s per-verb checks and `runChannelVerb`.
- **Module calls.** `channel-setup.ts` and `first-run-setup.ts` call `setup-steps.ts`. That reaches `secrets.ts`, `channel-link.ts`, `channel.ts`, each transport's `probe()`, `installer.ts`, `plist-render.ts`, `state-root.ts`, `repo-config.ts`, `identity.ts`, `scripts/bot-check.cjs`, `assets/recipes/` and `host-tools.ts`.
- **State root.** `setup.json`, owner `channel-setup`.
- **launchd.** `daemon:signal` and `tunnel:whatsapp` beside `listen:<channel>`, each with the process it starts.
- **The network edge.** Meta to cloudflared to `127.0.0.1:8787`, drawn as the only public side. The Signal daemon on `127.0.0.1:8080`.
- **Outside tools.** brew, npm, cargo, signal-cli, cloudflared, each behind the consent function.
- **Doctor.** `/doctor:install` to `/doctor:bots` to `bots setup --check --json`. The screen's first-run page to `bots setup`.
- **Hub.** No new mode and no new slash command. An AI session has no tty, so it can only check and name the command.

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| MAP-01 | `ARCHITECTURE.md` at the skill root: every part of skilled bots and how the parts connect, with ASCII diagrams in fenced `text` blocks, each part shown as built and as planned | High | M | - |
| MAP-02 | One standalone HTML system map at `assets/architecture-map.html`, built through the `/design:diagram` workflow | High | S | - |

### Decisions

| D | Decision |
|---|---|
| D1 | `ARCHITECTURE.md` follows sk-doc's skill `ARCHITECTURE.md` template, `sk-create-readme/assets/architecture-template.md`, with its eight fixed sections. Its diagrams are ASCII in fenced `text` blocks. No Mermaid |
| D2 | The HTML map is one standalone file built through `/design:diagram` with `--output-format html-svg`. It opens with `<!doctype html>` and draws the map as inline SVG |
| D3 | Fable 5.2 high reads the code and writes both files. A fresh Opus high agent checks every claimed connection against the code. On `REVISE`, Fable high makes one revision pass and Opus high re-checks. The record is `evidence/review.md`, and its last line reads `Final verdict: PASS` |
| D4 | The writing tasks stop at `HANDOFF ARCHITECTURE`. The unit orchestrator cannot dispatch agents, so the top orchestrator dispatches the writer and the reviewer. Vibe writes only the link lines and the packet docs |
| D5 | A planned connection is tagged `[planned: <child slug>]` and a built one `[built: <child slug>]`. A `Waived` row shows no connection. Every current-state claim cites `path:line` |
| D6 | The docs are in product voice, as 017's guides are: no spec id, no `specs/` path, no phase talk and the word "packet" is not used (a mode lives in a "mode folder") |
| D7 | The writer lists every place a later child's plan gets a connection wrong in `evidence/plan-conflicts.md`, one row per conflict ending `\| open \|` or `\| fixed \|`. It also covers `018-channel-setup` and `019-first-run-setup`, and reads the parity interaction spec and key map of `016.004`. Each is fixed in that child's spec docs through a Vibe brief before that child builds |
| D8 | The skill-root entry follows `.skilled/repo-rules/skill-hub-routing.md` as 017 did: no mode, router or manifest file changes, so `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` still pass |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Mermaid diagrams: D1 says "Its diagrams are ASCII in fenced `text` blocks. No Mermaid".
- A mode, router or manifest file change: D8 says "no mode, router or manifest file changes", so `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` still pass.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Create | Every part of skilled bots and how the parts connect, with ASCII diagrams (MAP-01, D1) |
| `.skilled/skills/system-skilled-bots/assets/architecture-map.html` | Create | One standalone HTML system map with inline SVG (MAP-02, D2) |
| `.skilled/skills/system-skilled-bots/README.md` | Modify | One link line to both files (REQ-009) |
| `.skilled/skills/system-skilled-bots/SKILL.md` | Modify | One link line to both files (REQ-009) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/review.md` | Create | The Opus high record, its last line `Final verdict: PASS` (D3, REQ-007) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/plan-conflicts.md` | Create | One row per plan conflict, each ending `\| open \|` or `\| fixed \|`, covering `018-channel-setup` and `019-first-run-setup` and reading the parity interaction spec and key map of `016.004` (D7, REQ-010) |
| Later children's spec docs, only where `plan-conflicts.md` names a conflict | Modify | One Vibe brief per file, each row marked `\| fixed \|` (D7, REQ-010) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | MAP-01 | Both product files exist | `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 0 |
| REQ-002 | MAP-01 | `ARCHITECTURE.md` passes the class sk-doc resolves for it. sk-doc's router sends a skill `ARCHITECTURE.md` to `sk-create-readme`'s architecture template, and `validate_document.py` has no architecture class, so the file is checked as `readme` | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/ARCHITECTURE.md --type readme` exits 0 |
| REQ-003 | MAP-01 | No hard voice blocker | `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/ARCHITECTURE.md` exits 0 |
| REQ-004 | MAP-01 | Product voice: no spec id, `specs/` path, phase talk or "packet" | The product-voice check below exits 1 |
| REQ-005 | MAP-01 | Every module in `runtime/lib/*.ts` is named | The module check below prints nothing |
| REQ-006 | MAP-01 | Every top-level verb in `bots --help` is named | The verb check below prints nothing |
| REQ-007 | MAP-01 | A fresh Opus high review passed every claimed connection, with one row for each of the twelve parts | `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`, and `for p in P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12; do rg -q "^\| $p \|" $F/evidence/review.md \|\| echo "no review row for $p"; done` prints nothing |
| REQ-008 | MAP-02 | The HTML map is a standalone document with an SVG | `head -1 $SK/assets/architecture-map.html \| rg -c -i '^<!doctype html>'` prints `1`, and `rg -c '<svg' $SK/assets/architecture-map.html` prints at least `1` |
| REQ-009 | MAP-01 | `README.md` and `SKILL.md` link both files, and the routing files are unchanged | `rg -l 'ARCHITECTURE\.md' $SK/README.md $SK/SKILL.md \| rg -c .` prints `2`, and `rg -l 'architecture-map\.html' $SK/README.md $SK/SKILL.md \| rg -c .` prints `2`, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check $SK` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK \| rg -c '^OK: parent-skill-check'` prints `1` |
| REQ-010 | MAP-01 | Every plan conflict the writer found is fixed in its child's spec docs | `ls $F/evidence/plan-conflicts.md` exits 0, and `rg -c '\| open \|$' $F/evidence/plan-conflicts.md` prints nothing |
| REQ-011 | MAP-01 | Each of the seven planned connections carries its tag | `for t in event-intake declared-chain declared-workflows grants-and-skills record-provenance channel-health create-mode-rename; do rg -q -F "[planned: $t]" $SK/ARCHITECTURE.md \|\| echo "no tag $t"; done` prints nothing |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Both product files exist, the HTML map opens with `<!doctype html>` and it holds an SVG.
- **SC-002**: `ARCHITECTURE.md` passes the `readme` class and the voice scan.
- **SC-003**: `ARCHITECTURE.md` carries no spec id, no `specs/` path, no phase talk and not the word `packet`.
- **SC-004**: Every module in `runtime/lib/*.ts` and every top-level verb in `bots --help` is named.
- **SC-005**: The Opus high review record ends with `Final verdict: PASS`.
- **SC-006**: `README.md` and `SKILL.md` link both files, the leaf manifest check passes and no plan conflict is left open.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `017-user-and-install-guides` merged into `system-skilled-bots`, because the two guides and their link lines in `README.md` and `SKILL.md` are the surface it sits beside | There would be no guide surface to sit beside, and the link lines of REQ-009 would have no neighbour | W19 waits for that merge, and T001 confirms it and writes `Base:` before any file is written |
| Dependency | `016-improvement-research/004-claude-code-ui-parity` merged into `system-skilled-bots`, with its `design/interaction-spec.md` and `design/key-map.md`, because D7 reads both | D7 could not read the interaction spec or the key map, so the plan-conflict rows would have no source | W19 waits for that merge, and T001 confirms it and writes `Base:` before any file is written |
| Risk | 017's live checks break after the refresh | Med | 018 D8. The parent reads 017's stored rows, never its commands |
| Risk | A Vibe worker invents a line or flag | Med | Z2 and each child's row tests. Briefs name the exact REQ text |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: the phase changes no runtime path, so it holds no timing limit.

### Security
- **NFR-S01**: N/A: the phase adds no service, no credential and no network path, so it holds no security limit.

### Reliability
- **NFR-R01**: Every current-state claim cites `path:line`, and a fresh Opus high agent checks every claimed connection against the code (D3, D5).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: with no plan conflict found, `plan-conflicts.md` holds no `open` row and the check prints nothing (REQ-010).
- Maximum input: all 51 modules in `runtime/lib/*.ts` and all 19 top-level verbs in `bots --help` are named, and the module and verb checks print nothing (REQ-005, REQ-006).
- Failure path: a spec id, a `specs/` path, phase talk or the word `packet` in `ARCHITECTURE.md` makes the product-voice check exit 0 instead of 1, which fails REQ-004.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | Four file groups and about 390 lines, one M row at about 300 lines and one S row at about 90, two Vibe workers in W19 |
| Risk | 18/25 | Nine D rows, product voice, the clean-rename bar, a fresh Opus high review and plan conflicts across later children |
| Research | 12/20 | Fable high reads the code first: 51 modules, 19 verbs, the state root, the jobs and the hub |
| **Total** | **50/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---

