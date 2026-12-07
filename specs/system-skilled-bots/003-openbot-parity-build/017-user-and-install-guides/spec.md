---
title: "Feature Specification: Phase 17: user-and-install-guides"
description: "Two operator guides for skilled bots at the skill root: an INSTALL-GUIDE.md with a check after every step and a task-led USER-GUIDE.md for the CLI, the terminal app, the messaging clients and loop and workflow recipes. Every claim is taken from the code and every example outside the messaging clients is run in a scratch world. No runtime file changes."
trigger_phrases:
  - "user and install guides"
  - "phase 17 user and install guides"
  - "skilled bots user guide"
importance_tier: "important"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 17: user-and-install-guides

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
| **Phase** | 17 of 18 |
| **Predecessor** | 016-improvement-research |
| **Successor** | `018-improvements-build` |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, both guides exist at the skill root and pass their validator class, every `bash` block outside MESSAGING CLIENTS has a recorded run and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 17** of the OpenBot parity build. It writes the operator's install guide and user guide over the reviewed and researched surface.

**Scope Boundary**: The phase writes four product files and no other. `INSTALL-GUIDE.md` and `USER-GUIDE.md` sit at the root of `.skilled/skills/system-skilled-bots/`, and `README.md` and `SKILL.md` in that folder each gain one link line to each guide. No runtime, CLI, crate, playbook, catalog, router or registry file changes.

**Dependencies**:
- 015's registry reads `0 0` for P0 and P1 and 016's `research/research.md` is present on `system-skilled-bots` (D1).
- A scratch world from `mktemp -d` with its own checkout, home and state root (D7).

**Deliverables**:
- `INSTALL-GUIDE.md` and `USER-GUIDE.md` at `.skilled/skills/system-skilled-bots/`.
- One link line to each guide in that folder's `README.md` and `SKILL.md`.
- `evidence/example-runs.md`, `evidence/transcripts/`, `evidence/claim-review.md` and `evidence/voice.md` in this folder.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The skill has a `README.md` and mode references written for agents, but no install guide and no task-led user guide. The operator asked on 2026-11-29 for a user and install guide with great UX on how to use the bots, the terminal app, the messaging clients and how to create loops and workflows with them. Without the guides an operator learns the runtime from code and agent references.

### Purpose
An operator installs skilled bots and then uses the CLI, the terminal app, the messaging clients and loop and workflow recipes from two guides whose every claim is taken from the code.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md .skilled/skills/system-skilled-bots/USER-GUIDE.md
ls: .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md: No such file or directory
ls: .skilled/skills/system-skilled-bots/USER-GUIDE.md: No such file or directory
(exit 1)
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md: No such file or directory
(exit 1)
```

Neither guide exists yet, and 016's research output is not on this branch, so the build's precondition does not hold today.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write `INSTALL-GUIDE.md` with the ten H2 sections of `plan.md` section 3.1, numbered 0 to 9, where every install step carries a check.
- Write `USER-GUIDE.md` with the twelve H2 sections of `plan.md` section 3.2, task-led from the first bot through to the related documents.
- Add one link line to each guide in `.skilled/skills/system-skilled-bots/README.md` section 3 and `SKILL.md` section 5.
- Run every `bash` block outside MESSAGING CLIENTS in a `mktemp -d` world with its own checkout, home and state root (D7, D8), and record each run.
- Read every claim in both guides against the code in one Fable medium pass, and run the voice check on both guides (D12).

### The two guides

**Fence rule, which the example check depends on.** A block the reader types is fenced `bash` and holds no `$` prompt. Expected output follows in a `text` fence. A `BOT.md` is fenced `markdown`, and JSON is fenced `json`.

**Names in examples.** Bot ids are single words: `digest`, `triage`, `reviewer`, `collect`, `writer`. `bots` means `node .skilled/bin/bots.cjs`, said once per guide.

`INSTALL-GUIDE.md` H2 sections, numbered 0 to 9:

- 0 AI-FIRST SETUP GUIDE
- 1 OVERVIEW
- 2 PREREQUISITES
- 3 INSTALLATION
- 4 VERIFICATION
- 5 CONFIGURATION
- 6 UPGRADE
- 7 UNINSTALLATION
- 8 TROUBLESHOOTING
- 9 RELATED RESOURCES

`USER-GUIDE.md` H2 sections, numbered 1 to 12:

- 1 OVERVIEW
- 2 QUICK START
- 3 WRITE A BOT
- 4 RUN AND ANSWER
- 5 SCHEDULE AND STOP
- 6 THE TERMINAL APP
- 7 MESSAGING CLIENTS
- 8 LOOPS AND WORKFLOWS
- 9 MEMORY, SKILLS AND SECRETS
- 10 TROUBLESHOOTING
- 11 FAQ
- 12 RELATED DOCUMENTS

The full outlines, the MESSAGING CLIENTS and LOOPS AND WORKFLOWS detail and the five recipes are in `plan.md` section 3.

### Out of Scope
- Any runtime, CLI, crate, playbook, catalog, router or registry change - D2: the guides describe the merged code
- A feature a 016 plan seed proposes - D13: a plan seed is never documented as a feature
- Running a real channel account - D9: provider steps read `Documented, not run here`
- A user-guide document class in sk-doc - the guide validates as `readme` (D4)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | Create | The install guide, H2 names from the `install_guide` class |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Create | The task-led user guide, twelve H2 sections |
| `.skilled/skills/system-skilled-bots/README.md` | Modify | Two rows in the section 3 NAVIGATION table |
| `.skilled/skills/system-skilled-bots/SKILL.md` | Modify | Two bullets in section 5 REFERENCES |
| `evidence/` | Create | `example-runs.md`, `transcripts/`, `claim-review.md` and `voice.md` |
| `scratch/` | Create | `surface.md`, `confirmed.md`, `research-notes.md` and `world.sh` |
| `tasks.md`, `acceptance-criteria.md` and `implementation-summary.md` | Modify | Task ticks, `Met` rows with evidence and the close |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance |
|----|-------------|------------|
| REQ-001 | The build starts only after 015 and 016 have merged. | AC-001 |
| REQ-002 | `INSTALL-GUIDE.md` exists at the skill root, passes the `install_guide` class and keeps the install-guide contract test green. | AC-002 |
| REQ-003 | `USER-GUIDE.md` exists at the skill root, passes the `readme` class and holds the twelve H2 sections of `plan.md` section 3.2 in order. | AC-003 |
| REQ-004 | Neither guide holds a spec id, a `specs/` path or phase talk. | AC-004 |
| REQ-005 | Every refusal name after `bots: ` and every `--flag` in the guides exists in `bots.cjs`, `runtime/lib/*.ts`, `scripts/bot-check.cjs` or the crate source. Four external-tool flags are excepted by name. | AC-005 |
| REQ-006 | A Fable medium pass reads every claim in both guides against the code and records zero wrong claims after fixes. | AC-006 |
| REQ-007 | Every `bash` block has one row in `evidence/example-runs.md`. Each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript file. | AC-007 |
| REQ-008 | No example leaves a launchd job, a job file or a keychain item, and no run names the real state root. | AC-008 |
| REQ-009 | LOOPS AND WORKFLOWS holds the mechanisms table and five recipes, each with a `BOT.md`, its commands, the result the operator sees, its mechanism and whether it was run. | AC-009 |
| REQ-010 | MESSAGING CLIENTS covers the roster, link and unlink, Telegram, Slack, Signal, WhatsApp and the terminal transport, each with what to create, the secret names, how an approval looks and how a failed send looks. | AC-010 |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance |
|----|-------------|------------|
| REQ-011 | `README.md` and `SKILL.md` each link both guides, and the derived routing files are unchanged. | AC-011 |
| REQ-012 | Both guides pass the Human Voice Rules: no hard blocker and a `publish` verdict. | AC-012 |
| REQ-013 | The phase changes no file outside the four product files, its own folder, the parent's docs and a trigger index rebuild (`trigger-index.json` and `retrieval/fixtures/`), and its folder passes strict validation. | AC-013 |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: An operator installs the runtime and runs a first bot by following `INSTALL-GUIDE.md` alone.
- **SC-002**: Every `bash` block outside MESSAGING CLIENTS was run, and `evidence/example-runs.md` records its exit code and transcript.
- **SC-003**: A Fable medium pass reads every claim in both guides against the code and finds none wrong.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 015 and 016 merged into `system-skilled-bots` | High | T001 checks 015's registry and 016's `research.md` and stops the build if either fails |
| Risk | 015 changes a refusal name, an exit code, a printed line or a key after this plan | Med | T002 captures the merged surface and its diff from `a332282c0c5`. Every literal in `plan.md` section 3 is re-read from that capture before a writer uses it, and V-005 fails on a name the code no longer holds |
| Risk | 015 changes routing or the hub `SKILL.md` | Med | Re-read `SKILL.md` section 5 and `README.md` section 3 before T019 and T020, and re-run the two routing checks |
| Risk | The plan's inferred items are wrong | Med | T003 settles all seven with a `file:line` before any guide states them |
| Risk | An example run touches real state | High | `stateRoot` and `HOME` both point into the world, secrets use `--store file`, and AC-008 searches the transcripts for the real state root path. Recipe 1 does write one real job file to `~/Library/LaunchAgents`, as the playbook does, and V-008 proves it is gone |
| Risk | The recursion guard refuses a run with exit 3 | Med | It fires when the bot's own executor binary is an ancestor. Examples name `cli-codex` and run from a Vibe worker, as 013's recorded run did. Never run them from a Codex session |
| Risk | The integration checkout is a linked worktree, which schedule verbs refuse as a run tree | Med | The harness passes `--skilled-tree "$W/skilled"`, as the playbook's `sbots` helper does |
| Risk | The stub cannot make a bot write a file or print `[REMEMBER]` | Med | Recipes 4 and 5 use the playbook's stand-in executor and a hand-made file, and each row names that harness addition |
| Risk | The parent goal is amended by someone else first, or Q036 lands in between | Med | Re-measure with `goal.cjs packet` before and after. Use the D4 fallback if over. Keep the parent edits row-level to limit conflicts with 015's worktrees |
| Risk | The `readme` class is a weak gate for the user guide | Med | AC-003 pins the twelve headings, and AC-006, AC-007 and AC-009 to AC-012 carry the real checks |
| Risk | The voice scanner's band does not apply to a long file | Med | The user guide will pass 400 lines, so the record is hard blockers and deductions plus the Fable verdict, as `scoring-and-verification.md` says |
| Risk | A Vibe worker "improves" a refusal line or invents a flag | High | D6 and V-005, and each brief says to copy lines from `scratch/surface.md` and the transcripts only |
| Risk | 016's research suggests features | Med | D13: the guides describe the merged code only |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: the phase writes two guides, so there is no response time target.
- **NFR-P02**: N/A: there is no throughput target.

### Security
- **NFR-S01**: Every example runs in a `mktemp -d` world with its own home and state root, stores secrets with `--store file` and never names the real state root.
- **NFR-S02**: No guide, transcript or evidence file carries a key, a token or a real channel account.

### Reliability
- **NFR-R01**: Every published `bash` block outside MESSAGING CLIENTS has a transcript that ends with `exit=<n>`.
- **NFR-R02**: Every launchd job an example installs is removed, which V-008 in `acceptance-criteria.md` proves.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: when 015's registry is absent or reads above `0 0`, or 016's `research.md` is missing, T001 fails and the build does not start.
- Maximum input: the user guide passes 400 lines, so the voice record is hard blockers and deductions plus the Fable verdict, not the scanner's band.
- Failure path: a block outside MESSAGING CLIENTS that cannot be run is not published, and a provider step reads `Documented, not run here`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | Two new guides and two link lines, no code |
| Risk | 6/25 | Example runs touch launchd and a scratch state root |
| Research | 10/20 | Every claim read against the code and every example run |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The seven inferred items in `plan.md` are settled in T003 with a `file:line` before any guide states them.
<!-- /ANCHOR:questions -->

---

