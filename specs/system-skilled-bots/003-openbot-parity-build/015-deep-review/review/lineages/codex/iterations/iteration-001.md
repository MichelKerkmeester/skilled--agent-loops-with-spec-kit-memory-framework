# Review Iteration 001

## Dispatcher
- Route: `mode=review`, `target_agent=deep-review`; lineage session `fanout-codex-1795942815799-kltu0c`.
- Target: `specs/system-skilled-bots/003-openbot-parity-build`; focus: correctness on frontier node `F-1-005`.
- Operator review focus addressed by checking the registered refusal against the installer and CLI path, then comparing the activity grouping with phase 001's model.

## Files Reviewed
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`
- `.skilled/bin/bots.cjs:573-579,1758-1759`
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27-34,142-151`
- `.skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:74-89,187-204,242-251`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:180-200,286`
- `.skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:207-219`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:442-465,681-723`
- `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:471-495,573`
- Seed context: `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:28-52`.
- Context-only comparison: `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91`; `specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/data-model.md:43-53,129-130`; `.../design/state-machines.md:80-95`.

## Findings - New

### P0 Findings
None.

### P1 Findings
1. **Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** -- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595` -- For a cron below the 900-second floor, the real checker emits `FAIL: routine-floor-15-minutes` [SOURCE: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301`]. The installer returns `reason: 'checker-failed'` for any nonzero checker result and preserves the named invariant only in `detail`; `bots schedule install` prints that top-level reason [SOURCE: `.skilled/bin/bots.cjs:573-579,1758-1759`]. The contract registers `routine-floor-15-minutes` as an install refusal [SOURCE: `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91`]. The direct floor check later in the installer can return the named reason, but the real checker rejects first, so the public path does not reach it. This confirms the shared current-code behavior behind seeded cases F001 and F002.
```json
{"type":"contract_mismatch","claim":"A real checker floor failure reaches bots schedule install as top-level reason checker-failed, while the contract registers routine-floor-15-minutes as the install refusal; the invariant id is only nested in detail.","evidenceRefs":[".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595",".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:299-301",".skilled/bin/bots.cjs:573-579",".skilled/bin/bots.cjs:1758-1759","specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91"],"counterevidenceSought":["The installer has a later direct checkRoutineFloor branch that returns routine-floor-15-minutes; installer tests exercise that branch with the checker stubbed."],"alternativeExplanation":"The generic checker-failed reason may be intentional for checker errors, and the detail still contains the floor id; this does not make the registered id the public top-level refusal on the real-checker path.","finalSeverity":"P1","confidence":0.84,"downgradeTrigger":"Downgrade to P2 if the CLI contract guarantees only that the refusal id appears somewhere in detail and no caller relies on the top-level reason."}
```
Finding class: cross-consumer
Scope proof: The producer `installer.ts` and CLI consumer `.skilled/bin/bots.cjs` are both present in the fixed review list at lines 203 and 2; the code finding is confined to those in-scope paths. The refusal table is context evidence only.
Affected surface hints: `bots schedule install` stderr; installer refusal result; callers branching on refusal reason.
Case: Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.

### P2 Findings
None.

## Traceability Checks
- F001 and F002 are confirmed against the current checker → installer → CLI path. Their transcript paths are not in the fixed review list, so the confirmation relies on current in-scope implementation evidence.
- The refusal table names `routine-floor-15-minutes`; the public wrapper currently emits `checker-failed` as the reason and retains the invariant only in detail.
- The activity group ids/order and run-row mapping agree with phase 001's design table and state machine [SOURCE: `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:27-34,146-151`; context: `.../data-model.md:43-53`, `.../state-machines.md:80-95`].

## Integration Evidence
- `.skilled/bin/bots.cjs:1758-1759` sends schedule-install refusals through `describeRefusal`; `:573-579` formats the reason before detail.
- `bot-check.cjs:299-301` emits the named routine-floor invariant that the installer wraps.

## Edge Cases
- The fixed scope file contains 380 paths. The bound frontier also names `slot-lister.ts` and `contracts/refusals.md`, which are absent from that list; phase 001's design documents are also outside it. Per the dispatch instruction, this conflict is recorded and code findings remain limited to files in the fixed list. Those documents were used only as context.
- F001 and F002 describe separate transcripts but converge on the same producer/consumer path, so they are represented by one finding with both seed ids.
- The install is refused before job-file writes; no evidence supports an unsafe schedule being installed. The issue is the public refusal reason contract.

## Confirmed-Clean Surfaces
- Activity group ordering and the run-state mapping match the phase 001 design for the reviewed group contract.
- Cron translation exposes named refusal ids through `CRON_REFUSALS`; this pass found no contrary name in the searched translator paths.

## Ruled Out
- The later direct floor guard in `installer.ts` does return the named floor reason when reached, but the real-checker failure occurs first; it does not refute F001/F002.
- No activity grouping mismatch was found in the reviewed mapping.

## Next Focus
- dimension: security
- focus area: refusal handling and schedule/status trust boundaries in F-1-005
- reason: correctness pass confirmed the floor refusal wrapper; inspect whether the same module set crosses identity, path, or untrusted schedule boundaries
- rotation status: next uncovered dimension for F-1-005
- blocked/productive carry-forward: productive: direct producer-to-CLI tracing; blocked: fixed scope list omits two frontier paths and the contract doc
- required evidence: direct reads of in-scope guards and the exact consumer paths for schedule and status refusal data

Review verdict: CONDITIONAL
