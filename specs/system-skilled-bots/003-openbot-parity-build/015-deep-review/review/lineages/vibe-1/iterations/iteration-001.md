# Review Iteration 001

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-001 (depth 1 of 3), dimension correctness
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus by checking the durable-record contract in `contracts/records.md` against the modules that write and validate those records, and by confirming the two seeded findings that name an install refusal the code cannot produce.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:1-588`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:1-527`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:180-470`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:1-160`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:1-150`
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:80-110`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:170-220`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:560-650`
- `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts:1-112`
- `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:1-126`
- `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:1-94`
- `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:1-145`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:34-195`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/BOT-036.txt`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/BOT-038.txt`
- `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json` (rows F001, F002)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Install refusal for a sub-floor cron is reported as `checker-failed`, not the documented `routine-floor-15-minutes`** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:594` -- `refusals.md:91` names `routine-floor-15-minutes` as "Checker invariant, and an install refusal" with exit 4 for `bots install`. The install path runs the definition checker first and returns `checker-failed` on any non-zero checker exit (`installer.ts:594-596`), so the installer's own floor refusal at `installer.ts:620-621` is unreachable for exactly the input the contract names: the checker's own floor row (`scripts/bot-check.cjs:300`) fails first. The observed operator output is `bots: checker-failed: FAIL: routine-floor-15-minutes: ...` with exit 4, and `checker-failed` appears nowhere in `refusals.md`. Confirms seeded findings F001 (BOT-036) and F002 (BOT-038).
   Finding class: contract-mismatch
   Scope proof: both cited files are inside the declared review target `specs/system-skilled-bots/003-openbot-parity-build` and inside frontier node F-1-001's scope (`installer.ts` is reached through `routine.ts`'s floor check and the `bots install` verb the node's question names).
   Affected surface hints: `bots install`, `bots schedule install`, `contracts/refusals.md` refusal table, `scripts/bot-check.cjs` floor row, `runtime/tests/installer.vitest.ts`
   Case: an operator installs a bot whose `BOT.md` declares `*/5 * * * *`. The checker fails the floor row, the installer returns `checker-failed`, and a script that keys on the documented `routine-floor-15-minutes` refusal never matches.
   ```json
   {
     "type": "contract-mismatch",
     "claim": "The install refusal for a cron under the 900-second floor is reported as `checker-failed`, while contracts/refusals.md:91 documents `routine-floor-15-minutes` as an install refusal with exit 4.",
     "evidenceRefs": [
       "specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91",
       ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:594",
       ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:620",
       ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300",
       "specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/BOT-038.txt"
     ],
     "counterevidenceSought": "Searched refusals.md for `checker-failed` (no row) and for a rule that lets a checker invariant surface under a wrapper name (none). Read installer.ts:618-622 to see whether the direct floor refusal is reachable before the checker; it is not, because the checker call at installer.ts:594 precedes it.",
     "alternativeExplanation": "The wrapper name could be intentional if refusals.md documented `checker-failed` as the install-time carrier of every checker invariant. It does not: the table has no `checker-failed` row, and line 91 names the floor refusal itself as the install refusal.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if refusals.md gains a `checker-failed` row that names the floor invariant as its detail, making the wrapper the documented carrier."
   }
   ```

### P2 Findings

2. **`contracts/records.md` cites `definition.ts:88` for the secret name grammar, but that line is `LOCAL_ONLY`** -- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:441` -- The section 8 "Name grammar" sentence cites `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:88` for `^[a-z0-9][a-z0-9-]*$` and the 64-character bound. Line 88 is `export const LOCAL_ONLY = 'local-only';`; the grammar is `BOT_ID_PATTERN` at `definition.ts:104` and the bound is `SECRET_NAME_MAX = 64` at `definition.ts:107`. The tag resolves, so `validate.sh --strict` does not warn, and a reader following it lands on an unrelated constant.
   Finding class: stale-reference
   Scope proof: the citing document and the cited file are both inside the declared review target.
   Affected surface hints: `contracts/records.md` section 8, `runtime/lib/definition.ts`
   Case: a reader checking whether a secret name may contain an underscore follows the citation to `LOCAL_ONLY` and finds no grammar at all.

3. **`contracts/records.md` state-root citations point at folder-creation and roster lines, not the writers they claim** -- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:33` -- Section 1 cites `state-root.ts:181-182` for the needs-you write, section 4 cites `state-root.ts:176-178` for the run record, and the install-record table cites `state-root.ts:212-213` for the install record. Those lines are, respectively, the `paths.needsYou`/`paths.records` entries of `ensureIdentityState` (`state-root.ts:181-182`), two `mkdirSync` calls (`state-root.ts:176-178`), and the `operatorsFile` doc comment (`state-root.ts:212-213`). The path map the citations mean is `state-root.ts:142-150`.
   Finding class: stale-reference
   Scope proof: both files are inside the declared review target.
   Affected surface hints: `contracts/records.md` sections 1, 4 and the install-record table, `runtime/lib/state-root.ts`
   Case: a reader verifying that the run record lands under `<identity>/records/` follows `state-root.ts:176-178` and reads two `mkdirSync` calls with no path in them.

4. **`validateRunRecord` does not check `posture.apps`, which the contract declares a non-null string array** -- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:314` -- `records.md` section 4 declares `posture.apps` as "string array, the honored server names, `[]` when none declared", null "no". The validator checks `posture.secretsUsed` (`run-record.ts:314`) and `posture.skills` (`run-record.ts:315`) but never `posture.apps`, so a record whose `posture.apps` is a string, an object or absent passes `validateRunRecord` and is read back as a `RunRecord`.
   Finding class: validation-gap
   Scope proof: the validator and the contract are both inside the declared review target.
   Affected surface hints: `runtime/lib/run-record.ts` `validateRunRecord`, `contracts/records.md` section 4, `runtime/tests/run-record.vitest.ts`
   Case: a record written by an older runtime, or edited by hand, carries `"apps": "github"`. `readRunRecord` returns it as valid, and a reader that iterates `posture.apps` iterates the characters of a string.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | `contracts/records.md` sections 1, 2, 4, 6, 7 and 8 checked against `needs-you.ts`, `run-record.ts`, `routine-state.ts`, `memory.ts`, `definition.ts` and `state-root.ts`. Three citation defects recorded (findings 2 and 3); the record shapes themselves match. |
| `checklist_evidence` | notApplicable | This iteration reviewed runtime modules and a contract document, not a phase checklist. The phase 015 checklist is the synthesis phase's input. |

## Integration Evidence

- `bots install` / `bots schedule install` refusal surface: `installer.ts:594-596` returns `checker-failed`; `refusals.md:91` documents `routine-floor-15-minutes`. Confirmed against the recorded operator transcript `013-manual-testing-scenarios/scratch/transcripts/BOT-038.txt`.
- Definition checker: `scripts/bot-check.cjs:300` prints the `routine-floor-15-minutes` FAIL row that the installer wraps.

## Edge Cases

- The installer's own floor refusal at `installer.ts:620-621` is not dead code in general: it is reachable when the checker passes but the installer's own period computation disagrees. It is unreachable for the sub-floor case the contract names, which is why finding 1 is scoped to that input rather than to the whole branch.
- `openItemForBot` (`needs-you.ts:407`) does not filter by item kind, while `holdForBot` (`needs-you.ts:452`) and `itemAwaitingResume` (`needs-you.ts:487`) do. Its only callers are tests (`runtime/tests/needs-you.vitest.ts:118-120`), so no runtime path lets a review item hold a bot. Recorded as a clean surface with a note, not a finding.
- `records.md` section 1 says "Thirteen keys ship today. Four phases add six more"; `ITEM_KEYS` (`needs-you.ts:129-149`) holds nineteen. The arithmetic agrees, so no finding.

## Confirmed-Clean Surfaces

- `needs-you.ts` closed key list and `unknown-key` refusal: `ITEM_KEYS` at `needs-you.ts:129-149`, refusal at `needs-you.ts:196-197`. Matches `records.md` section 1.
- Derived item state: `needsYouState` at `needs-you.ts:266-269` derives `answered`/`expired`/`open` and stores nothing. Matches `records.md` section 1.
- Grant torn-record rule: `validGrant` at `needs-you.ts:170-190` refuses a grant whose scope, `grantedBy` and `grantedAt` are not all null or all set, and refuses a grant whose scope disagrees with the answer's. Matches `records.md` section 3.
- Routine state damage rule: `readRoutineState` at `routine-state.ts:100-152` returns every field null for a missing, unparseable, unknown-key or wrong-version file, and never as met. Matches `records.md` section 6.
- Memory entry id: `entryId` at `memory.ts:104-106` is the first 8 hex of the SHA-256 of the line's UTF-8 bytes. Matches `records.md` section 7.
- Run record field groups: `FIELD_GROUPS` at `run-record.ts:274` holds the eight groups the contract names, and `schemaVersion !== 1` refuses at `run-record.ts:308`.

## Ruled Out

- "The needs-you item validator accepts a stored `state` key": ruled out. `ITEM_KEYS` has no `state`, so `validateNeedsYouItem` refuses it `unknown-key` at `needs-you.ts:196-197`.
- "`postRunCauses` accepts a fourth key or a non-string name": ruled out. `run-record.ts:420-428` requires exactly three keys and a string array.
- "`request.grant` accepts a scope outside `once`/`deny`": ruled out. `run-record.ts:399-402` checks the scope literal and the action kind against `ALL_ACTION_KINDS`.

## Next Focus

- Dimension: correctness
- Focus area: frontier node F-1-006, the CLI front door `bots.cjs`, the definition checker `bot-check.cjs`, the four `cli-*.vitest.ts` suites, `.github/workflows/bots-runtime.yml` and `contracts/cli-json.md`
- Reason: F-1-001's correctness pass is complete; F-1-006 is the lineage's second bound node and its correctness dimension is uncovered
- Rotation status: F-1-001 correctness covered; F-1-006 correctness next
- Blocked/productive carry-forward: productive — reading the contract first and then the writer found three citation defects and one validation gap in one pass
- Required evidence: `bots.cjs` verb and flag table against the docs that name them, the `--json` envelope against `contracts/cli-json.md`, and the seeded findings F013 (bot-check `resolveApps` refusal) and F012 (missing `// MODULE:` headers)

Review verdict: CONDITIONAL
