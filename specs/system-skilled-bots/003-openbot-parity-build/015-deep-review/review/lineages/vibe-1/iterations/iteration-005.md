# Review Iteration 005

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-001 (depth 1 of 3), dimension traceability
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus by taking the eight seeded rows that name `runtime/lib/README.md` and checking each claim against the folder and the modules it describes, rather than re-deriving them.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:13-100`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:49`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1176`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1202`
- `.skilled/skills/system-skilled-bots/runtime/lib/contract.ts:1-8`
- `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-8`
- `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The lib README's module count and FILES table are stale: it says 32 modules, the folder holds 50, and the table omits `apps.ts` and `contract.ts`** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15` -- The overview reads "This folder holds the bots domain logic as 32 flat modules" (`README.md:15`). The folder holds 51 `.ts` files, one of which is the ambient `better-sqlite3.d.ts` the table itself lists as a type declaration (`README.md:100`), so 50 modules. The section 3 FILES table (`README.md:45-100`) has 49 rows and lists neither `apps.ts` nor `contract.ts`, both of which are modules with a `// MODULE:` header (`apps.ts:2`, `contract.ts:2`). This confirms seeded rows F003 and F007 (the count) and F004 and F008 (the table), with one correction: the table lists 49 rows, not the 48 F008 states.
   Finding class: doc-drift
   Scope proof: `runtime/lib/README.md` is the per-module inventory of the folder frontier node F-1-001 scopes, and both omitted modules are named in that node's scope list.
   Affected surface hints: `runtime/lib/README.md` section 1 and section 3, `runtime/lib/apps.ts`, `runtime/lib/contract.ts`, seeded rows F003, F004, F007, F008
   Case: a reader who trusts the inventory to find the module that filters a run's UTCP config reads 32 names, finds no `apps.ts` row, and concludes the filtering lives in `definition.ts` or `installer.ts`, which is where the checker's refusal text points.
   ```json
   {
     "type": "doc-drift",
     "claim": "runtime/lib/README.md states 32 flat modules while the folder holds 50, and its FILES table omits apps.ts and contract.ts.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/runtime/lib/README.md:15",
       ".skilled/skills/system-skilled-bots/runtime/lib/README.md:45",
       ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts:2",
       ".skilled/skills/system-skilled-bots/runtime/lib/contract.ts:2",
       "specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json"
     ],
     "counterevidenceSought": "Counted the folder with a directory listing rather than the doc, and checked whether either omitted file were a non-module: both carry a MODULE header and export functions the runner and the CLI call, so neither is a type stub like better-sqlite3.d.ts.",
     "alternativeExplanation": "The count could be a deliberate count of groups rather than files. It is not: the sentence says flat modules and the table it introduces is one row per file.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the count is shown to be a group count or the two modules are shown to be generated files excluded from the inventory by convention."
   }
   ```

2. **The `delivery.ts` row says the one channel is `desktop`, but the module declares five** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74` -- The row reads "The one channel is `desktop`, sent through `osascript`" (`README.md:74`). `delivery.ts:49` declares `DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp']`, and `delivery.ts:143` validates a declared channel against that list. This confirms seeded rows F005 and F010.
   Finding class: doc-drift
   Scope proof: `delivery.ts` is named in frontier node F-1-001's scope and the README row is its inventory entry.
   Affected surface hints: `runtime/lib/README.md` section 3 `delivery.ts` row, `runtime/lib/delivery.ts`, seeded rows F005, F010
   Case: an operator reads the row, concludes only desktop delivery exists, and files a request for Telegram delivery that the module already implements.
   ```json
   {
     "type": "doc-drift",
     "claim": "The README delivery.ts row states a single desktop channel while delivery.ts declares five channels.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/runtime/lib/README.md:74",
       ".skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:49",
       ".skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:143"
     ],
     "counterevidenceSought": "Read the whole delivery.ts constant block and the validator that consumes it, to rule out a second narrower list the row could be describing. There is one list and the validator reads it.",
     "alternativeExplanation": "The row could describe the only channel that is wired end to end. It does not say that, and the module's own validator accepts all five.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the other four channels are shown to be declared but unreachable, which would make the row's substance right and its wording wrong."
   }
   ```

3. **The `runner.ts` row drops two steps from the fixed order it claims to state** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:69` -- The row reads "`runBot` runs one bot in a fixed order: approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result" (`README.md:69`). `runSeeded` accounts the scheduled fire before the disable switch (`runner.ts:1176`) and refuses a completed routine before the needs-you hold (`runner.ts:1202`), so the order has twelve steps and the row names ten. This confirms seeded row F009.
   Finding class: doc-drift
   Scope proof: `runner.ts` is named in frontier node F-1-001's scope and the README row is its inventory entry.
   Affected surface hints: `runtime/lib/README.md` section 3 `runner.ts` row, `runtime/lib/runner.ts` `runSeeded`, seeded row F009
   Case: a reader debugging why a disabled bot still recorded a fire reads the row, sees the disable switch before any accounting step, and looks for the bug in `disabledCause` instead of in the fire accounting that runs first.
   ```json
   {
     "type": "doc-drift",
     "claim": "The README runner.ts row states a ten-step fixed order while runSeeded performs twelve, omitting the scheduled-fire accounting and the routine-completed refusal.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/runtime/lib/README.md:69",
       ".skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1176",
       ".skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1202"
     ],
     "counterevidenceSought": "Walked runSeeded from the approval check to the dispatch call and listed every refusal in source order, rather than trusting the row's own list. The two omitted steps are both refusal paths with their own reason codes in the reason table at runner.ts:153.",
     "alternativeExplanation": "The row could be naming only the steps that can refuse a manual run. The scheduled-fire accounting refuses a stale schedule on a manual run too, so that reading does not hold.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the row is shown to describe only the manual-run path and the two omitted steps are unreachable on that path."
   }
   ```

### P2 Findings

None new this iteration.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | The eight seeded rows that name `runtime/lib/README.md` checked against the folder and the modules: F003, F004, F005, F007, F008, F009 and F010 confirmed; F011 refuted. |
| `checklist_evidence` | notApplicable | This iteration reviewed a module inventory against the modules, not a phase checklist. |

## Integration Evidence

- Seeded row F011 (C-06) refuted: it names `check_readme_references.py` and an `S5-readme-references` battery row as the failing reader. Neither string occurs anywhere in the repository (`rg -l 'check_readme_references'` and `rg -n 'readme-references|S5'` both return no hits), so the failure it reports cannot be reproduced. The residual fact it points at is real — the README does name state-root-relative folders such as `channels/queue/` (`README.md:84`) — but no checker reads them, so the row as filed is stale.
- Seeded row F006 (L1-1, `crates/bots-tui/design/mockups.md:50`) is outside frontier node F-1-001's scope and was not reached this iteration; it stays open for the maintainability pass.

## Edge Cases

- The FILES table has 49 rows, not the 48 seeded row F008 states. The substance of F008 holds (two modules are missing) and the count in the row is off by one, so the row is confirmed with that correction rather than refuted.
- `better-sqlite3.d.ts` is listed in the table and is not a module. The 50-module count excludes it; counting it would make the folder 51 files and the table 49 of 51, which changes the arithmetic but not the finding.

## Confirmed-Clean Surfaces

- Every one of the 49 table rows names a file that exists; no row is a phantom entry.
- The `runner.ts` row's other claims hold: `EXIT_CODES` 0 to 5 is defined at `runner.ts:134-141`, and the precheck process group is real.
- The `delivery.ts` row's "at most once" claim holds: `deliverRecord` keys its record by run id.

## Ruled Out

- "The FILES table lists a module that no longer exists": ruled out. All 49 rows resolve to a file in the folder.
- "The module count is a group count": ruled out. The sentence introduces the one-row-per-file table.

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-006's traceability dimension — the seeded rows F021 through F024, each a scenario the manual-testing playbook lacks for a verb the CLI ships
- Reason: F-1-001's traceability pass is complete for the README rows; the remaining seeded traceability rows all name the playbook, which is inside F-1-006's scope
- Rotation status: F-1-001 correctness, security and traceability covered; F-1-006 correctness and security covered, traceability next
- Blocked/productive carry-forward: productive — reading the inventory against the folder confirmed six seeded rows and refuted one in a single pass
- Required evidence: each seeded row's named verb in `bots.cjs` and the playbook's scenario list

Review verdict: CONDITIONAL
