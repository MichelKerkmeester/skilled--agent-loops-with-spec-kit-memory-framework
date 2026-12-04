# DEEP-REVIEW — Iteration 1 (glm lineage)

Dispatcher: fan-out lineage glm, session `fanout-glm-1796345003084-kjg7y1`, generation 1, mode review. Route proof: Resolved route: mode=review target_agent=deep-review. Iteration 1 of 3, stop policy max-iterations. Sources read this iteration: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/steer.md` — absent (does not exist); config, strategy, registry, state log read per Step 2.

## Dimension

**Correctness** — logic, state transitions, and behavior against observable intent, applied to the declared target: system-skilled-bots docs and guides against the code (11 scope files vs `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`).

## Operator Review Focus (how this iteration addressed it)

The bound focus asks for doc-vs-code mismatches, tying each to a doc file:line plus the contradicting code file:line, naming the five latest code changes as first checks. This iteration checked all five against the code and the in-scope docs:

1. **enqueue `--source` refusals + extra positional word** — code confirmed at `.skilled/bin/bots.cjs:405` (`unexpected argument: ${ids[1]}`) and `.skilled/bin/bots.cjs:409-411` (the three producer refusals, exit 2 via `usageExit`; behavior pinned by `runtime/tests/workflow.vitest.ts:404-428`). Doc check: `USER-GUIDE.md:2394` already documents all three refusals with the exact refusal text and exit 2. No in-scope doc claims the extra positional word is accepted or silent, and none enumerates enqueue's argument refusals in a way the new refusal contradicts. Result: **no mismatch** (docs already updated); recorded under Ruled Out with evidence.
2. **Malformed drained request id loses `.json` suffix** — code confirmed at `runtime/lib/request-drain.ts:363,384` (`name.replace(/\.json$/, '')` for the quarantined id). Doc check: `status-and-inbox.md:62` and `USER-GUIDE.md:2600-2607` describe quarantine lines and the `malformed-request` reason without ever showing a `.json`-suffixed request id. Result: **no mismatch**.
3. **Secret prompt aborts on Ctrl+C/Ctrl+D even after a byte** — code confirmed at `.skilled/bin/bots.cjs:2561-2563` (byte 0x03/0x04 sets `stopped`) and `.skilled/bin/bots.cjs:2591` (`stopped` → `bots: secret-no-input: <name>`, exit 2). Doc check: `USER-GUIDE.md:2474` names only one producer of that refusal ("An empty pipe prints..."). **Mismatch found — P2 finding 2.**
4. **`bots secret list` writes no state** — code confirmed: `secretVerb` returns before `ensureIdentityState` for `list` (`.skilled/bin/bots.cjs:2479-2495`, comment at 2494) and `listSecrets` only reads the index (`runtime/lib/secrets.ts:884-893`; ENOENT reads as an empty index at `secrets.ts:293`). Doc check: `ARCHITECTURE.md:777` and `USER-GUIDE.md:2471` are consistent with a read-only list. Result: **no mismatch**.
5. **Setup record job undo needs its id** — code confirmed at `runtime/lib/setup-steps.ts:154-176` (`UNDO_FIELD_BY_KIND.job = 'id'`; a job undo without a non-empty `id` refuses the whole record as `setup-record-malformed`). Doc check: no in-scope doc describes the setup record's undo field shape (`USER-GUIDE.md:2606`, `ARCHITECTURE.md:374`, `INSTALL-GUIDE.md:581-612` describe the record and its refusals without the undo fields), so there is no doc line the code change contradicts. Result: **no tieable mismatch** (recorded under Ruled Out).

## Files Reviewed

- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1982-2015,2184-2217,2388-2478,2541-2607`
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:258,297,340,374,722-800`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:36-93`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:39-82`
- `.skilled/skills/system-skilled-bots/SKILL.md` (enqueue/secret claim scan — no concrete CLI claims found)
- `.skilled/bin/bots.cjs:395-420,2440-2630,3240-3365` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:179-315,880-960` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:343-391` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:140-200` (read-only)

## Findings by Severity

### P0 Findings

None.

### P1 Findings

1. **Child-write-bar Evidence column cites stale `bots.cjs` line anchors** -- .skilled/skills/system-skilled-bots/ARCHITECTURE.md:777 -- The enforcement table's Evidence column claims each CLI enforcement point lives at a specific `.skilled/bin/bots.cjs` line, and ten of those anchors no longer point at the code they name: row 773 `bots.cjs:3315` (actual remember check 3332-3341; 3315 is `return 0;` in the help branch), row 774 `bots.cjs:3322` (actual chat check 3343-3348; 3322 is a closing brace), row 775 `bots.cjs:3328` (actual status check 3349-3353; 3328 is the workflow-check comment), row 776 `bots.cjs:3333` beside the correct `bots.cjs:286` (actual eleven-verb check ~3354-3359), row 777 `bots.cjs:3340` (actual secret check 3360-3365, refusal printed at 3364; 3340 is `return 2;` inside the remember check), row 779 `bots.cjs:3265` (actual setup bar 3288-3293; 3265 is blank), row 780 `bots.cjs:3271` (actual intake bar 3294-3299; 3271 is a `switch` in `describeOutcome`), row 781 `bots.cjs:3277` (actual workflow bar 3300-3305; 3277 is the awaiting-decision case), row 782 `bots.cjs:3283` (actual grants bar 3306-3311; 3283 is the `ended` template), and the prose at ARCHITECTURE.md:787 citing `bots.cjs:3293` for the post-parse per-verb checks (actual 3330-3365). A reader verifying any of these rows lands on unrelated code, so the section's verifiability contract is broken even though every refusal claim itself remains true.
   Finding class: broken cross-reference (stale evidence anchor), systematically wrong across the table.
   Scope proof: every cited path is inside the declared review target pair (in-scope doc `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` vs declared comparator `.skilled/bin/bots.cjs`); no finding reaches outside.
   Affected surface hints: ARCHITECTURE.md §6 "The child-write bar" table + following prose; remediation is a mechanical anchor refresh against the current file.
   Case: An operator or auditor opens `.skilled/bin/bots.cjs` at line 3340 to verify where `bots secret set`/`forget` are refused inside a bot run, and reads `return 2;` inside the `remember` check instead of the secret check (printed at line 3364).
   ```json
   {"type":"claim","id":"R1-P1-001","type_class":"stale-cross-reference","claim":"ARCHITECTURE.md:773-782,787 cite .skilled/bin/bots.cjs line anchors for the child-write-bar enforcement points that no longer point at the claimed code (ten stale anchors across eight rows plus one prose citation).","evidenceRefs":[".skilled/skills/system-skilled-bots/ARCHITECTURE.md:777",".skilled/bin/bots.cjs:3340",".skilled/bin/bots.cjs:3364",".skilled/bin/bots.cjs:3315",".skilled/bin/bots.cjs:3332"],"counterevidenceSought":"Checked whether the anchors target a different artifact (they name .skilled/bin/bots.cjs, the file read); re-read every cited line directly; searched for a statement that the anchors are historical (none); noted the same column carries one still-correct anchor (bots.cjs:286 at ARCHITECTURE.md:776), which confirms drift rather than a convention of approximate pointers.","alternativeExplanation":"The anchors were correct when written and the per-verb check block grew (~30-40 lines inserted around bots.cjs:3320-3365) without the doc being refreshed; no intentional meaning attaches to the stale numbers.","finalSeverity":"P1","confidence":"0.92","downgradeTrigger":"If the project declares Evidence-column line anchors non-normative historical pointers, downgrade to P2."}
   ```
   Compact skeptic/referee pass (gate-relevant P1): SKEPTIC — tried to disprove by checking each anchor against the current file (all ten verified wrong, listed above) and by looking for an alternate file the numbers could fit (none named other than the target file); severity challenge: the refusal claims are true and the failure is doc-only, so P0 is ruled out and the finding cannot block runtime behavior; it stays a spec mismatch (doc's evidence contract vs code) at P1. REFEREE — confirmed: stale evidence anchors across the whole table, fix is mechanical; P1 stands with the downgrade trigger above.

### P2 Findings

2. **`secret-no-input` prompt-abort producer is undocumented** -- .skilled/skills/system-skilled-bots/USER-GUIDE.md:2474 -- The doc attributes the `bots: secret-no-input: <name>` refusal (exit 2) only to "an empty pipe". The code produces the same refusal from the terminal prompt path too: pressing Ctrl+C (0x03) or Ctrl+D (0x04) at the echo-off prompt aborts the read even after bytes were typed (`.skilled/bin/bots.cjs:2561-2563`, `stopped` flag consumed at `.skilled/bin/bots.cjs:2591`), and nothing is stored. The doc's rule as written tells a terminal user that `secret-no-input` means an empty pipe, which is now incomplete.
   Finding class: missing refusal producer (incomplete behavior description, no wrong instruction).
   Scope proof: in-scope doc line `USER-GUIDE.md:2474` vs declared comparator `.skilled/bin/bots.cjs:2591`.
   Affected surface hints: USER-GUIDE.md §9.2 Secrets, "The rest of the group" list; optionally the INSTALL-GUIDE.md troubleshooting row on the same refusal.
   Case: At a terminal, run `bots secret set demo`, type one character, then press Ctrl+C: the CLI prints `bots: secret-no-input: demo` and exits 2, but the documented rule (`USER-GUIDE.md:2474`) names only an empty pipe as the producer of that line.

## Traceability Checks

- **spec_code** (core): pass — doc claims were verified line-by-line against the code for the focus surface: `USER-GUIDE.md:2394` ↔ `bots.cjs:409-411` (three `--source` refusals, exact text), `USER-GUIDE.md:2471` ↔ `secrets.ts:179-180,293` (`secret-store-unreadable`, empty index reads as none), `ARCHITECTURE.md:777` ↔ `bots.cjs:3364` (secret child-write refusal exists; only the anchor is stale), `status-and-inbox.md:62` ↔ `request-drain.ts:363-384` (quarantined ids carry no `.json`). Evidence refs: those pairs.
- **checklist_evidence** (core): pass — all five focus changes from the dispatch checklist were each checked against code and in-scope docs; four verified clean with the pairs listed under Operator Review Focus, one produced finding 2 and one produced finding 1 via the anchor sweep. Evidence refs: `.skilled/bin/bots.cjs:405`, `.skilled/bin/bots.cjs:409-411`, `.skilled/bin/bots.cjs:2561-2563`, `.skilled/bin/bots.cjs:2591`, `.skilled/bin/bots.cjs:2479-2495`, `runtime/lib/secrets.ts:884-893`, `runtime/lib/request-drain.ts:363`, `runtime/lib/setup-steps.ts:154-176`.
- **skill_agent** (overlay): pass — `SKILL.md` was scanned for enqueue/secret CLI claims (grep over the file): it names no concrete verb/flag/exit claim that any code line contradicts; the concrete claims live in the mode packets reviewed above.
- **agent_cross_runtime** (overlay): notApplicable — the declared review target names no runtime mirror surfaces (`.claude/agents/` etc. are outside the 11 scope files and the target statement).

## Integration Evidence

Exact integration surfaces reviewed this iteration: the CLI entry `.skilled/bin/bots.cjs` (enqueue validation `checkEnqueue` 395-420, secret verbs `secretVerb` 2458-2530, prompt reader `readSecretFromPrompt`/`secretPromptBytes` 2532-2593, main bars 3287-3365) and the runtime library modules `runtime/lib/secrets.ts`, `runtime/lib/request-drain.ts`, `runtime/lib/setup-steps.ts`, each named with the exact lines above; the pinned behavior tests `runtime/tests/workflow.vitest.ts:404-428` were read as corroborating evidence for the enqueue refusals.

## Edge Cases

- Ambiguity: whether a doc row that merely omits a refusal (vs contradicting one) is reportable. Resolution: reported as a finding only where a doc line states a producer/rule the code now exceeds (finding 2); omissions with no stated rule (enqueue extra-positional word, setup-record undo shape) are recorded under Ruled Out rather than inflated into findings.
- Partial coverage: the correctness pass prioritized the five named code changes plus the enforcement table; the remaining verb tables of `run-queue-and-answer.md`, `schedule-lifecycle.md`, `bot-definition.md`, `approval-ladder.md`, `messaging-channels.md` were not line-checked this iteration and remain for the traceability pass (recorded in Next Focus).

## Confirmed-Clean Surfaces

- `bots enqueue` `--source chain|answer|git-commit` refusals, exit 2, and the extra-positional naming: docs already match code (`USER-GUIDE.md:2394` ↔ `bots.cjs:405,409-411`; tests `workflow.vitest.ts:404-428`).
- Malformed drained request id without `.json` suffix: no in-scope doc claims the suffix (`status-and-inbox.md:62`, `USER-GUIDE.md:2600-2607` ↔ `request-drain.ts:363,384`).
- `bots secret list` writes no state: code returns before `ensureIdentityState` and the list is a pure index read (`bots.cjs:2479-2495`, `secrets.ts:884-893`); docs consistent (`ARCHITECTURE.md:777`, `USER-GUIDE.md:2471`).
- `secret-store-unreadable` reason and exit 4 on an unreadable index: docs match code (`USER-GUIDE.md:2471` ↔ `secrets.ts:179-180,294`).
- Setup record job-undo id requirement: code refuses a record whose job undo lacks a non-empty id (`setup-steps.ts:154-176`); no in-scope doc states a contradicting record shape.

## Ruled Out

- Enqueue extra-positional-word refusal documentation: no in-scope doc claims extra positional arguments to `enqueue` are accepted or ignored (grep over all 11 scope files for "unexpected argument"/"ignored" found nothing about enqueue), so there is no doc line the `bots.cjs:405` refusal contradicts.
- Drained request id `.json` suffix: no in-scope doc shows a `.json`-suffixed quarantined request id (grep for `request-id.json`/`.json suffix` patterns across scope files: no hits), so the `request-drain.ts:363` change leaves no stale doc claim.
- `EAGAIN` note at the secret prompt (`USER-GUIDE.md:2453`, `INSTALL-GUIDE.md:659`): the prompt path performs no EAGAIN handling in code, but the doc describes an observed Node error output and its remedy, not a code behavior claim; no contradiction found this iteration.
- Secret prompt abort severity: considered P1 (an operator could believe a partially typed value was stored); ruled out — the code stores nothing on abort (`bytes` are discarded at `bots.cjs:2591-2592`), so no behavior is degraded; the gap is description-only, P2.

## SCOPE VIOLATIONS

None. All writes this iteration stayed inside `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/`.

## Next Focus

- Dimension: security
- Focus area: trust-boundary and secrets-handling claims across the in-scope docs — the child-write bar's documented reads-allowed list vs `CHILD_REFUSED_VERBS` and the pre-parse bars, the vault redaction and `SKILLED_BOT_SECRET_<NAME>` env contract in USER-GUIDE/ARCHITECTURE vs `runtime/lib/secrets.ts` and `runtime/lib/runner.ts`, channel token handling in `messaging-channels.md` vs `runtime/lib/channel-*.ts`, and the intake signature/secret claims vs `runtime/lib/event-intake.ts`.
- Reason: second dimension in the risk-ordered queue, first not yet covered; the enforcement table verified in iteration 1 is the bar whose read-form list security must double-check.
- Rotation status: correctness complete (1 of 4 dimensions); security next, then traceability.
- Blocked/productive carry-forward: productive — the anchor-drift sweep pattern (doc evidence column vs current code line) extends directly to the remaining docs' cited lines in the traceability pass; nothing blocked.
- Required evidence: each security finding must cite the doc file:line plus the contradicting code file:line, per the bound focus.
- Recovery note: not applicable (no recovery path active).

Review verdict: CONDITIONAL
