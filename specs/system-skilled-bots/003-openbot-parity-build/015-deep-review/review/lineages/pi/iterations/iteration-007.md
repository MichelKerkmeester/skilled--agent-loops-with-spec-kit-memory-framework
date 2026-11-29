# Iteration 7 - Frontier node F-1-008: traceability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-008, depth 1, skill docs, mode references, feature catalog, bot template, playbook
- Dimension this iteration: traceability
- Operator review focus: every verb, flag and field a doc names must exist in the CLI that has to accept it, so this pass diffed the CLI's own verb and option tables against every command the catalog and the four mode references name. Addressed by extracting the verb table from `bots.cjs` and the `bots <verb>` and `--<flag>` mentions from the four mode-reference folders and the catalog, then checking each mismatch by hand.

## Files Reviewed

- `.skilled/bin/bots.cjs:112-200` (verb table, option tables, flag set)
- `.skilled/skills/system-skilled-bots/feature-catalog/` (verb mentions across 22 entries)
- `.skilled/skills/system-skilled-bots/bots-run/`, `bots-status/`, `bots-schedule/`, `bots-author/` (flag and verb mentions)
- `.skilled/skills/system-skilled-bots/bots-status/references/status-and-inbox.md:91`
- `.skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md:248`
- `.skilled/crates/bots-tui/src/lib.rs:95-112` (the binary's own flag parser)

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

None. The pass found no doc naming a verb, flag or field the built code lacks.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the CLI's verb table holds 19 verbs and every one of them is named somewhere in the catalog or the mode references; no reference names a verb the table lacks.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the doc-versus-verb inventory.
- `feature_catalog_code` -- status: pass, gateClass: soft, applicable: true -- the catalog's command surface matches the verb table: `run`, `disable`, `enable`, `pause`, `resume`, `inbox`, `enqueue`, `drain`, `answer`, `chat`, `remember`, `channel`, `secret`, `skill`, `schedule`, `status`, `activity`, `routines`, `ui`.
- `playbook_capability` -- status: notApplicable, gateClass: soft, applicable: false -- this pass did not re-check scenario coverage; iteration 2 did and its four gaps stand.

## Integration Evidence

- The `bots ui` flag chain is documented exactly as it runs: the reference says the verb passes `--mono` when `NO_COLOR` is set and `--ascii` when asked (`bots-status/references/status-and-inbox.md:91`), the CLI does both (`bots.cjs:2005-2007`), and the crate's own parser accepts both (`crates/bots-tui/src/lib.rs:112` plus the `--ascii` arm).
- The two flags the mode references use that are not ours are external: `signal-cli daemon --http` (`bots-run/references/messaging-channels.md:139`) and cargo's `--manifest-path`/`--release` in the build hints, so neither is a missing CLI option.

## Edge Cases

- The hub `README.md` and `SKILL.md` name nine of the nineteen verbs not at all: `run`, `disable`, `enable`, `pause`, `resume`, `enqueue`, `drain`, `schedule` and `status`. Recorded, not raised: the hub is a router with a MODES AND PACKETS section and no verb list, and each of those nine is named in its mode reference, so the split is the layering the docs describe rather than a gap.
- `--unregister`, `--rebuild`, `--list`, `--forget`, `--type` and `--bot` appear in the references and are all in the CLI's option tables (`bots.cjs:140,146-148`), including `--unregister` under the status options.

## Confirmed-Clean Surfaces

- All 19 verbs in `VERB_SPECS` are documented somewhere in the reviewed doc set.
- Every flag the mode references claim for `bots` verbs is in the option tables: `--full-access` (schedule), `--schedule-index` (run), `--transcript`/`--conversation` (chat), `--role`/`--secret`/`--as` (channel), `--store` (secret), `--name` (skill), `--ascii` (ui), `--scope` (answer), `--source`/`--event-id`/`--key`/`--prompt`/`--origin`/`--fired-slot`/`--git-commit` (enqueue).
- The crate reads no environment variable of its own and takes both display choices from argv (`crates/bots-tui/src/lib.rs:95-112`), which is what the terminal-screen reference states.

## Ruled Out

- "Nine verbs missing from the hub docs is a documentation gap": refuted as a defect, each is in its mode reference and the hub carries no verb list of its own.
- "The references use `--http`, which the CLI lacks": refuted, it belongs to `signal-cli`, which the doc names.
- "`--mono` is a `bots ui` flag the CLI does not accept": refuted, the CLI never accepts it and never should: it passes it to the crate binary, exactly as the doc says.

## Next Focus

- Dimension: maintainability
- Focus area: frontier node F-1-008, fourth pass (duplication across the catalog and references, stale cross-links, ownership of one truth per claim)
- Reason: traceability is covered for this node; maintainability is the last uncovered dimension
- Rotation status: correctness, security and traceability complete for F-1-008
- Required evidence: `feature-catalog/feature-catalog.md:546` against `feature-catalog/vault/secret-vault.md:24`, the catalog's index rows against the entry files, the playbook's index against its scenario files
- Recovery note: none

Review verdict: PASS
