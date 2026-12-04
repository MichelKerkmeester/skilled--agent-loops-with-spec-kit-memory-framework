# Deep Review Report - system-skilled-bots slash commands vs the bots CLI

Lineage: `fanout-deepseek-1796348560447-gbirdp` (generation 1, lineageMode `new`), artifact dir `specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/lineages/deepseek/`.

## 1. Executive Summary

<!-- MACHINE-OWNED: START -->
- **Overall verdict: FAIL**
- **hasAdvisories: false**
- **Active findings: P0 = 0, P1 = 1, P2 = 5** — these are the counts the verdict used (`review-verdict.cjs` read from `deep-review-findings-registry.json` and the `terminal_gates` row).
- **Stop reason: `maxIterationsReached`** (2 of 2 iterations dispatched).
- **Failed required gates at the stop: `scope`, `coverage`.**
<!-- MACHINE-OWNED: END -->

The FAIL is gate-derived, not P0-derived. No P0 finding exists. The verdict is FAIL because two of the three required terminal gates failed at the stop:

- `scope` (`findings-out-of-scope`): one finding (`R2-P2-001`) was filed against the routing packet line that carries the contradicted claim (`.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26`) instead of the in-scope command line that carries the same claim (`.skilled/commands/bots/status.md:21`). The review itself did not stray outside its target; the finding's primary `file` field did. Recorded rather than repaired, because the iteration record and its delta are write-once in this run.
- `coverage` (`coverage-too-young`): the dimension-coverage gate requires at least one iteration after the one that completes all four dimensions (`coverageAge >= 1`). This lineage was configured for 2 iterations and reviewed two dimensions per iteration, so all four completed in iteration 2 and no stabilization pass remained. With `maxIterations: 2` and four configured dimensions this gate cannot pass; a rerun needs a cap of at least 3, or one dimension left for a third pass.

Adversarial self-check outcome: `R1-P1-001` was re-read against the unchanged source at `.skilled/commands/bots/status.md:21`, `.skilled/bin/bots.cjs:2897` and `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:490-495`; the Hunter/Skeptic/Referee pass confirmed it at P1 and recorded `<R1-P1-001 P1>` through the gateway. No finding was downgraded or retired as a false positive.

Review scope: 21 pre-bound files — the `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status` and `/doctor:bots` command docs, their ten workflow YAML variants, their five presentation contracts and `command-metadata.json`. Evidence surfaces read outside the target (never modified): `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, the mode-packet `SKILL.md` files, the feature catalog and the execution reference.

Operator review focus: Mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (.skilled/bin/bots.cjs, runtime/), the /doctor:bots checker and the owning mode packets. Check each command line a step would run: verb, subcommand, flags, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, parsed refusal lines, script paths. Check auto and confirm YAML agree, presentation matches the workflow, argument-hint and description match command-metadata.json and the CLI, read-only commands run no mutating verb, and confirm-mode gates exist. Report only mismatches tied to a command file and line plus the contradicting code or mode-packet line. No style preferences.

## 2. Planning Trigger

`/speckit:plan` is **required**: the review carries an active P1 on a declared read-only surface plus five P2 advisories, and the terminal stop failed two required gates. The planning packet below is built from the registry and the iteration `findingDetails`.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": {
    "P0": [],
    "P1": ["R1-P1-001"],
    "P2": ["R1-P2-001", "R1-P2-002", "R2-P2-001", "R2-P2-002", "R2-P2-003"]
  },
  "remediationWorkstreams": [
    {
      "id": "W1",
      "severity": "P1",
      "title": "Make the /bots:status read-only claim true, or make it honest",
      "findings": ["R1-P1-001"],
      "surfaces": [".skilled/commands/bots/status.md", ".skilled/commands/bots/assets/bots-status-auto.yaml", ".skilled/commands/bots/assets/bots-status-confirm.yaml", ".skilled/commands/bots/assets/bots-status-presentation.txt", ".skilled/skills/system-skilled-bots/command-metadata.json"],
      "fixCompletenessRequired": true
    },
    {
      "id": "W2",
      "severity": "P2",
      "title": "Complete the /bots:schedule id and flag surface",
      "findings": ["R1-P2-001"],
      "surfaces": [".skilled/skills/system-skilled-bots/command-metadata.json", ".skilled/commands/bots/schedule.md", ".skilled/commands/bots/assets/bots-schedule-presentation.txt", ".skilled/commands/bots/assets/bots-schedule-auto.yaml", ".skilled/commands/bots/assets/bots-schedule-confirm.yaml"],
      "fixCompletenessRequired": true
    },
    {
      "id": "W3",
      "severity": "P2",
      "title": "Reconcile the --as flag across the /bots:run surfaces",
      "findings": ["R1-P2-002"],
      "surfaces": [".skilled/commands/bots/run.md", ".skilled/commands/bots/assets/bots-run-presentation.txt", ".skilled/skills/system-skilled-bots/command-metadata.json"],
      "fixCompletenessRequired": true
    },
    {
      "id": "W4",
      "severity": "P2",
      "title": "Declare the scoped Bash grant the packets describe, or rewrite the packet claim",
      "findings": ["R2-P2-001"],
      "surfaces": [".skilled/commands/bots/status.md", ".skilled/commands/bots/run.md", ".skilled/commands/bots/schedule.md", ".skilled/commands/doctor/bots.md", ".skilled/commands/bots/assets/bots-status-auto.yaml", ".skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md"],
      "fixCompletenessRequired": true
    },
    {
      "id": "W5",
      "severity": "P2",
      "title": "Guard the /bots:create write with a pre-write checkpoint or rename its Cancel outcome",
      "findings": ["R2-P2-002"],
      "surfaces": [".skilled/commands/bots/assets/bots-create-confirm.yaml", ".skilled/commands/bots/create.md", ".skilled/commands/bots/assets/bots-create-presentation.txt"],
      "fixCompletenessRequired": true
    },
    {
      "id": "W6",
      "severity": "P2",
      "title": "Add channel setup to the /bots:run subverb enumeration",
      "findings": ["R2-P2-003"],
      "surfaces": [".skilled/commands/bots/assets/bots-run-auto.yaml", ".skilled/commands/bots/assets/bots-run-confirm.yaml", ".skilled/commands/bots/assets/bots-run-presentation.txt", ".skilled/commands/bots/run.md"],
      "fixCompletenessRequired": true
    }
  ],
  "specSeed": [
    "Amend the /bots:status contract: the first read on a state root without a status index builds the index and applies retention, so the route is read-only only once an index exists. State the permitted write or remove the claim.",
    "Restate the /bots:schedule accepted ids as drain, listen:<channel>, daemon:signal, tunnel:whatsapp and intake:<provider>, and name --port and --team where the CLI accepts them.",
    "Name --as in the /bots:run argument hint and metadata, matching the presentation and the CLI.",
    "State whether the bots slash commands carry a Bash allowlist; if not, drop the claim from the routing packet rather than implying an enforcement that does not exist.",
    "State the /bots:create confirm gate as a post-write review gate, and say what Cancel does with the written draft."
  ],
  "planSeed": [
    "W1: decide between a non-building read path (a status read that refuses on a missing index and names bots status --rebuild) and an amended contract; then update the five status surfaces and prove the behavior on an empty state root.",
    "W2: update the schedule metadata hint, the usage line and the accepted-input paragraph; verify against bots schedule install intake:github --port 47900 and bots schedule install daemon:signal.",
    "W3: add --as to run.md's hint and command-metadata.json; recheck the presentation usage line still matches.",
    "W4: either write the allowlist into the four frontmatter lines (and the mirror) or correct the routing packet and the status workflow's grant wording.",
    "W5: move the create checkpoint ahead of the template/recipe copy, or keep it post-write and change the third option from Cancel to Keep the draft.",
    "W6: add setup to the three channel subverb enumerations and confirm an executor following only the workflow accepts it."
  ],
  "findingClasses": ["behavior-contract", "metadata-drift", "contract-drift", "gate-placement", "surface-drift"],
  "affectedSurfacesSeed": [
    ".skilled/commands/bots/create.md",
    ".skilled/commands/bots/run.md",
    ".skilled/commands/bots/schedule.md",
    ".skilled/commands/bots/status.md",
    ".skilled/commands/doctor/bots.md",
    ".skilled/commands/bots/assets/bots-create-auto.yaml",
    ".skilled/commands/bots/assets/bots-create-confirm.yaml",
    ".skilled/commands/bots/assets/bots-run-auto.yaml",
    ".skilled/commands/bots/assets/bots-run-confirm.yaml",
    ".skilled/commands/bots/assets/bots-schedule-auto.yaml",
    ".skilled/commands/bots/assets/bots-schedule-confirm.yaml",
    ".skilled/commands/bots/assets/bots-status-auto.yaml",
    ".skilled/commands/bots/assets/bots-status-confirm.yaml",
    ".skilled/commands/bots/assets/bots-create-presentation.txt",
    ".skilled/commands/bots/assets/bots-run-presentation.txt",
    ".skilled/commands/bots/assets/bots-schedule-presentation.txt",
    ".skilled/commands/bots/assets/bots-status-presentation.txt",
    ".skilled/commands/doctor/assets/doctor-bots-auto.yaml",
    ".skilled/commands/doctor/assets/doctor-bots-confirm.yaml",
    ".skilled/commands/doctor/assets/doctor-bots-presentation.txt",
    ".skilled/skills/system-skilled-bots/command-metadata.json"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

<!-- MACHINE-OWNED: START -->
| ID | Severity | Dimension | Title | File:line | Finding class | Disposition |
|----|----------|-----------|-------|-----------|---------------|-------------|
| R1-P1-001 | P1 | correctness | A read-only route builds the status index and applies retention | `.skilled/commands/bots/status.md:21` | behavior-contract | active |
| R1-P2-001 | P2 | traceability | /bots:schedule id and flag surface omits intake ids and --port/--team | `.skilled/commands/bots/schedule.md:15` | metadata-drift | active |
| R1-P2-002 | P2 | traceability | --as exposed by one /bots:run surface, omitted by two | `.skilled/commands/bots/run.md:3` | metadata-drift | active |
| R2-P2-001 | P2 | security | Mode packet claims a Bash allowlist the command files never declare | `.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26` | contract-drift | active (out-of-scope filing) |
| R2-P2-002 | P2 | maintainability | /bots:create confirm checkpoint sits after the only write | `.skilled/commands/bots/assets/bots-create-confirm.yaml:48` | gate-placement | active |
| R2-P2-003 | P2 | maintainability | /bots:run channel subverb enumeration omits setup | `.skilled/commands/bots/assets/bots-run-auto.yaml:38` | surface-drift | active |
<!-- MACHINE-OWNED: END -->

Evidence, impact and fix guidance per finding:

- **R1-P1-001** — Evidence: `bots status` reaches `statusReport` (`.skilled/bin/bots.cjs:2897`), which calls `openSnapshot`; on `index-missing` that builds and renames an index file and executes retention plans (`.skilled/skills/system-skilled-bots/runtime/lib/status.ts:490-495`, `status-index.ts:684-757`). Impact: a first read on a state root without an index writes and can delete run folders/items, against the command's "read-only" wording and the workflow's "only reads". Fix: either refuse on a missing index and name `bots status --rebuild`, or state the build and retention in all five status surfaces.
- **R1-P2-001** — Evidence: metadata hint `<bot-id|listen:<channel>>` (`.skilled/skills/system-skilled-bots/command-metadata.json:106`), presentation usage `<bot-id>` (`bots-schedule-presentation.txt:36`), command doc id paragraph omits intake (`.skilled/commands/bots/schedule.md:15`), while the CLI documents `schedule install intake:<provider> [--port]` (`.skilled/bin/bots.cjs:66-73`) and refuses `--port` only outside intake ids (`installer.ts:1180`). Impact: an intake install loses its port/team or is reported invalid. Fix: extend the three surfaces and the schedule workflow inputs.
- **R1-P2-002** — Evidence: hint and metadata omit `--as` (`.skilled/commands/bots/run.md:3`, `command-metadata.json:53`); presentation includes it (`bots-run-presentation.txt:52`); CLI accepts it (`.skilled/bin/bots.cjs:38`, `:238`). Impact: attribution is undiscoverable from the hint. Fix: add `[--as <name>]` to both.
- **R2-P2-001** — Evidence: packet claim (`.skilled/skills/system-skilled-bots/feature-catalog/hub-routing/four-mode-hub-routing.md:26`), status router claim (`.skilled/commands/bots/status.md:21`), frontmatter grants bare `Bash` on four routers (line 4 each) and the mirror (`.opencode/commands/bots/status.md:4`). Impact: the declared permission boundary has no implementation; only prose constrains the route. Fix: declare scoped grants or correct the packet.
- **R2-P2-002** — Evidence: copy step (`.skilled/commands/bots/assets/bots-create-confirm.yaml:45`) precedes checkpoint (48-53) whose Cancel yields `STATUS=CANCELLED` (62); doc fixes the placement (`.skilled/commands/bots/create.md:73`). Impact: Cancel leaves a written BOT.md behind. Fix: move the gate before the copy or rename the option.
- **R2-P2-003** — Evidence: enumerations omit `setup` (`.skilled/commands/bots/assets/bots-run-auto.yaml:38`, `bots-run-confirm.yaml:40`, `bots-run-presentation.txt:22`); router documents it (`.skilled/commands/bots/run.md:15`); CLI accepts it (`.skilled/bin/bots.cjs:442`, `:528`). Impact: a validating executor can reject a supported subverb. Fix: add `setup` to the three enumerations.

## 4. Remediation Workstreams

P0 workstreams: none.

P1 workstreams:
1. **W1 - status read-only boundary.** One decision (non-building read, or amended contract), then the five status surfaces and a proof run on an empty state root. Fix-completeness: the claim, the workflow invariant, the presentation and the metadata must all say the same thing, and the chosen behavior must be observed on a state root with no `index/`.

P2 advisories (separate, non-blocking):
- **W2 - schedule id/flag surface.**
- **W3 - run `--as` reconciliation.**
- **W4 - Bash allowlist declaration.**
- **W5 - create checkpoint placement.**
- **W6 - channel `setup` enumeration.**

## 5. Spec Seed

- The `/bots:status` contract must state what a read does when no status index exists, because the current "read-only" wording is false on first use.
- The `/bots:schedule` accepted ids must name every id the installer accepts: `drain`, `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`; and the flags `--port`/`--team` where they apply.
- The `/bots:run` hint must expose `--as` once any surface exposes it.
- The bots mode packets must not claim a Bash allowlist unless the command frontmatter declares one.
- The `/bots:create` contract must say whether its checkpoint is a pre-write approval or a post-write review, and what Cancel keeps.

## 6. Plan Seed

- Decide W1's shape first: the cheapest correct fix is a read path that does not build (refuse with `index-missing` and name `--rebuild`), because it makes every existing read-only claim true without weakening status.
- For W1, update `status.md`, both status workflows, the status presentation and two metadata fields in one change, then verify on a state root with the index removed.
- For W2 and W3, regenerate the metadata hints from the CLI usage and diff them against `command-metadata.json` so the three surfaces cannot drift again.
- For W4, choose one owner for permission declarations (frontmatter or a generated contract) and make the packet cite it.
- For W5, move the gate or rename the outcome; either way the presentation must say what happens to the draft on Cancel.
- For W6, add `setup` to the three enumerations and re-run one confirm-mode pass to see it accepted.
- Rerun `/deep:review` with `--max-iterations=3` so the coverage gate can see a stabilization pass after all four dimensions complete.

## 7. Traceability Status

Core protocols:

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| `spec_code` | partial | `.skilled/bin/bots.cjs:237-262`, `.skilled/commands/bots/run.md:49-56` | Three command-surface claims drift from the CLI: R1-P1-001, R1-P2-001, R1-P2-002. Every command line itself parses. |
| `checklist_evidence` | notApplicable | `.skilled/commands/bots/status.md:2-4` | The target is a command pack, not a spec packet; no checklist exists. |

Overlay protocols:

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| `skill_agent` | pass | `.skilled/commands/bots/create.md:32`, `run.md:34`, `schedule.md:36`, `status.md:32`, `.skilled/commands/doctor/bots.md:6` | None; all four owner packets exist and `ownerMode` matches. |
| `agent_cross_runtime` | pass | `.opencode/commands/bots/status.md:4` vs `.skilled/commands/bots/status.md:4` | None in the sampled mirror (one file). |
| `feature_catalog_code` | partial | `feature-catalog/scheduling/launchd-installer.md:61`, `status/status-and-inbox-report.md:67`, `runs/bot-runner.md:60`, `definition/definition-checker.md:41`, `hub-routing/four-mode-hub-routing.md:26` | Handler rows match; the routing packet's Bash-allowlist claim has no implementation (R2-P2-001). |
| `playbook_capability` | notApplicable | `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | The playbook covers CLI capability pages; no page names a bots command surface. |

`AC_COVERAGE`: exempt. The review target is a set of files, not a spec folder, so the acceptance-criteria coverage signal does not apply.

## 8. Deferred Items

- The five P2 advisories are deferred behind W1: they do not block the current verdict but should ride the same change so the pack's surfaces converge.
- The registry carries no `frontier` object, so no exhausted or blocked frontier node is listed as follow-up review work.
- A second review pass with `--max-iterations=3` is recommended to clear the coverage gate; the current `coverage-too-young` failure is a cap artifact, not a finding about the code.

## Dimension Expansion Map

- Saturated directions: none recorded (default depth mode; no frontier, no pivots).
- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Swept: correctness, traceability (iteration 1), security, maintainability (iteration 2).
- Remaining frontier: none.
- Selected review directions: the operator's focus (command-to-CLI mismatch), then the permission/gate angle carried from iteration 1.

## 9. Search Ledger

*No search-depth state captured (legacy v1 record)*

The iterations recorded their ruled-out directions in `iterations/iteration-001.md` and `iterations/iteration-002.md` and in the delta `ruled_out` rows; no v2 `searchLedger` was emitted because these records are v1.

## Audit Appendix

Convergence summary: 2 iterations dispatched, stop reason `maxIterationsReached`, `newFindingsRatio` 1.0 in both passes (all findings new), 0 resolved, 0 repeated. Terminal gates: evidence pass, scope fail (`findings-out-of-scope`), coverage fail (`coverage-too-young`).

Coverage summary: 4 of 4 configured dimensions covered (correctness and traceability in iteration 1; security and maintainability in iteration 2); 21 of 21 scope files read; 6 open findings (1 P1, 5 P2); 0 P0.

Ruled-out claims:
- Missing or wrong script path: every referenced script and asset exists (iteration 1).
- Argument-count or unknown-flag break: every workflow command line parses (iteration 1).
- `/bots:run` exit-code mismatch: the 0/1/2/3/4/5 table matches (iteration 1).
- Hidden mutating verb in `/doctor:bots`: the checker and the setup check write nothing (iteration 2).
- `--as`/`--role` privilege escalation: actor and roster validation reject both (iteration 2).
- `--full-access` gate gap: tty and install-only rules hold (iteration 2).

Sources reviewed: the 21 pre-bound files plus the evidence surfaces listed in each iteration's Integration Evidence section.

### Cross-Reference Appendix

Core Protocols: `spec_code` (partial), `checklist_evidence` (notApplicable).

Overlay Protocols: `skill_agent` (pass), `agent_cross_runtime` (pass, sampled), `feature_catalog_code` (partial), `playbook_capability` (notApplicable).
