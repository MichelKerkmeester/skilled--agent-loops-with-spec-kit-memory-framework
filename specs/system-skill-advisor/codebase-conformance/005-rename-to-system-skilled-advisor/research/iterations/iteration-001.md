# Iteration 1: Machine-readable rename references outside the skill tree

## Focus

Q1: enumerate the machine-read hits outside the skill folder and outside frozen history, and classify each as loud or silent failure.

The resolved packet is `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor`. Config says `progressiveSynthesis: true` and session id `2026-11-29T07:43:30Z`. Counting the state projection found no completed iteration record yet. The strategy's Next Focus is Q1. [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json:26] [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-config.json:40] [INFERENCE: based on counting type=iteration rows in specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-state.jsonl] [SOURCE: specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/deep-research-strategy.md:156]

## Actions Taken

- Read the run config, state log, strategy and registry before choosing focus. Counted zero `type=iteration` records, so this is iteration 1.
- Searched the current worktree for the exact old identity, excluding `.git/`, `specs/`, the renamed skill tree, `node_modules/` and cache directories. The broad pass found 319 files and 5,025 occurrences, including prose and frozen history.
- Narrowed the machine-file pass by also excluding benchmark, changelog, manual-playbook and feature-catalog directories. It found 114 files / 4,308 matches by extension, plus the extensionless pre-commit hook (1), for 115 files / 4,309 matches. The inventory below records each matching file and occurrence count. It is a candidate inventory: literal matches in fixtures and generated indexes are not all live path consumers.
- Read targeted caller and CI lines to separate direct path failures from silent filtering, stale lookup data and process-cleanup misses. No files in the rename target were written.

## Findings

1. **The working inventory has 115 machine-file candidates outside the target skill tree and frozen-history directories.** The broad literal search found 319 files / 5,025 occurrences; the narrower candidate inventory has 115 files / 4,309 occurrences. The difference is mostly prose and files excluded as benchmark/changelog/manual-playbook/feature-catalog history. `rg` honors ignore rules and does not traverse directory symlinks by default, so ignored `dist/` output and runtime mirror links still need separate checks. [INFERENCE: based on the two ripgrep result sets and their explicit exclusions]

2. **Direct imports, package roots, daemon identity and doctor checks fail loudly when the new path is not wired through.** The short CLI file remains `.skilled/bin/skill-advisor.cjs`, but it resolves the old runtime directory and freshness key at lines 22 and 73; those internal path/key values must move while the CLI name stays. The IPC bridge accepts the old service id and derives the old database root; the socket server separately pins the old fallback socket directory. The OpenCode message identity adapter imports compiled code from the old skill root. These are runtime availability failures (missing module, unknown service or stale/missing dist), not safe cosmetic references. [SOURCE: .skilled/bin/skill-advisor.cjs:22] [SOURCE: .skilled/bin/skill-advisor.cjs:73] [SOURCE: .skilled/bin/lib/launcher-ipc-bridge.cjs:92] [SOURCE: .skilled/bin/lib/launcher-ipc-bridge.cjs:96] [SOURCE: .skilled/skills/system-spec-kit/shared/ipc/socket-server.ts:28] [SOURCE: .opencode/plugins/lib/opencode-message-identity.js:13]

3. **CI contains both loud commands and silent trigger gaps.** Build/install commands in `.github/workflows/spec-kit-check.yml`, `advisory-checks.yml`, and `skill-advisor-stress.yml`, plus dependency/cache paths in `.github/actions/setup/action.yml`, still name the old runtime. A stale build path fails when that job runs. A stale path filter is silent on later edits under the new path: for example, the stress workflow filters the old runtime, hooks, launcher and plugin names at lines 14–22, so future changes can stop selecting the suite. The rename commit itself may still trigger from deleted old paths; that does not protect subsequent edits under the new name. [SOURCE: .github/workflows/skill-advisor-stress.yml:14] [SOURCE: .github/workflows/skill-advisor-stress.yml:22] [SOURCE: .github/workflows/spec-kit-check.yml:138] [SOURCE: .github/actions/setup/action.yml:34]

4. **Cleanup and ignore rules fail silently.** `.gitignore` has 45 old-root/runtime globs; after the move, generated JS, databases, lease files and local deltas may become visible to Git unless the globs move too. `orphan-mcp-sweeper.sh` classifies the old launcher/server command strings, while `session-cleanup.sh` only selects those old strings for termination. Missed new process names can leave a live daemon behind during cleanup or fail to preserve it as a recognized advisor process. [SOURCE: .gitignore:67] [SOURCE: .gitignore:162] [SOURCE: .gitignore:209] [SOURCE: .skilled/scripts/orphan-mcp-sweeper.sh:214] [SOURCE: .skilled/scripts/session-cleanup.sh:109]

5. **Doctor, create and integration assets are executable workflow inputs, not all prose.** The doctor setup path explicitly reports a build repair using the old runtime path; graph-freshness/rebuild commands name the old SQLite and JSON graph locations; phrase-reach, parent-skill checks and integration helpers resolve old paths. Create-command YAML also invokes old runtime scripts. Missing inputs surface as failed checks or command errors, so these references must move while short command names such as `/doctor:skill-advisor` stay. [SOURCE: .skilled/commands/doctor/assets/doctor-setup.yaml:59] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-graph-freshness.yaml:62] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:38] [SOURCE: .skilled/commands/doctor/scripts/doctor-phrase-reach.cjs:49] [SOURCE: .skilled/commands/create/assets/create-command-auto.yaml:470]

6. **Tests and generated retrieval data need different treatment.** Path assertions in runtime, plugin, doctor, socket, launcher, integration and sk-doc consumer tests fail loudly when stale; their fixture contents should be changed only when they assert the live renamed root. Generated trigger-index and retrieval fixtures contain thousands of old-name occurrences and can silently serve stale routing/search results until regenerated. Their literal counts are not a safe completion criterion because frozen specs and history are intentionally indexed. [SOURCE: .skilled/skills/system-spec-kit/runtime/data/trigger-index.json:2763] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json:1703] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/generation-diagnostics.json:7025] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/phrase-variants.json:1907]

7. **There is a deliberate short-token boundary.** Keep `.skilled/bin/skill-advisor.cjs`, its user-facing CLI role, and `/doctor:skill-advisor`. Change only the long skill identity, root paths, service/package identity and any long-name-derived process or socket paths. Whether `/tmp/system-skill-advisor`, `serviceName: system-skill-advisor`, environment-variable names, and plugin status IDs are compatibility tokens or part of the full rename remains ambiguous; these should be decided together before the daemon cutover. [SOURCE: .skilled/bin/skill-advisor.cjs:22] [SOURCE: .skilled/bin/lib/launcher-ipc-bridge.cjs:92] [SOURCE: .skilled/commands/doctor/_routes.yaml:132] [SOURCE: .opencode/plugins/system-skill-advisor.js:39]

8. **The redirect and relocation records found here point into frozen spec history, not the live skill root.** `cite-drift-redirects.json` has 83 literal matches and `relocation-ledger.json` has 1. Their entries map old `specs/system-skill-advisor/...` paths; leave them intact. Existing history matches mean a global replacement is unsafe. [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432] [SOURCE: .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json:160]

### File-by-file machine-file candidate inventory

Classification key: **L** = stale active path/key fails loudly when exercised (import, build, doctor check or test); **S** = stale filter/index/ignore/process match silently misses later work or leaves stale state; **D** = prose/comment should change; **H** = frozen history/test data to preserve. A file can contain both L and S references. Counts are literal matches, not counts of distinct dependencies.

**Live code, workflow and doctor inputs**

- **D** `AGENTS.md` (1); `.opencode/plugins/system-spec-gate.js` (1, comment only); `.skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs` (1, comment only); `.skilled/skills/system-spec-kit/runtime/tests/architecture-seam.vitest.ts` (1, historical comment); `.skilled/skills/system-spec-kit/runtime/cli/tests/validation-gate-hardening.vitest.ts` (1, spec-path example comment).
- **L/S** `.opencode/plugins/system-skill-advisor.js` (9; rename the plugin file and full plugin identity; whether loader discovery itself is automatic remains for Q3); `.opencode/plugins/lib/opencode-message-identity.js` (1); `.pi/extensions/prompt-advisor.ts` (1); `.skilled/hooks/session-lifecycle/vibe/turn-start.mjs` (1); `.skilled/hooks/session-lifecycle/vibe/compaction-context.mjs` (1).
- **L** `.skilled/bin/system-skill-advisor-launcher.cjs` (18); `.skilled/bin/skill-advisor.cjs` (5, keep filename and short CLI, move its old root/freshness values); `.skilled/bin/lib/launcher-ipc-bridge.cjs` (4); `.skilled/skills/system-spec-kit/shared/ipc/socket-server.ts` (3); `.skilled/skills/system-spec-kit/runtime/cli/lib/dist-freshness.cjs` (4); `.skilled/skills/system-spec-kit/runtime/scripts/finalize-dist.mjs` (1); `.skilled/skills/system-spec-kit/runtime/cli/deploy-mcp.sh` (2); `.skilled/skills/system-spec-kit/runtime/cli/observability/smart-router-measurement.ts` (2); `.skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs` (4); `.skilled/skills/system-spec-kit/runtime/hooks/lib/spec-gate/spec-gate-core.mjs` (1); `.skilled/skills/system-spec-kit/runtime/hooks/claude/directive-lifecycle-boundary.ts` (1); `.skilled/skills/system-spec-kit/runtime/hooks/claude/user-prompt-submit.ts` (2); `.skilled/skills/system-spec-kit/runtime/hooks/cursor/user-prompt-submit.ts` (2); `.skilled/skills/sk-code/sk-code-skilled/assets/scripts/router-replay-lib.cjs` (1); `.skilled/skills/sk-git/scripts/worktree-naming.sh` (1).
- **S** `.skilled/scripts/orphan-mcp-sweeper.sh` (5); `.skilled/scripts/session-cleanup.sh` (2); `.gitignore` (45).
- **L/S** `.github/actions/setup/action.yml` (5); `.github/workflows/skill-advisor-stress.yml` (18); `.github/workflows/spec-kit-check.yml` (10); `.github/workflows/skill-doc-frontmatter.yml` (5); `.github/workflows/prompt-card-sync.yml` (2); `.github/workflows/routing-registry-drift.yml` (11); `.github/workflows/advisory-checks.yml` (2); extensionless `.skilled/scripts/git-hooks/pre-commit` (1).
- **L** `.skilled/commands/create/assets/create-skill-parent-auto.yaml` (4); `.skilled/commands/create/assets/create-command-confirm.yaml` (2); `.skilled/commands/create/assets/create-command-auto.yaml` (2); `.skilled/commands/doctor/_routes.yaml` (10); `.skilled/commands/doctor/assets/doctor-sk-skill-convert.yaml` (3); `.skilled/commands/doctor/assets/doctor-sk-skill-check.yaml` (1); `.skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml` (4); `.skilled/commands/doctor/assets/doctor-skill-advisor-tune.yaml` (9); `.skilled/commands/doctor/assets/doctor-setup.yaml` (2); `.skilled/commands/doctor/assets/doctor-skill-graph-freshness.yaml` (2); `.skilled/commands/doctor/assets/doctor-skill-budget.yaml` (1); `.skilled/commands/doctor/scripts/doctor-phrase-reach.cjs` (3); `.skilled/commands/doctor/scripts/skill-graph-freshness.cjs` (3); `.skilled/commands/doctor/scripts/parent-skill-check.cjs` (2); `.skilled/commands/doctor/scripts/orphan-process-check.cjs` (1); `.skilled/commands/doctor/scripts/lib/sk-skill-integrate.cjs` (2); `.skilled/commands/doctor/scripts/lib/sk-skill-surface.cjs` (1).

**Identity registries and generated machine data**

- **L/S** `.skilled/skills/system-deep-loop/mode-registry.json` (2; drift-guard path); `.skilled/skills/cli-external-orchestration/mode-registry.json` (1; packetSkillName/source-of-truth description); `.skilled/skills/sk-code/graph-metadata.json` (1; target id); `.skilled/commands/doctor/assets/agents-md-manifest.json` (3; current and prior embedded AGENTS bodies); `.skilled/skills/sk-code/sk-code-quality/assets/quality-defaults.json` (2).
- **S** `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json` (1,114); `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json` (1,759); `generation-diagnostics.json` (650); `phrase-variants.json` (186); `residue-allowlist.json` (8); `lane-residue-allowlist.json` (5). Rebuild/generated-data ownership must be verified in Q2.
- **L/S** `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` (48); `baseline-readme-verdicts.json` (60); `.skilled/skills/system-spec-kit/runtime/cli/tests/fixtures/anchor-repair-sample/index.json` (6). These are machine-read test inputs; preserve embedded historical packet paths unless the test proves the current live skill-root contract is what it asserts.
- **H** `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` (83); `.skilled/skills/sk-doc/shared/scripts/relocation-ledger.json` (1). Their matches are frozen spec-path history, not live skill-root paths.

**Test and evaluation files** (stale active-path assertions fail loudly; historical fixture values must not be blindly rewritten)

- `.skilled/skills/sk-git/scripts/tests/worktree-naming.test.sh` (1); `.skilled/skills/sk-code/sk-code-skilled/scripts/tests/declared-surfaces-parity.test.cjs` (2); `.skilled/scripts/git-hooks/tests/pre-commit.test.sh` (2); `.skilled/hooks/session-lifecycle/vibe/turn-start.test.mjs` (1); `.skilled/hooks/cli-dispatch/pi/directive-dedup.test.ts` (1); `.skilled/hooks/cli-dispatch/pi/dispatch-preflight-lint.test.ts` (1).
- `.opencode/plugins/tests/session-cleanup.test.cjs` (3); `.opencode/plugins/tests/system-skill-advisor.test.cjs` (16); `.opencode/plugins/tests/v2-hard-plugins.test.cjs` (5); `.opencode/plugins/tests/goal-doc-contract.test.cjs` (1); `.opencode/plugins/tests/system-dist-freshness-guard.test.cjs` (5); `.vibe/plugins/repo-guards/tests/dist-freshness.test.mjs` (3); `.github/scripts/tests/broken-move-drill.sh` (3).
- `.skilled/bin/launcher-private-skill-roots.vitest.ts` (1); `launcher-heartbeat-watchdog.vitest.ts` (1); `launcher-threshold-env.vitest.ts` (1); `compiled-routing-foundation.vitest.ts` (2); `compiled-routing-flag-propagation.vitest.ts` (1).
- `.skilled/skills/system-spec-kit/shared/tests/socket-server.test.ts` (1); `.skilled/skills/system-spec-kit/runtime/tests/architecture-seam.vitest.ts` (1); `runtime/tests/spec-gate-pi-extension.vitest.ts` (2); `runtime/tests/hook-adapter-path-parity.vitest.ts` (1); `runtime/tests/launcher-ipc-bridge-probe.vitest.ts` (27); `runtime/tests/hooks/spec-gate-core.test.mjs` (1); `runtime/tests/orphan-sweeper-temp-path.vitest.ts` (4); `runtime/tests/launcher-session-proxy.vitest.ts` (1); `runtime/tests/orphan-sweeper-ipc-preserve.vitest.ts` (1).
- `.skilled/skills/system-spec-kit/runtime/cli/evals/check-source-dist-alignment.ts` (1); `runtime/cli/tests/check-source-dist-alignment-orphans.vitest.ts` (1); `runtime/cli/tests/sweep-lane-residue.vitest.ts` (8); `runtime/cli/tests/test_dual_threshold.py` (1).
- `.skilled/skills/system-deep-loop/runtime/tests/unit/synthesis-closeout-refinements.vitest.ts` (3); `reduce-state-refinement-other-file.vitest.ts` (7).
- `.skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs` (1); `sk-create-skill/scripts/tests/skill-root-reader-inventory.test.cjs` (14); `skill-root-metadata-contract.test.cjs` (1); `.skilled/skills/sk-doc/scripts/tests/test_root_name_consumer_matrix.py` (1); `test_validate_catalog_package.py` (4).
- `.skilled/commands/doctor/scripts/tests/sk-skill-integrate.test.cjs` (5); `run-all.sh` (1); `doctor-phrase-reach.test.cjs` (4); `doctor-helper-contract.test.cjs` (1); `skill-advisor-route-contract.test.cjs` (1); `parent-skill-check-invariants.test.cjs` (1); `sk-skill-convert.test.cjs` (3); `doctor-root-resolution.test.cjs` (1); `doctor-setup-contract.test.cjs` (1); `orphan-process-check.test.cjs` (6).

## Questions Answered

- Answered: Which files outside the skill folder and outside frozen history read the old root/name, and how missed references fail? The inventory names 115 machine-file candidates with counts. Direct path/build/doctor/test assertions fail loudly; workflow path filters, ignore globs, process matching and generated lookup data fail silently or leave stale state. Frozen packet redirects are separated.

## Questions Remaining

- Which routing and identity surfaces key on `skill_id`, and exactly which advisor-graph, trigger-index and dist rebuild regenerates each?
- Which symlinks, runtime mirrors, user-level copies and linked-project installers carry the old path?
- Which hits inside the skill folder are live self-paths versus prose, and where should long identity stop while preserving `skill-advisor`?
- How many frozen-history matches are covered by the redirects, and which remaining docs should change?

## Ruled Out

- A global string replacement is unsafe: it would rewrite frozen spec/changelog/benchmark history and historical test inputs that must remain readable.

## Dead Ends

- None. The first source pass produced path counts and concrete caller evidence. Follow-up work should verify generated-data ownership and the remaining symlink/install surfaces.

## Edge Cases

- Ambiguous boundary: daemon service id, default socket directory, environment-variable names and plugin status id may be compatibility API despite containing the long old identity. Resolve these together before changing daemon identity.
- Missing dependency: no separate ignored `dist/` inventory or symlink traversal was performed; the rebuild and runtime-mirror checks remain open.
- Contradictory evidence: none found in this pass.
- Partial success: Q1's external machine-file candidate inventory is recorded; the broader rename map and cutover verification remain for later iterations.

## Sources Consulted

- `.github/workflows/skill-advisor-stress.yml:14`
- `.github/workflows/spec-kit-check.yml:138`
- `.github/actions/setup/action.yml:34`
- `.gitignore:67`
- `.skilled/bin/skill-advisor.cjs:22`
- `.skilled/bin/lib/launcher-ipc-bridge.cjs:92`
- `.skilled/skills/system-spec-kit/shared/ipc/socket-server.ts:28`
- `.skilled/scripts/orphan-mcp-sweeper.sh:214`
- `.skilled/scripts/session-cleanup.sh:109`
- `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:2763`
- `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432`

## Assessment

- New information ratio: 0.64
- Questions addressed: Q1, external machine-file candidates and loud/silent failure classes
- Questions answered: Which files outside the skill folder and outside frozen history read the old root/name, and how missed references fail?

## Reflection

- What worked and why: Pairing occurrence counts with narrow reads of callers exposed silent path-filter and cleanup failures that a global grep alone cannot classify.
- What did not work and why: A file-extension filter missed the extensionless pre-commit hook; the separate check corrected the count. The default ripgrep walk also does not cover ignored build outputs or symlink targets.
- What I would do differently: Resolve the route/identity registries and generated-data owners before treating any old-token count as a rename completion gate.

## Recommended Next Focus

Which routing and identity surfaces key on the old `skill_id` (graph metadata, mode registries, advisor graph/database, trigger-index and retrieval fixtures), and what exact rebuild regenerates each?
