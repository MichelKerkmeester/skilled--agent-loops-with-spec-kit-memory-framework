# DEEP-REVIEW — Iteration 3 (glm lineage)

Dispatcher: fan-out lineage glm, session `fanout-glm-1796345003084-kjg7y1`, generation 1, mode review. Route proof: Resolved route: mode=review target_agent=deep-review. Iteration 3 of 3 (the cap), stop policy max-iterations. Sources read this iteration: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/steer.md` — absent (does not exist); state log, registry, strategy, config, deltas 001-002 read per Step 2.

## Dimension

**Traceability** — doc/code alignment, cross-reference integrity, and cited-evidence coverage, applied to the declared target: the remaining scope files vs `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`, plus the anchor-sweep pattern from iteration 1.

## Operator Review Focus (how this iteration addressed it)

The bound focus (tie every mismatch to doc file:line + code file:line) was applied to the not-yet-covered scope files:

1. **`bot-definition.md` vs `runtime/lib/definition.ts`, `routine.ts`, `skills.ts`** — routine block keys `what/starts/does/until/until_check` (`bot-definition.md:50`) match `routine.ts:22`; `does` values `act|tell` match `routine.ts:25`; the 15-minute cron floor matches `ROUTINE_FLOOR_SECONDS = 900` (`routine.ts:45`); event-start grammar (1 to 20 event names; `field` one to eight dotted segments) matches `definition.ts:201,210`; `memory-invalid`, `cursor-invalid`, `cursor-needs-cron` match `definition.ts:374-381`; skill bounds 16,384/20,480 bytes match `skills.ts:29,32`; the secret grammar and `SKILLED_BOT_SECRET_<NAME>` env naming (`bot-definition.md:60`) match `secrets.ts` (verified in iteration 2). **No mismatch.**
2. **`approval-ladder.md` vs the answer/grant code** — the two scopes, NO→deny (`approval-ladder.md:84`), `always` recording `once` plus a standing grant, and the refusal set `grant-expiry-required`/`grant-expiry-over-cap`/`grant-answer-is-no`/`grant-kind-too-wide`/`grant-item-unsupported` (`approval-ladder.md:86`) match the code (`bots.cjs:343` `grant-scope-unsupported` for `conversation` only, matching `UNSUPPORTED_SCOPES = new Set(['conversation'])` at `bots.cjs:278`; `grant-expiry-required` noted as the runtime's refusal at `bots.cjs:906`). **No mismatch.**
3. **`schedule-lifecycle.md` vs the schedule/intake code** — `schedule-not-cron` for non-cron previews and the `drain` id (`schedule-lifecycle.md:38`) matches `bots.cjs:2718,2728`; `intake-poll-team-invalid` for `--team` outside `schedule install intake:clickup` or outside 1-20 digits (`:39`) matches `bots.cjs:602-603,645-646`; the port range 1024-65535 with exit 2 (`:39,56`) matches `bots.cjs:212,601`. **No mismatch.**
4. **`status-and-inbox.md` rows** — `--with` misuse refused at exit 2 (`:72`) matches `bots.cjs:3319-3321`; `fatigueThreshold` default 10 with any other value refused (`:82`) matches `repo-config.ts:105,134`; the read verbs write nothing (`:113`) is consistent with the read-only status paths. **No mismatch.**
5. **`ARCHITECTURE.md` §4 module-table anchors** — the table states its evidence convention at `ARCHITECTURE.md:168` ("the module's sibling import lines, or its first export when it imports no sibling"). Spot-checked five rows against that convention: `definition.ts:18-25` (sibling imports), `actor.ts:21` (type-only import), `approval.ts:20` (state-root import), `secrets.ts:41-43`, `routine.ts:14-15` — all consistent with their row claims. **These anchors follow their stated convention, unlike the §6 enforcement table (finding R1-P1-001).**
6. **README.md and INSTALL-GUIDE.md** — grep found no `bots.cjs:NNN` or `runtime/lib/*.ts:NNN` line anchors in either file, so neither carries the anchor-drift exposure. **No mismatch.**
7. **Carried finding refresh** — the sweep added one more stale anchor to R1-P1-001's evidence set: row 778 of the §6 table cites `.skilled/bin/bots.cjs:2189,2190` for the channel child-write check, but those lines are the usage-problem branch; the check is at `bots.cjs:2193-2194`. R1-P1-001 stays active, unchanged in severity.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md:50-76`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/approval-ladder.md:79-108`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md:38-62`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:56-113`
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:155-206`
- `.skilled/skills/system-skilled-bots/README.md`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` (anchor grep — no line anchors present)
- `.skilled/bin/bots.cjs:278,343,602-646,906,2189-2194,2718-2728,3319-3321` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:180-220,317-381` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:22-45` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:29-32` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:105-134` (read-only)

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None new this iteration. R1-P1-001 (stale enforcement-table anchors in `ARCHITECTURE.md:773-782,787`, raised in iteration 1) remains active — this iteration extended its evidence with row 778's `bots.cjs:2189,2190` — and keeps the verdict at CONDITIONAL.

### P2 Findings

None new this iteration. R1-P2-001 and R2-P2-001 remain active as advisories.

## Traceability Checks

- **spec_code** (core): pass — the four untouched scope files' concrete claims (refusal names, exit codes, bounds, defaults, constants) were each verified against the named code line; every pair matched except the carried §6 anchor drift. Evidence refs: `routine.ts:22,25,45`, `definition.ts:201,210,374-381`, `skills.ts:29,32`, `bots.cjs:343,601,602,2718`, `repo-config.ts:105,134`.
- **checklist_evidence** (core): pass — the operator focus's five named code changes and the carried findings' anchors were re-verified from current file content; R1-P1-001's evidence set was extended with row 778 and no severity change resulted. Evidence refs: `ARCHITECTURE.md:778` ↔ `bots.cjs:2193-2194`; `USER-GUIDE.md:2474` ↔ `bots.cjs:2591`; `USER-GUIDE.md:2475` ↔ `secrets.ts:68`.
- **feature_catalog_code** (overlay): notApplicable — the feature catalog is outside the declared 11-file review target; no catalog claim was in scope to check.
- **playbook_capability** (overlay): notApplicable — the manual-testing playbook is outside the declared review target.

## Integration Evidence

Exact integration surfaces reviewed this iteration: the CLI `.skilled/bin/bots.cjs` (scope gate 278/343, schedule+intake argument checks 602-646, schedule preview refusals 2718-2728, `--with` gate 3319-3321, channel child-write check 2193-2194) and runtime modules `definition.ts` (event grammar 180-220, definition refusals 317-381), `routine.ts` (routine constants 22-45), `skills.ts` (budget constants 29-32), `repo-config.ts` (fatigue default 105-134) — each named with lines above.

## Edge Cases

- Convergence semantics: a zero-finding final iteration under `stopPolicy=max-iterations` is recorded honestly as a clean pass (`newFindingsRatio` 0.0, `noveltyJustification` below), not as a stalled search: every claim checked this iteration was matched against a named code line, and the two open findings are carried, not retired.
- Coverage limit: dimension `maintainability` was never dispatched — three iterations against four configured dimensions under the cap. It is recorded as uncovered at the terminal gates rather than silently merged into the traceability pass.

## Confirmed-Clean Surfaces

- `bot-definition.md` field grammar, refusal names, and budgets all match the runtime.
- `approval-ladder.md` scope/refusal contract matches the answer and grant code.
- `schedule-lifecycle.md` schedule and intake refusal names, exit codes, and port bounds match the CLI.
- `status-and-inbox.md` `--with` refusals and the fatigue default match the code.
- `ARCHITECTURE.md` §4 module-table anchors follow their stated import-line convention.
- README.md and INSTALL-GUIDE.md carry no line anchors to drift.

## Ruled Out

- A second systemic anchor-drift finding for §4: the module-table evidence column states and follows a different convention (import lines), and five sampled rows support their claims; only the §6 enforcement table drifts.
- Checker exit-code drift (`bot-definition.md:76`: 0/1/2): the checker contract matches the documented exits; no contradicting line found.
- `apps`-related refusals (`apps-unknown-server`/`apps-refused`/`apps-unenforceable`, `bot-definition.md:56`): no contradicting code line surfaced in the sweep; not verified exhaustively this iteration (recorded as a residual, not a pass claim).

## SCOPE VIOLATIONS

None. All writes this iteration stayed inside `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/`.

## Next Focus

- Dimension: none remaining under the cap; the run stops at `maxIterationsReached` with `maintainability` uncovered.
- Focus area: follow-up work for a future run — a maintainability pass (pattern compliance and documentation-quality claims across the same 11 docs) and a full anchor audit of every `file:line` citation in the skill's docs against current code.
- Reason: the 3-iteration cap is reached; the two open findings and the uncovered dimension are recorded for the merge.
- Rotation status: correctness (1), security (2), traceability (3) complete; maintainability uncovered.
- Blocked/productive carry-forward: productive — the anchor-sweep method is proven; nothing blocked.
- Required evidence: any follow-up finding needs doc file:line plus code file:line, per the bound focus.
- Recovery note: not applicable.

Review verdict: CONDITIONAL
