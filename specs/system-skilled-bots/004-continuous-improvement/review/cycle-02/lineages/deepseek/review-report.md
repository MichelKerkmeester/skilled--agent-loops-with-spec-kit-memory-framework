# Review Report: system-skilled-bots documentation against the runtime

Session: `fanout-deepseek-1796345003084-kjg7y1` · Generation 1 · Lineage mode `new` · Execution `auto` · Stop reason `maxIterationsReached` (3 of 3 iterations)

## 1. Executive Summary

- **Overall verdict: FAIL.** The finding severities are P2-only, but a required quality gate is still failing at the terminal stop: `coverage` returns `traceability-incomplete` because `checklist_evidence` is not applicable to a files target. The FAIL is the gate's, not a blocker finding's; no active P0 or P1 exists.
- **hasAdvisories: false.** The verdict is FAIL, so the advisory flag a PASS would carry is not set.
- **P0/P1/P2 counts: 0 / 0 / 7** — these are the counts the verdict used, read from `deep-review-findings-registry.json` after the last reducer pass.
- **Self-check outcomes:** no active P0 or P1 existed at synthesis, so no finding needed the Hunter/Skeptic/Referee replay and no `claim_adjudication` row was written. Two P2 findings were narrowed by the referee pass inside their own iteration: the `--locked` finding excludes `INSTALL-GUIDE.md:650-651` (correct reproductions of the CLI's own message text) and the version finding states the condition that would withdraw it.
- **Review scope:** 11 documentation files of the `system-skilled-bots` skill, checked against `.skilled/bin/bots.cjs` (3554 lines) and the `runtime/lib/*.ts` modules it calls. Roughly 40 tool passes per iteration covered the CLI contract, the packet references, the architecture map, the install and user guides, every documented refusal string, every fenced `bots ...` command line, and every markdown cross-reference.
- **Operator review focus:** "Places where the bots skill documentation disagrees with the runtime and the bots CLI as they are now. Check every concrete claim (a verb, flag, option, exit code, refusal or error line, default, file path, state folder, env variable, setup step) against .skilled/bin/bots.cjs and runtime/lib/*.ts. The latest code changes to verify in the docs: bots enqueue now refuses --source answer and --source git-commit (exit 2, naming the producer) beside --source chain, and names an extra positional word; a malformed drained request id no longer keeps its .json suffix; the secret prompt aborts on Ctrl+C or Ctrl+D even after a byte is typed; bots secret list writes no state; a setup record job undo needs its id. Report only mismatches you can tie to a doc file and line plus the code file and line that contradicts it: a wrong or stale claim, a missing refusal or exit code, a command that would fail as written, or a broken cross-reference. Do not report style or wording preferences."

### Focus outcome on the five named code changes

| Change | Verify result | Where |
|---|---|---|
| 1. `enqueue` refuses `--source answer` and `--source git-commit` beside `chain`, exit 2, naming the producer, and names an extra positional word | Documented in `USER-GUIDE.md:2394`; **missing from the execution packet's verb table** (finding R1-P2-001). Code: `bots.cjs:407-411`, extra positional at `bots.cjs:403`. | `run-queue-and-answer.md:43` |
| 2. A malformed drained request id no longer keeps its `.json` suffix | No doc claim to contradict; `request-queue.ts:535` strips the suffix and the docs describe ids without one. Cleared. | `status-and-inbox.md:62`, `USER-GUIDE.md:689` |
| 3. The secret prompt aborts on Ctrl+C or Ctrl+D even after a byte is typed | **Undocumented**: code aborts and returns `bots: secret-no-input` (exit 2) at `bots.cjs:2561-2563,2591`; `USER-GUIDE.md:2474` attributes that refusal to an empty pipe only (finding R1-P2-002). | `USER-GUIDE.md:2474` |
| 4. `bots secret list` writes no state | No doc contradicts it: `secretVerb` handles `list` before `ensureIdentityState` (`bots.cjs:2494-2503`) and `INSTALL-GUIDE.md:657` lists it among the reads. Cleared. | — |
| 5. A setup record's job undo needs its id | `setup-steps.ts:153-176` refuses a known undo kind without its field; the docs never state the record's field shape, so there is no contradicted line. Recorded as an edge case, not a finding. | `USER-GUIDE.md:2655` |

## 2. Planning Trigger

`/speckit:plan` is **not required** for the finding severity: no active P0 or P1 exists, and the seven P2 items are documentation corrections. The FAIL verdict comes from the `coverage` quality gate, so the next step is another review pass or a gate-scope decision, not a remediation plan for code.

```json
Planning Packet
{
  "triggered": false,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "R1-P2-001", "severity": "P2", "title": "The run-mode verb table omits the three refused enqueue sources", "file": ".skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43", "findingClass": "stale-refusal-contract"},
    {"id": "R1-P2-002", "severity": "P2", "title": "The secret prompt abort keys are undocumented", "file": ".skilled/skills/system-skilled-bots/USER-GUIDE.md:2474", "findingClass": "missing-documented-refusal"},
    {"id": "R2-P2-001", "severity": "P2", "title": "ARCHITECTURE.md CLI handler anchors are displaced", "file": ".skilled/skills/system-skilled-bots/ARCHITECTURE.md:76", "findingClass": "stale-cross-reference"},
    {"id": "R2-P2-002", "severity": "P2", "title": "README version 1.0.18.0 has no changelog entry", "file": ".skilled/skills/system-skilled-bots/README.md:8", "findingClass": "broken-release-reference"},
    {"id": "R2-P2-003", "severity": "P2", "title": "The status packet cites a cli-json.md it does not hold", "file": ".skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:101", "findingClass": "unresolvable-cross-reference"},
    {"id": "R3-P2-001", "severity": "P2", "title": "The manual screen build drops --locked", "file": ".skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:302", "findingClass": "divergent-duplicate-command"},
    {"id": "R3-P2-002", "severity": "P2", "title": "The identity-folder inventory omits five folders", "file": ".skilled/skills/system-skilled-bots/USER-GUIDE.md:2655", "findingClass": "incomplete-inventory"}
  ],
  "remediationWorkstreams": [],
  "specSeed": [],
  "planSeed": [],
  "findingClasses": ["stale-refusal-contract", "missing-documented-refusal", "stale-cross-reference", "broken-release-reference", "unresolvable-cross-reference", "divergent-duplicate-command", "incomplete-inventory"],
  "affectedSurfacesSeed": ["run-queue-and-answer.md verb table", "USER-GUIDE secret section", "ARCHITECTURE.md CLI chapter", "README release table", "status-and-inbox.md exit-code section", "INSTALL-GUIDE screen build", "USER-GUIDE state-root inventory"],
  "fixCompletenessRequired": false,
  "failedRequiredGateIds": ["coverage"],
  "releaseReadinessState": "in-progress"
}
```

## 3. Active Finding Registry

All seven findings are active P2. Evidence for each is a doc line plus the code line or file listing that contradicts it.

| ID | Severity | Dimension | Title | File:line | Finding class | Scope proof | Affected surface hints |
|---|---|---|---|---|---|---|---|
| R1-P2-001 | P2 | correctness | The run-mode verb table shows `--source <name>` as open and omits the three refused producer sources | `run-queue-and-answer.md:43` | stale-refusal-contract | Scope file + cited code file only | `bots enqueue`, packet verb table, `checkEnqueue` |
| R1-P2-002 | P2 | correctness | The secret prompt's Ctrl+C/Ctrl+D abort is undocumented | `USER-GUIDE.md:2474` | missing-documented-refusal | Scope file + cited code file only | `bots secret set`, vault prompt, refusal table |
| R2-P2-001 | P2 | traceability | `ARCHITECTURE.md`'s handler column and `main` citations point at other constructs | `ARCHITECTURE.md:76` | stale-cross-reference | Scope file + cited code lines only | Architecture CLI chapter, child-refusal table |
| R2-P2-002 | P2 | traceability | `README.md` carries `1.0.18.0` with no release entry | `README.md:8` | broken-release-reference | Scope file + `changelog/` listing + metadata versions | Hub README, changelog, version authority |
| R2-P2-003 | P2 | traceability | The status packet cites "the packet's `cli-json.md`", which the packet does not hold | `status-and-inbox.md:101` | unresolvable-cross-reference | Scope file + packet directory listing | Status exit-code section, `--json` envelope |
| R3-P2-001 | P2 | maintainability | The manual screen build drops the `--locked` flag the CLI build uses | `INSTALL-GUIDE.md:302` | divergent-duplicate-command | Scope file + `uiBuildOffer` | Screen build sections, `bots ui` repairs |
| R3-P2-002 | P2 | maintainability | The identity-folder inventory omits `grants`, `channels`, `approvals`, `deliveries` and `cursors` | `USER-GUIDE.md:2655` | incomplete-inventory | Scope file + `state-root.ts` accessors | State-root section, grants, channels, cursors |

Fix recommendations, in the order the merge should read them:

1. **R1-P2-001** — add the three source refusals and the extra-positional refusal to the `enqueue` row and to the file's exit-code section, matching `USER-GUIDE.md:2394`.
2. **R1-P2-002** — state in section 9.2 that the prompt aborts on Ctrl+C or Ctrl+D at any point and returns `secret-no-input` with exit 2, and keep the empty-pipe case as a second cause of the same line.
3. **R2-P2-001** — regenerate the handler column and the `main`/bar citations from the current file, or replace line numbers with symbol names, which cannot drift.
4. **R2-P2-002** — set the README version to the released value, or add the missing release entries.
5. **R2-P2-003** — name the real path of the CLI JSON contract, or drop the pointer.
6. **R3-P2-001** — print the same `--locked` command the CLI offers in the manual build sections.
7. **R3-P2-002** — list every folder the identity owns, or say the list is partial and point at `state-root.ts`.

## 4. Remediation Workstreams

P0: none.

P1: none.

P2 advisories, ordered by reader impact:

- **W1 — Refusal completeness (R1-P2-001, R1-P2-002).** Both are refusals an operator can hit today that the docs do not name. Together they are the highest-value edit because they change what a reader can diagnose.
- **W2 — Anchor and release integrity (R2-P2-001, R2-P2-002, R2-P2-003).** Every item is a pointer that resolves to the wrong place or to nothing. Symbol-based references remove the whole class of drift.
- **W3 — Duplicate-command and inventory drift (R3-P2-001, R3-P2-002).** Two places where one fact is stated twice and the two statements disagree, or is stated once and incompletely.

## 5. Spec Seed

- The hub's documentation must state, once, that `bots enqueue` writes only operator sources: `chain`, `answer` and `git-commit` belong to their producers and are refused with exit 2 naming the producer.
- The secret section must document both causes of `secret-no-input`: an empty pipe and an abort key at the prompt.
- Architecture references should be symbol-anchored (`statusVerb`, `main`, `setupBarRefusal`) rather than line-anchored, because the CLI file grows and every line anchor drifts with it.
- A release version printed in a shipped document must resolve to a `changelog/v<version>.md` entry.
- The state-root inventory is a contract: any folder an identity owns and a verb writes to must appear in it.

## 6. Plan Seed

- Task 1: edit `run-queue-and-answer.md`'s `enqueue` row and exit-code section to name the three refused sources and the extra-positional refusal (design: reuse the `USER-GUIDE.md:2394` wording).
- Task 2: edit `USER-GUIDE.md` section 9.2 to document the prompt abort keys beside the empty-pipe refusal.
- Task 3: rewrite `ARCHITECTURE.md`'s CLI chapter citations against the current `bots.cjs`, preferring symbol names over line numbers.
- Task 4: reconcile `README.md`'s frontmatter version with `changelog/`, or add the missing entries.
- Task 5: point `status-and-inbox.md:101` at the real CLI JSON contract path.
- Task 6: align the `INSTALL-GUIDE.md` manual build command with the `--locked` form the CLI runs.
- Task 7: complete the identity-folder inventory in `USER-GUIDE.md` or mark it partial with a pointer.
- Task 8: add a doc test that resolves every markdown link and every backticked path in these eleven files, so W2's class cannot return silently.

## 7. Traceability Status

Core protocols:

- `spec_code` — **partial**. Every behavior claim checked agrees with the code except the seven findings. Evidence: `ARCHITECTURE.md:76`, `README.md:8`, `status-and-inbox.md:101`, `install-guide:302`, `USER-GUIDE.md:2655`, `run-queue-and-answer.md:43`, `USER-GUIDE.md:2474`. The protocol cannot reach `pass` while the findings are open.
- `checklist_evidence` — **notApplicable**. The target is a set of doc files with no `checklist.md` or `implementation-summary.md`. The terminal `coverage` gate reads this protocol as missing and fails `traceability-incomplete`; that gate failure is the reason the verdict is FAIL.

Overlay protocols:

- `skill_agent` — **pass**. The four `/bots:*` commands, `/doctor:bots` and the four packet folders exist and route as the mode table claims; `/doctor:bots` runs the same `bot-check.cjs` as `bots workflow check`.
- `playbook_capability` — **pass**. The Telegram setup walk and the derived WhatsApp secret-name bound match `channel-setup.ts`.
- `agent_cross_runtime` — **notApplicable**. This hub owns no agent definitions.
- `feature_catalog_code` — **notApplicable**. `feature-catalog/` is outside the declared scope.

`AC_COVERAGE` — **exempt**. The review target is not a spec folder, so the acceptance-coverage signal does not apply.

## 8. Deferred Items

- The `bots enqueue --source` omission is also visible from `ARCHITECTURE.md:441`, which lists the six queue sources without naming the producer rule; it was not reported separately because the sentence does not show an operator-facing command form. A doc sweep after the W1 fix should update both.
- The CLI's own `ui-not-built` and `ui-contract-mismatch` messages print the un-locked build command (`bots.cjs:3236,3247`) while `uiBuildOffer` runs the locked form. That is a code-internal inconsistency, outside this doc review, and recorded here so the `INSTALL-GUIDE` fix does not chase the wrong end.
- `feature-catalog/feature-catalog.md` anchors were not audited (out of scope) and are the natural next doc target.

### Dimension Expansion Map

- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Selected review directions: correctness (iteration 1), traceability (iteration 2), maintainability with a security pass (iteration 3).
- Saturated directions: every documented child-write refusal and every approval-ladder word list checked out, so that surface needs no further pass.
- Remaining frontier: none recorded; this lineage ran in `default` depth mode.

## 9. Search Ledger

This run used legacy v1 iteration records, so no `searchCoverage`, `candidateCoverage` or `searchDebt` state was captured. The audit trail is in the iteration files:

- Iteration 1 reviewed correctness: the enqueue contract, the secret section, the drain back-off numbers, the approval word lists, and all fenced command examples.
- Iteration 2 reviewed traceability: 124 `bots.cjs` citations and every `runtime/lib` citation in `ARCHITECTURE.md`, the version authority, the mode-table pointers, the tie-break order, and every document link.
- Iteration 3 reviewed maintainability and security: the install guide, the definition reference, the schedule reference, the channel reference, every child-write bar, the skill and cursor bounds, the activity groups and the routine switch order.

`hasSearchDebt`: false. Ruled-out directions are recorded in `deep-review-strategy.md` section 10, one entry per direction with the reason it was cleared.

## 10. Audit Appendix

**Convergence summary.** Stop reason `maxIterationsReached` at 3 of 3 iterations; `stopPolicy` was `max-iterations`, so convergence was telemetry only. Dimension coverage 4/4. Terminal gates: evidence `pass` (`all-findings-cited`), scope `pass` (`all-findings-in-scope`), coverage `fail` (`traceability-incomplete`).

**Coverage summary.** 11 of 11 scope files were read at least once and appear in section 15 of the strategy with the dimensions that reviewed them. Six files carry findings; five are clean.

**Ruled-out claims (summary).** The empty-drain state-folder claim holds (`queueFolders` → `ensureIdentityState`); all `runtime/lib` anchors in `ARCHITECTURE.md` hold; the hub `SKILL.md` version authority holds; every mode-table packet and command exists; every documented child-write bar matches its bar function; every schedule id refusal exists with the documented exit; the activity groups and the routine switch order match their modules; `bot-definition.md`'s event, cursor and skill bounds match the runtime constants.

**Sources reviewed.** `.skilled/skills/system-skilled-bots/{SKILL.md, README.md, ARCHITECTURE.md, INSTALL-GUIDE.md, USER-GUIDE.md}`, the six mode-packet reference files, `.skilled/bin/bots.cjs`, and the `runtime/lib` modules named in each iteration's Files Reviewed list, plus `mode-registry.json`, `hub-router.json`, `changelog/v1.0.0.0.md`, `description.json`, `.skilled/commands/doctor/bots.md` and `.skilled/commands/bots/*.md`.

**Cross-reference appendix — Core Protocols:** `spec_code` partial, `checklist_evidence` notApplicable (see section 7). **Overlay Protocols:** `skill_agent` pass, `playbook_capability` pass, `agent_cross_runtime` notApplicable, `feature_catalog_code` notApplicable.

**Release readiness:** `in-progress`. No active P0, but the stop reason is not `converged`, so the run cannot be reported as converged.
