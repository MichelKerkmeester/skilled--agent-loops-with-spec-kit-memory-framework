# Review Iteration 008

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: cross-reference fallback. All four dimensions are complete on both frontier nodes, so this iteration works the remaining seeded rows rather than a new dimension, which is the fallback the review contract names when no dimension remains.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the contract half: `contracts/refusals.md` is the record phase 002 and the CLI both write, and the install refusal the CLI prints is not the one the contract names.
- Sources read: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `.skilled/bin/bots.cjs`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:575-600`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:290-310`
- `.skilled/bin/bots.cjs:1762-1800`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:85-95`
- `specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md:30-55`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The install refusal names `checker-failed` where the contract names the invariant** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595` -- The installer runs the checker at `installer.ts:592` and, on a non-zero exit, returns `{ ok: false, reason: 'checker-failed', detail: failures.join('; ') }` at `:595`. The CLI prints that reason through `installerRefusal`, so an operator whose bot fails the routine floor sees `bots: checker-failed: FAIL: routine-floor-15-minutes: bots/pb-fast/BOT.md: "* * * * *" is under the 900-second floor` with exit 4. The contract names a different refusal: `002-routine-layer/design/refusals.md:52` fixes the install line as `bots: routine-floor-15-minutes: <detail>` on stderr with exit 4, and `contracts/refusals.md:91` lists `routine-floor-15-minutes` as "Checker invariant, and an install refusal". The checker itself already produces the right id — `bot-check.cjs:300-301` calls `fail(floor.reason, ...)` with `floor.reason` equal to `routine-floor-15-minutes` — so the id is available at the point the installer discards it in favour of the generic `checker-failed`. Every other install refusal in the same table names its own reason, so this one is the exception rather than the pattern. Confirms seeded `F001` (source `012-failures`, `BOT-036`) and `F002`, which is the same defect from the same source.
   Finding class: traceability
   Scope proof: `installer.ts`, `bot-check.cjs` and `bots.cjs` are in `review-scope-files.txt`; both contract files are cited as the packet records the CLI must match.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`
   Case: an operator installs a bot whose cron expression fires every minute. The install refuses with `bots: checker-failed: FAIL: routine-floor-15-minutes: ...`, so a script that matches the documented `bots: routine-floor-15-minutes:` prefix to tell a floor refusal from a malformed definition does not match, and the operator is told the checker failed rather than which invariant failed.
   ```json
   {"type":"traceability","claim":"installer.ts:595 returns reason checker-failed for every checker failure, while 002-routine-layer/design/refusals.md:52 fixes the install line as bots: routine-floor-15-minutes: <detail> and contracts/refusals.md:91 lists routine-floor-15-minutes as an install refusal.","evidenceRefs":["runtime/lib/installer.ts:592-596","scripts/bot-check.cjs:300-301","specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md:52","specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91"],"counterevidenceSought":"Read installerRefusal in bots.cjs for a mapping that rewrites checker-failed back to the invariant id, and grepped the runtime for a second install path that returns the id directly. installerRefusal prints the reason it is given, and the only install path is the one at installer.ts:592-596.","alternativeExplanation":"The installer may deliberately collapse every checker failure into one reason, on the theory that the detail line already carries the invariant id. That explains the shape but not the contract, which names the id as the refusal reason and gives it its own row in the refusal table, and it leaves the documented prefix unmatched.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if contracts/refusals.md:91 and 002-routine-layer/design/refusals.md:52 are amended to say the install refusal is checker-failed with the invariant id in the detail, so the contract names the reason the CLI prints."}
   ```

### P2 Findings

None.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | fail | `contracts/refusals.md:91` and `002-routine-layer/design/refusals.md:52` against `installer.ts:595` | The contract names `routine-floor-15-minutes` as the install refusal reason and the installer returns `checker-failed`; the P1 above is that departure. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F001, F002 | Thirteen of the 24 seeded rows reached (F001, F002, F003, F004, F005, F006, F007, F008, F009, F010, F011, F013, F014). F001 and F002 are the same defect and are filed once. 11 rows not yet reached. |

## Integration Evidence

- `.skilled/bin/bots.cjs:1780` `scheduleVerb` and the `install` verb both reach `rt.installer.installSchedule`, which reaches the checker at `installer.ts:592`, so the one refusal reason serves both verbs and the contract's `bots install` row covers both.
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300-301` already carries the invariant id in `floor.reason`, so the fix is a mapping in the installer rather than a new check.

## Edge Cases

- All four dimensions are complete on both frontier nodes, so this iteration is the cross-reference fallback the review contract names rather than a new dimension. The finding is filed under traceability because that is the dimension it belongs to.
- `installer.ts` is not in `F-1-002`'s scope list, but it is in `review-scope-files.txt` and the contract it departs from is the packet record the seeded row cites. The finding stays inside the declared review target and names the node as the fallback rather than claiming `F-1-002` covered the installer seam.
- `F001` and `F002` are the same defect from the same source (`012-failures`, `BOT-036`). They are confirmed together and filed once, so the registry does not carry one defect twice.

## Confirmed-Clean Surfaces

- `bot-check.cjs:300-301` reports the floor failure under the invariant id, so the checker side of the contract is correct and only the installer's mapping is wrong.
- `installer.ts:578-583` refuses an unreadable registered-roots file with its own reason and a detail that says nothing changed, which is the pattern the floor refusal should follow.
- `installer.ts:585-590` returns the label refusal unchanged rather than collapsing it, which is the second precedent for naming the specific reason.

## Ruled Out

- **The checker reports the floor failure under a generic id.** Ruled out: `bot-check.cjs:300-301` passes `floor.reason`, which is `routine-floor-15-minutes`.
- **A second install path returns the invariant id directly.** Ruled out: `bots.cjs:1780` and the `install` verb both reach the one checker call at `installer.ts:592`.
- **`installerRefusal` rewrites `checker-failed` back to the invariant id.** Ruled out: it prints the reason it is given.

## Next Focus

- Dimension: cross-reference fallback
- Frontier node: none; both nodes are complete on all four dimensions
- Focus area: the remaining seeded rows F015 to F024, which are hub-router, trigger-index and playbook coverage claims
- Reason: the stop gate's `checklist_evidence` protocol is the one unfinished core protocol, and it closes when the remaining rows are reached.
- Rotation status: all dimensions complete on `F-1-002` and `F-1-007`; cross-reference fallback in progress.
- Blocked/productive carry-forward: productive — reading the contract's refusal table against the installer found a P1 the four dimension passes had not.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
