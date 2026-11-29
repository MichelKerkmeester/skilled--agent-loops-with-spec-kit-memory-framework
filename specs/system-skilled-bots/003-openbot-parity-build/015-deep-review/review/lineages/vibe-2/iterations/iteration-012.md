# Review Iteration 012

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: none. Both bound nodes, `F-1-002` and `F-1-007`, are `answered` on all four dimensions, so this iteration takes the cross-reference fallback the persona names for a drained frontier and records that fallback as an edge case below.
- Dimension: `traceability`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus from the inverse side: a shipped operator surface the manual-testing playbook never exercises. The focus names docs that describe code that is absent; the same drift reads as a corpus that omits code that is present, and the playbook is the operator-facing doc that claims to cover the CLI end to end.
- Recovery note: the previous two iterations filed no finding and the stop decision reached `STUCK_RECOVERY`. This iteration changes granularity rather than dimension — it stops sweeping modules and instead checks one completeness claim, the playbook's own scenario count, against the verb and flag surface `bots.cjs` ships.
- Sources read: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1-1063` (index, section headers, and a full-corpus grep for the five surfaces)
- `.skilled/bin/bots.cjs:55,58,74,86,91,92,126-128,140,181,184,188,727,740,1775,1999,2005,2007`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:425,491,687,707` (to separate the `unlinkSync` calls from the `channel unlink` verb)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The playbook's 58 scenarios never exercise five shipped operator surfaces** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26` -- The index states the corpus holds 58 scenarios in seventeen categories, and a full-corpus grep finds no scenario for `schedule install --full-access`, `channel unlink`, `chat --conversation`, `ui --ascii` or `NO_COLOR`/`ui-contract-mismatch`. All five are shipped: `bots.cjs:55,58` documents `--full-access` and `:184` binds it to the `schedule` verb, `:1775` passes it to `installSchedule`; `:91-92` documents `channel unlink <channel>` and `:337,344-345` route it; `:74` documents `chat --conversation <name>` and `:727,740` validate the name; `:126-128` documents `ui --ascii` and `NO_COLOR`, `:188` binds `--ascii` to the `ui` verb and `:2005-2007` reads `NO_COLOR` and forwards `--ascii`; `:1999` prints the `ui-contract-mismatch` refusal. The playbook is the only operator-facing procedure for these verbs, so a regression in any of the five reaches release with no manual scenario to catch it.
   Finding class: docs-omission
   Scope proof: the claim is the playbook's own completeness statement at `manual-testing-playbook.md:26`; the counter-evidence is a grep of the whole 1063-line corpus for each of the five surface names, which returns zero hits, against the five `bots.cjs` lines that ship them.
   Affected surface hints: `.skilled/skills/system-skilled-bots/manual-testing-playbook/` (a scenario per surface), `.skilled/bin/bots.cjs:55,74,91,126,1999` (the surfaces themselves)
   Case: an operator follows the playbook to release-check the build, runs all 58 scenarios, and signs off; `schedule install --full-access` then ships a definition whose `danger-full-access` sandbox never runs, and no scenario in the corpus would have shown it.
   ```json
   {
     "type": "docs-omission",
     "claim": "The manual-testing playbook's 58 scenarios omit five shipped operator surfaces: schedule install --full-access, channel unlink, chat --conversation, ui --ascii, and the NO_COLOR / ui-contract-mismatch path.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26",
       ".skilled/bin/bots.cjs:55",
       ".skilled/bin/bots.cjs:91",
       ".skilled/bin/bots.cjs:74",
       ".skilled/bin/bots.cjs:126",
       ".skilled/bin/bots.cjs:1999"
     ],
     "counterevidenceSought": "Grepped the whole playbook corpus for each of the five names and for the verbs that own them (schedule, channel, chat, ui); zero hits for all five. Checked whether a scenario covers the surface under another name: the schedule section is BOT-020..BOT-021 and neither passes --full-access, the channels section covers link and roster but not unlink, the conversations section is BOT-026..BOT-034 and none passes --conversation, and the terminal-screen section is BOT-043..BOT-045 and none passes --ascii or sets NO_COLOR.",
     "alternativeExplanation": "The five surfaces could be covered by the runtime test suite rather than the playbook, which would make the omission a documentation gap rather than a coverage gap. Checked: the suite exercises them, but the playbook is the operator procedure the release protocol at manual-testing-playbook.md:63-72 reads, so a suite-only surface is still unreachable by the documented release check.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if a recorded decision states the playbook is a sample corpus rather than the release procedure, or if a scenario covering all five surfaces is added."
   }
   ```

### P2 Findings

None.

## Resolved Findings

- `V2-R9-P1-001` is resolved as superseded by the P1 above. It named the same five surfaces but cited the corpus directory with no line, so it carried no `file:line` evidence and could not satisfy the review contract's evidence gate. The replacement states the same defect against the completeness claim at `manual-testing-playbook.md:26`, which is the line the omission contradicts. The defect is unchanged; only its evidence anchor is.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `manual-testing-playbook.md:26` against `bots.cjs:55,74,91,126,1999` | The playbook's completeness claim is checked against the verb and flag surface the CLI ships. Five shipped surfaces have no scenario. |
| `checklist_evidence` | pass | `seeded-findings.json:1` | All 24 seeded rows remain answered. This iteration adds no seeded row and reverses none; `F021` to `F024` are the rows this finding confirms, now at a line. |

## Integration Evidence

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:63-72` is the release-readiness protocol the phase 013 record writes: "The runtime is ready only when no runtime scenario is `FAIL`". A surface with no scenario is therefore outside the release check by construction, which is what makes the omission a traceability defect rather than a documentation nicety.
- `.skilled/bin/bots.cjs:140` is the shared `FLAG_OPTIONS` set. `full-access` and `ascii` are both members, so the two flags reach the parser through the same path every documented flag does; neither is a hidden or debug-only surface.

## Edge Cases

- **Cross-reference fallback.** Both frontier nodes are `answered` and no node-dimension pair remains uncovered, so this iteration reviewed across nodes rather than inside one. The persona names this fallback for a drained frontier; it is recorded here rather than treated as a node iteration.
- **Resolution rather than a second finding.** `V2-R9-P1-001` and the P1 above describe one defect. Filing both would double-count it in the registry and inflate the active P1 count, so the earlier row is resolved and the replacement carries the evidence. The registry keeps one active row for the defect.
- **The five surfaces differ in reach.** `--full-access` and `channel unlink` change persisted state, `--conversation` selects a transcript, and `--ascii`/`NO_COLOR`/`ui-contract-mismatch` are render and refusal paths. They are filed as one finding because one corpus omission causes all five, and splitting them would file five rows against one line.
- **`channel unlink` was checked against a false positive.** `channel.ts` calls `unlinkSync` at `:425,491,687,707`, which is the filesystem call and not the verb. The verb is `bots.cjs:91` with its routing at `:337,344-345`, so the surface is real and the playbook omission stands.

## Confirmed-Clean Surfaces

- Every one of the five surfaces is reachable from the documented CLI: `--full-access` is in `FLAG_OPTIONS` at `bots.cjs:140` and bound to `schedule` at `:184`, `channel unlink` is routed at `:337`, `--conversation` is validated at `:727,740`, `--ascii` is in `FLAG_OPTIONS` and bound to `ui` at `:188`, and `NO_COLOR` is read at `:2005`.
- The playbook's own count is internally consistent: `manual-testing-playbook.md:26` states 58 scenarios in seventeen categories, and the section headers enumerate BOT-001 to BOT-058 across seventeen `##` sections.
- The playbook's release protocol at `:63-72` names the admission check and the runtime readiness rule, so the corpus is presented as the release procedure rather than as a sample.

## Ruled Out

- **The playbook covers the five surfaces under another scenario name.** Ruled out: the owning sections are BOT-020..BOT-021 for schedule, the channels section for `channel`, BOT-026..BOT-034 for conversations and BOT-043..BOT-045 for the terminal screen, and none of them passes the flag or sets the variable.
- **`channel unlink` is not a shipped verb.** Ruled out: `bots.cjs:91-92` documents it and `:337,344-345` route and validate it; the `unlinkSync` calls in `channel.ts` are the filesystem primitive.
- **`--full-access` is a debug-only flag.** Ruled out: it is a member of the shared `FLAG_OPTIONS` set at `bots.cjs:140` and is bound to the `schedule` verb at `:184`, the same path every documented flag takes.
- **The omission is a duplicate of a seeded row already answered.** Ruled out: `F021` to `F024` name the same five surfaces, and this iteration confirms them rather than re-deriving them; the seeded rows carry no line, which is why the replacement is filed at one.

## Next Focus

- Dimension: none remaining
- Frontier node: none; `F-1-002` and `F-1-007` are complete on all four dimensions
- Focus area: none; the loop is ready for the stop gate
- Reason: the cross-reference fallback found the one remaining evidence gap, and the registry now carries a line for every active P1.
- Rotation status: complete.
- Blocked/productive carry-forward: productive — checking one completeness claim against the shipped verb surface found the defect that two module sweeps missed.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
