---
title: "Feature Specification: Alignment remediation for the bots work"
description: "Two alignment runs over the bots work merged on 2026-12-11 found stale docs, four documents that fail the doc validator and bots requests the advisor could not route. This packet fixes the findings that hold up, after checking each one against the code, and records why the others need no change."
trigger_phrases:
  - "bots alignment remediation"
  - "bots doc alignment findings"
  - "bots skilled alignment findings"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Alignment remediation for the bots work

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/676-bots-alignment-remediation` |
| **Parent Spec** | ../spec.md |
| **Phase** | 14 of 15 |
| **Predecessor** | 013-claude-dark-theme |
| **Successor** | 015-alignment-residuals |
| **Handoff Criteria** | Every finding from both runs is fixed or has a recorded reason in `implementation-summary.md`, and the gates in `tasks.md` pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 14** of the bots refinement research packet. It fixes what two alignment runs found after phases 012 and 013 merged into main.

**Scope Boundary**: the docs, command assets, routing vocabulary and code comments the two runs named. No runtime behaviour changes.

**Dependencies**:
- The doc alignment run on topic `system-skilled-bots` and the skilled alignment run over `df6c66b8245..4f16ec7e229`, both under `~/.local/state/`.

**Deliverables**:
- Fixed docs, command assets and routing vocabulary, and a disposition for every finding.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots work merged on 2026-12-11 changed the terminal screen's palette and refreshed its docs, but several docs still describe the old screen. For example, many pages say the active tab stands on an accent chip, but the chip is now grey, and a playbook turn still names the old light quiet ink. Four documents fail the doc validator. The advisor also routed no skill for "link my Slack channel to the release bot" and "start the signal channel listener for the release bot".

### Purpose
Every finding that holds up against the code is fixed, every other finding has a recorded reason, and both upheld routing probes reach their mode.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node .skilled/commands/assets/local-skilled-alignment/aggregate-findings.cjs --run-dir <skilled run>
STATUS=OK aggregate-findings: findings=33 P0=0 P1=7 P2=26 open=33 handed_off=0 rebutted=0 inferred=4 outside_scope=3 overturned=0 problems=0
$ node .skilled/commands/assets/local-skilled-alignment/aggregate-findings.cjs --run-dir <doc run> --map .../doc-map.yaml
STATUS=OK aggregate-findings: findings=54 P0=0 P1=3 P2=51 open=54 handed_off=0 rebutted=0 inferred=13 outside_scope=0 overturned=0 problems=1
battery: pass 134, fail 4, not applicable 3 (the four fails are S2-validate-document, "Missing required section: overview")
run-probes: pass=7 fail=3 (P06, P09, P10); the critic upheld P06 and P10
```
The counts above come from the two run folders. Every count this packet states about the state before the change is taken from this block.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Fix the four documents the doc validator rejected by adding an OVERVIEW section, and keep both design mockups byte-identical to their spec-folder sources.
- Correct stale doc claims: the grey tab chip, the light quiet ink, stale line citations, launchd-only wording that leaves out Linux systemd, module and state counts, missing file rows and refusal texts.
- Add routing vocabulary so standing grants, workflow approval, stopping a run, linking a channel and the channel listener reach the right bots mode, and pin the new routes with canaries.
- Name the foreground `bots channel listen` form beside the schedule job in the `/bots:run` refusal and the execution docs.
- Record a reason for each finding that needs no change.

### Out of Scope
- Runtime behaviour: lane A's five code findings are judgment calls. Each has a recorded reason in `implementation-summary.md`.
- The advisor's shared scorer: the exact prompt `bots grants list` still scores below the surfacing gate, while `list the bots grants` routes. Tuning the shared scorer is a separate change across every skill.
- The surface map's missing Rust owner: it lives in the operator's local alignment command, outside the repository.
- The skill's version bump and the three unlisted environment variables: both predate the scope.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/` docs: `USER-GUIDE.md`, `README.md` files, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `THIRD-PARTY-NOTICES.md`, mode `SKILL.md` and `README.md` files, feature catalog and playbook pages | Modify | Stale claims corrected |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`, `chat-mockups.md` and their two spec-folder sources | Modify | OVERVIEW section, renumbered sections, reverse-video row, glyph citation |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md`, `components/index.md` | Modify | OVERVIEW section |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs`, `tests/panes/dl_05.rs`, `tests/render_keys.rs` | Modify | Doc comments name the grey chip |
| `.skilled/skills/system-skilled-bots/ROUTER.md`, `hub-router.json`, `graph-metadata.json` | Modify | Routing vocabulary and the generated advisor signals |
| `.skilled/bin/lib/compiled-routing/` bots canary fixture and activation manifest, plus the archived authored manifest | Modify | Five canaries and the refreshed policy hash |
| `.skilled/commands/README.txt`, `.skilled/commands/bots/` run, schedule and status docs and assets | Modify | Verb lists, the status hint, systemd wording and the listen refusal |
| `README.md`, `.skilled/changelog/skilled/v4.2.2.0.md` | Modify | Linux wording, and a bots section in the open release notes |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The four documents the battery rejected pass `validate_document.py`, and each design mockup copy is byte-identical to its spec-folder source. |
| REQ-002 | No doc or code comment in the bots skill still calls the active tab's chip an accent chip. |
| REQ-003 | The Rust crate passes `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`, and the bots runtime vitest suite passes. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Probes P06 and P10 route to `skilled-bot-execution` and `skilled-bot-scheduling`, and the compiled router sends the five new canary prompts to their modes. |
| REQ-005 | The bots hub's compiled-route status reads `compiled-serving`, and the compiled-route tests fail no more cases than they did at HEAD. |
| REQ-006 | Every finding from both runs is fixed or has a recorded reason in `implementation-summary.md`. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `rg -n "accent chip" .skilled/skills/system-skilled-bots` prints nothing, and the four documents pass `validate_document.py`.
- **SC-002**: `run-probes.cjs` reports P06 and P10 as pass, and `compiled-route-status.cjs --hub system-skilled-bots` reports `compiled-serving`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The skill advisor reads `graph-metadata.json` intent signals | Med: a signal it never hears cannot route | Regenerate the signals with `generate-router-intent-signals.cjs --write` and re-run the probes |
| Risk | New routing phrases could pull other requests into the bots hub | Med | Use multi-word, bot-specific phrases only. Re-score the existing canaries and compare the compiled-route tests with HEAD |
| Risk | A line citation fixed by number drifts again on the next edit | Low | Cite the line that holds the thing named, and keep the citations to the lines a turn depends on |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the change edits docs, routing vocabulary and comments, and runs no service.
- **NFR-P02**: N/A: no request path changes.

### Security
- **NFR-S01**: N/A: the change reads no credential and adds no network call.
- **NFR-S02**: N/A: no stored data changes.

### Reliability
- **NFR-R01**: N/A: no uptime target applies. The Rust and vitest suites are the reliability check.
- **NFR-R02**: N/A: the change adds no failure path.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: N/A: the change adds vocabulary and text, and no input can be empty.
- Maximum input: the command asset test fills each placeholder with a dummy value, so the listen refusal names a concrete channel, `slack`, rather than `<channel>`.
- Failure path: a routing phrase that pulled a wrong request would fail an existing canary. All earlier canaries still route as before.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | About fifty docs and assets, four routing files and three comment edits |
| Risk | 8/25 | Docs and routing vocabulary only. Routing changes are pinned by canaries |
| Research | 12/20 | Two alignment runs, twelve review lanes, two critics and a check of each finding against the code |
| **Total** | **35/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should the advisor's shared scorer route the exact prompt `bots grants list`? Open: `list the bots grants` routes today, and the scorer is shared by every skill.
- Should the operator's local alignment command add a Rust owner to its surface map? Open: it is the operator's own tool, outside the repository.
<!-- /ANCHOR:questions -->

---
