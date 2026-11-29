# Iteration 5: Remaining in-tree machine and generated references

## Focus

Enumerate remaining `system-skill-advisor` machine/config references inside the skill tree, with emphasis on runtime paths, tests, hooks, Python and shell scripts. Separate generated `dist` output, active test expectations and frozen changelog/baseline material. Preserve the short `skill-advisor` token.

## Actions Taken

- Read the run config, state projection, strategy and findings registry. The config enables progressive synthesis, the session id is `2026-11-29T07:43:30Z`, and four canonical iteration records existed before this run. Iteration 5 narrative and delta targets were absent.
- Checked the exhausted approaches. The only relevant blocked direction is global replacement because it would rewrite frozen history and fixtures. I used exact-name, scoped searches instead.
- Counted exact `system-skill-advisor` occurrences across source/config extensions below `.skilled/skills/system-skill-advisor/`, excluding `dist` and `node_modules`: 98 files, 382 occurrences. The list below is relative to that skill root; counts are lexical matches, not proposed edit counts.
- Repeated the ignored generated-output search against the explicit `runtime/dist` path with `--no-ignore`: 14 files, 37 occurrences. The initial glob-only query returned no matches; the direct-path scan found the ignored output.
- Counted versioned changelog references separately: 84 files, 307 occurrences. Also inspected the active Gate 2 golden prompts, routing baseline and redirect entries.
- No source files, tests, builds or runtime processes were changed or run.

## Findings

1. **The remaining machine/config inventory is broad but bounded.** The scan found 98 files and 382 exact-name matches across code, config, generated manifests, runtime state, tests and benchmark code. A match count is not a change count: each line must be classified by whether it encodes a live path/identity, a test expectation or captured history. [INFERENCE: based on the scoped exact-string `rg -c` inventory; the command output listed 98 paths and the sum of their counts was 382.]

   **Identity metadata, hooks and runtime state**

   - `leaf-scopes.json` = 1; `leaf-aliases.json` = 118; `leaf-manifest.config.json` = 2; `leaf-manifest.json` = 1; `graph-metadata.json` = 14.
   - `scripts/doctor.sh` = 3; `hooks/vibe/prompt-advisor.mjs` = 1; `hooks/lib/skill-advisor-cli-fallback.ts` = 2.
   - `runtime/package.json` = 3; `runtime/package-lock.json` = 2; `runtime/database/.system-skill-advisor-launcher.json` = 1; `runtime/database/.skill-advisor-owner.json` = 1; `runtime/bench/scorer-calibration.bench.ts` = 1; `runtime/scripts/skill-graph.json` = 1.

   **Runtime libraries and scripts**

   - `runtime/handlers/advisor-validate.ts` = 4; `runtime/skill-advisor-cli.ts` = 6; `runtime/advisor-server.ts` = 13; `runtime/lib/freshness.ts` = 2; `runtime/lib/df-idf.ts` = 1; `runtime/lib/subprocess.ts` = 1; `runtime/lib/skill-advisor-brief.ts` = 1; `runtime/lib/skill-graph/skill-graph-db.ts` = 1; `runtime/lib/freshness/generation.ts` = 1; `runtime/lib/scorer/projection.ts` = 1; `runtime/lib/scorer/fusion.ts` = 2; `runtime/lib/daemon/lease.ts` = 1.
   - `runtime/scripts/skill_advisor_runtime.py` = 1; `runtime/scripts/init-skill-graph.sh` = 5; `runtime/scripts/verify-zombie-soak.sh` = 9; `runtime/scripts/skill_advisor.py` = 7; `runtime/scripts/skill_graph_compiler.py` = 5; `runtime/scripts/command-bridges/derive-command-bridges.cjs` = 3; `runtime/scripts/measure-brief-cost.mjs` = 1; `runtime/scripts/routing-accuracy/capture-local-native-divergence-ledger.mjs` = 1; `runtime/scripts/routing-accuracy/score-routing-corpus.py` = 3; `runtime/scripts/routing-accuracy/capture-command-routing-baseline.mjs` = 1; `runtime/scripts/routing-accuracy/command-routing-baseline.json` = 4.

   **Runtime tests**

   - `runtime/tests/rename-invariants.vitest.ts` = 6; `runtime/tests/launcher-lease.vitest.ts` = 12; `runtime/tests/launcher-stale-build-recycle.vitest.ts` = 6; `runtime/tests/doctor-command-bridges.vitest.ts` = 1; `runtime/tests/migration-lineage-identity.vitest.ts` = 1; `runtime/tests/skill-advisor-cli-test-utils.ts` = 3; `runtime/tests/cross-skill-edges.vitest.ts` = 6.
   - `runtime/tests/command-bridge-resolution-guard.vitest.ts` = 1; `runtime/tests/measure-brief-cost.vitest.ts` = 1; `runtime/tests/doctor-brief-render.vitest.ts` = 2; `runtime/tests/launcher-bootstrap.vitest.ts` = 6; `runtime/tests/compat/shim.vitest.ts` = 1; `runtime/tests/cache/df-idf-cache.vitest.ts` = 1; `runtime/tests/python/test_skill_advisor.py` = 1; `runtime/tests/vocabulary-agreement.vitest.ts` = 8; `runtime/tests/system-skill-advisor-plugin.vitest.ts` = 3; `runtime/tests/handlers/skill-graph-corrupt-honesty.vitest.ts` = 2; `runtime/tests/scorer/advisor-self-recommendation-penalty-contract.vitest.ts` = 9; `runtime/tests/compat/python-compat.vitest.ts` = 1; `runtime/tests/discovery-pipeline-parity.vitest.ts` = 1; `runtime/tests/launcher-reap-pid-reuse.vitest.ts` = 9; `runtime/tests/scorer/native-scorer.vitest.ts` = 1.
   - `runtime/tests/doctor/skill-graph-freshness-panel.vitest.ts` = 3; `runtime/tests/skill-advisor-cli-repo-paths.vitest.ts` = 3; `runtime/tests/skill-advisor-cli-parity.vitest.ts` = 1; `runtime/tests/skill-advisor-launcher-orphan-reaping.vitest.ts` = 7; `runtime/tests/scorer/projection-fallback-049-005.vitest.ts` = 1; `runtime/tests/launcher-install-guard.vitest.ts` = 5; `runtime/tests/command-bridges-drift-guard.vitest.ts` = 1; `runtime/tests/parity/local-native-divergence-ratchet.vitest.ts` = 3; `runtime/tests/parity/router-signature-parity.vitest.ts` = 7; `runtime/tests/handlers/advisor-status.vitest.ts` = 2; `runtime/tests/scorer/executor-delegation.vitest.ts` = 1; `runtime/tests/state-containment.vitest.ts` = 4; `runtime/tests/scorer/provenance-self-boost-guard.vitest.ts` = 1.
   - `runtime/tests/parity/python-ts-parity.vitest.ts` = 2; `runtime/tests/routing-registry-drift-guard.vitest.ts` = 1; `runtime/tests/legacy/advisor-graph-health.vitest.ts` = 2; `runtime/tests/parity/capture-ledger-workspace-root.vitest.ts` = 1; `runtime/tests/command-metadata-e2e.vitest.ts` = 1; `runtime/tests/skill-graph-diagnostic-redaction.vitest.ts` = 1; `runtime/tests/command-policy-derivation.vitest.ts` = 1; `runtime/tests/compiled-routing-consumption.vitest.ts` = 1; `runtime/tests/legacy/advisor-graph-evidence-calibration.vitest.ts` = 1; `runtime/tests/workspace-root.vitest.ts` = 1; `runtime/tests/typo-flags.vitest.ts` = 1; `runtime/tests/legacy/advisor-freshness.vitest.ts` = 3; `runtime/tests/hooks/prompt-advisor.vitest.ts` = 1; `runtime/tests/hooks/vibe-prompt-advisor.vitest.ts` = 2; `runtime/tests/legacy/advisor-corpus-parity.vitest.ts` = 2; `runtime/tests/hooks/advisor-runtime-list-parity.vitest.ts` = 1; `runtime/tests/routing-parity-deep-skills.vitest.ts` = 1; `runtime/tests/manual-testing-playbook.vitest.ts` = 2; `runtime/tests/parity/python-ts-constant-parity.vitest.ts` = 1; `runtime/tests/dist-build-record-contract.vitest.ts` = 1; `runtime/tests/compiled-routing-hub-registry.vitest.ts` = 1.

   **Stress tests**

   - `runtime/stress-test/skill-advisor/python-bench-runner-stress.vitest.ts` = 1; `runtime/stress-test/skill-advisor/hooks-parity-stress.vitest.ts` = 1; `runtime/stress-test/skill-advisor/opencode-plugin-bridge-stress.vitest.ts` = 2; `runtime/stress-test/skill-advisor/python-compat-stress.vitest.ts` = 3; `runtime/stress-test/skill-advisor/mcp-diagnostics-stress.vitest.ts` = 1.

2. **Live path and identity references need a targeted rename, with both loud and silent failure modes.** `hooks/lib/skill-advisor-cli-fallback.ts` hardcodes the socket directory and database path; leaving those old can split callers onto old runtime state. `freshness/generation.ts` and `scorer/projection.ts` also resolve the old database directory. `daemon/lease.ts` and `skill_advisor.py` key process/graph behavior on the old identity. The full id also appears beside the retained short `skill-advisor` token in the scorer set, so change only the full id there. By contrast, `init-skill-graph.sh` imports compiled modules and Python scripts by repository-relative path, and `scripts/doctor.sh` prints commands under the old folder, so those stale invocations fail loudly after the move. The Vibe hook's single full-name hit is a source comment describing the tree layout, not a runtime selector. [INFERENCE: the source proves the old defaults and identity filters, but not post-rename behavior; a renamed-root launch and inspection of the opened database/socket and process match would confirm the silent-failure cases.] [SOURCE: .skilled/skills/system-skill-advisor/hooks/lib/skill-advisor-cli-fallback.ts:92] [SOURCE: .skilled/skills/system-skill-advisor/hooks/lib/skill-advisor-cli-fallback.ts:188] [SOURCE: .skilled/skills/system-skill-advisor/runtime/lib/freshness/generation.ts:35] [SOURCE: .skilled/skills/system-skill-advisor/runtime/lib/scorer/projection.ts:74] [SOURCE: .skilled/skills/system-skill-advisor/runtime/lib/daemon/lease.ts:109] [SOURCE: .skilled/skills/system-skill-advisor/runtime/lib/scorer/fusion.ts:127] [SOURCE: .skilled/skills/system-skill-advisor/runtime/scripts/skill_advisor.py:304] [SOURCE: .skilled/skills/system-skill-advisor/runtime/scripts/init-skill-graph.sh:25] [SOURCE: .skilled/skills/system-skill-advisor/scripts/doctor.sh:7] [SOURCE: .skilled/skills/system-skill-advisor/hooks/vibe/prompt-advisor.mjs:39]

3. **Generated identity and compiled output must be regenerated after source edits.** `graph-metadata.json` holds both `skill_id` and repository paths. `leaf-manifest.config.json` names the workflow identity and documents that leaf manifests/aliases are generated; regenerate `leaf-manifest.json` and `leaf-aliases.json` with `ci-skill-root-metadata.cjs --fix`. The runtime package manifest and lock carry the package name; the manifest's build scripts also carry both dist-freshness package keys. The generated `runtime/dist` tree has 14 matched JavaScript files and 37 references, including the server, CLI, socket/lease and graph code. Rebuild it with `npm run build` from the runtime package after the folder and package identity change; do not hand-edit generated JavaScript. [SOURCE: .skilled/skills/system-skill-advisor/graph-metadata.json:3] [SOURCE: .skilled/skills/system-skill-advisor/graph-metadata.json:154] [SOURCE: .skilled/skills/system-skill-advisor/leaf-manifest.config.json:7] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:2] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:11] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:12] [SOURCE: .skilled/skills/system-skill-advisor/runtime/package.json:13] [INFERENCE: the 14-file/37-match generated-output count comes from the explicit `--no-ignore` scan of `runtime/dist` and should return to zero for the old identity after a successful rebuild.]

4. **Active tests and frozen artifacts need different treatment.** The rename invariant and launcher tests read live launcher/root paths, and the plugin test checks the plugin id; update their old full identity expectations. [INFERENCE: those assertions should fail CI after the root/plugin rename if unchanged; running the suite after the cutover would confirm.] In the active Gate 2 corpus, the four `expectedSkillAny` values are machine-read routing expectations and should change to the new skill id while keeping the original prompt text. The routing baseline's four old-id values are captured comparison data and should remain unchanged. There are 84 versioned changelog files with 307 matches; preserve their historical contents. `doctor.sh` and the fixture README matches are prose/user instructions and should be refreshed when they describe the live path. [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/rename-invariants.vitest.ts:31] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/rename-invariants.vitest.ts:84] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/launcher-lease.vitest.ts:49] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/launcher-lease.vitest.ts:197] [SOURCE: .skilled/skills/system-skill-advisor/runtime/tests/system-skill-advisor-plugin.vitest.ts:422] [SOURCE: .skilled/skills/system-skill-advisor/runtime/scripts/fixtures/gate2-golden-prompts.jsonl:34] [SOURCE: .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-routing-baseline.json:1459] [SOURCE: .skilled/skills/system-skill-advisor/changelog/v2.0.5.0.md:2] [SOURCE: .skilled/skills/system-skill-advisor/scripts/doctor.sh:5]

   `cite-drift-redirects.json` contains legacy `.opencode/skills/system-skill-advisor` path moves and historical `specs/system-skill-advisor` relocations, but the exact-name scan found no `.skilled/skills/system-skill-advisor` to `.skilled/skills/system-skilled-advisor` redirect. Those rows do not cover the live skill-root move. The changelog and baseline contents remain frozen regardless. [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:438] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:4806] [INFERENCE: this conclusion follows from the exact-name search output, whose matching redirects were confined to `.opencode/skills` and `specs/` paths.]

## Questions Answered

- No strategy question is closed in full. This iteration answers the in-tree scan and classification portion of the question about live self-paths, test expectations, generated output and the retained short token.

## Questions Remaining

- Which files outside the skill folder and outside frozen history read the old path or name, and which fail loudly versus silently?
- Which routing and identity surfaces key on `skill_id`, and which rebuild regenerates each?
- Which runtime mirrors, symlinks, user-level files and linked-project install paths name the skill?
- Inside the skill tree, which of the remaining prose and machine hits should change, and where is the full-name/short-token boundary ambiguous?
- Which frozen-history matches are covered by cite-drift redirects, and what is the complete cutover and rollback order?

## Edge Cases

- **Ambiguous identity boundary:** full skill id, folder, package, plugin and launcher names are rename targets; the short `skill-advisor` CLI, hook directory and permission rule are retained. `system-skill-advisor-launcher` is a full-name process/lease identifier, not the short CLI token.
- **Partial success:** in-tree machine/config, generated dist and selected frozen sources were classified. This iteration did not re-enumerate all Markdown prose or prove all historical citation coverage.
- **Contradiction:** none found.
- **Missing dependency:** no linked project was needed for this in-tree focus.

## Sources Consulted

- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json`
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-state.jsonl`
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md`
- `.skilled/skills/system-skill-advisor/graph-metadata.json`
- `.skilled/skills/system-skill-advisor/leaf-manifest.config.json`
- `.skilled/skills/system-skill-advisor/runtime/package.json`
- `.skilled/skills/system-skill-advisor/runtime/package-lock.json`
- `.skilled/skills/system-skill-advisor/hooks/lib/skill-advisor-cli-fallback.ts`
- `.skilled/skills/system-skill-advisor/runtime/lib/freshness/generation.ts`
- `.skilled/skills/system-skill-advisor/runtime/lib/scorer/projection.ts`
- `.skilled/skills/system-skill-advisor/runtime/lib/scorer/fusion.ts`
- `.skilled/skills/system-skill-advisor/runtime/lib/daemon/lease.ts`
- `.skilled/skills/system-skill-advisor/runtime/scripts/init-skill-graph.sh`
- `.skilled/skills/system-skill-advisor/runtime/scripts/skill_advisor.py`
- `.skilled/skills/system-skill-advisor/runtime/dist/`
- `.skilled/skills/system-skill-advisor/runtime/tests/`
- `.skilled/skills/system-skill-advisor/runtime/scripts/fixtures/gate2-golden-prompts.jsonl`
- `.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-routing-baseline.json`
- `.skilled/skills/system-skill-advisor/changelog/`
- `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json`
- Scoped `rg -c` exact-name scans of the in-tree source/config, `runtime/dist`, changelog and fixture paths.

## Assessment

- New information ratio: 0.875 (three findings are new classifications of the remaining in-tree references; the frozen-history finding extends the previous inventory).
- Questions worked: in-tree machine/config self-path inventory and frozen fixture/history classification.
- Questions answered in full: none.
- Questions remaining: the broader root-level machine paths, runtime mirror/install paths and full cutover/rollback audit.

## Reflection

- What worked and why: counting source/config references separately from ignored generated output exposed 14 compiled files that the ordinary search omitted. Reading test assertions distinguished active identity expectations from the frozen routing baseline.
- What did not work and why: a glob-only `rg` search returned no dist files because the generated directory is ignored. The explicit path plus `--no-ignore` corrected the scan. This iteration did not review every Markdown file in the skill tree.
- What I would do differently: perform the final residue scan after the rename using a full-name allowlist for retained CLI names, then compare old and new identities in tests, generated graphs and dist freshness state.

## Recommended Next Focus

Finish the cutover checklist from the root-level runtime, mirror and installer evidence. Include the new findings here: update live path/identity sources and active test expectations; regenerate leaf metadata; rebuild runtime dist with `npm run build`; rebuild the advisor graph and trigger index; preserve changelog and benchmark baselines; and restore the old root, database snapshot and generated outputs as the rollback path if post-cutover validation fails.

## Verification

- The iteration narrative exists with the required sections, and the delta has six valid JSONL rows: one canonical iteration record, four sourced findings and one ruled-out direction.
- The append gateway returned exit 0 with receipt sequence 13 and refreshed the projection. The projection contains exactly five iteration records and exactly one iteration-5 record.
- `validate.sh ... --strict` returned exit 2 and `RESULT: FAILED`. It reported three enforced errors outside this research output: six template placeholders in `implementation-summary.md`, a `graph-metadata.json` source-fingerprint mismatch and generated metadata drift in `description` and `causal_summary`. Its suggested `repair-derived.cjs --apply` action would write outside this agent's allowed paths, so it was not run.
- No tests or builds were run because this was read-only research over the rename target.

## SCOPE VIOLATIONS

- scope_violation: The strict validator suggested repairing `implementation-summary.md` and generated packet metadata. Those paths are outside the authorized research outputs, so no repair was attempted.
