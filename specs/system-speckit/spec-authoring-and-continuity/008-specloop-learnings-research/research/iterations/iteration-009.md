# Iteration 9: Key Question 8 — stale-proposal handling, queue states, conflict/concurrency rules in tests/test_cli.py and controller.ts

## Focus

Key Question 8: read tests/test_cli.py and ui/src/lib/controller.ts stale-proposal handling, review queue states and conflict/concurrency rules — the last uncompared specloop surface — and check whether any of them change the ranking.

The strategy named this the last uncompared surface. Prior iterations read controller.ts lines 1-629 (iteration 2, framed as queue/decision machinery) and cli.py ranges 40-84, 340-599, 1-140, 575-656, 855-965 (iterations 2-3) — never cli.py 656-855 and never tests/test_cli.py at all (iteration 1 deferred its grep). The narrow question was whether the unread ranges hold mechanisms that alter the ranked catalog (A, B, C, E, F, G, A', B', C').

## Actions Taken

1. Read `tests/test_cli.py` in full (399 lines, 13 tests) — the file's first read of the run.
2. Read `specloop_cli/cli.py:700-839` — `version_of`, `working_side`, and the full HTTP `Handler` (GET/PUT/SSE) — the first read of the API/concurrency surface.
3. Read `ui/src/lib/controller.ts:85-109` and `:358-397` — the version-gated load, the 3-attempt `edit()` retry loop and the version-gated `undo()`.
4. Grepped `specloop_cli/cli.py` and `controller.ts` for `stale|version|409|conflict|queue|refresh` to locate the concurrency machinery precisely.
5. Grepped system-spec-kit's runtime (`cli/**` + `lib/**` ts/mjs/js/sh) for `lock|atomic|os.replace|.tmp` to find the kit's own write-safety surface.
6. Read `research/research.md` (the ranked catalog and iteration-8 verdicts) to test ranking impact.

## Findings

1. **The uncompared surface was real but narrow: `cli.py:656-855` (HTTP API + version machinery) and all of `tests/test_cli.py` had never been read; controller.ts's conflict semantics had been read (lines 370-391, iteration 2) but only framed as queue/decision machinery, never as concurrency rules.** Prior reads: cli.py 40-84, 340-599 (iteration 2), 1-140, 575-656, 855-965 (iteration 3); controller.ts 1-629 (iteration 2). The stale/conflict analysis below therefore rests on genuinely new code surface for the server and the tests. [SOURCE: research/deep-research-state.jsonl:7,10 (iteration sources); research/deep-research-strategy.md:141-144,196-199 (exhausted-approach records)]

2. **specloop's stale-proposal/concurrency model is version-based optimistic concurrency on one shared file, and it exists because two writers (browser UI + CLI) mutate `docs/spec.json`.** The version is content-derived SHA-1 of the raw text (`version_of`, cli.py:717-718); GET returns it beside the text (`working_side`, cli.py:728-734); PUT compares the body's version against the current file under a server lock and rejects a mismatch with `409` plus the *fresh* version so the client can retry (cli.py:826-830); the accepted write is atomic tmp + `os.replace` (cli.py:831-833); the UI retries the whole read-modify-write cycle up to 3 times (controller.ts:370-378) and refuses `undo` when the file changed in between (controller.ts:380-391); the UI skips a rebuild when the version is unchanged (controller.ts:94); the server pushes `change` events over SSE on mtime (cli.py:769-794) and enforces local-only access via Host/Origin checks (cli.py:743-746, 796-799). The tests pin every rule: stale PUT → 409 (test_cli.py:381-384), foreign Origin → 403 (:386-389), `/api/revisions` → 404 (:364-366). [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:717-718,728-734,826-834,769-794; /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:94,370-391; /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:364-389]

3. **There is no adoption gap for the concurrency machinery: system-spec-kit already owns atomic tmp+rename writes and uses exclusive locks, and its concurrency model is single-actor sessions, so optimistic versioning has no scenario to serve.** The gate-state writer persists via `${finalPath}.${pid}.${ts}.tmp` temp files (`writeGateStateAtomic`, spec-gate-core.mjs:845-859, temp-name regex at :78) — the same pattern as specloop's `.json.tmp` + `os.replace` (cli.py:831-833) — and shared sweeps take an exclusive mkdir lock (`acquireSweepLock`, spec-gate-core.mjs:1024-1033; the continuity writer's lock was mapped in iteration 7). The kit's writes are session-scoped state files and per-session packet docs, not a multi-writer single document; the 409/retry/SSE machinery is the answer to a problem the kit's architecture does not have. Adopting it would be Class C (authority/timing — no conflict authority exists) at best. [SOURCE: .skilled/skills/system-spec-kit/runtime/hooks/lib/spec-gate/spec-gate-core.mjs:78,365,845-859,1024-1033; .skilled/skills/system-spec-kit/runtime/cli/continuity/generate-context.ts:95-118 (writer lock surface, per iteration 7)]

4. **Ranking verdict: no candidate changes position; the new evidence independently corroborates iteration 8's B-fold-into-A.** The strongest nugget is that specloop itself removed `status`/`needs` fields from the agreed record: `set --status`/`--needs` are refused outright (test_cli.py:230-232), and the legacy converter strips them, with `todo` reporting "Nothing waits." even for a behavior carrying `"status": "open defect"` (test_cli.py:268-304). Pending state lives in the separate proposal object, never as a status column on the agreed record — the exact two-source-drift argument iteration 8 used to reject candidate B's status column (research.md:108). specloop's own tests are independent evidence that the kit's decision-record rows should not gain a decided/applied column; B's fold into A stands confirmed, not re-ranked. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:230-232,268-304; specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md:107-113]

5. **Two design inputs, not ranking items.** (a) The tests pin the categorized `todo` vocabulary — "Waiting for the owner" (test_cli.py:212), "Answer: the owner commented" (:238), "Nothing waits." (:228,292) — the concrete states for candidate A's categorized worklist (iteration-2 finding 2); the queue-state machinery itself was already compared in iteration 2, and the tests add the state vocabulary, not new states. (b) The `409` response carries the fresh version as recovery data (cli.py:829) — a conflict-response-with-recovery-data pattern worth remembering for the append gateway's refusal receipts, but a UX detail, not a ranked mechanism. SSE change events and the local-only CORS check stay inside the already-rejected browser-queue surface (Class B, iteration 5). [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:210-238; /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:829]

## Questions Answered

- Which specloop mechanisms in tests/test_cli.py and ui/src/lib/controller.ts (stale-proposal handling, review queue states, conflict or concurrency rules) have not yet been compared with system-spec-kit, and do any change the ranking?

Answer: the never-compared mechanisms are the server-side version/conflict rules (cli.py:656-855) and the whole test suite (test_cli.py). Compared against the kit's atomic-write + exclusive-lock surface, none enter the adopt ranking: optimistic versioning serves a multi-writer single-file scenario the kit does not have, the atomic pattern already exists in the kit, and the status/needs removal in specloop's own tests corroborates (rather than changes) iteration 8's B-fold-into-A verdict.

## Questions Remaining

- For the top three adopt recommendations so far, where exactly would each land in system-spec-kit (validator-registry.json rule entry, template file, continuity writer), what is the smallest change, and what would it cost to build and maintain? (partially covered by iteration 7 for C', iteration 8 for A/B/C/E/F; the remaining pieces fold into the final ranked list)
- What is the final ranked list of improvements, each with value, cost, evidence path and a do-not-adopt counterpart, and which ranking claims rest on inference rather than observed evidence? (iteration 10)

## Ruled Out

- Re-reading `ui/src/lib/controller.ts:629-739` (deleteComment/closeThread continuation and helpers): BLOCKED in strategy §9 — the queue/decision machinery is fully captured by lines 97-103, 370-391, 546-629, and nothing in Key Question 8's stale/concurrency frame needs the tail.
- Re-reading `controller.ts:546-629` (apply/settleQueue): read in iteration 2; the queue-state comparison it supports was already recorded.
- Grepping tests/test_cli.py for traceability semantics: BLOCKED in strategy §9 (iteration 1) — replaced by the full read, which was the correct move for a 399-line file.

## Dead Ends

- **Optimistic version concurrency (version tag + 409 + retry + SSE) as an adoptable mechanism**: eliminated — the kit's single-actor session model has no multi-writer single-document scenario, and the atomic-write half already exists (spec-gate-core.mjs:845-859). Candidate for reducer promotion to "Exhausted Approaches" so a future run does not re-derive this.
- **SSE change-event push**: already inside the Class B browser-queue rejection (iteration 5); the tests add no new information.

## Edge Cases

- Ambiguous input: none — "stale-proposal handling" was read as version/conflict handling because that is what the tests and server implement (test_cli.py:381-384, cli.py:826-834); the proposal-withdraw semantics (test_cli.py:251-254) were already assessed in iteration 5's Class D rejection.
- Contradictory evidence: none — the apparent tension (iteration 8 rejected B's status column; specloop once had status fields) resolves in the same direction: specloop's own tests enforce the removal, corroborating the rejection.
- Missing dependencies: none.
- Partial success: none — all six research actions succeeded.

## Sources Consulted

- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:1-399
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:700-839
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:85-109,358-397
- .skilled/skills/system-spec-kit/runtime/hooks/lib/spec-gate/spec-gate-core.mjs:78,365,845-859,1024-1033
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/research.md:107-113
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-state.jsonl:7,10
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/deep-research-strategy.md:141-144,196-199

## Assessment

- New information ratio: 0.8 (findings 1-3 fully new: unread surface identification, the server-side concurrency model, the kit's own write-safety surface; findings 4-5 partially new: corroboration and design inputs extending iteration-2 and iteration-8 verdicts). No simplicity bonus: the synthesis rests on new external evidence, not on reorganization.
- Questions addressed: 1 (Key Question 8).
- Questions answered: 1 (Key Question 8) — the last specloop surface is now compared; none of its mechanisms change the ranking.

## Reflection

- What worked and why: reading the *server* (cli.py:656-855) rather than only the UI made the concurrency model concrete — the version/409/atomic-replace rules live server-side, and the tests pin them end-to-end. The kit-side grep targeted write-safety primitives (lock/atomic/tmp) instead of searching for "conflict", which found `writeGateStateAtomic` where a conflict-vocabulary search would have missed it. Reading research.md's iteration-8 verdicts before judging ranking impact kept the verdict a corroboration check instead of a re-derivation.
- What did not work and why: nothing failed. The one near-miss was the initial runtime grep for `lock|conflict|stale`, which returned only trigger-index.json data hits; narrowing to code globs (`cli/**` + `lib/**`) and specific primitives fixed it in one call — the pattern-guessing trap from iteration 1's registry grep, avoided by reading instead of guessing.
- What I would do differently: nothing material; the 24-call budget held with 6 calls to spare after writes. The one deliberate scope choice — not re-reading controller.ts:546-629 (BLOCKED) — is validated by the exhausted-approach record, which had already captured the queue-state comparison.

## Recommended Next Focus

Key Question 9 (final ranked list): synthesize the ranked catalog with the cost corrections and verdicts now in place — A (survives reduced: shipped half + carriedBy-reliability rule), B (folded into A), C (template wording), E (unchanged), F (re-formed or dropped), G, A', B', C' (fold into A' as aggregate render surface) — and name which ranking claims rest on inference vs observed evidence. Fold the residual of Key Question 6 (landing spots for the surviving A/E/C items: registry entry, template, rule script) into that final list rather than running a separate iteration on it.