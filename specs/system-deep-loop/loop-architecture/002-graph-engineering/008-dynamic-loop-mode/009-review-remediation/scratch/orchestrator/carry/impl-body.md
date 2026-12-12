<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

Every finding the three read-only checks raised against `/deep:loop` is now closed or named out of scope. The runner no longer reports `done` while a dependent item is still open, and a prompt that names only the hub defers again. The CI checks this change had broken pass again.

### Phase 9: review-remediation

Three checks read the /deep:loop build: a deep review, a skilled-alignment run and a doc-alignment run. They found 106 problems across the runner, the workflow, routing, generated mirrors and the docs. This phase fixed 101 of them, one brief at a time. DeepSeek V4.1 Flash max workers made every edit, and the orchestrator reran each task's check before the next brief. The other five wait on the operator: the skill-graph reindex, the probes that depend on it and a root release note entry.

You can now trust `loop.cjs status`. It prints the items still open and the finding counts, and the workflow's report step reads those instead of guessing. The runner and the goal lint read one cap grammar from `loop-patterns.cjs`, so a `Loop:` row that one accepts the other accepts too.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Modified | Rotation stop, done condition, duplicate and verify guards, contract digests with `rebind`, symlink and realpath guards, `status` open items and findings |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop-patterns.cjs` and its test | Created | One cap and exit grammar for the runner and the goal lint |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs` | Modified | A case per runner fix, 51 to 72 tests |
| `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs`, its test, docs, `SKILL.md` and `changelog/v1.4.8.0.md` | Modified | The lint uses the shared grammar and checks `Loop:` rows. The mode moves to 1.4.8.0 |
| `.skilled/commands/deep/assets/deep-loop.yaml`, `.skilled/commands/deep/loop.md` | Modified | Quoting, the note slot, status outputs, the no-progress rule and rebind |
| `.skilled/skills/system-deep-loop/hub-router.json`, `ROUTER.md`, `mode-registry.json`, `SKILL.md`, `description.json` | Modified | The bare `deep-loop` alias is dropped and the hub moves to 2.3.0.2 |
| `.skilled/skills/system-deep-loop/README.md`, feature catalog, manual testing playbook, `deep-loop/references/loop-contract.md`, `deep-loop/SKILL.md` | Modified | Docs match the shipped runner, backend and counts |
| `.skilled/skills/system-deep-loop/changelog/v2.3.0.0.md` to `v2.3.0.2.md`, `deep-loop/changelog/v1.0.0.0.md`, `.skilled/changelog/system-deep-loop/deep-loop` | Modified and created | Entries pass the shape check, and the hub changelog folder links the packet changelog |
| `.skilled/skills/system-spec-kit/shared/gate-3-classifier.ts` and its test | Modified | A plain `/deep:loop` prompt fires Gate 3 |
| `AGENTS.md`, `.cursor/rules/skill-routing.md`, `.skilled/commands/doctor/assets/agents-md-manifest.json` | Modified | Gate 4 and the cursor trigger list name `/deep:loop` |
| `.skilled/agents/orchestrate.md` and its six runtime copies | Modified | The orchestrator names all three deep commands |
| `README.md`, `.skilled/commands/README.txt`, `.skilled/commands/speckit/README.txt`, `system-spec-kit/README.md`, `system-spec-kit/references/workflows/quick-reference.md`, `.skilled/skills/.state/loop-guard/README.md` | Modified | Counts and command lists include `/deep:loop` (48 modes, 50 commands) |
| `.skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs` and its test | Modified | The family count comes from the registry |
| `.skilled/skills/*/command-metadata.json` | Modified | argumentHint values match command frontmatter |
| `.dsh/`, `.vibe/`, compiled contracts, activation manifests, canary cases, advisor command bridges, ratchet ledger | Regenerated | Rebuilt by their own scripts, never hand-edited |
| `008-dynamic-loop-mode/spec.md`, child `spec.md`, `implementation-summary.md` continuity and generated metadata | Modified | Phase statuses match what shipped |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The baseline came first: loop tests 51/51, goal lint 47/47, Gate 3 69/69, ratchet 8/9 and admission with 4 drift. `scratch/p1-probes.sh` reproduced all four P1s. Then five workstreams ran in order: runner, workflow, routing, generated surfaces and docs. Each change went to one DeepSeek V4.1 Flash max worker through `scratch/orchestrator/dispatch.sh`. The orchestrator read every diff and reran that task's check before the next brief. `scratch/orchestrator/build-log.md` records each task's time and check.

Verification reran every suite against the baseline, the P1 probes and the nine failing battery rows of alignment run `20261211T050326Z`. Nothing was committed or pushed, as D5 requires.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| One shared `loop-patterns.cjs` for the runner and the lint | Two copies of the cap grammar had already drifted in both directions. One module makes a third drift impossible |
| Refresh the sk-doc manifest while syncing system-deep-loop's | The sk-create-goal edits had moved sk-doc's policy hash, and a stale manifest blocks the sync move simulation for every hub |
| Refresh both manifests again and recompile the contracts during verification | Later doc edits and the sk-create-goal version bump moved both policy hashes, so the front door served legacy until the manifests matched again |
| Sync the sk-doc and system-skilled-bots argumentHint copies without a hub bump | They are derived mirrors of command frontmatter, and the checker names frontmatter as the source |
| Carry the sk-create-goal lint change in the mode's own version, 1.4.8.0 | sk-create-goal is a versioned mode packet with its own changelog. The finding asked for that entry, not an sk-doc hub release |
| Run OpenCode 2.5.0 for the workers, not the pinned 2.3.2 | The operator approved the installed version for this build |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `node --test` loop tests | PASS, 72/72 (baseline 51) |
| `node --test` goal lint tests | PASS, 48/48 (baseline 47) |
| Gate 3, drift checker and ratchet vitests | PASS, 70/70, 12/12 and 9/9 (ratchet baseline 8/9) |
| `compiled-route-admission.cjs --all` | PASS, exit 0. system-deep-loop 17 pass, 0 drift |
| `compiled-route.cjs --hub system-deep-loop --prompt "use the system-deep-loop skill"` | PASS, action `defer` |
| `compiled-route-status.cjs --all`, sync `--check` and `--verify`, route guard | PASS. 9 of 9 hubs compiled-serving, 69 served copies match |
| `check-contract-drift.cjs`, `derive-command-bridges.cjs --check`, `command-catalog-mirror-check.cjs --strict` | PASS, each exit 0 |
| Six dsh and Vibe sync `--check` runs, `check-agent-mirror-sync.cjs --all` | PASS, each exit 0 |
| `scratch/p1-probes.sh` | PASS. All four P1s print the fixed output |
| Battery rerun of run `20261211T050326Z` | 8 of 9 rows pass. S7-skill-graph-freshness stays open for the operator reindex |
| Acceptance criteria | 8 of 8 Met, 0 waived. See `acceptance-criteria.md`. Every P0 and P1 checklist row in `tasks.md` is ticked |
| `validate.sh --strict --recursive` on 008 | RESULT: PASSED for all ten folders |
| @review gate | REVIEW_VERDICT |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The skill-graph reindex is still open.** `skill-graph-freshness.cjs --strict` reports signal drift for system-deep-loop until the operator runs the canonical reindex. The advisor probes that depend on it (D-11, PRB-01, PRB-02) are rescored after that.
2. **The singular unit `pass` can read as a cap.** Text such as "attempt 4 PASS" matches the cap grammar, as in `019-memory-decommission-branch-landing/goal.md:97`. That goal's lint verdict did not change.
3. **`shared/dist` is gitignored.** A checkout that takes this change must run `tsc --build` in `system-spec-kit/shared` before the hooks see `/deep:loop` as a Gate 3 trigger.
4. **No root release note entry.** v4.2.1.0 is already tagged, so the Deep Loop entry (C-11) belongs to the next release note.
<!-- /ANCHOR:limitations -->
