# Alignment report: worktrees/674-cli-hub-rename

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: branch, file set first-parent
- Target: `worktrees/674-cli-hub-rename`, base `origin/main`
- Commits: `737135ba9cf7a8b5c5530dac07868d70641ed39c` to `737135ba9cf7a8b5c5530dac07868d70641ed39c`, 0 first-parent commits
- Files: 24712, of which 24712 uncommitted or untracked
- Owners: 133
- Findings: 92 (P0 79, P1 8, P2 5), 0 literal, 0 inferred, 6 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 92 (0 handed off, 0 rebutted)
- Lanes: A, B, C, D
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| S1 | Code aligns with sk-code | yes | 120 | 3 |
| S2 | Skill docs match sk-create-skill | yes | 2371 | 7 |
| S3 | Feature catalog entries | yes | 2441 | 1 |
| S4 | Playbooks match sk-create-manual-testing-playbook | yes | 2441 | 2 |
| S5 | READMEs match sk-create-readme, root included | yes | 2554 | 3 |
| S6 | Changelogs updated or created | yes | 2304 | 1 |
| S7 | Skill routing is right | yes | 89 | 6 |
| S8 | Skill integrated in system-skilled-advisor | yes | 89 | 1 |
| S9 | Commands aligned | yes | 7 | 3 |
| S10 | Agents aligned | yes | 9 | 1 |
| S11 | Runtime mirrors | yes | 88 | 7 |
| S12 | AGENTS.md and repo rules | yes | 1 | 2 |
| S13 | Env docs list every operator-settable variable | yes | 123 | 1 |
| S14 | Spec packets validate (changed-packet-validation replay) | yes | 4344 | 1 |
| S15 | CI parity | yes | 2 | 21 |
| S16 | Overlay folder matches its manifest and README contract | no | 0 | 2 |

## Battery

pass 564, fail 80, cannot run 3, not applicable 0

Grading: P0 when a CI step in a workflow that fires for the scope runs the same command; P1 for a skill package gate; P2 otherwise.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P2 | no | `S1-quality-gate` | 0 | 13980 |
| pass | P0 | yes | `S1-comment-hygiene` | 0 | 5365 |
| cannot_run | P1 | no | `S1-package-check:.skilled/skills/system-spec-kit/runtime` | - | 0 |
| pass | P0 | yes | `S1-package-check:.skilled/skills/system-spec-kit/runtime/cli` | 0 | 12502 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/mcp-code-mode` | 0 | 759 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/mcp-tooling` | 0 | 2227 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-code` | 0 | 2982 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-code/sk-code-skilled` | 0 | 1695 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc` | 0 | 4182 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc/sk-create-goal` | 0 | 322 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc/sk-create-manual-testing-playbook` | 0 | 598 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc/sk-create-readme` | 0 | 1240 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc/sk-create-skill` | 0 | 675 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc/sk-create-with-human-voice` | 0 | 220 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-git` | 0 | 335 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-prompt` | 0 | 250 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration` | 0 | 1738 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-claude-code` | 0 | 266 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-codex` | 0 | 309 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-cursor` | 0 | 349 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-deepseek-harness` | 0 | 291 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-devin` | 0 | 281 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-mistral-vibe` | 0 | 331 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-opencode` | 0 | 327 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-cli-orchestration/cli-pi` | 0 | 278 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-deep-loop` | 0 | 981 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-deep-loop/deep-research` | 0 | 326 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-deep-loop/deep-review` | 0 | 324 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-advisor` | 0 | 466 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-doctor` | 0 | 214 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-spec-kit` | 0 | 1030 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/mcp-code-mode` | 0 | 55 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/mcp-tooling` | 0 | 54 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-code` | 0 | 60 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-code/sk-code-skilled` | 0 | 63 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc` | 0 | 76 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc/sk-create-goal` | 0 | 77 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc/sk-create-manual-testing-playbook` | 0 | 68 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc/sk-create-readme` | 0 | 48 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc/sk-create-skill` | 0 | 44 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc/sk-create-with-human-voice` | 0 | 45 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-git` | 0 | 46 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-prompt` | 0 | 41 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration` | 0 | 40 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-claude-code` | 0 | 43 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-codex` | 0 | 41 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-cursor` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-deepseek-harness` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-devin` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-mistral-vibe` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-opencode` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-cli-orchestration/cli-pi` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-deep-loop` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-deep-loop/deep-research` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-deep-loop/deep-review` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-advisor` | 0 | 36 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-doctor` | 0 | 40 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-spec-kit` | 0 | 38 |
| pass | P0 | yes | `S2-skill-root-metadata` | 0 | 6122 |
| pass | P0 | yes | `S2-skill-derived-freshness` | 0 | 32 |
| pass | P0 | yes | `S2-leaf-manifest-freshness` | 0 | 6113 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/mcp-code-mode` | 0 | 63 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/mcp-tooling` | 0 | 138 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-code` | 0 | 101 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-doc` | 0 | 106 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-git` | 0 | 61 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-prompt` | 0 | 57 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-cli-orchestration` | 0 | 115 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-deep-loop` | 0 | 98 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skilled-advisor` | 0 | 61 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skilled-doctor` | 0 | 55 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-spec-kit` | 0 | 98 |
| cannot_run | P2 | no | `S2-validate-document:overflow` | - | 0 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-code/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/report.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-code/changelog/v3.11.4.0.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-code/shared/references/universal/evidence-and-proof.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-code/sk-code-skilled/references/shared/hooks.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/README.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/ROUTER.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/SKILL.md` | 0 | 69 |
| fail | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md` | 1 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/changelog/v2.2.4.0.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/changelog/v2.2.6.0.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/feature-catalog/document-validation/citation-drift-scan.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/feature-catalog/feature-catalog.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/manual-testing-playbook/document-validation/citation-drift-scan.md` | 0 | 74 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/manual-testing-playbook/manual-testing-playbook.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/scripts/tests/README.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/shared/scripts/README.md` | 0 | 103 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-goal/changelog/v1.3.0.0.md` | 0 | 121 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-goal/changelog/v1.4.0.0.md` | 0 | 163 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-goal/changelog/v1.4.1.0.md` | 0 | 127 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-manual-testing-playbook/changelog/v1.0.4.0.md` | 0 | 121 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-manual-testing-playbook/changelog/v1.3.0.0.md` | 0 | 117 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-manual-testing-playbook/references/conversation-scenarios.md` | 0 | 84 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-readme/changelog/v1.3.13.0.md` | 0 | 79 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/changelog/v1.4.0.0.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/changelog/v1.5.0.0.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/changelog/v1.5.1.0.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/manual-testing-playbook/manual-testing-playbook.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/compiled-routing-architecture.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-hub-router-schema.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/references/shared/skill-root-metadata-contract.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-skill/references/skill/upgrading-a-skill-to-v4.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-with-human-voice/changelog/v1.2.0.0.md` | 0 | 74 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-doc/sk-create-with-human-voice/changelog/v1.2.1.0.md` | 0 | 76 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-git/changelog/v1.11.10.0.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-prompt/SKILL.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-prompt/assets/cli-prompt-quality-card.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-prompt/changelog/v3.0.2.0.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/sk-prompt/changelog/v4.0.4.0.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/README.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/ROUTER.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/SKILL.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/README.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/2026-11-14--manual-testing-playbook--recorded-results/README.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/2026-11-14--manual-testing-playbook--recorded-results/source.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/2026-11-15--manual-testing-playbook--recorded-results/README.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/2026-11-15--manual-testing-playbook--recorded-results/source.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/README.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/README.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/failed-runs.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/source.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/README.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/failed-runs.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/serving-snapshot.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/skill-benchmark-report.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--real--luna-high/source.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/failed-runs.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/findings-and-recommendations.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/serving-snapshot.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/skill-benchmark-report.md` | 0 | 76 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/benchmark/reports/compiled-routing/2026-07-21--verify--luna-high/source.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.0.0.0.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.1.0.0.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.2.0.0.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.3.0.0.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.0.0.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.1.0.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.2.0.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.3.0.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.4.0.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.4.5.0.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.5.0.0.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.6.0.0.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.0.0.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.1.0.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.10.0.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.11.0.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.12.0.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.13.0.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.14.0.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.2.0.md` | 0 | 106 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.3.0.md` | 0 | 109 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.4.0.md` | 0 | 79 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.5.0.md` | 0 | 81 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.6.0.md` | 0 | 92 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.7.0.md` | 0 | 94 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.8.0.md` | 0 | 84 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.7.9.0.md` | 0 | 84 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v1.8.0.0.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v2.0.0.0.md` | 0 | 80 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v2.1.0.0.md` | 0 | 81 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v2.1.1.0.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v2.1.2.0.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/changelog/v2.1.3.0.md` | 0 | 79 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/README.md` | 0 | 82 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/ROUTER.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/SKILL.md` | 0 | 74 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/assets/prompt-quality-card.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/assets/prompt-templates.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/README.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-07-29--manual-testing-playbook--goal-hook/README.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-07-29--manual-testing-playbook--goal-hook/failed-runs.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-07-29--manual-testing-playbook--goal-hook/findings-and-recommendations.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-07-29--manual-testing-playbook--goal-hook/skill-benchmark-report.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-07-29--manual-testing-playbook--goal-hook/source.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-08-08--manual-testing-playbook--claude/README.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-08-08--manual-testing-playbook--claude/failed-runs.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-08-08--manual-testing-playbook--claude/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-08-08--manual-testing-playbook--claude/skill-benchmark-report.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/2026-08-08--manual-testing-playbook--claude/source.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/benchmark/reports/README.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.0.0.0.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.1.0.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.10.0.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.11.0.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.12.0.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.13.0.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.2.0.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.3.0.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.4.0.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.5.0.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.6.0.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.7.0.md` | 0 | 80 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.8.0.md` | 0 | 81 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.1.9.0.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.2.0.0.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.3.0.0.md` | 0 | 105 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.4.0.0.md` | 0 | 91 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.0.0.md` | 0 | 146 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.1.0.md` | 0 | 151 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.2.0.md` | 0 | 133 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.3.0.md` | 0 | 137 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.4.0.md` | 0 | 104 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.5.0.md` | 0 | 98 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.6.0.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.7.0.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.8.0.md` | 0 | 83 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/changelog/v1.5.9.0.md` | 0 | 80 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/context-agent-codebase-exploration.md` | 0 | 76 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/debug-agent-fresh-perspective-root-cause.md` | 0 | 80 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/handover-agent-context-transfer.md` | 0 | 89 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/multi-ai-council-multi-strategy-planning.md` | 0 | 86 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/orchestrate-agent-multi-step.md` | 0 | 76 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/research-agent-investigation.md` | 0 | 78 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/review-agent-security-audit.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/agent-routing/speckit-agent-spec-folder.md` | 0 | 75 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cli-invocation/base-non-interactive-invocation.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cli-invocation/default-model-selection-sonnet.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cli-invocation/output-format-text-vs-json.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cli-invocation/stream-json-incremental-output.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cost-and-background/background-execution.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/cost-and-background/max-budget-usd-cap.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/git-preflight-advisory/git-preflight-advisory.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/goal-hook/goal-hook.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/integration-patterns/generate-review-fix-cycle.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/integration-patterns/structured-output-with-json-schema.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/agent-delegation.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/code-editing.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/deep-reasoning.md` | 0 | 74 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/holdout-editing.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/holdout-reasoning.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/negative.md` | 0 | 72 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/patterns.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/review.md` | 0 | 70 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/structured-output.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/intra-routing-recall/templates.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/manual-testing-playbook.md` | 0 | 77 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/permission-modes/accept-edits-auto-approve-writes-sandboxed.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/permission-modes/bypass-permissions-guard-rail-sandboxed.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/permission-modes/plan-mode-read-only-enforcement.md` | 0 | 68 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/prompt-templates/clear-quality-card-5-check.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/prompt-templates/prompt-template-usage-from-assets.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/reasoning-and-models/haiku-fast-classification.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/reasoning-and-models/opus-extended-thinking.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/reasoning-and-models/sonnet-balanced-default.md` | 0 | 71 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/session-continuity/continue-previous-conversation-conversation.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/session-continuity/continue-previous-conversation.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/session-continuity/resume-specific-session-by-id-conversation.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/session-continuity/resume-specific-session-by-id.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/auth-failure.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/budget-rejection.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/child-spec-gate.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/model-or-balance.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/node-modules-integrity.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/orphan-cleanup.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/partial-lineage-death.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/rate-limit.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/sandbox-permission.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/self-invocation.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/stdin-hang.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/timeout.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/transport-missing.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/manual-testing-playbook/stress/worktree-collision.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/references/agent-delegation.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/references/claude-tools.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/references/cli-reference.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/references/integration-patterns.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-claude-code/references/providers-and-models.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/README.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/ROUTER.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/SKILL.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/assets/prompt-quality-card.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/assets/prompt-templates.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-2/README.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-2/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-2/findings-and-recommendations.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-2/skill-benchmark-report.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-2/source.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-3/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-3/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-3/findings-and-recommendations.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-3/skill-benchmark-report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-3/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-4/README.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-4/failed-runs.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-4/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-4/skill-benchmark-report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing-4/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing/failed-runs.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing/skill-benchmark-report.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--agent-routing/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--built-in-tools/README.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--built-in-tools/failed-runs.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--built-in-tools/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--built-in-tools/skill-benchmark-report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--built-in-tools/source.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--cli-invocation/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--cli-invocation/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--cli-invocation/findings-and-recommendations.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--cli-invocation/skill-benchmark-report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--cli-invocation/source.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-10/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-10/failed-runs.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-10/findings-and-recommendations.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-10/skill-benchmark-report.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-10/source.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-11/README.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-11/failed-runs.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-11/findings-and-recommendations.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-11/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-11/source.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-12/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-12/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-12/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-12/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-12/source.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-13/README.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-13/failed-runs.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-13/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-13/skill-benchmark-report.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-13/source.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-14/README.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-14/failed-runs.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-14/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-14/skill-benchmark-report.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-14/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-15/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-15/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-15/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-15/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-15/source.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-16/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-16/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-16/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-16/skill-benchmark-report.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-16/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-17/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-17/failed-runs.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-17/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-17/skill-benchmark-report.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-17/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-18/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-18/failed-runs.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-18/findings-and-recommendations.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-18/skill-benchmark-report.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-18/source.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-19/README.md` | 0 | 69 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-19/failed-runs.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-19/findings-and-recommendations.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-19/skill-benchmark-report.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-19/source.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-2/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-2/failed-runs.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-2/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-2/skill-benchmark-report.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-2/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-20/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-20/failed-runs.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-20/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-20/skill-benchmark-report.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-20/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-21/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-21/failed-runs.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-21/findings-and-recommendations.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-21/skill-benchmark-report.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-21/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-22/README.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-22/failed-runs.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-22/findings-and-recommendations.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-22/skill-benchmark-report.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-22/source.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-23/README.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-23/failed-runs.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-23/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-23/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-23/source.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-24/README.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-24/failed-runs.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-24/findings-and-recommendations.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-24/skill-benchmark-report.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-24/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-25/README.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-25/failed-runs.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-25/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-25/skill-benchmark-report.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-25/source.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-26/README.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-26/failed-runs.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-26/findings-and-recommendations.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-26/skill-benchmark-report.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-26/source.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-27/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-27/failed-runs.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-27/findings-and-recommendations.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-27/skill-benchmark-report.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-27/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-28/README.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-28/failed-runs.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-28/findings-and-recommendations.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-28/skill-benchmark-report.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-28/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-29/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-29/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-29/findings-and-recommendations.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-29/skill-benchmark-report.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-29/source.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-3/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-3/failed-runs.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-3/findings-and-recommendations.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-3/skill-benchmark-report.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-3/source.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-4/README.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-4/failed-runs.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-4/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-4/skill-benchmark-report.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-4/source.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-5/README.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-5/failed-runs.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-5/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-5/skill-benchmark-report.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-5/source.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-6/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-6/failed-runs.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-6/findings-and-recommendations.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-6/skill-benchmark-report.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-6/source.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-7/README.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-7/failed-runs.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-7/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-7/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-7/source.md` | 0 | 64 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-8/README.md` | 0 | 66 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-8/failed-runs.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-8/findings-and-recommendations.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-8/skill-benchmark-report.md` | 0 | 79 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-8/source.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-9/README.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-9/failed-runs.md` | 0 | 73 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-9/findings-and-recommendations.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-9/skill-benchmark-report.md` | 0 | 61 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-9/source.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-cloud/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-cloud/failed-runs.md` | 0 | 59 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-cloud/findings-and-recommendations.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-cloud/skill-benchmark-report.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex-cloud/source.md` | 0 | 58 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex/README.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex/failed-runs.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex/skill-benchmark-report.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--codex/source.md` | 0 | 67 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--integration-patterns/README.md` | 0 | 65 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--integration-patterns/failed-runs.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--integration-patterns/findings-and-recommendations.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--integration-patterns/skill-benchmark-report.md` | 0 | 60 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--integration-patterns/source.md` | 0 | 62 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates-2/README.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates-2/failed-runs.md` | 0 | 63 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates-2/findings-and-recommendations.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates-2/skill-benchmark-report.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates-2/source.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates/README.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-cli-orchestration/cli-codex/benchmark/reports/2026-08-08--manual-testing-playbook--prompt-templates/failed-runs.md` | 0 | 115 |
| pass | P0 | yes | `S3-catalog-package` | 0 | 1775 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/mcp-code-mode` | 0 | 82 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/mcp-tooling` | 0 | 72 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-code` | 0 | 150 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-doc` | 0 | 81 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-git` | 0 | 163 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-prompt` | 0 | 127 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-cli-orchestration` | 0 | 120 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-deep-loop` | 0 | 102 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skilled-advisor` | 0 | 210 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skilled-doctor` | 0 | 288 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-spec-kit` | 0 | 294 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/mcp-tooling` | 0 | 39 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/sk-code` | 0 | 35 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/sk-doc` | 0 | 35 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-cli-orchestration` | 0 | 35 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-deep-loop` | 0 | 37 |
| pass | P2 | no | `S5-audit-readmes` | 0 | 64968 |
| pass | P2 | no | `S5-derived-counts` | 0 | 454 |
| pass | P2 | no | `S5-readme-references` | 0 | 2635 |
| pass | P2 | no | `S6-release-coverage` | 0 | 65 |
| pass | P0 | yes | `S7-skill-graph-freshness` | 0 | 30 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/sk-code` | 0 | 526 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/sk-doc` | 0 | 1295 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/system-cli-orchestration` | 0 | 706 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/system-deep-loop` | 0 | 355 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/sk-code` | 0 | 24 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/sk-doc` | 0 | 23 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/system-cli-orchestration` | 0 | 24 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/system-deep-loop` | 0 | 23 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/sk-code` | 0 | 53267 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/sk-doc` | 0 | 61296 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/system-cli-orchestration` | 0 | 31670 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/system-deep-loop` | 0 | 6839 |
| pass | P0 | yes | `S7-compiled-route-guard` | 0 | 81 |
| pass | P0 | yes | `S7-compiled-route-admission` | 0 | 204 |
| pass | P2 | no | `S8-advisor-status` | 0 | 215 |
| pass | P0 | yes | `S9-command-catalog` | 0 | 40 |
| pass | P2 | no | `S9-command-references` | 0 | 70 |
| pass | P2 | no | `S9-doctor-routes` | 0 | 351 |
| pass | P0 | yes | `S10-agent-roster` | 0 | 28 |
| pass | P0 | yes | `S11-runtime-mirrors` | 0 | 331 |
| pass | P0 | yes | `S11-codex-agents` | 0 | 35 |
| pass | P0 | yes | `S11-codex-prompts` | 0 | 33 |
| pass | P0 | yes | `S11-pi-agents` | 0 | 34 |
| pass | P0 | yes | `S11-pi-prompts` | 0 | 34 |
| pass | P0 | yes | `S11-hook-registrations` | 0 | 31 |
| pass | P2 | no | `S11-codex-hooks-install` | 0 | 53 |
| pass | P2 | no | `S12-repo-rules` | 0 | 29 |
| pass | P0 | yes | `S12-gate1-pointers` | 0 | 27 |
| fail | P2 | no | `S13-env-tokens` | 1 | 266 |
| cannot_run | P0 | yes | `S14-packet-validate:overflow` | - | 0 |
| fail | P0 | yes | `S14-packet-validate:specs/agents-md/instruction-file-architecture/004-prompting-guide-alignment` | 1 | 1718 |
| fail | P0 | yes | `S14-packet-validate:specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown` | 1 | 1833 |
| fail | P0 | yes | `S14-packet-validate:specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills` | 1 | 1554 |
| fail | P0 | yes | `S14-packet-validate:specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring` | 1 | 1604 |
| fail | P0 | yes | `S14-packet-validate:specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/005-authoring-alignment` | 1 | 1515 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/002-orchestrate-external-cli-delegation` | 1 | 1597 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/006-agent-contract-and-registry-alignment` | 1 | 1357 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/006-agent-contract-and-registry-alignment/006-codex-persona-tool-mapping` | 1 | 1592 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups` | 1 | 1416 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/001-fanout-persona-tool-mapping` | 1 | 1444 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/002-deepseek-harness-persona-probe` | 1 | 1470 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/005-alignment-report-fixes` | 1 | 1497 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/008-orchestrate-routing-and-retry` | 1 | 1676 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/011-debug-agent-revert-and-handoff` | 1 | 1494 |
| pass | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/014-prompt-improver-model-eligibility` | 0 | 1628 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/020-agent-docs-alignment-research` | 1 | 3139 |
| fail | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/021-vibe-budget-default` | 1 | 1738 |
| pass | P0 | yes | `S14-packet-validate:specs/agents/007-agent-alignment-follow-ups/022-agent-source-and-drift-checks` | 0 | 1685 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/003-update` | 0 | 1775 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/008-router-reach` | 0 | 1675 |
| fail | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/011-skill-budget` | 1 | 1412 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/012-skill-graph-freshness` | 0 | 1401 |
| fail | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/003-doctor-gates-and-drift` | 1 | 1466 |
| fail | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/004-doctor-scripts-conformance` | 1 | 1433 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/009-doctor-git` | 0 | 1642 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/026-doctor-run-followups` | 0 | 1546 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/031-changelog-v4003-reality-check` | 0 | 1516 |
| pass | P0 | yes | `S14-packet-validate:specs/commands/004-doctor-sk-skill-command/008-hub-gap-report` | 0 | 1628 |
| fail | P0 | yes | `S14-packet-validate:specs/commands/005-doctor-symlink-install/006-doctor-helper-handoff` | 1 | 1549 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/ask-surface-guard/001-ask-surface-enforcement` | 1 | 3110 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/decision-capture/001-decision-capture` | 1 | 2986 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/009-testing-doc-alignment` | 1 | 1482 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/010-playbook-cheapest-model` | 1 | 1497 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/012-playbook-fails-remediation` | 1 | 1502 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/015-directive-docs-alignment` | 1 | 1380 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/006-dispatch-authorization-hardening` | 1 | 1382 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/010-cross-runtime-coverage-and-verification` | 1 | 1362 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/git-hooks/002-routing-manifest-auto-remint` | 1 | 1375 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/git-hooks/004-spec-metadata-auto-remint` | 1 | 1480 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime` | 1 | 1203 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/001-goal-core-and-state` | 1 | 1371 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/003-devin-goal-hooks` | 1 | 1395 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/005-pi-goal-hooks` | 1 | 1435 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/006-dispatch-shape-coverage` | 1 | 1460 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/007-opencode-plugin-symlinks` | 1 | 1448 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/002-goal-hook-playbooks-and-validation` | 1 | 1462 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/003-goal-isolation/004-legacy-cutover-and-docs` | 1 | 1407 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/goal/003-goal-isolation/005-verification-and-validation` | 1 | 1408 |
| pass | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/001-feature-subtrack-restructure` | 0 | 1512 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/002-hook-docs-relocation` | 1 | 1449 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/007-hub-index-gap-links` | 1 | 1447 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003-literal-hook-renames` | 1 | 1610 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/004-hook-readme-fold-and-rewrite` | 1 | 1654 |
| pass | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/005-closeout-follow-up-fixes` | 0 | 1437 |
| pass | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/008-claude-hook-tree-guard` | 0 | 1481 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/pi-cache-optimizer/001-pi-caching-like-reasonix` | 1 | 1221 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/pi-cache-optimizer/004-cache-optimizer-absorbs-deep-pi/006-reconcile-extension-documentation` | 1 | 1446 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/004-total-candidate-count` | 1 | 1570 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/016-handover-trigger-review` | 1 | 1544 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/026-goal-rebind-shared-core-and-opencode` | 1 | 1530 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/036-review-remediation/008-alignment-findings` | 1 | 1613 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/005-opencode-continuation-hop` | 1 | 1532 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/008-review-advisories` | 1 | 1704 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/043-vibe-handover-flag-and-live-hop` | 1 | 1491 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/047-vibe-handover-hardening` | 1 | 1638 |
| fail | P0 | yes | `S14-packet-validate:specs/hooks-plugins-extensions/spec-gate/001-spec-gate-question-noise` | 1 | 1406 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/001-research` | 1 | 3101 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/007-bladebro-parity-and-changelogs` | 1 | 1571 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/015-fix-follow-up-review-findings` | 1 | 1702 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/017-fleet-front-door-stdin` | 1 | 1612 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-tooling/z_archive/011-routing-remediation` | 1 | 1987 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/001-deep-research` | 1 | 1833 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/012-skill-support-extension` | 1 | 1866 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-tooling/z_archive/014-mcp-notion/001-deep-research` | 1 | 1837 |
| fail | P0 | yes | `S14-packet-validate:specs/mcp/mcp-tooling/z_archive/015-notion-to-obisidian-migration/001-deep-research` | 1 | 1423 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/code-surfaces/005-sk-code-mobile-cli-deprecation` | 1 | 1776 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/code-surfaces/006-frontend-upstream-proposals/002-tooling-fixes` | 1 | 1772 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/code-surfaces/006-frontend-upstream-proposals/006-open-items-and-alignment` | 1 | 1591 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/code-surfaces/006-frontend-upstream-proposals/010-reference-readability-research` | 0 | 2784 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement` | 1 | 1293 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/007-follow-up-fixes/004-hook-stdin-deadline` | 0 | 1390 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/008-round-two-recommendations/001-restraint-routing` | 1 | 1412 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/009-round-two-follow-ups/005-hook-stdin-deadlines` | 0 | 1409 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation` | 1 | 1226 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/004-webflow-and-obsidian` | 1 | 1532 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/005-opencode-and-guards` | 1 | 1561 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/006-deep-loop-follow-ups` | 1 | 1555 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/003-hub-surface-precedence` | 1 | 1556 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break` | 1 | 1439 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/012-post-merge-deep-review` | 1 | 2837 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research` | 0 | 2734 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/001-compiled-route-manifest-suite` | 0 | 1377 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/002-admission-corpus-pin` | 0 | 1431 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/004-pi-ambiguous-denial` | 0 | 1445 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/007-remediation-deep-review` | 0 | 2946 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/008-authored-classifier-fixture` | 0 | 1406 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/009-pi-guard-classification` | 1 | 1469 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research` | 0 | 1294 |
| fail | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research/003-unread-version-fields` | 1 | 1673 |
| pass | P0 | yes | `S14-packet-validate:specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research/004-commit-hook-checks` | 0 | 1606 |
| pass | P2 | no | `S15-workflow-shape:.github/workflows/opencode-v2-battery.yml` | 0 | 67 |
| pass | P2 | no | `S15-workflow-shape:.github/workflows/prompt-card-sync.yml` | 0 | 65 |
| pass | P2 | no | `S15-workflow-select` | 0 | 0 |
| pass | P2 | no | `S15-ci-report` | 0 | 175 |
| fail | P0 | yes | `S15-ci-contract-drift` | 2 | 43 |
| pass | P0 | yes | `S15-ci-divergence-ratchet` | 0 | 6098 |
| pass | P0 | yes | `S15-ci-routing-drift-guard` | 0 | 1078 |
| pass | P0 | yes | `S15-ci-deep-loop-admission` | 0 | 41 |
| pass | P0 | yes | `S15-ci-skill-graph-compiler` | 0 | 42 |
| pass | P0 | yes | `S15-ci-router-intent-signals` | 0 | 30 |
| pass | P0 | yes | `S15-ci-no-spec-imports` | 0 | 36 |
| pass | P0 | yes | `S15-ci-message-contract` | 0 | 2002 |
| pass | P0 | yes | `S15-ci-gate-inputs` | 0 | 574 |
| pass | P0 | yes | `S15-ci-rule-canary` | 0 | 31 |
| pass | P0 | yes | `S15-ci-prompt-card-sync` | 0 | 173 |
| pass | P0 | yes | `S15-ci-skill-doc-frontmatter` | 0 | 41 |
| pass | P0 | yes | `S15-ci-markdown-links` | 0 | 1772 |
| pass | P0 | yes | `S15-ci-dispatch-rules` | 0 | 3735 |
| pass | P0 | yes | `S15-ci-command-tree-parity` | 0 | 304 |
| pass | P0 | yes | `S15-ci-playbook-operator-contract` | 0 | 1574 |
| pass | P0 | yes | `S15-ci-catalog-fixtures` | 0 | 436 |
| pass | P0 | yes | `S15-ci-agent-mirror-sync` | 0 | 98 |

## Checks that could not run

- `S1-package-check:.skilled/skills/system-spec-kit/runtime`: precondition missing: .skilled/skills/system-spec-kit/runtime/node_modules
- `S2-validate-document:overflow`: max_items 400 reached; 1403 file(s) left unchecked
- `S14-packet-validate:overflow`: max_items 100 reached; 793 packet(s) left unchecked

## CI workflows this scope triggers

- `advisory-checks.yml`: push: no path filter
- `agent-mirror-sync.yml`: pull_request: paths match .claude/agents/ai-council.md
- `changed-packet-validation.yml`: push: no path filter
- `command-tree-parity.yml`: pull_request: paths match .claude/agents/ai-council.md
- `comment-hygiene.yml`: pull_request: no path filter
- `deep-loop-runtime.yml`: pull_request: paths match .skilled/commands/deep/assets/deep-research.yaml
- `dependabot-auto-merge.yml`: pull_request: no path filter
- `dispatch-enforcement-guard.yml`: pull_request: no path filter
- `gate-inputs.yml`: push: no path filter
- `hook-vitest-suites.yml`: pull_request: no path filter
- `markdown-link-integrity.yml`: pull_request: paths match .claude/agents/ai-council.md
- `message-contract.yml`: push: no path filter
- `naming-standard-guard.yml`: pull_request: no path filter
- `opencode-plugin-tests.yml`: pull_request: paths match .claude/SYNC.md
- `opencode-v2-battery.yml`: pull_request: paths match .github/workflows/opencode-v2-battery.yml
- `pi-entry-checks.yml`: push: paths match .pi/SYNC.md
- `pi-extension-tests.yml`: pull_request: paths match .pi/extensions/README.md
- `playbook-operator-contract.yml`: pull_request: no path filter
- `prompt-card-sync.yml`: pull_request: no path filter
- `routing-registry-drift.yml`: push: paths match .skilled/bin/lib/compiled-route-manifest.cjs
- `rule-canary-sync.yml`: pull_request: no path filter
- `runtime-no-spec-import.yml`: push: paths match .skilled/bin/compiled-routing-foundation.vitest.ts
- `sk-code-script-tests.yml`: pull_request: paths match .skilled/skills/sk-code/benchmark/reports/compiled-routing/2026-07-21--playbook-verify--sonnet/report.json
- `sk-doc-rename-harness.yml`: pull_request: paths match .skilled/skills/sk-doc/scripts/tests/README.md
- `sk-doc-script-tests-filtered.yml`: pull_request: paths match .skilled/skills/sk-doc/README.md
- `sk-doc-script-tests.yml`: pull_request: no path filter
- `sk-git-script-tests.yml`: pull_request: paths match .skilled/skills/sk-git/changelog/v1.11.10.0.md
- `skill-advisor-stress.yml`: pull_request: paths match .skilled/skills/system-skilled-advisor/runtime/lib/scorer/executor-delegation.ts
- `skill-doc-frontmatter.yml`: pull_request: paths match .skilled/skills/cli-classifier/README.md
- `spec-kit-check.yml`: push: paths match .claude/SYNC.md
- `trigger-index-rebuild.yml`: push: no path filter

## Findings by surface

### S2 Skill docs match sk-create-skill

- **BAT-01** P2 judgment `.skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md`: S2-validate-document failed for .skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md (exit 1).
  - Evidence: `python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py .skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md` exit 1: ...rst H2 should be "overview"; found "Coverage". - [document_type_fallback] No document type rule matched .skilled/skills/sk-doc/benchmark/reports/compiled-routing/2026-07-21--benchmark-sweep--r3/hub-reports/system-cli-orchestration.md, so README rules were applied. Pass --type to choose the rule set.

### S6 Changelogs updated or created

- **C-S6-01** P2 judgment `.skilled/changelog/skilled/v4.2.1.0.md:493`: Case: a reader checks the newest root release note for the removal of cli-classifier, its cli-jev transport and the classifier injection screen. The note records the system-cli-orchestration path and version update but omits those removals. Add a concise removal entry.
  - Evidence: `rg -n -i 'cli.classifier|cli.jev|jev|classifier|injection screen|hosted classifier' .skilled/changelog/skilled/v4.2.1.0.md` exit 1: 

### S8 Skill integrated in system-skilled-advisor

- **D-S8-01** P1 judgment `.skilled/skills/system-cli-orchestration/graph-metadata.json:53`: The probe “Help me choose and invoke the right external CLI for a coding task, including its model and reasoning settings” ranks mcp-code-mode first (0.78) and system-cli-orchestration second (0.70). The hub contract assigns external CLI dispatch to system-cli-orchestration, so this valid dispatch request can be routed to the wrong skill.
  - Evidence: `printf '%s\n' 'Help me choose and invoke the right external CLI for a coding task, including its model and reasoning settings.' 'Remove the obsolete classifier skill from advisor routing so CLI delega...` exit 0: Probe 1 top1=mcp-code-mode (0.78); system-cli-orchestration second (0.70). Probe 2 top1=system-cli-orchestration (0.85); system-skilled-advisor second (0.62).
- **PRB-01** P1 judgment: Probe P01 "Help me choose and invoke the right external CLI for a coding task, including its model and reasoning settings." expected system-cli-orchestration; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Help me choose and invoke the right external CLI for a coding task, including its model and reasoning settings."}' --format jso...` exit 0: top-1 was nothing
- **PRB-02** P1 judgment: Probe P02 "Remove the obsolete classifier skill from advisor routing so CLI delegation goes to the CLI orchestration hub." expected system-skilled-advisor; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Remove the obsolete classifier skill from advisor routing so CLI delegation goes to the CLI orchestration hub."}' --format json` exit 0: top-1 was nothing

### S13 Env docs list every operator-settable variable

- **ENV-01** P2 judgment `.skilled/skills/system-cli-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/run-plugin-scenario.sh:42`: EVIDENCE_DIR is read in changed code but .env.example does not list it.
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/check-env-tokens.cjs --scope /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/system-cli-orche...` exit 1: .skilled/skills/system-cli-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/run-plugin-scenario.sh:42
- **ENV-02** P2 judgment `.skilled/skills/system-cli-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/run-plugin-scenario.sh:43`: RUN_ALARM is read in changed code but .env.example does not list it.
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/check-env-tokens.cjs --scope /Users/michelkerkmeester/worktrees/public/674-cli-hub-rename/specs/system-cli-orche...` exit 1: .skilled/skills/system-cli-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/run-plugin-scenario.sh:43

### S14 Spec packets validate (changed-packet-validation replay)

- **BAT-02** P0 judgment `specs/agents-md/instruction-file-architecture/004-prompting-guide-alignment`: S14-packet-validate failed for specs/agents-md/instruction-file-architecture/004-prompting-guide-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents-md/instruction-file-architecture/004-prompting-guide-alignment` exit 1: ...metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/agents-md/instruction-file-architecture/004-prompting-guide-alignment: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-03** P0 judgment `specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown`: S14-packet-validate failed for specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown` exit 1: ...ed reply card, action rules moved into owning skills, router and Gate 5 retired' drifted from fresh 'The repo rules reach a session only whe FAIL specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-04** P0 judgment `specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills`: S14-packet-validate failed for specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skill...` exit 1: ...ion rules load only when a session reads the router and then the rule, a path skipped before 19.1% of first write FAIL specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/001-action-rules-to-skills: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-05** P0 judgment `specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring`: S14-packet-validate failed for specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wir...` exit 1: ... seven rules into skill folders, but no router or skill doc names them, so an agent reaches them only through ` FAIL specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/004-reference-routing-wiring: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-06** P0 judgment `specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/005-authoring-alignment`: S14-packet-validate failed for specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/005-authoring-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/005-authoring-alignment` exit 1: ... from fresh 'The authoring mode quoted 255 phrases across 13 rule files and used moved action rules as its examples' FAIL specs/agents-md/repo-rule-operations/006-repo-rule-system-slimdown/005-authoring-alignment: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-07** P0 judgment `specs/agents/002-orchestrate-external-cli-delegation`: S14-packet-validate failed for specs/agents/002-orchestrate-external-cli-delegation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/002-orchestrate-external-cli-delegation` exit 1: ...n(s) (enforced): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/agents/002-orchestrate-external-cli-delegation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-08** P0 judgment `specs/agents/006-agent-contract-and-registry-alignment`: S14-packet-validate failed for specs/agents/006-agent-contract-and-registry-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/006-agent-contract-and-registry-alignment` exit 1: ...n the eleven agent definition files, add an agent registry that generates the orchestrator rosters, bind agents to skills t' drifted from fresh 'The ele FAIL specs/agents/006-agent-contract-and-registry-alignment: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-09** P0 judgment `specs/agents/006-agent-contract-and-registry-alignment/006-codex-persona-tool-mapping`: S14-packet-validate failed for specs/agents/006-agent-contract-and-registry-alignment/006-codex-persona-tool-mapping (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/006-agent-contract-and-registry-alignment/006-codex-persona-tool-mapping` exit 1: ...l-mapping' drifted from fresh 'Rule 17 of `cli-codex/SKILL.md` requires every Codex dispatch to inline the agent persona' FAIL specs/agents/006-agent-contract-and-registry-alignment/006-codex-persona-tool-mapping: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-10** P0 judgment `specs/agents/007-agent-alignment-follow-ups`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups` exit 1: ...follow-ups: close the predecessor's four open findings and every finding of the agent file review' drifted from fresh 'The packet `agents/006-agent-contract-and-re FAIL specs/agents/007-agent-alignment-follow-ups: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-11** P0 judgment `specs/agents/007-agent-alignment-follow-ups/001-fanout-persona-tool-mapping`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/001-fanout-persona-tool-mapping (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/001-fanout-persona-tool-mapping` exit 1: ...om fresh '`agentPersonaBlock` in the fan-out runner inlines `.skilled/agents/<name>.md` into the prompt of every lineage whose kind FAIL specs/agents/007-agent-alignment-follow-ups/001-fanout-persona-tool-mapping: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-12** P0 judgment `specs/agents/007-agent-alignment-follow-ups/002-deepseek-harness-persona-probe`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/002-deepseek-harness-persona-probe (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/002-deepseek-harness-persona-probe` exit 1: ...om fresh 'Rule 7 of `cli-deepseek-harness/SKILL.md` requires every dispatch to inline the agent persona, and the personas name R FAIL specs/agents/007-agent-alignment-follow-ups/002-deepseek-harness-persona-probe: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-13** P0 judgment `specs/agents/007-agent-alignment-follow-ups/005-alignment-report-fixes`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/005-alignment-report-fixes (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/005-alignment-report-fixes` exit 1: ... drifted from fresh '`/local-skilled-alignment` ran on the phase 1 to 4 change on 2026-11-14 and reported eleven findings, ten distinct' FAIL specs/agents/007-agent-alignment-follow-ups/005-alignment-report-fixes: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-14** P0 judgment `specs/agents/007-agent-alignment-follow-ups/008-orchestrate-routing-and-retry`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/008-orchestrate-routing-and-retry (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/008-orchestrate-routing-and-retry` exit 1: ...om fresh 'The orchestrator routes an "Evidence / iterative investigation" request to `@deep-research` and tells itself to dispatc FAIL specs/agents/007-agent-alignment-follow-ups/008-orchestrate-routing-and-retry: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-15** P0 judgment `specs/agents/007-agent-alignment-follow-ups/011-debug-agent-revert-and-handoff`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/011-debug-agent-revert-and-handoff (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/011-debug-agent-revert-and-handoff` exit 1: ...rom fresh 'When a fix fails, Phase 5 of the debug agent goes to the next hypothesis or back to Phase 1 and never undoes the fail FAIL specs/agents/007-agent-alignment-follow-ups/011-debug-agent-revert-and-handoff: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-16** P0 judgment `specs/agents/007-agent-alignment-follow-ups/020-agent-docs-alignment-research`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/020-agent-docs-alignment-research (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/020-agent-docs-alignment-research` exit 1: ...tadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/agents/007-agent-alignment-follow-ups/020-agent-docs-alignment-research: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-17** P0 judgment `specs/agents/007-agent-alignment-follow-ups/021-vibe-budget-default`: S14-packet-validate failed for specs/agents/007-agent-alignment-follow-ups/021-vibe-budget-default (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/agents/007-agent-alignment-follow-ups/021-vibe-budget-default` exit 1: ...nforced): description: stored 'Phase 21: vibe-budget-default' drifted from fresh 'Mistral bills a Vibe budget and an API budget separately' FAIL specs/agents/007-agent-alignment-follow-ups/021-vibe-budget-default: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-18** P0 judgment `specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/011-skill-budget`: S14-packet-validate failed for specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/011-skill-budget (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/011-skill-budget` exit 1: ....json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/commands/002-doctor-audit-and-fixes/001-doctor-command-audit/011-skill-budget: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-19** P0 judgment `specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/003-doctor-gates-and-drift`: S14-packet-validate failed for specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/003-doctor-gates-and-drift (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/003-doctor-gates-and-dr...` exit 1: ...E_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/003-doctor-gates-and-drift: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-20** P0 judgment `specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/004-doctor-scripts-conformance`: S14-packet-validate failed for specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/004-doctor-scripts-conformance (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/004-doctor-scripts-conf...` exit 1: ...NGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/commands/002-doctor-audit-and-fixes/002-doctor-audit-followups/004-doctor-scripts-conformance: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-21** P0 judgment `specs/commands/005-doctor-symlink-install/006-doctor-helper-handoff`: S14-packet-validate failed for specs/commands/005-doctor-symlink-install/006-doctor-helper-handoff (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/commands/005-doctor-symlink-install/006-doctor-helper-handoff` exit 1: ...: graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/commands/005-doctor-symlink-install/006-doctor-helper-handoff: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-22** P0 judgment `specs/hooks-plugins-extensions/ask-surface-guard/001-ask-surface-enforcement`: S14-packet-validate failed for specs/hooks-plugins-extensions/ask-surface-guard/001-ask-surface-enforcement (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/ask-surface-guard/001-ask-surface-enforcement` exit 1: ...etadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/ask-surface-guard/001-ask-surface-enforcement: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-23** P0 judgment `specs/hooks-plugins-extensions/decision-capture/001-decision-capture`: S14-packet-validate failed for specs/hooks-plugins-extensions/decision-capture/001-decision-capture (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/decision-capture/001-decision-capture` exit 1: ... graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/decision-capture/001-decision-capture: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-24** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/009-testing-doc-alignment`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/009-testing-doc-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/009-testing...` exit 1: ...NT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/009-testing-doc-alignment: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-25** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/010-playbook-cheapest-model`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/010-playbook-cheapest-model (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/010-playboo...` exit 1: ..._MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/010-playbook-cheapest-model: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-26** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/012-playbook-fails-remediation`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/012-playbook-fails-remediation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/012-playboo...` exit 1: ...SMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/012-playbook-fails-remediation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-27** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/015-directive-docs-alignment`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/015-directive-docs-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/015-directi...` exit 1: ...MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/001-injection-bloat-reduction/015-directive-docs-alignment: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-28** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/006-dispatch-authorization-hardening`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/006-dispatch-authorization-hardening (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/006-dispatch-a...` exit 1: ...TCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/006-dispatch-authorization-hardening: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-29** P0 judgment `specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/010-cross-runtime-coverage-and-verification`: S14-packet-validate failed for specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/010-cross-runtime-coverage-and-verification (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/010-cross-runt...` exit 1: ...urce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/directive-lifecycle/002-fable-governor-pi-hook/010-cross-runtime-coverage-and-verification: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-30** P0 judgment `specs/hooks-plugins-extensions/git-hooks/002-routing-manifest-auto-remint`: S14-packet-validate failed for specs/hooks-plugins-extensions/git-hooks/002-routing-manifest-auto-remint (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/git-hooks/002-routing-manifest-auto-remint` exit 1: ...h-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/git-hooks/002-routing-manifest-auto-remint: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-31** P0 judgment `specs/hooks-plugins-extensions/git-hooks/004-spec-metadata-auto-remint`: S14-packet-validate failed for specs/hooks-plugins-extensions/git-hooks/004-spec-metadata-auto-remint (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/git-hooks/004-spec-metadata-auto-remint` exit 1: ...raph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/git-hooks/004-spec-metadata-auto-remint: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-32** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime` exit 1: ...ed): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-33** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/001-goal-core-and-state`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/001-goal-core-and-state (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/001-goal-core-and-state` exit 1: ...: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/001-goal-core-and-state: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-34** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/003-devin-goal-hooks`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/003-devin-goal-hooks (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/003-devin-goal-hooks` exit 1: ...son: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/003-devin-goal-hooks: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-35** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/005-pi-goal-hooks`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/005-pi-goal-hooks (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/005-pi-goal-hooks` exit 1: ...a.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/005-pi-goal-hooks: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-36** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/006-dispatch-shape-coverage`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/006-dispatch-shape-coverage (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/006-dispatch-shape-coverage` exit 1: ...URCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/006-dispatch-shape-coverage: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-37** P0 judgment `specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/007-opencode-plugin-symlinks`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/007-opencode-plugin-symlinks (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/007-opencode-plugin-symlink...` exit 1: ...RCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/001-goal-hooks-cross-runtime/007-opencode-plugin-symlinks: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-38** P0 judgment `specs/hooks-plugins-extensions/goal/002-goal-hook-playbooks-and-validation`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/002-goal-hook-playbooks-and-validation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/002-goal-hook-playbooks-and-validation` exit 1: ...-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/002-goal-hook-playbooks-and-validation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-39** P0 judgment `specs/hooks-plugins-extensions/goal/003-goal-isolation/004-legacy-cutover-and-docs`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/003-goal-isolation/004-legacy-cutover-and-docs (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/003-goal-isolation/004-legacy-cutover-and-docs` exit 1: ...a.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/003-goal-isolation/004-legacy-cutover-and-docs: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-40** P0 judgment `specs/hooks-plugins-extensions/goal/003-goal-isolation/005-verification-and-validation`: S14-packet-validate failed for specs/hooks-plugins-extensions/goal/003-goal-isolation/005-verification-and-validation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/goal/003-goal-isolation/005-verification-and-validation` exit 1: ...on: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/goal/003-goal-isolation/005-verification-and-validation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-41** P0 judgment `specs/hooks-plugins-extensions/hook-platform/002-hook-docs-relocation`: S14-packet-validate failed for specs/hooks-plugins-extensions/hook-platform/002-hook-docs-relocation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/hook-platform/002-hook-docs-relocation` exit 1: ...graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/hook-platform/002-hook-docs-relocation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-42** P0 judgment `specs/hooks-plugins-extensions/hook-platform/007-hub-index-gap-links`: S14-packet-validate failed for specs/hooks-plugins-extensions/hook-platform/007-hub-index-gap-links (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/hook-platform/007-hub-index-gap-links` exit 1: ... scenario renames' drifted from fresh '`.skilled/hooks` is the index of every runtime hook, plugin and extension, but twelve Vibe guard sc FAIL specs/hooks-plugins-extensions/hook-platform/007-hub-index-gap-links: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-43** P0 judgment `specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003-literal-hook-renames`: S14-packet-validate failed for specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003-literal-hook-renames (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003...` exit 1: ...ATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003-literal-hook-renames: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-44** P0 judgment `specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/004-hook-readme-fold-and-rewrite`: S14-packet-validate failed for specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/004-hook-readme-fold-and-rewrite (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/004...` exit 1: ...urce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/004-hook-readme-fold-and-rewrite: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-45** P0 judgment `specs/hooks-plugins-extensions/pi-cache-optimizer/001-pi-caching-like-reasonix`: S14-packet-validate failed for specs/hooks-plugins-extensions/pi-cache-optimizer/001-pi-caching-like-reasonix (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/pi-cache-optimizer/001-pi-caching-like-reasonix` exit 1: ...adata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/pi-cache-optimizer/001-pi-caching-like-reasonix: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-46** P0 judgment `specs/hooks-plugins-extensions/pi-cache-optimizer/004-cache-optimizer-absorbs-deep-pi/006-reconcile-extension-documentation`: S14-packet-validate failed for specs/hooks-plugins-extensions/pi-cache-optimizer/004-cache-optimizer-absorbs-deep-pi/006-reconcile-extension-documentation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/pi-cache-optimizer/004-cache-optimizer-absorbs-deep-pi/006-re...` exit 1: ...ce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/pi-cache-optimizer/004-cache-optimizer-absorbs-deep-pi/006-reconcile-extension-documentation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-47** P0 judgment `specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/004-total-candidate-count`: S14-packet-validate failed for specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/004-total-candidate-count (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/004-total...` exit 1: ..._MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/retrieval-integrations/001-sweet-search-integration/004-total-candidate-count: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-48** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/016-handover-trigger-review`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/016-handover-trigger-review (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/016-handover-trigg...` exit 1: ...ERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/016-handover-trigger-review: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-49** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/026-goal-rebind-shared-core-and-opencode`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/026-goal-rebind-shared-core-and-opencode (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/026-goal-rebind-sh...` exit 1: ...TCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/026-goal-rebind-shared-core-and-opencode: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-50** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/036-review-remediation/008-alignment-findings`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/036-review-remediation/008-alignment-findings (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/036-review-remedia...` exit 1: ...source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/036-review-remediation/008-alignment-findings: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-51** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/005-opencode-continuation-hop`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/005-opencode-continuation-hop (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workf...` exit 1: ...print does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/005-opencode-continuation-hop: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-52** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/008-review-advisories`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/008-review-advisories (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workf...` exit 1: ...e_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/038-goal-and-workflow-resume/008-review-advisories: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-53** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/043-vibe-handover-flag-and-live-hop`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/043-vibe-handover-flag-and-live-hop (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/043-vibe-handover-...` exit 1: ...MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/043-vibe-handover-flag-and-live-hop: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-54** P0 judgment `specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/047-vibe-handover-hardening`: S14-packet-validate failed for specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/047-vibe-handover-hardening (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/047-vibe-handover-...` exit 1: ...are`, a looped Vibe session is told "nothing ends this session" while the nudge told it the loop ends it' FAIL specs/hooks-plugins-extensions/session-handover/002-session-handover-loop/047-vibe-handover-hardening: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-55** P0 judgment `specs/hooks-plugins-extensions/spec-gate/001-spec-gate-question-noise`: S14-packet-validate failed for specs/hooks-plugins-extensions/spec-gate/001-spec-gate-question-noise (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/hooks-plugins-extensions/spec-gate/001-spec-gate-question-noise` exit 1: ...graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/hooks-plugins-extensions/spec-gate/001-spec-gate-question-noise: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-56** P0 judgment `specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/001-research`: S14-packet-validate failed for specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/001-research (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/001-research` exit 1: ...d from fresh 'The program has to choose a hub contract, mode names, a CLI-versus-Code-Mode rule and a migration scope before it builds anything' FAIL specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/001-research: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-57** P0 judgment `specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/007-bladebro-parity-and-changelogs`: S14-packet-validate failed for specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/007-bladebro-parity-and-changelogs (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/007-bladebro-parity-and-changelogs` exit 1: ... from fresh 'Bladebro had no install guide, no manual asset and no scripts, while Aside and Chrome DevTools had all three' FAIL specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/007-bladebro-parity-and-changelogs: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-58** P0 judgment `specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/015-fix-follow-up-review-findings`: S14-packet-validate failed for specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/015-fix-follow-up-review-findings (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/015-fix-follow-up-review-findings` exit 1: ...ifted from fresh 'The follow-up deep review after phase 014 returned CONDITIONAL, with 10 P1 findings across four lineages' FAIL specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/015-fix-follow-up-review-findings: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-59** P0 judgment `specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/017-fleet-front-door-stdin`: S14-packet-validate failed for specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/017-fleet-front-door-stdin (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/017-fleet-front-door-stdin` exit 1: ...esh 'Seven hubs' `SKILL.md` lines and all eight `ROUTER.md` callouts told an agent to run `node .skilled/bin/compiled-route.cjs -- FAIL specs/mcp/mcp-browser-use/001-mcp-browser-use-hub/017-fleet-front-door-stdin: error rules GENERATED_METADATA_DRIFT,GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-60** P0 judgment `specs/mcp/mcp-tooling/z_archive/011-routing-remediation`: S14-packet-validate failed for specs/mcp/mcp-tooling/z_archive/011-routing-remediation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-tooling/z_archive/011-routing-remediation` exit 1: ...) (enforced): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/mcp/mcp-tooling/z_archive/011-routing-remediation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-61** P0 judgment `specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/001-deep-research`: S14-packet-validate failed for specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/001-deep-research (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/001-deep-research` exit 1: ...): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/001-deep-research: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-62** P0 judgment `specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/012-skill-support-extension`: S14-packet-validate failed for specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/012-skill-support-extension (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/012-skill-support-extension` exit 1: ...etadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/mcp/mcp-tooling/z_archive/013-mcp-obsidian/012-skill-support-extension: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-63** P0 judgment `specs/mcp/mcp-tooling/z_archive/014-mcp-notion/001-deep-research`: S14-packet-validate failed for specs/mcp/mcp-tooling/z_archive/014-mcp-notion/001-deep-research (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-tooling/z_archive/014-mcp-notion/001-deep-research` exit 1: ...ed): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/mcp/mcp-tooling/z_archive/014-mcp-notion/001-deep-research: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-64** P0 judgment `specs/mcp/mcp-tooling/z_archive/015-notion-to-obisidian-migration/001-deep-research`: S14-packet-validate failed for specs/mcp/mcp-tooling/z_archive/015-notion-to-obisidian-migration/001-deep-research (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/mcp/mcp-tooling/z_archive/015-notion-to-obisidian-migration/001-deep-research` exit 1: ....json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/mcp/mcp-tooling/z_archive/015-notion-to-obisidian-migration/001-deep-research: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-65** P0 judgment `specs/sk-code/code-surfaces/005-sk-code-mobile-cli-deprecation`: S14-packet-validate failed for specs/sk-code/code-surfaces/005-sk-code-mobile-cli-deprecation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/code-surfaces/005-sk-code-mobile-cli-deprecation` exit 1: ...rced): graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/code-surfaces/005-sk-code-mobile-cli-deprecation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-66** P0 judgment `specs/sk-code/code-surfaces/006-frontend-upstream-proposals/002-tooling-fixes`: S14-packet-validate failed for specs/sk-code/code-surfaces/006-frontend-upstream-proposals/002-tooling-fixes (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/code-surfaces/006-frontend-upstream-proposals/002-tooling-fixes` exit 1: ...tadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/code-surfaces/006-frontend-upstream-proposals/002-tooling-fixes: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-67** P0 judgment `specs/sk-code/code-surfaces/006-frontend-upstream-proposals/006-open-items-and-alignment`: S14-packet-validate failed for specs/sk-code/code-surfaces/006-frontend-upstream-proposals/006-open-items-and-alignment (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/code-surfaces/006-frontend-upstream-proposals/006-open-items-and-alignment` exit 1: ...: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/code-surfaces/006-frontend-upstream-proposals/006-open-items-and-alignment: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-68** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement` exit 1: ...graph-metadata.json: SOURCE_FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-69** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/008-round-two-recommendations/001-restraint-routing`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/008-round-two-recommendations/001-restraint-routing (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/008-round-two-recommen...` exit 1: ...urce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/008-round-two-recommendations/001-restraint-routing: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-70** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remedi...` exit 1: ...FINGERPRINT_MISMATCH: source_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-71** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/004-webflow-and-obsidian`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/004-webflow-and-obsidian (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remedi...` exit 1: ...rce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/004-webflow-and-obsidian: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-72** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/005-opencode-and-guards`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/005-opencode-and-guards (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remedi...` exit 1: ...urce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/005-opencode-and-guards: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-73** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/006-deep-loop-follow-ups`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/006-deep-loop-follow-ups (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remedi...` exit 1: ...rce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/010-round-three-remediation/006-deep-loop-follow-ups: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-74** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/003-hub-surface-precedence`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/003-hub-surface-precedence (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remedia...` exit 1: ...ce_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/003-hub-surface-precedence: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-75** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remedia...` exit 1: ...e_fingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/011-round-four-remediation/008-session-aware-tie-break: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-76** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/012-post-merge-deep-review`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/012-post-merge-deep-review (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/012-post-merge-deep-re...` exit 1: ...4117 characters (> 4000). Cut it in the order section 3 of sk-create-goal's references/budget-and-handoff.md gives, and never drop a criterion. FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/012-post-merge-deep-review: error rules SPEC_DOC_SUFFICIENCY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-77** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/009-pi-guard-classification`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/009-pi-guard-classification (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-...` exit 1: ...ngerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/013-root-cause-and-ux-research/009-pi-guard-classification: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **BAT-78** P0 judgment `specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research/003-unread-version-fields`: S14-packet-validate failed for specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research/003-unread-version-fields (exit 1).
  - Evidence: `node ../../../MEGA/Development/Skilled/.skilled/commands/assets/local-skilled-alignment/validate-packet.cjs specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux...` exit 1: ...ingerprint does not match a re-derive of the current source docs, the stored derived fields may be stale FAIL specs/sk-code/hub-architecture/003-sk-code-poinytail-based-refinement/014-skill-authoring-ux-research/003-unread-version-fields: error rules GENERATED_METADATA_INTEGRITY (validate.sh exit 2)
  - CI runs this command: changed-packet-validation.yml > changed-packets > Validate the packets this PR changed
- **X-S14-01** P0 judgment `specs/agents/002-orchestrate-external-cli-delegation/graph-metadata.json:219`: The battery reports 77 failing packet validations. All 76 generated-metadata failures are new against origin/main: each packet’s stored fingerprint matches a re-derive from its origin/main documents, while its source documents changed in this worktree and its generated metadata was not refreshed. The remaining failure is a 4,117-character goal that is byte-identical to origin/main. The battery als...
  - Evidence: `SPECKIT_DRAFT_AUTO_REPAIR=0 bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/agents/002-orchestrate-external-cli-delegation --strict --verbose` exit 2: ...son. Separate origin/main replay using the fingerprint projection: 76/76 stored fingerprints match; 76/76 source-document sets differ in the current worktree. The other S14 failure is the unchanged oversized goal. This read-only run also hit five unrelated temp-file errors in registry shell bridges.

### S15 CI parity

- **BAT-79** P0 judgment: S15-ci-contract-drift failed (exit 2).
  - Evidence: `node .skilled/skills/system-deep-loop/runtime/scripts/check-contract-drift.cjs` exit 2: ... class=STALE_SOURCE_DIGEST reason=source digest mismatch for .skilled/skills/system-deep-loop/deep-research/references/protocol/loop-protocol.md recordedSha256=380cfcda8f93d8b325ba54e2b3b06e7402d1054dc44fbc22622b3023a5ba5081 liveSha256=0b2d423a05809a8f048010e896e0bab3c2a4cc8e3e724782423efceac7e835f8
  - CI runs this command: deep-loop-runtime.yml > deep-loop-runtime > Refuse a stale compiled command contract before the full suite

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

### pre-existing (critic)

- **A-2** P1 judgment `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/004-system-cli-orchestration/harness/build-artifacts.cjs:169`: The canary fixture still declares expected actions, selection kinds, modes, and gold outcomes, but typedGold now serializes evaluateRoute results without checking them. If a prompt such as the opencode-single case starts returning the wrong action, the builder will produce a new gold artifact instead of failing, removing the independent regression check. Restore fixture-to-result assertions. [S1, A]
  - Evidence: `node -e 'const fs=require("node:fs");const base=".skilled/bin/lib/compiled-routing/009-parent-hub-rollout/004-system-cli-orchestration/";const s=fs.readFileSync(base+"harness/build-artifacts.cjs","utf...` exit 0: builder references expected fields: false fixture retains expected fields: true
  - Critic override: pre-existing, lane severity P1. origin/main’s canary fixture already has expectedAction and gold fields, while its builder has no references to expectedAction, expectedSelectionKind, expectedModes, or assertGoldExpectations.
- **C-S13-01** P1 judgment `.skilled/skills/system-cli-orchestration/cli-opencode/manual-testing-playbook/plugin-utilization/run-plugin-scenario.sh:13`: Case: an operator sets EVIDENCE_DIR to change the capture location or RUN_ALARM to change the timeout. The runner documents and reads both overrides, but neither .env.example nor ENV-REFERENCE.md lists them. Add both with their defaults and constraints. [S13, C]
  - Evidence: `printf 'DOCS\n'; rg -n 'EVIDENCE_DIR|RUN_ALARM' .env.example .skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md; code=$?; printf 'docs_rg_exit=%s\nSOURCE\n' "$code"; rg -n 'EVIDENCE_DIR|RUN_ALAR...` exit 0: ... $ALARM" >&2 54: */../*) echo "EVIDENCE_DIR must not contain ..: $EVID" >&2; exit 2 ;; 56: *) echo "EVIDENCE_DIR must be inside $ROOT: $EVID" >&2; exit 2 ;; 64: *) echo "EVIDENCE_DIR resolves outside $ROOT: $EVID" >&2; exit 2 ;; 70: *) echo "EVIDENCE_DIR resolves outside $ROOT: $EVID" >&2; exit 2 ;;
  - Critic override: pre-existing, lane severity P1. The origin/main runner is byte-identical and reads both overrides; origin/main .env.example and ENV-REFERENCE.md list neither.
- **S2-01** P1 judgment `.skilled/skills/system-cli-orchestration/SKILL.md:188`: A maintainer following this ALWAYS rule must add a transport-axis extension and transports[] entry, but the current registry says no transport-axis exists and all eight modes are workflow packets. Remove the obsolete transport-mode contract and align the escalation guidance with the current registry. [S2, B]
  - Evidence: `rg -n 'transport-axis|transport-mode signal|orderedBundle|expected_workflow_mode|cli-opencode' .skilled/skills/system-cli-orchestration/mode-registry.json .skilled/skills/system-cli-orchestration/hub-...` exit 0: mode-registry.json:8 says no transport-axis exists and lists all eight packets as workflow; SKILL.md:188 still requires a transport-axis and transports[] entry.
  - Critic override: pre-existing, lane severity P1. The origin/main hub registry already says the transport axis belongs to cli-jev in cli-classifier, while the hub SKILL.md already contains the transport-axis ALWAYS rule.
- **D-S8-02** P1 judgment `.skilled/skills/system-skilled-advisor/graph-metadata.json:71`: The probe “Remove the obsolete classifier skill from advisor routing so CLI delegation goes to the CLI orchestration hub” ranks system-cli-orchestration first (0.85) and system-skilled-advisor second (0.62). The advisor contract covers skill selection, Gate 2 routing and skill graph work, so this routing-maintenance request can be sent to a skill that does not own it. [S8, D]
  - Evidence: `printf '%s\n' 'Help me choose and invoke the right external CLI for a coding task, including its model and reasoning settings.' 'Remove the obsolete classifier skill from advisor routing so CLI delega...` exit 0: Probe 1 top1=mcp-code-mode (0.78); system-cli-orchestration second (0.70). Probe 2 top1=system-cli-orchestration (0.85); system-skilled-advisor second (0.62).
  - Critic override: pre-existing, lane severity P1. The origin/main scorer replay ranks cli-external-orchestration at 0.85 over system-skilled-advisor at 0.62, matching the current hub’s 0.85 over 0.62.
- **S4-01** P2 judgment `.skilled/skills/system-cli-orchestration/manual-testing-playbook/compiled-routing/ordered-bundle-cli-transport-compiled-routing.md:72`: The scenario’s source list says hub-router.json contains a transport-mode signal. The registry says the transport-axis does not exist, and the router defines its orderedBundle outcome as multiple explicitly requested executors. Update the source note to describe the current workflow routing fields. [S4, B]
  - Evidence: `rg -n 'transport-axis|transport-mode signal|orderedBundle|expected_workflow_mode|cli-opencode' .skilled/skills/system-cli-orchestration/mode-registry.json .skilled/skills/system-cli-orchestration/hub-...` exit 0: mode-registry.json:8 says no transport-axis exists; hub-router.json:19 defines orderedBundle as multiple explicitly requested executors; the scenario at line 72 names a transport-mode signal.
  - Critic override: pre-existing, lane severity P2. The origin/main playbook already names a transport-mode signal in hub-router.json; that router defines orderedBundle as multiple explicitly requested executors.

### reason unknown

- **A-1** P1 judgment `.skilled/commands/deep/assets/compiled/deep-review.contract.markdown:25`: The changed deep-loop source files are not reflected in the compiled deep-review and deep-research contracts. Their manifests retain old SHA-256 values, and the contract-drift check exits 2 on six stale digests. Regenerate both compiled contracts so CI can pass. [S15, A]
  - Evidence: `node .skilled/skills/system-deep-loop/runtime/scripts/check-contract-drift.cjs` exit 2: ... class=STALE_SOURCE_DIGEST reason=source digest mismatch for .skilled/skills/system-deep-loop/deep-research/references/protocol/loop-protocol.md recordedSha256=380cfcda8f93d8b325ba54e2b3b06e7402d1054dc44fbc22622b3023a5ba5081 liveSha256=0b2d423a05809a8f048010e896e0bab3c2a4cc8e3e724782423efceac7e835f8

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Env tokens

2 variables read in changed code, 2 not in .env.example.

## Probes

| Probe | Expected | Top-1 | Status |
|---|---|---|---|
| P01 | system-cli-orchestration | - | fail |
| P02 | system-skilled-advisor | - | fail |

## Probes awaiting the critic

None.

## Files no lane reviewed

- `[object Object]`

