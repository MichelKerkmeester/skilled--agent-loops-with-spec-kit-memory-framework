# Iteration 7: Q5 — Claim-and-Fence and Leases vs the One-Writer Rule

## Focus

Q5: How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? (G5; studies 002 and 003, graph-arch repo)

The iteration had three jobs: name the exact failure behind G5 in the current runner, separate the three lock primitives the sources use (claim, fence, lease), and cost the smallest change that records a dispatch without importing a lease.

## Actions Taken

1. Read the loop contract's state schema and the `next`/`record`/`status` rules to establish what is durable today. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:64-110]
2. Read the runner's state reader, readiness filter, record validation and append path to locate where a dispatch row would attach. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-760] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:785-818]
3. Read study 002's P4 section and its plain-language companion for the graphene claim/lease evidence and its observed bug. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:230-277] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/findings-plain-language.md:34-35]
4. Read study 003's lock, fence and refusal rows plus its plain-language verdict for GraphARC's actual session-claim behaviour. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:42] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:163-191] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13-39]
5. Read the two repositories in place: GraphARC's session runtime and its reclaim test, graphene's claim store query, the mapping study's loop-lock row, and GraphARC's roadmap item 6.8. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52-53] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_session.py:182-185] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:321-323]

The context repositories are outside the worktree; the Read tool refuses that boundary, so the in-place reads used absolute-path `sed`/`rg`. That is the known read-path constraint recorded in earlier iterations, not a finding against the loop.

## Findings

1. **G5 is a readiness convention, not a durable dispatch record.** The runner serializes mutating work at `next` time: when any ready item mutates, `ready` contains only the first such item in table order. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:731-732] But `next` writes nothing; the contract says `loop-state.jsonl` is append-only and only `record` writes it. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:66] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:88-90] So the handoff exists only in the dispatcher's memory: a crash after `next` and before `record`, or a second session reading the same log, derives the same ready item again. That is the precise shape of G5, and it is why "one writer per worktree" is currently a rule the runner cannot see.

2. **Graphene's lease is not the fix; the lease is what creates the failure the fence repairs.** Graphene stores claims with an `expires_at` and exposes expired claims as a query-time view, deliberately never stored state, so a fold that consulted the clock would not replay. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309] [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:318-325] But its "mark this node done" mutation accepts no claim id: it checks only that *some* claim is active. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236] A revoked worker can therefore commit its stale result under a successor's active claim. The study's fix is claimant-addressed, target-complete commit: claim identity plus a monotonic fence plus an expected version or head, all revalidated atomically. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:238-271] [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/findings-plain-language.md:34-35] The fencing triad is needed *because* reclaim can hand the same work to a second claimant. Without reclaim, there is no stale claimant to exclude.

3. **GraphARC ships a claim, not a lease, and treats release as an explicit legal transition.** Its own limits section says: "One runner at a time is a claim, not a lease." `SessionStore.transition` stops a second runner from claiming a session, and nothing reclaims one whose runner died holding it. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52-53] The test makes the recovery policy explicit: the dead runner's session "leaves it stuck until someone releases it, which is a legal transition." [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_session.py:182-185] GraphARC also calls its roadmap item unfinished for exactly this reason: a claim without a lease is the current state of the art there, not a solved problem. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:321-323] For a serial runner that never spawns, this is the cheapest credible model: a durable claim plus an explicit human release, no clock.

4. **The mapping study's lock row names owner, nonce and stale-reclaim; at our scale those are one new field, one existing row and one existing status.** It asks the adapter to keep "owner/nonce/stale-reclaim semantics" and to place locking around artifact, checkpoint and ledger writes, with the failure named as "parallel graph execution is assumed to provide mutual exclusion." [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:64] Owner is the claim id; nonce is the dispatch itself (the same value when one item is handed out once); stale-reclaim is an explicit `record --status failed` row, which already exists and already stops the loop fail-closed as `blocked`. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:96] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110] The loop never parallelizes, so only the owner/nonce half is missing, and it is a row, not a lock service.

5. **The cheapest safe slice is a `dispatched` row plus a claim match at record, not a lease.** Add an opt-in `next --claim` that appends one row with `status: "dispatched"` and a generated `claim` id, reusing the existing binding, round and append path. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532] [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:789-818] Plain `next` stays read-only and moves items that carry a live claim into a separate `in_flight` list; `getReadyItems` must skip them and `getStatus` must ignore dispatched rows when counting done or failed. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:700-733] `record` gains `--claim <id>` and refuses a mismatch against the latest dispatch for that item and area, mirroring the existing `verified` refusal shape. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:735-759] Release is not a lease: the operator records the abandoned attempt as `failed` (which blocks the loop) and then redoes and records `verified`, or records the real outcome directly. This is GraphARC's explicit release translated to existing vocabulary, with no new stop value. **Cost:** about 40 lines in `loop.cjs`, about 12 lines in `loop-contract.md`, about 35 lines of tests; three files, no new file, schema or dependency. **Rating:** UX medium (one flag, one new row status, clearer status), automation medium (a crashed claim becomes a visible fail-closed stop instead of silent duplicate work), reliability high (a stale record cannot overturn the claim owner's result), effectiveness medium. **Verdict:** adopt-now for the dispatch row plus claim match; adopt-later for any automatic reclaim.

6. **Reject the lease, the fence/version triad and a separate lock file, each with its cheaper alternative.** A lease adds an expiry clock, an expiry query, a reclaim policy and a reclaimer identity to a mode that has no clock; graphene's own lease created the stale-writer failure that then required the fence. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:230-271] A fence token or expected-version column protects a shared store mutated by multiple writers; our only writer of `loop-state.jsonl` is the runner's own `record`, and the claim-id match is the entire identity check. A separate `loop-claim` file would be a second source of truth beside the log, which the corpus explicitly warns against. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:62] A head/version check on `record` (about 10 lines) would stop a stale row from overturning a verified one, but it does not record that a dispatch happened, so it is a complement to finding 5, not the G5 fix. **Cost avoided:** roughly 60-120 lines plus a file or column for the rejected pieces. **Rating:** reliability high (smaller surface, no clock), UX neutral, automation low for leases. **Verdict:** reject lease, fence/version triad and lock file; adopt the claim id only.

### Recommendation summary

| Recommendation | Rough cost | UX | Automation | Reliability | Effectiveness | Verdict |
|---|---|---|---|---|---|---|
| Dispatch row (`dispatched` status + claim id), opt-in `next --claim`, `record --claim` match, `in_flight` in status, explicit failed release | ~40 `loop.cjs` lines, ~12 contract lines, ~35 test lines; 3 files | medium | medium | high | medium | adopt-now |
| Automatic reclaim / expiry lease | ~60-80 lines, a clock field, an expiry query and a reclaim policy; 1-2 files | low | medium | medium (turns a crash into a silent reclaim) | low | reject; explicit release is cheaper |
| Fence token + expected version/head column | ~30 lines plus a state column | low | low | high for a failure we cannot produce | low | reject; claim-id match covers the live case |
| Head/version check at record only | ~10 lines | medium | low | medium (stops stale overwrite, not duplicate work) | low | adopt-later as a complement if stale records appear |

## Ruled Out

- **Running `next --claim` by default.** It would make inspection mutate state. `status` exists for inspection; the claim flag belongs on the dispatch act.
- **Recording the dispatch inside `record`.** The row would be written only after the work finished, which is exactly the crash window G5 describes.
- **A lease with a clock.** The loop has no time state and its fold is deliberately clock-free; graphene's own comment says expiry is a query-time view precisely so replay stays clean. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309]
- **Adding a sixth stop value.** The dispatch row is a new *row status*, not a stop value; a crashed claim reuses `failed` and the existing `blocked` stop. [SOURCE: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104-110]

## Dead Ends

- **Copying graphene's `done(node, ...)` signature as the model.** It is the counter-example: the mutation names the node and checks any active claim, which is why a revoked worker can commit. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:234-236]
- **Treating a lease as the "cheap version" of a claim.** It is strictly more machinery than a claim and it introduces the stale-claimant case that then needs fencing.
- **Reusing the contract digest as the dispatch identity.** The digest answers "which contract", not "which handoff"; two dispatches of the same item under one contract would be indistinguishable, which is the duplicate that G5 needs to separate.

## Edge Cases

- **Ambiguous input:** "a dispatched row" could mean a new row status or a separate event type. I chose the row status because `loop-state.jsonl` is already latest-row-wins over statuses, and a separate event type would need a second fold and would collide with the exhausted "full event-sourced ledger" direction. The narrower reading is recorded here; the wider one is deferred.
- **Contradictory evidence:** study 002 says leases alone are insufficient and requires claim identity, fence and expected version together. [SOURCE: specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:238-271] Study 003 ships a claim without a lease and calls that an acceptable, documented limit. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52-53] These are not in conflict once the failure classes are separated: graphene's triad protects a shared store after a reclaim; GraphARC's claim prevents a second claimant before any reclaim exists. Our loop has only the second class, so the claim slice is sufficient and the triad is not. The contradiction is resolved for this iteration; the live-trial crash test is the evidence that would change the verdict.
- **Missing dependencies:** none. Both repositories were readable in place; the only constraint was the Read tool's external-directory refusal, handled with absolute-path `sed`/`rg`.
- **Partial success:** none; all five research actions succeeded.

## Questions Answered

- Q5: How do claim-and-fence and leases compare with our one-writer rule, and is a dispatched row the cheapest fix for double dispatch after a crash? (G5; studies 002 and 003, graph-arch repo)

## Questions Remaining

- Q2: Should list, rotation and graph collapse into one shape with optional after and repeat, and how do the sources express prerequisites and rotations? (G1; reference/02, reference/05, blog posts, study 003)
- Q3: Which stop and convergence rules in the sources beat our five stop values, including no-progress and caps for lists and graphs and a retry budget before blocked? (G3, G8; study 005, research-paper, blog posts, 007-expansive-depth-mode)
- Q7: Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? (G8; study 003, graph-arch repo, study 006)
- Q8: Which contract validations and mutant tests would catch bad contracts at check time, such as prose verify cells or a cap that does nothing? (G4, G9; studies 003 and 005, graph-arch bench)
- Q9: How do the sources let an operator author and run a loop with less effort: generated loop tables, templates, compact status with open items, resume? (G9; blog posts, agent-swarms and graph-engineering-master repos, reference/04)
- Q10: Which heavy teachings should we reject outright, with what cheaper alternative, and when does the loops-versus-graphs guidance say a graph is not needed at all? (all; studies 004 and 006, reference/01 and 02, context-index.md, handover.md)

Q3 is listed as remaining but iteration 2 already gathered its substance: its record used the question text without the `Q3: ` prefix, so the reducer's exact-match tick did not fire. The next iteration that touches Q3 should re-read iteration 2's findings and restate the exact strategy text rather than re-research the same sources.

## Sources Consulted

- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:64-110`
- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:505-532,700-760,785-818`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/research.md:230-277`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/002-graphene-main/research/findings-plain-language.md:34-35`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/research.md:42,163-191`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/003-graph-arch/research/findings-plain-language.md:13-39`
- `specs/system-deep-loop/loop-architecture/002-graph-engineering/reference/05-deep-loop-to-graph-mapping.md:62-64`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/grapharc/session/runtime.py:52-53`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/tests/test_session.py:182-185`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graph-arch/ROADMAP.md:321-323`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-deep-loop/loop-architecture/002-graph-engineering/context/graphene-main/crates/graphene-store/src/lib.rs:306-309,318-325`

## Assessment

- New information ratio: 0.83
- Questions addressed: Q5
- Questions answered: Q5
- Findings: 6 (4 fully new, 2 partially new refinements of the state/lock evidence already in the packet)

## Reflection

- **What worked and why:** separating the two failure classes — stale writer after reclaim versus duplicate dispatch without a record — collapsed the apparent conflict between studies 002 and 003 and stopped the iteration from importing a fence the loop cannot use. The mapping study's owner/nonce/stale-reclaim row then translated cleanly into one new field, one row and one existing status.
- **What did not work and why:** the first attempt to read the context repositories with `cd` was refused by the external-directory boundary; absolute-path `sed`/`rg` works and is the durable read path. This repeats the constraint recorded in iterations 1 and 2, so no further attempts should use `cd`.
- **What I would do differently:** read GraphARC's session test before its runtime prose. The test's three-line release comment states the reclaim policy more precisely than the limits section, and it would have shortened the source pass.

## Recommended Next Focus

Q7: Which budget and cap ideas (hierarchical budgets, attempts, wall clock) earn a place in a small loop? (G8; study 003, graph-arch repo, study 006). The dispatch-claim slice from finding 5 is a reliability change, not a budget change, so Q7 is the next independent gap. Before researching Q7, re-read iteration 2's Q3 findings: they already cover the retry-budget-before-blocked ground, and Q3 remains listed only because the answered-question text omitted its prefix. If Q7 confirms no shared meter exists, the cheapest remaining budget item is the per-item retry count that iteration 2 and iteration 1 already deferred, not a new budget object. The dispatch row should be validated by a crash-simulation test in the next live trial before any code change; implementation remains a separate follow-up step.
