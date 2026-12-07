---
title: "Feature Specification: Phase 16: guide-refresh"
description: "Both guides describe what 018 built, with every block run again and every claim read against the code."
trigger_phrases:
  - "guide refresh"
  - "phase 16 guide refresh"
  - "guides describe the 018 build"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16: guide-refresh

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
| **Phase** | 16 of 19 |
| **Predecessor** | `015-create-mode-rename` |
| **Successor** | `017-architecture-map` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Both guides describe what 018 built. **Rows:** WF-20, IO-36.

**Dependencies**:
- 018.001 to 018.015 and 018.017 to 018.019, each merged, because 015 closes WF-06 `Waived` and still merges its rename, and 018.017 is the architecture map, which builds first and shows every connection this child adds.
- 017 merged, because the two guides exist and this phase refreshes them.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md`, refreshed with its ten H2 sections kept.
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, refreshed with its twelve H2 sections kept.
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md`, with its Verdict column copied from `results.csv`.
- This folder's `evidence/`, holding the example runs, the voice scan, the claim review and the transcripts.
- This folder's `scratch/`, holding the `mktemp -d` world and the surface and delta notes.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Both guides must describe what 018 built, and today they do not. The 013 scenario inventory's Verdict column is not reconciled with the executed results file. An operator who wants to reach a local receiver from a hosted provider has no guide for it.

### Purpose
Both guides describe what 018 built, with every block run again and every claim read against the code.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `SK=.skilled/skills/system-skilled-bots`. Both guides exist. These are the gaps the refresh closes.

```text
$ bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" .skilled/skills/system-skilled-bots/USER-GUIDE.md .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md || echo "missing $s"; done'
missing bots runs
missing bots workflow check
missing bots intake listen
missing bots schedule preview
missing bots grants list
missing bots setup
missing bots channel setup
missing setup --check
missing setup --remove
missing listen:
missing skilledTree
missing fatigueThreshold
$ node -e "const f=require('fs'),D='specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/',r=new Map(f.readFileSync(D+'results.csv','utf8').split('\n').slice(1).filter(Boolean).map(l=>{const c=l.split(',');return [c[0],c[2]]})),bad=f.readFileSync(D+'scenario-inventory.md','utf8').split('\n').filter(l=>/^\| BOT-\d{3} \|/.test(l)).filter(l=>{const c=l.split('|').map(s=>s.trim());return r.has(c[1])&&c[c.length-2]!==r.get(c[1])});console.log(bad.length)"
33
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-36: Reconcile the 013 scenario inventory's Verdict column with the executed results file
- WF-20: An operator guide for reaching a local receiver from a hosted provider

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-36 | Reconcile the 013 scenario inventory's Verdict column with the executed results file | Low | S | 52 |
| WF-20 | An operator guide for reaching a local receiver from a hosted provider | Low | M | 57 |

### Decisions

| D | Decision |
|---|---|
| D1 | It builds last and writes only the two guides, the inventory file and its own folder |
| D2 | The install guide keeps its ten H2 sections and the user guide its twelve. New material lands as H3 under an existing H2 |
| D3 | Product voice: no spec id, no `specs/` path, no phase talk. Every literal is copied from the merged code |
| D4 | Every `bash` block of both guides is run again on the merged code in a `mktemp -d` world, using a copy of 017's `scratch/world.sh`. This folder's `evidence/example-runs.md` holds one row per block as the guides now stand |
| D5 | A provider-bound step reads `Documented, not run here`. The intake is run for real against loopback with signed fixture posts. `setup --check` blocks run for real in the `mktemp -d` world. An interactive setup is run under the test pty with every answer `no`. Provider steps stay `Documented, not run here`. |
| D6 | A feature appears only if its verb or key is in the merged code. A `Waived` row is not documented |
| D7 | The tunnel subsection sits under `## 8. LOOPS AND WORKFLOWS`. Its precheck is the D7 precheck below the table |
| D8 | Recipes 6 and 7 are added as `### Recipe 6: A review that starts when a task changes status` and `### Recipe 7: A chain the drain follows` |
| D9 | One Fable medium pass per guide checks every claim against the code and the voice |
| D10 | The inventory's Verdict column is copied from `results.csv` |

**D7 precheck.** The tunnel's precheck exits 1 when the intake health check does not answer.

```bash
curl -fsS -o /dev/null "$BOTS_INTAKE_URL/healthz" || exit 1
```

### Section map

| Guide section | What changes |
|---|---|
| Install 3, 6, 7 | The `listen:<channel>` and `intake` jobs: install, upgrade, remove |
| Install 5 | Three new config keys |
| Install 8 | Named checker refusals, the `--json` error object, the `ui` fallback line |
| User 3 | Recipes through `/bots:create`, the event start, the cursor, several cron starts |
| User 4 | `bots runs`, the answer surface, an approved skill that lands, a standing grant with its expiry |
| User 5 | `schedule preview`, the routine clock, missed slots, one failure notice, the threshold |
| User 6 | Overlay scroll, palette verbs, the new keys, the first-run page, the conversation picker, the listener in the header |
| User 7 | The roster gate on starts, the group warning, the receipt, held prompts, listener health, the WhatsApp window, edited prompts, Slack threads |
| User 8 | The workflow file and `workflow check`, the intake with ClickUp as the worked case, the chain, the reconcile leg, the tunnel, the mechanisms table, recipes 6 and 7 |
| User 9, 10, 11 | Memory run ids. Quarantined requests and failed-read lines. "Can one bot start another?" still answers no |

### Setup additions to the guides

| Guide section | What it gains |
|---|---|
| Install 0 | The AI-first prompt becomes "run `bots setup --check`, then `bots setup`" |
| Install 2 | Homebrew as an optional row |
| Install 3 | A first H3, "Run the guided setup", with each question and what a yes does. The existing steps stay as the by-hand path. A new H3 for `bots channel setup <channel>` |
| Install 4 | `bots setup --check` and its expected lines |
| Install 5 | The keys setup writes and the ones it leaves |
| Install 6 | Rerun `bots setup` after updating Skilled |
| Install 7 | `bots channel setup <channel> --remove`, `bots setup --remove`, and what stays: the state root and the provider accounts |
| Install 8 | `setup-needs-tty`, no brew, an old cargo, an expired code, a changed quick-tunnel URL |
| User 2 | Quick start leads with `bots setup` |
| User 5.5 | Setup installs the drain job |
| User 6.1 | `bots ui` offers the build |
| User 7 | One-command setup, then per provider: the shipped step sheet, what is manual, the daemon and tunnel jobs, the tunnel kinds, check and remove |
| User 10, 11 | The new refusals, and "What does setup change on my machine?" |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A file outside the two guides, the inventory file and this folder: D1 says it writes only those.
- A spec id, a `specs/` path or phase talk in either guide: D3 says "no spec id, no `specs/` path, no phase talk".
- A provider-bound step run here: D5 says it reads `Documented, not run here`.
- A `Waived` row: D6 says it is not documented.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | Modify | Keeps its ten H2 sections and passes its class and the contract test (D2, REQ-002) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | Keeps its twelve sections and passes its class (D2, REQ-003) |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md` | Modify | The Verdict column is copied from `results.csv` (D10, REQ-011) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/` | Create | One row per `bash` block, the voice scan, the claim review and the transcripts (D4, REQ-007) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/scratch/` | Create | The `mktemp -d` world and the surface and delta notes (D4) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | Gate | Every earlier child is closed | V-001 in `acceptance-criteria.md` prints `0` |
| REQ-002 | Guides | The install guide passes its class and the contract test | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0, and `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10` (a regression gate: it passes today and must still pass after the refresh) |
| REQ-003 | Guides | The user guide passes its class and keeps twelve sections | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0, and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12` (a regression gate: it passes today and must still pass after the refresh) |
| REQ-004 | Guides | Neither guide holds a hard voice blocker | `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c '\| publish \|$' $F/evidence/voice.md` prints `2` |
| REQ-005 | Guides | Every built surface is named | V-005 in `acceptance-criteria.md` prints nothing |
| REQ-006 | Guides | Every refusal name and flag in the guides exists in the code | 017's V-005 command, with `S+'scripts/setup-bootstrap.cjs'`, `S+'scripts/recipe-instantiate.cjs'` and `.skilled/commands/bots/create.md` added to its code list, prints a third number of `0`. An outside-tool flag the setup sections document may join the exclusion list `x`, each with one recorded reason in `evidence/flag-exclusions.md` |
| REQ-007 | Guides | Every `bash` block has a row here, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript | 017's V-007 command with `E` set to this folder's `evidence/` prints `0 true true` |
| REQ-008 | Guides | A Fable medium pass records zero wrong claims | `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `2` |
| REQ-009 | WF-20 | The tunnel precheck exits 0 when the intake answers and 1 when it does not | `rg -c '^exit=0$' $F/evidence/transcripts/tunnel-up.txt` and `rg -c '^exit=1$' $F/evidence/transcripts/tunnel-down.txt` each print `1`, and `rg -c -F '/healthz' $SK/USER-GUIDE.md` prints at least `1` |
| REQ-010 | Guides | Seven recipes, and no launchd job left behind | `rg -c '^### Recipe [1-7]: ' $SK/USER-GUIDE.md` prints `7`, and 017's V-008 command over this folder's transcripts prints `clean` |
| REQ-011 | IO-36 | Every inventory verdict matches its results row | The command below prints `0` |
| REQ-012 | Map | The architecture map matches the merged code: no connection is marked planned, a `Waived` row shows no connection, and every module and top-level verb is named | `rg -c '\[planned:' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing, the module and verb checks of child 017 (its V-005 and V-006) print nothing, and `rg -c '^\| ARCHITECTURE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The install guide passes its class and the contract test, and both guides keep their section counts.
- **SC-002**: Neither guide holds a hard voice blocker, and the voice evidence records two publish rows.
- **SC-003**: Every built surface is named in a guide.
- **SC-004**: Every `bash` block has a row in the example runs evidence, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript.
- **SC-005**: A Fable medium pass records zero wrong claims for each guide.
- **SC-006**: Every inventory verdict matches its results row.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.001 to 018.015 and 018.017 to 018.019, each merged, because 015 closes WF-06 `Waived` and still merges its rename, and 018.017 is the architecture map, which builds first and shows every connection this child adds | A guide cannot describe a surface that has not merged, so REQ-005 would have nothing to find | 016 runs last in W34 and waits for every earlier child to merge |
| Dependency | 017 merged, because the two guides exist and this phase refreshes them | There would be no guide to refresh, and REQ-002 and REQ-003 would have nothing to validate | 017 merges before W34, and 016 is the last child of the build |
| Risk | 017's live checks break after the refresh | High | 018 D8. The parent reads 017's stored rows, never its commands |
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
- **NFR-S01**: The intake is run for real against loopback with signed fixture posts, and a provider-bound step reads `Documented, not run here` (D5).

### Reliability
- **NFR-R01**: Every `bash` block of both guides is run again on the merged code in a `mktemp -d` world, and no launchd job is left behind (D4, REQ-010).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: with no earlier child holding an `Unmet` row, the gate command prints `0` (REQ-001).
- Maximum input: every `bash` block of both guides has a row, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript (REQ-007).
- Failure path: the tunnel precheck exits 1 when the intake does not answer (REQ-009).
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 20/25 | Five file groups and about 390 lines, one S row at about 90 lines and one M row at about 300, three workers in W34 |
| Risk | 18/25 | Product voice, every block rerun, provider-bound steps not run and a Fable pass per guide |
| Research | 8/20 | T002 reads the merged `bots --help`, every refusal name and the crate key table before a line is written |
| **Total** | **46/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---

