# Deep Review Report - OpenBot Parity Build

- Session: fanout-devin-1795942815799-kltu0c (generation 1, lineageMode new)
- Target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder, 380 scope files)
- Iterations: 6 dispatched, stop at the iteration 7 convergence check
- Stop reason: `converged` (`frontier_drained`)
- Terminal gates: evidence pass, scope pass, coverage pass

## 1. Executive Summary

- **Overall verdict: CONDITIONAL**
- hasAdvisories: false (P2 items are present, but the verdict is driven by P1 findings, not advisories)
- **Counts the verdict used: P0 = 0, P1 = 9, P2 = 6** (read from `deep-review-findings-registry.json` after the adversarial self-check)
- Review scope: the nine channel modules and their inventory doc, the manual-testing playbook's channel and routine sections, the bots-tui mockups, the hub router vocabulary, and the seeded findings from phases 013 and 014.
- Operator review focus (verbatim from config): Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it. The review target is read-only: never edit a file outside your own lineage folder. Report every finding with path:line.

### Seeded-row outcome (24 rows)

| Disposition | Rows |
|---|---|
| Refuted | F001, F002, F012, F024 |
| Confirmed P1 | F003, F004, F006, F007, F008, F009, F016, F017, F018, F020, F021, F022, F023 |
| Confirmed P2 (downgraded with reason) | F005, F010, F013, F015, F019 |
| Withdrawn as a finding against this target (kept as a recommendation) | F020's carrier row R6-P1-003, see §8 |
| Not settled | F011 (checker half), F014 (the two rule violations were not identified) |

### Self-check outcomes

- Nine active P1 findings were re-read at their cited lines and confirmed.
- One P1 (R6-P1-003, the stale trigger index) was withdrawn: its anchor lives in `system-spec-kit`, outside this review target, so per the scope lock it is context evidence rather than a finding. Its substance is kept in §8 as a cross-surface recommendation.
- No P2 was re-graded.

## 2. Planning Trigger

`/speckit:plan` is **required**: the nine P1 findings are documentation and coverage defects that a remediation plan can close in one pass.

```json
{
  "triggered": true,
  "verdict": "CONDITIONAL",
  "hasAdvisories": false,
  "activeFindings": [
    {"id": "R2-P1-001", "severity": "P1", "findingClass": "cross-consumer", "file": "specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/goal.md"},
    {"id": "R3-P1-001", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/runtime/lib/README.md"},
    {"id": "R3-P1-002", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/runtime/lib/README.md"},
    {"id": "R3-P1-003", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/runtime/lib/README.md"},
    {"id": "R4-P1-001", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md"},
    {"id": "R5-P1-001", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md"},
    {"id": "R5-P1-002", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md"},
    {"id": "R6-P1-001", "severity": "P1", "findingClass": "instance-only", "file": ".skilled/crates/bots-tui/design/mockups.md"},
    {"id": "R6-P1-002", "severity": "P1", "findingClass": "class-of-bug", "file": "specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/report.md"}
  ],
  "remediationWorkstreams": [
    {"id": "WS-1", "title": "Correct the runtime/lib inventory doc", "findings": ["R3-P1-001", "R3-P1-002", "R3-P1-003", "R3-P2-001", "R4-P2-001"]},
    {"id": "WS-2", "title": "Close the playbook coverage gaps", "findings": ["R4-P1-001", "R5-P1-001", "R5-P1-002"]},
    {"id": "WS-3", "title": "Reconcile the terminal roster contract", "findings": ["R2-P1-001"]},
    {"id": "WS-4", "title": "Bring the design mockups to the shipped chat pane", "findings": ["R6-P1-001"]},
    {"id": "WS-5", "title": "Fix hub routing for status-style prompts", "findings": ["R6-P1-002", "R6-P2-001"]},
    {"id": "WS-6", "title": "Channel hardening advisories", "findings": ["R1-P2-001", "R1-P2-002"]},
    {"id": "WS-7", "title": "Checker and docs polish", "findings": ["R5-P2-001"]}
  ],
  "specSeed": ["phase 011 goal D3 terminal-roster sentence", "phase 003 mockups state 4 and its frame", "runtime/lib README counts, table and rows"],
  "planSeed": ["recount runtime/lib and regenerate the FILES table", "add BOT scenarios for channel unlink, schedule install --full-access and chat --conversation", "widen hub stage-one vocabulary or add a status alias row", "align goal D3 with the answer-seam decision"],
  "findingClasses": ["cross-consumer", "class-of-bug", "instance-only"],
  "affectedSurfacesSeed": ["runtime/lib/README.md", "manual-testing-playbook", "bots-tui design mockups", "hub router vocabulary", "phase 011 goal"],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### P1

| ID | Title | Dimension | File:line | Finding class | Disposition |
|---|---|---|---|---|---|
| R2-P1-001 | The terminal roster contract is stated three ways, and the goal statement contradicts the code | security | `011-messaging-channels/goal.md:47` | cross-consumer | Open; fix by amending goal D3 and the `channel-link.ts:8-9` header to the settled decision at `spec.md:226,296` |
| R3-P1-001 | The module inventory opening sentence undercounts the folder by eighteen modules | traceability | `runtime/lib/README.md:15` | instance-only | Open; 32 → 50 |
| R3-P1-002 | The FILES table omits two modules while listing a declaration file | traceability | `runtime/lib/README.md:47` | instance-only | Open; add `apps.ts` and `contract.ts`, drop the `.d.ts` row |
| R3-P1-003 | The runner row states a fixed order that is not the code fixed order | traceability | `runtime/lib/README.md:69` | instance-only | Open; add the `completed` switch and `skills` |
| R4-P1-001 | The shipped `bots channel unlink` verb has no scenario anywhere in the playbook | maintainability | `manual-testing-playbook.md:934` | instance-only | Open; add a scenario for the revocation verb |
| R5-P1-001 | No scenario covers `bots schedule install --full-access` | traceability | `manual-testing-playbook.md:400` | instance-only | Open |
| R5-P1-002 | No scenario covers `bots chat --conversation <name>` | traceability | `manual-testing-playbook.md:464` | instance-only | Open |
| R6-P1-001 | The design mockups still describe the chat tab as a placeholder the crate no longer draws | traceability | `bots-tui/design/mockups.md:50` | instance-only | Open; the pane ships at `panes.rs:383` |
| R6-P1-002 | Three status-style prompts route to nothing | traceability | `014-.../evidence/skilled-alignment/report.md:370` | class-of-bug | Open; probes P08, P09 and P11 all returned `-` |

### P2

| ID | Title | Dimension | File:line | Disposition |
|---|---|---|---|---|
| R1-P2-001 | A live lock holder older than 60 seconds is treated as stale | correctness | `channel.ts:478` | Advisory |
| R1-P2-002 | The Telegram inline keyboard is unbounded in button count | correctness | `channel-telegram.ts:797` | Advisory |
| R3-P2-001 | The delivery row states one channel where the module declares five and queues four | traceability | `runtime/lib/README.md:74` | Advisory |
| R4-P2-001 | Two state-root-relative code spans are written as if they were repository paths | maintainability | `runtime/lib/README.md:82` | Advisory |
| R5-P2-001 | An `apps` bot whose checkout config does not parse passes the checker as an info row | traceability | `scripts/bot-check.cjs:265` | Advisory; documented carve-out |
| R6-P2-001 | The hub stage-one vocabulary and run aliases are closed literal lists | traceability | `graph-metadata.json:44` | Advisory; mechanism behind R6-P1-002 |

## 4. Remediation Workstreams

**P1, in order**

1. **WS-1 - runtime/lib inventory** (`R3-P1-001`, `R3-P1-002`, `R3-P1-003`): recount to 50 modules, add the two missing rows, drop the declaration-file row, restore the two runner steps. One edit to one file closes three P1s.
2. **WS-2 - playbook coverage** (`R4-P1-001`, `R5-P1-001`, `R5-P1-002`): three scenarios, each with a feature file, for the revocation verb, the full-access install and the named conversation.
3. **WS-3 - terminal roster** (`R2-P1-001`): amend goal D3 and the `channel-link.ts` header to the settled `channel`-surface decision; no code change.
4. **WS-4 - mockups** (`R6-P1-001`): replace state 4 and its frame with the shipped chat pane's states.
5. **WS-5 - routing** (`R6-P1-002`, `R6-P2-001`): widen the stage-one vocabulary or add a status alias row so P08/P09/P11 match; re-run the probe set as the proof.

**P2 advisories, separate**

- `R1-P2-001`: treat a live pid as non-stale regardless of age, or raise `LOCK_STALE_MS` above the longest legitimate hold.
- `R1-P2-002`: cap the Telegram keyboard rows and fall back to the text form past the cap, as Slack already does.
- `R3-P2-001`, `R4-P2-001`: one sentence each in the README.
- `R5-P2-001`: decide whether a broken `.utcp_config.json` is a checkout defect or a definition defect, then make the comment and the `info`/`fail` call agree.
- `R6-P2-001`: recorded as the mechanism behind R6-P1-002; no separate fix beyond WS-5.

## 5. Spec Seed

- Phase 011 `goal.md` D3: replace "A terminal answer needs no roster" with the settled decision that the terminal answers on the `channel` surface and the roster must name the OS user (`spec.md:226,296`).
- Phase 003 design `mockups.md`: replace state 4 and the "Shell, Chat tab, placeholder" frame with the shipped chat pane states (`Chat · choose a bot`, `Chat · <bot>`, message count).
- `.skilled/skills/system-skilled-bots/runtime/lib/README.md`: 50 modules, 50 table rows, the two omitted modules added, the declaration file out of the module table, and the runner row's full order.
- Manual-testing playbook: three new scenarios and their feature files; the channel section's coverage claim updated to name the revocation verb.
- Hub routing: a status alias row or a widened stage-one vocabulary, with the probe set named as the proof.

## 6. Plan Seed

- Recount `runtime/lib` and regenerate the FILES table from `readdirSync` rather than by hand.
- Add BOT scenarios for `bots channel unlink`, `bots schedule install --full-access` and `bots chat --conversation <name>`, each with expected signals and a feature file.
- Amend phase 011 goal D3 and the `channel-link.ts` module header in one change.
- Rewrite mockup state 4 and its frame against `panes.rs`.
- Add a status alias row to `hub-router.json` and re-run the phase 014 probe set as the proof.
- File the two channel hardening advisories as follow-ups rather than blocking work.

## 7. Traceability Status

**Core protocols**

- `spec_code` - **pass**. Phase 011's three channel contracts were checked against the code: inbound authentication (`channel-link.ts:494-508`, every transport's `resolveLink` call), chunk bounds (`channel.ts:196-202` and each transport's split), and non-approver refusal (`answer.ts:287-290`). The terminal surface contradiction is filed as R2-P1-001 rather than as a code defect.
- `checklist_evidence` - **pass**, with two rows named as unsettled. 22 of 24 seeded rows reached a disposition with file:line; F011 (checker half) and F014 (the unnamed rule pair) are recorded in §8 rather than passed silently.

**Overlay protocols**

- `skill_agent` - not applicable: no skill or agent definition was under review.
- `agent_cross_runtime` - not applicable: no agent mirror was in scope.
- `feature_catalog_code` - partial: the feature catalog's channel and chat capabilities were compared for the `--conversation` row only (R5-P1-002).
- `playbook_capability` - pass: the playbook's capabilities were compared against the CLI for link, unlink, chat, schedule and terminal screen.

**AC_COVERAGE** - exempt: the review target folder holds no `acceptance-criteria.md`; the phase 015 packet's own acceptance file is outside the target.

## 8. Deferred Items

- **Cross-surface recommendation (withdrawn finding R6-P1-003)**: the shipped trigger index at `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` holds 47,467 phrases and none of the four new playbook feature files (`queue-unknown-not-retried`, `channel-link-and-reply`, `floor-fifteen-minutes`, `screen-refuses-without-binary`). The index is a downstream build artifact outside this review target, so it is recorded here rather than as an open finding. A rebuild of the index would make the new playbook docs reachable.
- **F011, checker half**: `operators.json` and `channels/queue/` in the README are state-root paths; whether `check_readme_references.py` exempts them was not determined without running the tool. Recorded at P2 as R4-P2-001 on the README side.
- **F014, crate rules**: the hub README's claim that the crate is reviewed against the Rust rules names no specific pair; the two checkable rules (`//!` module docs, `# Errors` on fallible public operations) are followed (`lib.rs:99`, `cli.rs:300,327,353,428,470`). Left unverified rather than refuted.
- **Frontier follow-up**: F-1-004 is `answered` with all four dimensions covered; the registry lists no exhausted or blocked node.

## Dimension Expansion Map

- Saturated directions: none.
- Completed pivots: 0. Failed pivots: 0. Audited overrides: 0.
- Selected review directions: correctness → security → traceability → maintainability on frontier node F-1-004, then two cross-cutting traceability passes over the seeded backlog.
- Remaining frontier: none (F-1-004 answered; no proposal was admitted).

## 9. Search Ledger

- `searchCoverage`: required bug classes none; covered, ruled out, deferred and blocked all empty; `graphCoverageMode` null (no graphless fallback was needed).
- `candidateCoverage`: `frontier:F-1-004` covered.
- `searchDebt`: empty.
- `ruledOutCandidates`: the four refuted seeded rows and the three ruled-out security directions recorded in the iteration deltas.
- `cleanSearchProof`: the coverage graph holds DIMENSION and FILE nodes with COVERS edges for every reviewed dimension, and the frontier node is answered.

## 10. Audit Appendix

### Convergence summary

- Ratios per iteration: 1.0, 1.0, 1.0, 1.0, 1.0, 1.0 (every iteration confirmed new rows, so the ratio never fell; the stop came from the dimension-coverage signal at weight 0.45 with the frontier drained, not from the rolling ratio).
- Weighted stop score 0.45; decision STOP, reason `converged`, detail `frontier_drained`.
- Blocked-stop rows: one at the iteration 5 check (dimensionCoverageGate, before the per-iteration graph upsert was run), then a clean stop.

### Coverage summary

- Dimensions: correctness, security, traceability, maintainability - all covered on F-1-004, plus two cross-cutting traceability passes.
- Files read: 380 scope entries seeded in the coverage graph; 9 channel modules read end to end or in the relevant sections, plus the README, the playbook, the mockups, the router metadata and the trigger index.

### Scope gate sequence

The terminal gate first ran at the stop and failed `scope` on one finding anchored to `system-spec-kit`'s trigger index. That first run was a read: it printed the failure and wrote nothing. The adversarial self-check then withdrew that finding (R6-P1-003) as out-of-target evidence, and the gate was re-run at the same stop; it passed all three gates, and that pass is the `terminal_gates` row in the ledger. The report records the failure that preceded it so a reader can see why the withdrawal happened.

### Ruled-out claims

- F001/F002 (`checker-failed` vs `routine-floor-15-minutes`): the docs were updated to expect the pair the code produces.
- F012 (test MODULE headers): 57 of 57 test files carry the banner.
- F024 (terminal screen display surface): BOT-043, BOT-044 and BOT-045 cover it.
- Cross-phase delivery target mismatch: both sides write `channel:conversationId`.
- Path traversal, token leakage and pairing brute force: each ruled out with the guard cited.

### Sources reviewed

`channel.ts`, `channel-link.ts`, `channel-approval.ts`, `channel-queue.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-terminal.ts`, `delivery.ts`, `answer.ts`, `state-root.ts`, `identity.ts`, `installer.ts`, `bot-check.cjs`, `bots.cjs`, `runner.ts`, `runtime/lib/README.md`, `manual-testing-playbook.md` and its feature files, `bots-tui/design/mockups.md`, `bots-tui/src/view/{panes,tabs}.rs`, `graph-metadata.json`, `hub-router.json`, `trigger-index.json`, the phase 011 spec and goal, the phase 014 evidence report, and `check_readme_references.py`.

### Cross-reference appendix

**Core Protocols**: `spec_code` pass; `checklist_evidence` pass with two named limits.

**Overlay Protocols**: `playbook_capability` pass; `feature_catalog_code` partial; `skill_agent` and `agent_cross_runtime` not applicable.

---

Review verdict: CONDITIONAL
