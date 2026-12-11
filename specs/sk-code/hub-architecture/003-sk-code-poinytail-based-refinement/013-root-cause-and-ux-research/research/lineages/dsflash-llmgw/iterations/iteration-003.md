# Iteration 3: The test and canary cluster — stale pins against a growing tree

## Focus

Part 2's first cluster, each item confirmed by reading the code or running the check read-only: the compiled-route-admission `LIVE_CORPUS_SIZE` pin at 80 against 86 live scenarios, and the manifest tests at 26 pass / 16 fail. The thread connecting them is the question this iteration answers: why do these suites fail against a tree that its own guards call fresh.

## Actions Taken

1. Ran `node --test .skilled/bin/tests/compiled-route-admission.test.cjs` and read the summary; counted the live gold corpus per hub through the admission module's own loader.
2. Read `.skilled/bin/tests/compiled-route-manifest.test.cjs` against `.skilled/bin/compiled-route-sync.cjs` and its `HUBS` list; counted the pinned hub-count assertions and the test total.

## Findings

1. **The compiled-route-admission test fails exactly one test, and the failure is the pinned corpus size.** `LIVE_CORPUS_SIZE = 80` is a deliberate change-detector ("A change here means scenarios were added or removed, so the baseline report needs a rerun"), and the suite asserts the total gold scenario count across `DEFAULT_ON_HUBS` equals it. The live count is now **86**, so the assertion fails `actual: 86, expected: 80`; a full read-only run reports `tests 29`, `pass 28`, `fail 1`, matching the round-four record. [SOURCE: .skilled/bin/tests/compiled-route-admission.test.cjs:32] [SOURCE: .skilled/bin/tests/compiled-route-admission.test.cjs:237] [SOURCE: specs/sk-code/011-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break/goal.md:93] — **CONFIRMED** (read the pin and the test; ran the suite; counted the corpus through its loader). **P1**: a permanently red suite hides new failures behind a known one. **Smallest fix**: set the constant to 86 and rerun the baseline report the comment requires — one constant plus the report it points at.

2. **The manifest tests' 16 failures have an identified, sufficient cause: the suite pins "all 6 hubs resolve" while the tree serves 7 hubs.** `.skilled/bin/tests/compiled-route-manifest.test.cjs` asserts `/all 6 hubs resolve/` at seven sites; `.skilled/bin/compiled-route-sync.cjs` emits `` `all ${HUBS.length} hubs resolve` `` and its `HUBS` list now holds seven entries including `sk-design`. The test file was last changed on 2026-09-20; `sk-design` became the seventh hub on 2026-09-22 (`7148389d98`), so these assertions have failed since then, independent of the epic — exactly what the round-four log records ("the manifest test (26 pass, 16 fail) fail at baseline with a fresh manifest too"). The suite has 42 tests, matching 26 pass + 16 fail. Only the seven `all 6 hubs` sites are enumerated here; the remaining failing tests cannot be enumerated without running the suite, and running it writes `.skilled/bin/tests/.sandboxes` outside this lineage's write boundary. [SOURCE: .skilled/bin/tests/compiled-route-manifest.test.cjs:162] [SOURCE: .skilled/bin/tests/compiled-route-manifest.test.cjs:461] [SOURCE: .skilled/bin/compiled-route-sync.cjs:51] [SOURCE: .skilled/bin/compiled-route-sync.cjs:1020] [SOURCE: git:7148389d98] — **CONFIRMED** for the pinned text, the 7-entry list and the timeline; **INFERRED** that these sites account for the recorded failures. **P1**. **Smallest fix**: make the test read the count instead of pinning it — replace `all 6 hubs` with `all \\d+ hubs`, the shape the CLI already prints.

3. **The two failures share one producing mechanism: literals that pin a count or membership of a growing set, owned by another file, with no reader that keeps them in step.** The hub set grew 6→7 (manifest test) and the scenario corpus grew 80→86 (admission test) — in each case the producer updated and the consumer did not, and nothing links them. The repo already prefers derived values elsewhere (the sync message derives from `HUBS.length`; the compiled-route guard derives freshness from the manifest library), so this is drift, not an absent capability. [SOURCE: .skilled/bin/compiled-route-sync.cjs:1020] [SOURCE: .skilled/bin/compiled-route-guard.cjs:1] — **CONFIRMED** (read). **P1 by external-user impact**: two red suites with two different causes and no shared explanation is the first thing an adopter sees. **Smallest fix**: none beyond findings 1-2 — do not add a meta-checker; fix the two consumers to derive from their owners.

## Ruled Out

- **A cross-suite registry that binds pinned counts to their owning lists.** Rejected under `.skilled/repo-rules/prevent-overengineering.md`: two literals across two test files are cheaper to fix directly, and the registry would be a new layer with no caller once they are fixed. If a third instance appears, the calculus changes; two occurrences already exist in favor of a lint, but the smallest complete fix today is the two edits.
- **Running the manifest suite with a redirected sandbox to enumerate all 16 failures.** The sandbox root is hardcoded to `.skilled/bin/tests/.sandboxes`; redirecting it requires editing a copy of the suite, and the suite spawns CLIs that can touch live serving paths. Under this lineage's write boundary the correct action is to stop at the recorded count and the identified sufficient cause, and to name the run as the confirming step in the phase.

## Dead Ends

- Searching for a runner that reports "hub canaries" as a named suite found only the per-hub harnesses and the calibration corpus; the failure is real in the fixture evaluation (reproduced in memory) even though no single command prints the suite name the merge used.

## Edge Cases

- Ambiguous input: "manifest tests report 26 pass and 16 fail" could mean the leaf-manifest suite; the round-four log names the compiled-route manifest test by adjacency to the admission test, and the counts match that file's 42 tests. Selected interpretation recorded; the leaf-manifest suite currently passes `checked=14 fresh=14 failed=0`.
- Contradictory evidence: none. The suites genuinely fail; the routing guards genuinely pass.
- Missing dependencies: the manifest suite cannot be run within the write boundary; recorded as the confirming step rather than skipped silently.
- Partial success: both named items are confirmed; the 16-failure enumeration is partial. `Status: complete`.

## Questions Answered

- Q5 (first half): What are the root causes of the open test issues: the compiled-route-admission LIVE_CORPUS_SIZE 80 pin against 86 scenarios, and the manifest test failures? — answered for both.

## Questions Remaining

- Q5 (second half: none — the advisor battery is Q6; note the question text already covers both named items), Q6 to Q10.

## Sources Consulted

- .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/004-system-cli-orchestration/fixtures/canary-cases.v1.json:201
- .skilled/skills/system-cli-orchestration/mode-registry.json:8
- .skilled/bin/tests/compiled-route-admission.test.cjs:32,237
- .skilled/bin/tests/compiled-route-manifest.test.cjs:162,461,474,505,651,881,899
- .skilled/bin/compiled-route-sync.cjs:51,1020
- .skilled/bin/compiled-route-guard.cjs:21
- specs/sk-code/011-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break/goal.md:93
- git:7148389d98, git:144b1d339e
- Command run: `node --test .skilled/bin/tests/compiled-route-admission.test.cjs` -> tests 29, pass 28, fail 1

## Assessment

- New information ratio: 0.90
- Questions addressed: Q5
- Questions answered: Q5

## Reflection

- What worked and why: running the admission suite read-only and reading the manifest suite's pinned text turned "reported" issues into reproduced mechanisms with exact expected/actual values.
- What did not work and why: the manifest suite cannot be executed inside the write boundary, so its 16 failures are identified by a confirmed sufficient cause rather than a full enumeration; the boundary is the right constraint, and the confirming command is named for the phase.
- What I would do differently: check the fixture/test ownership first, since the same "consumer not updated with producer" pattern has produced failures in two suites of one cluster.

## Recommended Next Focus

Iteration 4: the advisor cluster — the probe battery at 13 of 17 with path-in-prompt false positives, and the never-passed `--surface-hint` that lets keyword ties fall back to a fixed surface order. Read the advisor's scoring path and the battery fixture, reproduce at least one false positive read-only, and find where the hint would be passed but is not.
