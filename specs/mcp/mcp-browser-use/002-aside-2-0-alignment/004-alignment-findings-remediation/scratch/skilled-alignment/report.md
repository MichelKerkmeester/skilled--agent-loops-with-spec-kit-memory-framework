# Alignment report: e43288f51d2..e46037c9361

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: range, file set first-parent
- Target: `e43288f51d2..e46037c9361`
- Commits: `e43288f51d20efe26f811b15028830adbf7cefa1` to `e46037c9361dc5b6038925dd71fcbb2626a4a2d3`, 1 first-parent commits
- Files: 169, of which 0 uncommitted or untracked
- Owners: 5
- Findings: 36 (P0 4, P1 16, P2 16), 7 literal, 0 inferred, 5 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 36 (0 handed off, 0 rebutted)
- Lanes: A, B, C, D
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| S1 | Code aligns with sk-code | yes | 5 | 3 |
| S2 | Skill docs match sk-create-skill | yes | 69 | 7 |
| S3 | Feature catalog entries | yes | 74 | 1 |
| S4 | Playbooks match sk-create-manual-testing-playbook | yes | 74 | 2 |
| S5 | READMEs match sk-create-readme, root included | yes | 76 | 3 |
| S6 | Changelogs updated or created | yes | 74 | 1 |
| S7 | Skill routing is right | yes | 11 | 6 |
| S8 | Skill integrated in system-skilled-advisor | yes | 11 | 1 |
| S9 | Commands aligned | no | 0 | 3 |
| S10 | Agents aligned | no | 0 | 1 |
| S11 | Runtime mirrors | yes | 2 | 7 |
| S12 | AGENTS.md and repo rules | no | 0 | 2 |
| S13 | Env docs list every operator-settable variable | yes | 5 | 1 |
| S14 | Spec packets validate (changed-packet-validation replay) | yes | 26 | 1 |
| S15 | CI parity | yes | 0 | 21 |
| S16 | Overlay folder matches its manifest and README contract | no | 0 | 2 |

## Battery

pass 112, fail 5, cannot run 0, not applicable 4

Grading: P0 when a CI step in a workflow that fires for the scope runs the same command; P1 for a skill package gate; P2 otherwise.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P2 | no | `S1-quality-gate` | 0 | 1026 |
| pass | P0 | yes | `S1-comment-hygiene` | 0 | 72 |
| not_applicable | P2 | no | `S1-package-check` | - | 0 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/mcp-browser-use` | 0 | 748 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/mcp-browser-use/mcp-aside-devtools` | 0 | 268 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/mcp-browser-use` | 0 | 58 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/mcp-browser-use/mcp-aside-devtools` | 0 | 48 |
| pass | P0 | yes | `S2-skill-root-metadata` | 0 | 7693 |
| pass | P0 | yes | `S2-skill-derived-freshness` | 0 | 38 |
| pass | P0 | yes | `S2-leaf-manifest-freshness` | 0 | 7818 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/mcp-browser-use` | 0 | 189 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/README.md` | 0 | 320 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/ROUTER.md` | 0 | 294 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/SKILL.md` | 0 | 279 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md` | 0 | 264 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/generic-browser-work-aside.md` | 0 | 243 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/manual-testing-playbook/manual-testing-playbook.md` | 0 | 270 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/INSTALL-GUIDE.md` | 0 | 293 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md` | 0 | 272 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md` | 0 | 280 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` | 0 | 263 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/assets/utcp-aside-manual.md` | 0 | 277 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md` | 0 | 269 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/README.md` | 0 | 281 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md` | 0 | 282 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/cookies-and-storage.md` | 0 | 266 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/dom-inspection.md` | 0 | 290 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/navigation-and-tabs.md` | 0 | 281 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/performance-timing.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/screenshots-and-pdf.md` | 0 | 264 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` | 0 | 293 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/install/install-and-doctor.md` | 0 | 277 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/mcp/mcp-transport-and-code-mode.md` | 0 | 284 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/memory/memory-and-history.md` | 0 | 253 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/repl-evidence-capture.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/site-skills.md` | 0 | 274 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/sub-profiles.md` | 0 | 264 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/agent-tasks.md` | 0 | 265 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/remote-hosts.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/session-control.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/troubleshoot/troubleshooting-recipes.md` | 0 | 245 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/direct-task.md` | 0 | 238 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/json-result-shape.md` | 0 | 250 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/session-continuation.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/session-inspect-stop.md` | 0 | 257 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/cli-lifecycle/help-fixture.md` | 0 | 239 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/cli-lifecycle/install-version.md` | 0 | 254 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/console-log-capture.md` | 0 | 254 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/console-network-capture.md` | 0 | 272 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/cookies-storage.md` | 0 | 268 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/dom-query-inspection.md` | 0 | 287 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/navigation-multi-tab.md` | 0 | 256 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/performance-timing.md` | 0 | 265 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/devtools-parity/screenshot-pdf-capture.md` | 0 | 273 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md` | 0 | 270 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/code-mode-discovery.md` | 0 | 274 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/four-tool-inventory.md` | 0 | 290 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/mcp-handshake.md` | 0 | 263 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/memory-mode-discovery.md` | 0 | 267 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/tools-list-discovery.md` | 0 | 268 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/mcp-transport/unbound-profile-error.md` | 0 | 280 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/probes-and-gaps/console-probe.md` | 0 | 318 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/probes-and-gaps/network-probe.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/repl-evidence/repl-open-tab.md` | 0 | 266 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/repl-evidence/repl-screenshot-artifact.md` | 0 | 262 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/aside-cli/README.md` | 0 | 260 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/aside-mcp/README.md` | 0 | 269 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | 0 | 282 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | 0 | 279 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | 0 | 280 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | 0 | 273 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | 0 | 274 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | 0 | 273 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/README.md` | 0 | 253 |
| pass | P0 | yes | `S3-catalog-package` | 0 | 2393 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/mcp-browser-use` | 0 | 58 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/mcp-browser-use` | 0 | 42 |
| pass | P2 | no | `S5-audit-readmes` | 0 | 79740 |
| pass | P2 | no | `S5-derived-counts` | 0 | 155 |
| pass | P2 | no | `S5-readme-references` | 0 | 2304 |
| fail | P2 | no | `S6-release-coverage` | 1 | 63 |
| fail | P0 | yes | `S7-skill-graph-freshness` | 1 | 39 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/mcp-browser-use` | 0 | 437 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/mcp-browser-use` | 0 | 29 |
| fail | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/mcp-browser-use` | 1 | 11296 |
| pass | P0 | yes | `S7-compiled-route-guard` | 0 | 146 |
| pass | P0 | yes | `S7-compiled-route-admission` | 0 | 349 |
| pass | P2 | no | `S8-advisor-status` | 0 | 186 |
| pass | P2 | no | `S11-runtime-mirrors` | 0 | 437 |
| pass | P2 | no | `S11-codex-agents` | 0 | 69 |
| pass | P2 | no | `S11-codex-prompts` | 0 | 65 |
| pass | P2 | no | `S11-pi-agents` | 0 | 44 |
| pass | P2 | no | `S11-pi-prompts` | 0 | 85 |
| pass | P2 | no | `S11-hook-registrations` | 0 | 66 |
| pass | P2 | no | `S11-codex-hooks-install` | 0 | 81 |
| fail | P2 | no | `S13-env-tokens` | 1 | 187 |
| pass | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/002-aside-2-0-alignment` | 0 | 3176 |
| pass | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/002-aside-2-0-alignment/001-aside-mode-v2-refresh` | 0 | 3026 |
| pass | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/002-aside-2-0-alignment/002-aside-catalog-and-playbook-v2` | 0 | 2565 |
| pass | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first` | 0 | 2636 |
| not_applicable | P2 | no | `S15-workflow-shape` | - | 0 |
| pass | P2 | no | `S15-workflow-select` | 0 | 0 |
| pass | P2 | no | `S15-ci-report` | 0 | 155 |
| not_applicable | P2 | no | `S15-ci-contract-drift` | - | 0 |
| pass | P0 | yes | `S15-ci-divergence-ratchet` | 0 | 11304 |
| pass | P0 | yes | `S15-ci-routing-drift-guard` | 0 | 1675 |
| pass | P0 | yes | `S15-ci-deep-loop-admission` | 0 | 52 |
| pass | P0 | yes | `S15-ci-skill-graph-compiler` | 0 | 59 |
| pass | P0 | yes | `S15-ci-router-intent-signals` | 0 | 38 |
| pass | P0 | yes | `S15-ci-no-spec-imports` | 0 | 102 |
| pass | P0 | yes | `S15-ci-message-contract` | 0 | 5213 |
| pass | P0 | yes | `S15-ci-gate-inputs` | 0 | 1340 |
| pass | P0 | yes | `S15-ci-rule-canary` | 0 | 52 |
| pass | P0 | yes | `S15-ci-prompt-card-sync` | 0 | 316 |
| pass | P0 | yes | `S15-ci-skill-doc-frontmatter` | 0 | 54 |
| fail | P0 | yes | `S15-ci-markdown-links` | 1 | 4309 |
| pass | P0 | yes | `S15-ci-dispatch-rules` | 0 | 5599 |
| pass | P0 | yes | `S15-ci-command-tree-parity` | 0 | 454 |
| pass | P0 | yes | `S15-ci-playbook-operator-contract` | 0 | 1956 |
| pass | P0 | yes | `S15-ci-catalog-fixtures` | 0 | 678 |
| not_applicable | P2 | no | `S15-ci-agent-mirror-sync` | - | 0 |

## Checks that could not run

None.

## CI workflows this scope triggers

- `advisory-checks.yml`: push: no path filter
- `changed-packet-validation.yml`: push: no path filter
- `command-tree-parity.yml`: pull_request: paths match .skilled/skills/mcp-browser-use/SKILL.md
- `comment-hygiene.yml`: pull_request: no path filter
- `dependabot-auto-merge.yml`: pull_request: no path filter
- `dispatch-enforcement-guard.yml`: pull_request: no path filter
- `gate-inputs.yml`: push: no path filter
- `hook-vitest-suites.yml`: pull_request: no path filter
- `markdown-link-integrity.yml`: pull_request: paths match .skilled/skills/mcp-browser-use/README.md
- `message-contract.yml`: push: no path filter
- `naming-standard-guard.yml`: pull_request: no path filter
- `opencode-plugin-tests.yml`: pull_request: paths match .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/010-mcp-browser-use/fixtures/canary-cases.v1.json
- `playbook-operator-contract.yml`: pull_request: no path filter
- `prompt-card-sync.yml`: pull_request: no path filter
- `routing-registry-drift.yml`: push: paths match .skilled/skills/mcp-browser-use/ROUTER.md
- `rule-canary-sync.yml`: pull_request: no path filter
- `runtime-no-spec-import.yml`: push: paths match .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/010-mcp-browser-use/fixtures/canary-cases.v1.json
- `sk-doc-script-tests.yml`: pull_request: no path filter
- `skill-doc-frontmatter.yml`: pull_request: paths match .skilled/skills/mcp-browser-use/README.md
- `trigger-index-rebuild.yml`: push: no path filter

## Findings by surface

### S1 Code aligns with sk-code

- **A-2** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh:82`: The probe watchdog signals only the background subshell that runs the pipeline, never the `aside mcp` process inside it, so a child that outlives stdin EOF keeps running after the script exits. That contradicts the guarantee stated at doctor.sh:61-62 ('A watchdog kills the child if it survives EOF, so the probe never hangs and never leaves a process behind') and repeated at examples/mcp-handshake-...
  - Evidence: `PATH=<aside stub whose 'mcp' ignores stdin>:... bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exit 0: doctor rc=0 elapsed=16s|! No initialize response from 'aside mcp'|LEAK CONFIRMED: pid 92226 (aside mcp) still running after doctor.sh exited|92226 S bash .../bin/aside mcp|same run of examples/mcp-handshake-probe.sh: probe rc=1 elapsed=15s, LEAK CONFIRMED pid 93559
- **A-3** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/agent-task-session.sh:33`: The new dash guard reads the first positional argument as the task prompt, so `--help` and `-h` never reach the parser's own `-h|--help` branch at line 45: the script prints 'The task prompt must not start with '-' and exits 1 instead of printing usage and exiting 0. Verified with a patched copy: --help then exits 0 with the usage text, --update is still refused with exit 1, and the resume path is...
  - Evidence: `PATH=<aside stub> bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/agent-task-session.sh --help` exit 1: The task prompt must not start with '-' (got '--help').\nUsage: agent-task-session.sh "<task prompt>" [--session <id>] [--account <id>] [--agent <id>]
- **A-4** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh:64`: The inventory loop that this commit added allows at most one space between the JSON key and value, while doctor.sh:103, added in the same commit for the same check, allows any whitespace. A pretty-printed tools/list such as {"name" : "exec"} or {"name": "exec"} makes the probe report 'NOTE: inventory differs from the four documented default tools ... Version drift' for a server that lists all four...
  - Evidence: `printf '{"tools":[{"name" : "exec"},{"name": "repl"}]}' > /tmp/pretty.json; for tool in exec repl; do grep -Eq "\"name\": ?\"$tool\"" /tmp/pretty.json; done` exit 1: old-regex exec: NO MATCH (false drift)|new-regex exec: MATCH|old-regex repl: NO MATCH (false drift)|new-regex repl: MATCH

### S2 Skill docs match sk-create-skill

- **B-1** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:237`: The DevTools-parity table marks two capabilities `recorded` where the packet's own evidence says they were never run on the build the label is defined against. Line 227 defines `recorded` as "ran on the build named in `references/aside-cli-reference.md`", and that file (line 28) names `2.26.1206.512`. Line 237 says Performance timing `page.evaluate(performance.getEntriesByType(...))` is `recorded`...
  - Evidence: `rg -n "Performance timing|Cookies \+ storage" .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md; rg -n "Not yet run on 2.26.1206.512" .skilled/skills/mcp-browser-use/mcp-aside-devtools/featu...` exit 0: ...record lists. Not yet run on 2.26.1206.512. A run on the 1.26 line, on 2026-11-22, read those names and keys without error. .../performance-timing.md:21: ... The Performance API calls in section 2 were not run. Not yet run on 2.26.1206.512. .../performance-timing.md:62: Not yet run on 2.26.1206.512.

### S3 Feature catalog entries

- **B-5** P2 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md:131`: `aside settings` is a new 2.0 command group — four subcommands (`get`, `save-sessions`, `computer-use`, `analytics`) per references/aside-cli-reference.md section 2 — and it has no catalog entry and no line in the capability count, although it carries a permission switch the packet explicitly forbids itself from touching (SKILL.md NEVER rule 4, "Enable Computer Use, Context Awareness, Full access"...
  - Evidence: `rg -n "aside settings" .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` exit 1: (no output; exit 1 — `aside settings` does not appear in the catalog root)
- **X-3** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md:89`: The DevTools-parity catalog row still describes ASD-012 as the probe "for the 1.26 line", while this commit rewrote that scenario to record both halves on 2.26.1206.512 (`page.on('console')` throws, `page.console.logs()` returns one entry) and demotes 1.26 to history. An operator scanning the catalog reads the console probe as legacy and can skip it on the build the packet targets. This row was no...
  - Evidence: `sed -n '89p' .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md; sed -n '3p;15p' .skilled/skills/mcp-browser-use/mcp-aside-devtools/manua...` exit 0: ...playbook | ASD-012 guarded console probe for the 1.26 line | description: "This scenario validates the console-capture gap for `ASD-012`... The listener error and the `page.console.logs()` entry shape are both recorded on 2.26.1206.512..." A probe on 2.26.1206.512 recorded both halves of the answer.

### S4 Playbooks match sk-create-manual-testing-playbook

- **B-2** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:517`: Four capabilities this commit adds to the feature catalog have no executable scenario in the playbook, so the lens "a new feature has a scenario" is unmet for them: site skills (feature-catalog/repl/site-skills.md, new, pointed at ASD-002 help-fixture only, which checks that the `aside skills` group is printed and exercises nothing), sub-profiles (feature-catalog/repl/sub-profiles.md, new, points ...
  - Evidence: `rg -c "^### ASD-" .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md; rg -n "site skill|sub-profile|subprofile|remote host|aside memory search" .skil...` exit 0: 26 61:- The host is macOS or Linux on arm64 or x64. Windows installs from the Aside app. A Linux host has no local Aside app, so it drives one through a remote host. (only hit is a precondition sentence; no `### ASD-` scenario section matches any of the four capabilities)
- **X-1** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/repl.md:56`: The commit adds `references/repl-api.md` to `RESOURCE_MAP["REPL"]` (ROUTER.md section 3 now lists three leaves, `repl-api.md` first), but AD-R02 still declares the old two-resource list at line 8 and states the map "names exactly" those two. Its own Pass/Fail line fails the scenario when ROUTER.md's entry stops matching the frontmatter, so this routing-recall scenario now self-fails. The blind hol...
  - Evidence: `sed -n '/^RESOURCE_MAP = {/,/^}/p' .skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md; sed -n '8,10p;56p;60,61p' .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/in...` exit 0: ...nd - Pass/fail: PASS if `../../ROUTER.md` §3 names the matched `REPL` keywords and both mapped resources exist; FAIL if the keyword weights or `RESOURCE_MAP["REPL"]` entry in `../../ROUTER.md` no longer matches this holdout: same two `expected_resources` and the same "names exactly" claim at line 60
- **B-4** P2 judgment `.skilled/skills/mcp-browser-use/manual-testing-playbook/manual-testing-playbook.md:49`: The root playbook's deterministic command notation mandates the file-based invocation — "Each scenario runs one command: `node .skilled/bin/compiled-route.cjs --hub mcp-browser-use --prompt-file <task-file>`, after the scenario prompt is written to that file with the file-write tool. A file has no closing line, so nothing in the prompt reaches the shell" — while all eight hub-routing scenarios, in...
  - Evidence: `rg -n -- '--prompt-file' .skilled/skills/mcp-browser-use/manual-testing-playbook/manual-testing-playbook.md; rg -c -- '--prompt "' .skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/g...` exit 0: 49:- Each scenario runs one command: `node .skilled/bin/compiled-route.cjs --hub mcp-browser-use --prompt-file <task-file>`, after the scenario prompt is written to that file with the file-write tool. A file has no closing line, so nothing in the prompt reaches the shell. 2

### S5 READMEs match sk-create-readme, root included

- **C3** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:210`: The Verification table states a result the command no longer produces: it promises 'one warning for the JSON fixture under references/', and the run reports three. The scope grew SKILL.md to 3019 words (over the 3000 recommendation) and added discovery-fixture-2026-12-06.json beside the 2026-07-16 fixture, so a reader who runs the documented check sees a result that disagrees with the README and c...
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py .skilled/skills/mcp-browser-use/mcp-aside-devtools --check` exit 0: ✅ Skill is valid! ⚠️ 3 warning(s): • SKILL.md has 3019 words (recommended max: 3000) • Unexpected file type in references/: references/discovery-fixture-2026-07-16.json (expected: .md) • Unexpected file type in references/: references/discovery-fixture-2026-12-06.json (expected: .md) Result: PASS
- **C4** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:131`: A derived count went stale inside a file the scope rewrote. README 131 says 'The router maps five intent domains to reference files'; the router now scores seven (TASK, REPL, SESSION, MEMORY, MCP, INSTALL, TROUBLESHOOT), because this scope added the SESSION and MEMORY intents. The count matched the pre-change ROUTER.md (TASK, REPL, MCP, INSTALL, TROUBLESHOOT) and was left behind when the intents w...
  - Evidence: `rg -n "Pattern 1: Simple Intent Routing" .skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md` exit 0: 64:- Pattern 1: Simple Intent Routing - TASK/REPL/SESSION/MEMORY/MCP/INSTALL/TROUBLESHOOT intents select the real flat `references/*.md` resources plus the flat `assets/utcp-aside-manual.md` snapshot.
- **C5** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:233`: The Related Documents row for the feature catalog still says 'five intent domains'. The catalog now lists six capability areas (Task, Repl, Mcp, Memory, Install, Troubleshoot), because this scope added the Memory area with memory-and-history.md, and the router it borrows the phrase from now has seven intents. Under either reading of 'intent domains' the number five is wrong, so the pointer underst...
  - Evidence: `rg -c "^\| (Task|Repl|Mcp|Memory|Install|Troubleshoot) \|" .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` exit 0: 6

### S6 Changelogs updated or created

- **BAT-01** P2 judgment: S6-release-coverage failed (exit 1).
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/check-release-coverage.cjs --scope ~/.local/state/local-skilled-alignment/Skilled/20261206T145046Z/scope.json --repo /Users...` exit 1: ...se required by .skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md MISSING release-notes mcp-aside-devtools required by .skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md STATUS=FINDINGS check-release-coverage: required=2 missing=2 notes=.skilled/changelog/skilled/v4.3.0.0.md

### S7 Skill routing is right

- **BAT-02** P0 judgment: S7-skill-graph-freshness failed (exit 1).
  - Evidence: `node .skilled/commands/doctor/scripts/skill-graph-freshness.cjs --strict` exit 1: ...Lite vs disk: none GHOST (in compiled json, not on disk): none MISSING (on disk, not in compiled json): none FAMILY MISMATCH compiled vs disk: none SIGNAL DRIFT compiled vs disk: mcp-browser-use NULL derived timestamp: none (report-only - the canonical reindex is operator-gated; nothing was written)
  - CI runs this command: routing-registry-drift.yml > routing-drift > Compiled skill graph freshness - compiled json matches graph-metadata
- **D-01** P0 judgment `.skilled/skills/mcp-browser-use/graph-metadata.json:259`: Re-stamping derived.last_updated_at to 2026-12-06 (it was 2026-11-24 at e43288f51d2) without regenerating the compiled graph leaves .skilled/skills/system-skilled-advisor/runtime/scripts/skill-graph.json at generated_at 2026-11-30T18:02:29.202842+00:00 and at the hub's previous 87 intent signals instead of the 110 now on disk, which the panel prints as SIGNAL DRIFT. The gate is live: .github/workf...
  - Evidence: `node .skilled/commands/doctor/scripts/skill-graph-freshness.cjs --strict` exit 1: ...0:00 is older than the newest source stamp 2026-12-06T00:00:00.000Z (mcp-browser-use); regenerate it with: python3 .skilled/skills/system-skilled-advisor/runtime/scripts/skill_graph_compiler.py --export-json FAMILY MISMATCH compiled vs disk: none SIGNAL DRIFT compiled vs disk: mcp-browser-use EXIT=1
- **BAT-03** P2 judgment `.skilled/skills/mcp-browser-use`: S7-router-vocabulary-reach failed for .skilled/skills/mcp-browser-use (exit 1).
  - Evidence: `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs --hub mcp-browser-use` exit 1: ...ser-use=0.9161 no-reach aside session list no-reach aside session inspect no-reach aside host list no-reach aside skills list no-reach aside skills show checked=1 hub(s), wrong-hub=0, outranked=1, no-reach=5, allowed=0, probe-error=0, stale=0, operator-local=0 advisor generation: 3703 RESULT: FAILED

### S8 Skill integrated in system-skilled-advisor

- **D-02** P1 judgment `.skilled/skills/mcp-browser-use/ROUTER.md:55`: Five of the phrases this change adds reach no skill at stage one: 'aside session list', 'aside session inspect', 'aside host list', 'aside skills list', 'aside skills show'. The same words as an operator types them also return nothing above the 0.8 bar: 'list my Aside sessions' returns an empty recommendation list, and 'List the Aside site skills and show me the Gmail one', 'inspect the aside sess...
  - Evidence: `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs --hub mcp-browser-use` exit 1: ... Aside site skills and show me the Gmail one' -> (none); 'List the Aside hosts and pick the remote machine to run on' -> (none) (compiled stage two) 'aside session list' -> route mcp-aside-devtools; 'aside skills show' -> route mcp-aside-devtools; 'list my Aside sessions' -> route mcp-aside-devtools
- **PRB-01** P1 judgment: Probe P05 "List my Aside sessions and inspect the one that is still running" expected mcp-browser-use/mcp-aside-devtools; top-1 was command-doctor-setup.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"List my Aside sessions and inspect the one that is still running"}' --format json` exit 0: top-1 was command-doctor-setup
- **PRB-02** P1 judgment: Probe P06 "inspect the aside session before I retry it" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"inspect the aside session before I retry it"}' --format json` exit 0: top-1 was nothing
- **PRB-03** P1 judgment: Probe P10 "Search my Aside browsing history for the invoice portal" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Search my Aside browsing history for the invoice portal"}' --format json` exit 0: top-1 was nothing
- **PRB-04** P1 judgment: Probe P11 "List the Aside site skills and show me the Gmail one" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"List the Aside site skills and show me the Gmail one"}' --format json` exit 0: top-1 was nothing
- **PRB-05** P1 judgment: Probe P12 "aside skills show the gmail site skill" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"aside skills show the gmail site skill"}' --format json` exit 0: top-1 was nothing
- **PRB-06** P1 judgment: Probe P14 "List the Aside hosts and pick the remote machine to run on" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"List the Aside hosts and pick the remote machine to run on"}' --format json` exit 0: top-1 was nothing
- **PRB-07** P1 judgment: Probe P16 "Tell me which Aside account and profile my session would use" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Tell me which Aside account and profile my session would use"}' --format json` exit 0: top-1 was nothing
- **PRB-08** P1 judgment: Probe P17 "Start the Aside MCP server and list the browser profiles it serves" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Start the Aside MCP server and list the browser profiles it serves"}' --format json` exit 0: top-1 was nothing
- **PRB-09** P1 judgment: Probe P25 "open this page in the editor and fix the typo" expected sk-doc; top-1 was mcp-browser-use.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"open this page in the editor and fix the typo"}' --format json` exit 0: top-1 was mcp-browser-use
- **X-2** P1 judgment `.skilled/skills/mcp-browser-use/graph-metadata.json:137`: "List my Aside sessions and inspect the one that is still running" returns `command-doctor-setup` at exactly the 0.80 bar as the only recommendation, with no `mcp-browser-use` row, so an in-domain session-control request is pointed at `/doctor:setup`. The phrase `my aside sessions` is declared in `intent_signals` and scores 0.88 on its own, but one added clause drops it under the bar; `list my asi...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"List my Aside sessions and inspect the one that is still running"}' --format json` exit 0: recommendations: [('command-doctor-setup', 0.8, 0.138, 'lexical')]; ambiguous: False; threshold: 0.8; no mcp-browser-use row (same advisor) 'my aside sessions' -> mcp-browser-use/0.88; 'list my aside sessions' -> (empty); 'aside session list' -> (empty)
- **D-04** P2 judgment `.skilled/skills/mcp-browser-use/hub-router.json:71`: The generic-browser-work class this change adds ('open this site', 'open this website', 'open the site', 'visit this url', lines 71-85, carried into graph-metadata.json intent_signals) matches page-editor prose. 'open this page in the editor and fix the typo' returns mcp-browser-use=0.8200 and sk-doc=0.8200 with the hub listed first, and 'open this site and fix the typo in the editor' returns mcp-...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"open this site and fix the typo in the editor"}' --format json` exit 0: bar: 0.8 'open this page in the editor and fix the typo' -> mcp-browser-use=0.8200, sk-doc=0.8200 'open this site and fix the typo in the editor' -> mcp-browser-use=0.8527 (no other skill above the bar) (compiled stage two) 'open this page in the editor and fix the typo' -> defer (no browser mode)

### S13 Env docs list every operator-settable variable

- **C6** P2 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55`: ASIDE_AGENT_ID is read from the environment and changes the --agent value the script passes, yet it is absent from .env.example, from ENV-REFERENCE.md and from the script's own usage block, which documents only [url] [session-dir]. Judged settable but script-local: no system component reads it and .env is loaded only for the Section 1 Code Mode secrets, so it does not belong in .env.example; the d...
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/check-env-tokens.cjs --scope .../scope.json --out .../C/env-tokens.json` exit 1: UNLISTED ASIDE_AGENT_ID .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55 STATUS=FINDINGS check-env-tokens: files=5 tokens=1 unlisted=1
- **ENV-01** P2 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55`: ASIDE_AGENT_ID is read in changed code but .env.example does not list it.
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/check-env-tokens.cjs --scope ~/.local/state/local-skilled-alignment/Skilled/20261206T145046Z/scope.json --out /Users/michel...` exit 1: .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55

### S15 CI parity

- **BAT-04** P0 judgment: S15-ci-markdown-links failed (exit 1).
  - Evidence: `node .skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs` exit 1: ...ts) .skilled/skills/.state/openbot-build/close-goal-types.md ](../../../../hooks/goal/bin/goal.cjs) .skilled/skills/.state/openbot-build/close-goal-types.md ](../../../../hooks/goal/bin/goal.cjs) Fix the link, or - if it is an intentional placeholder/example - add it to the ALLOWLIST in this script.
  - CI runs this command: markdown-link-integrity.yml > markdown-link-integrity > Check markdown link integrity (whole-repo)

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

### pre-existing (critic)

- **A-1** P0 literal `.skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs:38`: The ci-markdown-links step fails at HEAD because the guard's ROOTS (line 29) walk .skilled/skills and excluded() (line 88) tests EXCLUDE_SEGMENTS, which has no .state entry. All 442 broken links live under .skilled/skills/.state/openbot-build, a gitignored, untracked archive tree (.gitignore:135); none is under mcp-browser-use. So this commit did not cause the failure - a clean clone has no .state... [S15, A]
  - Evidence: `node .skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs` exit 1: ...s, 16732 links checked, 442 broken\n .skilled/skills/.state/openbot-build/close-goal-types.md ](../../../../hooks/goal/bin/goal.cjs) [442/442 lines start .skilled/skills/.state/openbot-build]|patched copy with '/.state/' added: EXIT=0 'check-markdown-links: 7959 files, 16235 links checked, 0 broken'
  - Critic override: pre-existing, lane severity P0. All 442 broken links sit under `.skilled/skills/.state/openbot-build/`, which is untracked and gitignored (`.gitignore:135` `.skilled/skills/.state/*/*`; `git ls-files --error-unmatch` on `close-goal-types.md` fails). A clean checkout has no `.state` tree, so the ci-markdown-links step passes at HEAD in CI, and `check-markdown-links.cjs` is not one of the 169 files in the range. The guard's ROOTS/...
- **D-03** P2 judgment `.skilled/skills/mcp-browser-use/ROUTER.md:54`: The hub declares 'core web vitals' on three routing surfaces (ROUTER.md LIGHTHOUSE_TRACE at line 54, hub-router.json browser-debug at line 133, graph-metadata.json intent_signals) and loses that phrase to sk-code: 0.9161 against 0.9500 for the bare phrase, 0.8632 against 0.9031 for 'core web vitals regressed on the landing page'. An outranked row is a failing kind, so the run ends RESULT: FAILED w... [S7, D]
  - Evidence: `node .skilled/skills/sk-doc/sk-create-skill/scripts/ci-router-vocabulary-reach.cjs --hub mcp-browser-use` exit 1: ...0 wrong-hub= 0 outranked= 1 no-reach= 5 allowed= 0 probe-error= 0 stale= 0 operator-local= 0 outranked core web vitals sk-code=0.9500, mcp-browser-use=0.9161 RESULT: FAILED (advisor probe) 'core web vitals regressed on the landing page' -> sk-code=0.9031, mcp-browser-use=0.8632, local-webflow=0.8368
  - Critic override: pre-existing, lane severity P2. `core web vitals` is declared by the hub before the range: it is unchanged context at ROUTER.md:54 and in hub-router.json's LIGHTHOUSE_TRACE class (`git show e43288f51d2:...ROUTER.md` line 54 carries it), and hub ROUTER.md:33 already records the sk-code loss as expected. The outranked row was failing before this commit; the commit's own regression is the five no-reach rows that D-02 records, so th...

### unchanged in range

- **B-3** P1 judgment `.skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/holdout-agentic-browser.md:22`: The holdout still pins the routing rule this commit replaced. Line 22 says "Bare agentic phrasing is discovery-only in `hub-router.json`, so the hub defers and asks the caller to name the outcome", and encodes a `generic-browser-automation` discovery class that no longer exists. This commit deleted that class from `routerPolicy.discoveryClasses` (now `["hub-identity"]` only), replaced it with `voc... [S4, B]
  - Evidence: `rg -n "discovery-only" .skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/holdout-agentic-browser.md; rg -n "discoveryClasses" .skilled/skills/mcp-browser-use/hub-router.json` exit 0: .... Bare agentic phrasing is discovery-only in `hub-router.json`, so the hub defers and asks the caller to name the outcome. hub-router.json: "discoveryClasses": ["hub-identity"] hub-router.json: "discoveryClassesContract": "... Generic browser work is not a discovery class: it scores the Aside mode."
- **C1** P2 judgment `README.md:299`: The root README section for mcp-browser-use was not updated by the scope and now misdescribes the hub in three ways. It leads with 'Chrome DevTools for inspection, debugging, Lighthouse and traces', but the shipped hub gives Aside the page-model, DOM-read and console/network band and leaves Chrome DevTools only raw CDP, Lighthouse, performance traces, HAR export and the user's own Chrome (SKILL.md... [S5, C]
  - Evidence: `rg -n "Aside comes before Bladebro" .skilled/skills/mcp-browser-use/SKILL.md && awk 'NR==299' README.md` exit 0: ...es. Aside comes before Bladebro. Bladebro comes before Chrome DevTools. || README.md:299:**[mcp-browser-use]** routes browser work to three modes: Chrome DevTools for inspection, debugging, Lighthouse and traces, Aside for deterministic signed-in proof, and Bladebro for stealth and agentic browsing.
- **C2** P2 judgment `.skilled/changelog/skilled/v4.3.0.0.md:44`: The open root release note names neither skill that bumped in this commit. .skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md and .skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md are the two newest skill entries, and v4.3.0.0.md has no row, section or mention of either ('aside' and 'mcp-browser-use' both return zero hits), so an operator reading the release never learns ... [S6, C]
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/check-release-coverage.cjs --scope .../scope.json --repo ~/MEGA/Development/Skilled` exit 1: ...se required by .skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md MISSING release-notes mcp-aside-devtools required by .skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md STATUS=FINDINGS check-release-coverage: required=2 missing=2 notes=.skilled/changelog/skilled/v4.3.0.0.md

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Env tokens

1 variables read in changed code, 1 not in .env.example.

## Probes

| Probe | Expected | Top-1 | Status |
|---|---|---|---|
| P01 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P02 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P03 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P04 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P05 | mcp-browser-use/mcp-aside-devtools | command-doctor-setup | fail |
| P06 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P07 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P08 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P09 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P10 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P11 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P12 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P13 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P14 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P15 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P16 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P17 | mcp-browser-use/mcp-aside-devtools | - | fail |
| P18 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P19 | mcp-browser-use/mcp-aside-devtools | mcp-browser-use/mcp-aside-devtools | pass |
| P20 | mcp-browser-use/mcp-bladebro | mcp-browser-use/mcp-bladebro | pass |
| P21 | mcp-browser-use/mcp-chrome-devtools | mcp-browser-use/mcp-chrome-devtools | pass |
| P22 | mcp-browser-use/mcp-chrome-devtools | mcp-browser-use/mcp-chrome-devtools | pass |
| P23 | mcp-browser-use/mcp-chrome-devtools | mcp-browser-use/mcp-chrome-devtools | pass |
| P24 | mcp-browser-use/mcp-chrome-devtools | mcp-browser-use/mcp-chrome-devtools | pass |
| P25 | sk-doc | mcp-browser-use | fail |
| P26 | sk-code | sk-code | pass |

## Probes awaiting the critic

None.

## Files no lane reviewed

- `specs/mcp/mcp-browser-use/graph-metadata.json`

