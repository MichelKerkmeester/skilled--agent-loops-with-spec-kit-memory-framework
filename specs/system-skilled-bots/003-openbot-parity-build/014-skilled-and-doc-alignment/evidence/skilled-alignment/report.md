# Alignment report: .skilled

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: path, file set full-diff
- Target: `.skilled`, base `b04f9f9718e`
- Commits: `b04f9f9718edb971dbf4f5673221c536114a265f` to `2500a887047609ce88afd215f8043aaf16637e56`, 36 first-parent commits
- Files: 371, of which 81 uncommitted or untracked
- Owners: 14
- Findings: 28 (P0 0, P1 8, P2 20), 10 literal, 0 inferred, 5 outside the scope; 1 more overturned by the critic and not counted
- Open findings: 18 (7 handed off, 3 rebutted)
- Lanes: A, B, C, D
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| S1 | Code aligns with sk-code | yes | 90 | 3 |
| S2 | Skill docs match sk-create-skill | yes | 190 | 7 |
| S3 | Feature catalog entries | yes | 278 | 1 |
| S4 | Playbooks match sk-create-manual-testing-playbook | yes | 278 | 2 |
| S5 | READMEs match sk-create-readme, root included | yes | 371 | 3 |
| S6 | Changelogs updated or created | yes | 292 | 1 |
| S7 | Skill routing is right | yes | 13 | 6 |
| S8 | Skill integrated in system-skill-advisor | yes | 13 | 1 |
| S9 | Commands aligned | yes | 15 | 3 |
| S10 | Agents aligned | no | 0 | 1 |
| S11 | Runtime mirrors | yes | 17 | 7 |
| S12 | AGENTS.md and repo rules | no | 0 | 2 |
| S13 | Env docs list every operator-settable variable | yes | 90 | 1 |
| S14 | Spec packets validate (changed-packet-validation replay) | no | 0 | 1 |
| S15 | CI parity | yes | 0 | 21 |
| S16 | Overlay folder matches its manifest and README contract | no | 0 | 2 |

## Battery

pass 204, fail 0, cannot run 0, not applicable 2

Grading: P0 when a CI step in a workflow that fires for the scope runs the same command; P1 for a skill package gate; P2 otherwise.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P2 | no | `S1-quality-gate` | 0 | 1693 |
| pass | P0 | yes | `S1-comment-hygiene` | 0 | 847 |
| not_applicable | P2 | no | `S1-package-check` | - | 0 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc` | 0 | 1381 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-deep-loop` | 0 | 653 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skill-advisor` | 0 | 264 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots` | 0 | 412 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-author` | 0 | 113 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-run` | 0 | 118 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-schedule` | 0 | 109 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-status` | 0 | 114 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-spec-kit` | 0 | 947 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc` | 0 | 34 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-deep-loop` | 0 | 34 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skill-advisor` | 0 | 38 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots` | 0 | 55 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-author` | 0 | 94 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-run` | 0 | 93 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-schedule` | 0 | 89 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-status` | 0 | 82 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-spec-kit` | 0 | 44 |
| pass | P0 | yes | `S2-skill-root-metadata` | 0 | 5263 |
| pass | P0 | yes | `S2-skill-derived-freshness` | 0 | 29 |
| pass | P0 | yes | `S2-leaf-manifest-freshness` | 0 | 5258 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-doc` | 0 | 108 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-deep-loop` | 0 | 109 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skill-advisor` | 0 | 74 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skilled-bots` | 0 | 70 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-spec-kit` | 0 | 97 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md` | 0 | 197 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/source.md` | 0 | 195 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/README.md` | 0 | 201 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/README.md` | 0 | 197 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/ROUTER.md` | 0 | 198 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/SKILL.md` | 0 | 195 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 0 | 196 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/README.md` | 0 | 190 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/source.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/README.md` | 0 | 195 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-author/README.md` | 0 | 205 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md` | 0 | 224 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/README.md` | 0 | 237 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/ROUTER.md` | 0 | 221 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/SKILL.md` | 0 | 212 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/approval-ladder.md` | 0 | 209 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/messaging-channels.md` | 0 | 205 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md` | 0 | 201 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-schedule/references/schedule-lifecycle.md` | 0 | 188 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/README.md` | 0 | 189 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/ROUTER.md` | 0 | 184 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/SKILL.md` | 0 | 176 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/references/status-and-inbox.md` | 0 | 174 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md` | 0 | 180 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md` | 0 | 174 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/apps/per-bot-apps.md` | 0 | 167 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/conversations/bot-conversations.md` | 0 | 171 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md` | 0 | 176 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/definition/definition-checker.md` | 0 | 178 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` | 0 | 198 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/memory/bot-memory.md` | 0 | 193 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/messaging-channels.md` | 0 | 198 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-answer.md` | 0 | 190 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-items.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/run-delivery.md` | 0 | 178 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md` | 0 | 186 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/runs/executor-posture-and-secret-guard.md` | 0 | 171 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/skills/bot-skills.md` | 0 | 172 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/status/status-and-inbox-report.md` | 0 | 186 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md` | 0 | 207 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/working-place/working-place-line.md` | 0 | 199 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md` | 0 | 1388 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md` | 0 | 2468 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/inbox-json-item-fields.md` | 0 | 734 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md` | 0 | 3004 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-unknown-server.md` | 0 | 1146 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/channels/queue-unknown-not-retried.md` | 0 | 3211 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/at-bot-routing.md` | 0 | 1316 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md` | 0 | 2167 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-non-approver.md` | 0 | 2585 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md` | 0 | 1590 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md` | 0 | 2772 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/memory-proposal-confirm.md` | 0 | 2256 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/park-answer-scope-once.md` | 0 | 2362 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/scope-deny-and-unsupported.md` | 0 | 1548 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/skill-proposal-review.md` | 0 | 2347 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/answer-resumes-parked-run.md` | 0 | 161 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/needs-you-park-and-hold.md` | 0 | 159 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | 0 | 186 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-block-injected.md` | 0 | 2380 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-bound-refuses.md` | 0 | 982 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/remember-appends-and-lists.md` | 0 | 2370 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/cron-start-fires-at-computed-slot.md` | 0 | 1311 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/fatigue-after-ten-failures.md` | 0 | 695 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/floor-fifteen-minutes.md` | 0 | 730 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/routine-block-renders.md` | 0 | 1767 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/until-outcome-completes.md` | 0 | 724 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md` | 0 | 174 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-list-injects-body.md` | 0 | 2133 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-over-budget.md` | 0 | 2470 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md` | 0 | 169 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-stale-and-rebuild.md` | 0 | 168 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md` | 0 | 1387 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/inbox-pane-answers.md` | 0 | 1848 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md` | 0 | 1356 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md` | 0 | 2365 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-reaches-child.md` | 0 | 1749 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-set-and-list.md` | 0 | 1053 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md` | 0 | 1933 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/working-place-line.md` | 0 | 2392 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/README.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/lib/README.md` | 0 | 174 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/tests/README.md` | 0 | 169 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/README.md` | 0 | 172 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/README.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/digest/BOT.md` | 0 | 55 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/nightly-report/BOT.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/plain/BOT.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md` | 0 | 49 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/nightly-digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/nightly-digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/nightly-digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/nightly-digest/BOT.md` | 0 | 52 |
| pass | P0 | yes | `S3-catalog-package` | 0 | 1379 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-doc` | 0 | 49 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-deep-loop` | 0 | 51 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skill-advisor` | 0 | 81 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skilled-bots` | 0 | 117 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-spec-kit` | 0 | 214 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/sk-doc` | 0 | 37 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-deep-loop` | 0 | 34 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-skilled-bots` | 0 | 36 |
| pass | P2 | no | `S5-audit-readmes` | 0 | 49989 |
| pass | P2 | no | `S5-derived-counts` | 0 | 192 |
| pass | P2 | no | `S5-readme-references` | 0 | 1748 |
| pass | P2 | no | `S6-release-coverage` | 0 | 36 |
| pass | P0 | yes | `S7-skill-graph-freshness` | 0 | 29 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/system-skilled-bots` | 0 | 207 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/system-skilled-bots` | 0 | 25 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/system-skilled-bots` | 0 | 6873 |
| pass | P0 | yes | `S7-compiled-route-guard` | 0 | 91 |
| pass | P0 | yes | `S7-compiled-route-admission` | 0 | 193 |
| pass | P2 | no | `S8-advisor-status` | 0 | 133 |
| pass | P0 | yes | `S9-command-catalog` | 0 | 38 |
| pass | P2 | no | `S9-command-references` | 0 | 57 |
| pass | P2 | no | `S9-doctor-routes` | 0 | 339 |
| pass | P0 | yes | `S11-runtime-mirrors` | 0 | 288 |
| pass | P0 | yes | `S11-codex-agents` | 0 | 38 |
| pass | P0 | yes | `S11-codex-prompts` | 0 | 31 |
| pass | P0 | yes | `S11-pi-agents` | 0 | 36 |
| pass | P0 | yes | `S11-pi-prompts` | 0 | 32 |
| pass | P0 | yes | `S11-hook-registrations` | 0 | 32 |
| pass | P2 | no | `S11-codex-hooks-install` | 0 | 53 |
| pass | P2 | no | `S13-env-tokens` | 0 | 193 |
| not_applicable | P2 | no | `S15-workflow-shape` | - | 0 |
| pass | P2 | no | `S15-workflow-select` | 0 | 0 |
| pass | P2 | no | `S15-ci-report` | 0 | 104 |
| pass | P0 | yes | `S15-ci-contract-drift` | 0 | 42 |
| pass | P0 | yes | `S15-ci-divergence-ratchet` | 0 | 5992 |
| pass | P0 | yes | `S15-ci-routing-drift-guard` | 0 | 1056 |
| pass | P0 | yes | `S15-ci-deep-loop-admission` | 0 | 44 |
| pass | P0 | yes | `S15-ci-skill-graph-compiler` | 0 | 41 |
| pass | P0 | yes | `S15-ci-router-intent-signals` | 0 | 28 |
| pass | P0 | yes | `S15-ci-no-spec-imports` | 0 | 42 |
| pass | P0 | yes | `S15-ci-message-contract` | 0 | 1664 |
| pass | P0 | yes | `S15-ci-gate-inputs` | 0 | 698 |
| pass | P0 | yes | `S15-ci-rule-canary` | 0 | 40 |
| pass | P0 | yes | `S15-ci-prompt-card-sync` | 0 | 272 |
| pass | P0 | yes | `S15-ci-skill-doc-frontmatter` | 0 | 56 |
| pass | P0 | yes | `S15-ci-markdown-links` | 0 | 1217 |
| pass | P0 | yes | `S15-ci-dispatch-rules` | 0 | 3628 |
| pass | P0 | yes | `S15-ci-command-tree-parity` | 0 | 273 |
| pass | P0 | yes | `S15-ci-playbook-operator-contract` | 0 | 1393 |
| pass | P0 | yes | `S15-ci-catalog-fixtures` | 0 | 392 |
| pass | P0 | yes | `S15-ci-agent-mirror-sync` | 0 | 96 |

## Checks that could not run

None.

## CI workflows this scope triggers

- `advisory-checks.yml`: push: no path filter
- `agent-mirror-sync.yml`: pull_request: paths match .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json
- `bots-runtime.yml`: pull_request: paths match .skilled/bin/bots.cjs
- `changed-packet-validation.yml`: push: no path filter
- `command-tree-parity.yml`: pull_request: paths match .skilled/commands/README.txt
- `comment-hygiene.yml`: pull_request: no path filter
- `deep-loop-runtime.yml`: pull_request: paths match .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md
- `dependabot-auto-merge.yml`: pull_request: no path filter
- `dispatch-enforcement-guard.yml`: pull_request: no path filter
- `gate-inputs.yml`: push: no path filter
- `hook-vitest-suites.yml`: pull_request: no path filter
- `markdown-link-integrity.yml`: pull_request: paths match .skilled/commands/README.txt
- `message-contract.yml`: push: no path filter
- `naming-standard-guard.yml`: pull_request: no path filter
- `opencode-plugin-tests.yml`: pull_request: paths match .skilled/bin/bots.cjs
- `playbook-operator-contract.yml`: pull_request: no path filter
- `prompt-card-sync.yml`: pull_request: no path filter
- `routing-registry-drift.yml`: push: paths match .skilled/skills/system-skill-advisor/runtime/scripts/skill-graph.json
- `rule-canary-sync.yml`: pull_request: no path filter
- `runtime-no-spec-import.yml`: push: paths match .skilled/bin/bots.cjs
- `sk-doc-rename-harness.yml`: pull_request: paths match .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json
- `sk-doc-script-tests-filtered.yml`: pull_request: paths match .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json
- `sk-doc-script-tests.yml`: pull_request: no path filter
- `skill-advisor-stress.yml`: pull_request: paths match .skilled/skills/system-skill-advisor/runtime/scripts/skill-graph.json
- `skill-doc-frontmatter.yml`: pull_request: paths match .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md
- `spec-kit-check.yml`: push: paths match .skilled/commands/README.txt
- `trigger-index-rebuild.yml`: push: no path filter

## Findings by surface

### S1 Code aligns with sk-code

- **F1** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:9`: The module header carries an ephemeral phase reference ("in this phase") that the same change set removed from the identical sentence in .skilled/bin/bots.cjs:124. AGENTS.md Comment Hygiene is a hard block on ephemeral artifact labels in code comments, and the durable WHY ("because no store supplies a rule, an auto-review switch or an extra-vigilant switch") already precedes it, so the phrase adds... [handed off]
  - Disposition: a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it
  - Evidence: `git -c core.fsmonitor=false diff HEAD -- .skilled/bin/bots.cjs | grep rungs` exit 0: - 'rungs 2 to 4 are not implemented in this phase, because no store supplies them.', + 'rungs 2 to 4 are not implemented, because no store supplies them.',
- **F2** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32`: Second site of the same class as F1, in the same file: the NOT_IMPLEMENTED_RUNGS doc comment says the rungs are "not implemented in this phase". The durable reason ("The rungs no store supplies") is already the sentence, so the phase reference is redundant and goes stale the moment a rule store lands. [handed off]
  - Disposition: a phase label in a code comment of approval-ladder.ts is code, so 015 fixes it
  - Evidence: `grep -rn "in this phase" .skilled/skills/system-skilled-bots/runtime/lib .skilled/skills/system-skilled-bots/runtime/tests` exit 0: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:9:// switch. Rungs 2 to 4 are not implemented in this phase and this module never .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32:/** The rungs no store supplies, so they are not implemented in this phase. */
- **F3** P2 literal `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:759`: The payload-table comment names two ephemeral artifacts ("another packet", "this phase") where the durable reason is that this runtime does not print the key. Both labels go stale on the next renumber, and the same change set removed the identical phrase from .skilled/bin/bots.cjs:124. [handed off]
  - Disposition: a phase label in a test comment of cli-run.vitest.ts is test code, so 015 fixes it
  - Evidence: `grep -rn "in this phase" .skilled/skills/system-skilled-bots/runtime/lib .skilled/skills/system-skilled-bots/runtime/tests` exit 0: .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:759:// this phase does not produce it.
- **F4** P2 judgment `.skilled/bin/bots.cjs:253`: The user-facing refusal for --scope always|conversation still says "no rule store lands in this phase", while the USAGE text for the same refusal was cleaned to "because no rule store lands" in this change set. The two describe one refusal in two phrasings, and the message carries a phase reference that goes stale when a rule store lands. Three assertions pin the stale wording (cli-run.vitest.ts:5... [handed off]
  - Disposition: the grant-scope refusal message in bots.cjs is code that three test assertions pin, so 015 changes the message and its tests together
  - Evidence: `grep -rn "in this phase" .skilled/bin/bots.cjs` exit 0: .skilled/bin/bots.cjs:253: if (UNSUPPORTED_SCOPES.has(options.scope)) return { message: 'grant-scope-unsupported: no rule store lands in this phase' };
- **F5** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:720`: The reply-table doc says "M07 takes the 1-based choice number or the word NO", but settle() passes 'YES' as well (channel-approval.ts:466 documents "the word YES or NO"). The two doc comments contradict each other and the reply table's is the wrong one, so a reader of REPLIES cannot tell that a yes/no prompt sends YES. [handed off]
  - Disposition: the REPLIES doc comment in channel.ts is code, so 015 fixes it
  - Evidence: `grep -n "M07 takes the 1-based choice number" .skilled/skills/system-skilled-bots/runtime/lib/channel.ts; grep -n "The choice number or the word YES or NO" .skilled/skills/system-skilled-bots/runtime/...` exit 0: 720: * check. M07 takes the 1-based choice number or the word NO. M12 counts down 466: * @param label - The choice number or the word YES or NO, as M07 prints it.
- **F6** P2 literal `.skilled/bin/bots.cjs:1627`: The echo-off prompt guards Ctrl-C and Ctrl-D only while the buffer is empty. With characters already typed the guard is false, so the control byte falls through to bytes.push(byte) and is stored inside the secret; normalizeSecretValue trims whitespace only, so 0x03 survives into the value the vault keeps. The operator sees "secret stored" and the credential then fails at use. The tty prompt path h... [handed off]
  - Disposition: the echo-off prompt in bots.cjs stores a Ctrl-C or Ctrl-D byte typed after other characters, which is a code defect, so 015 fixes it
  - Evidence: `sed -n '1627,1631p' .skilled/bin/bots.cjs; grep -c isTTY .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts` exit 0: if ((byte === 0x03 || byte === 0x04) && bytes.length === 0) { stopped = true; break; } bytes.push(byte); tty-tests=0

### S2 Skill docs match sk-create-skill

- **B-01** P1 judgment `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1`: The committed trigger index and its three sidecars are stale against the corpus, so 14 documents are missing from the retrieval path, 10 of them the new feature-catalog entries this phase adds plus the new bots-status/references/terminal-screen.md. system-spec-kit/SKILL.md:150 states the committed artifact answers Gate 1 on a fresh clone, and retrieval/README.md:81 states corpus-manifest.json, gen... [rebutted]
  - Disposition: the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it, so the finding is outside the phase scope
  - Evidence: `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs --check` exit 1: ...re-catalog/vault/secret-vault.md stale .skilled/skills/system-skilled-bots/feature-catalog/working-place/working-place-line.md note: manifest hash differs (index efeaf25ba83358dab91818ca9350371a611f172e6d19b466a96a579d12dc1e61, corpus 2934bf481540a63b875f90a805c36812bd27cbe92daa10e0a292ee280eda9f52)
- **B-04** P2 literal `.skilled/skills/system-skilled-bots/scripts/fixtures/README.md:91`: The FIXTURE MAP table lists 33 of the 34 fixture folders: it names routine-clean/ and skills-clean/ as 'none, it passes' but omits clean/, the folder the other 33 are copies of and the one the section's own prose describes. A reader using the table as the folder inventory misses the base fixture.
  - Evidence: `cd .skilled/skills/system-skilled-bots/scripts/fixtures && ls -d */ | sed 's#/##' | sort > /tmp/a && rg -o '^\| `([a-z0-9-]+)/`' README.md | sed 's/.*`\(.*\)\/`/\1/' | sort > /tmp/b && diff /tmp/a /tm...` exit 1: 3d2 < clean

### S3 Feature catalog entries

- **B-05** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:544`: The VAULT summary names bots secret set and bots secret list but not bots secret forget, while the shipped CLI has all three (bots.cjs secret verb group) and the vault/secret-vault.md entry this summary points at documents forget. A reader of the catalog summary alone believes the vault has no removal path.
  - Evidence: `rg -n 'forget' .skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md .skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` exit 0: ... forget of the same name exits 0 and reads `was not held`. .skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md:38:| `.skilled/bin/bots.cjs` | Handler | The `secret` verb group: set, list and forget, the stdin reader and the child-write refusal | (no match in feature-catalog.md)
- **E-02** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md:32`: The installer gained the --full-access grant in this scope and no feature-catalog entry describes it: rg over feature-catalog/ for "full-access|full access|danger-full-access" returns nothing, while installer.ts carries fullAccess at :223, :251, :267, :603, :764, :780-785, :909, :937, :966-967 and :1133. The grant is the only way a definition danger-full-access sandbox is honored; without it the i...
  - Evidence: `rg -n "full-access|full access|danger-full-access" .skilled/skills/system-skilled-bots/feature-catalog/` exit 1: 

### S4 Playbooks match sk-create-manual-testing-playbook

- **B-03** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:20`: The root index says the 8 hub-routing scenarios carry routing gold so the admission check replays every prompt, and that the 50 runtime scenarios are the operator set. The package validator's own census reads operator=52 routing_gold_excluded=6, because BOT-007 and BOT-008 carry expected_leaf_resources: [] and so fail the routing-gold signature that sk-create-manual-testing-playbook/SKILL.md:120 d...
  - Evidence: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package .skilled/skills/system-skilled-bots/manual-testing-playbook` exit 0: PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0
- **E-04** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md:39`: No scenario in the 58 covers the --full-access grant: rg over manual-testing-playbook/ for "full-access|full access|danger-full-access" returns nothing, and the schedule-lifecycle category holds two scenarios (this one and pause-and-disable-switches.md) and neither exercises it. The grant is the one operator act that decides whether a bot danger-full-access sandbox is honored or capped to workspac... [rebutted]
  - Disposition: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase
  - Evidence: `rg -n "full-access|full access|danger-full-access" .skilled/skills/system-skilled-bots/manual-testing-playbook/` exit 1: 

### S5 READMEs match sk-create-readme, root included

- **C-2** P2 literal `.skilled/skills/system-skilled-bots/scripts/fixtures/README.md:3`: The frontmatter description claims 'One clean bots folder' while the folder set holds three clean folders (clean, routine-clean, skills-clean). The same file's body at line 17 says 'The set of folders must equal `clean`, `routine-clean` and `skills-clean` plus one folder per hard invariant', and the sibling scripts/README.md line 27 says 'Three clean bots folders plus one folder per hard invariant...
  - Evidence: `ls -d .skilled/skills/system-skilled-bots/scripts/fixtures/*/ | sed 's|.*fixtures/||;s|/||' | rg -c '^(clean|routine-clean|skills-clean)$'` exit 0: 3
- **E-01** P2 judgment `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`: The overview says the folder holds "32 flat modules" and the FILES table lists 48, while the folder holds 50 modules (51 .ts files, one of them the better-sqlite3 type shim). Two modules this scope adds are absent from the table entirely: apps.ts and contract.ts. Both are named by feature-catalog entries (apps/per-bot-apps.md:38 calls apps.ts the config reader, the name resolver, the filtered writ... [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview count and the missing apps.ts and contract.ts rows
  - Evidence: `node -e "compare readdirSync(runtime/lib).filter(.ts) against the ^| `name.ts` rows of runtime/lib/README.md"` exit 0: files 51 listed 48 MISSING from README: [ apps.ts, better-sqlite3.d.ts, contract.ts ] LISTED but no file: []
- **E-03** P2 judgment `.skilled/skills/system-skilled-bots/bots-schedule/README.md:33`: The VERBS block presents a closed six-verb list ("bots schedule install <id> --repo <path>" and five more) and SKILL.md:50 repeats the same closed list in step 2, and neither names --full-access, which this scope adds. The flag is documented in the command layer (.skilled/commands/bots/schedule.md:3 and :15, plus both schedule assets and the presentation file) and in references/schedule-lifecycle....
  - Evidence: `rg -n "full-access|full access" .skilled/skills/system-skilled-bots/bots-schedule/` exit 0: references/schedule-lifecycle.md:37 references/schedule-lifecycle.md:54 (no match in README.md, SKILL.md or ROUTER.md)

### S7 Skill routing is right

- **D-02** P1 literal `.skilled/skills/system-skilled-bots/bots-status/ROUTER.md:74`: The status packet's stage-two router declares `what did the bots do today`, while the hub declares `what did the bots do` (hub-router.json:71, ROUTER.md:54, graph-metadata.json:112 and :302). A request the hub's own contract allows therefore hits stage one and falls to UNKNOWN_FALLBACK at stage two, so the packet asks for disambiguation on a request the hub already resolved. skill-hub-routing.md s...
  - Evidence: `rg -n 'what did the bots do' .skilled/skills/system-skilled-bots/bots-status/ROUTER.md .skilled/skills/system-skilled-bots/hub-router.json` exit 0: ...what did the bots do today ... .skilled/skills/system-skilled-bots/bots-status/ROUTER.md:74: "ACTIVITY": {"weight": 4, "keywords": [..., "what did the bots do today", ...]} replay of bots-status/ROUTER.md INTENT_SIGNALS: what did the bots do -> UNKNOWN_FALLBACK what did the bots do today -> ACTIVITY
- **D-04** P2 literal `.skilled/skills/system-skilled-bots/ROUTER.md:105`: ROUTER.md tells the reader the hub ships without a compiled activation manifest and returns the legacy sentinel until it is activated. The manifest exists with servingAuthority `compiled`, compiled-route-guard.cjs reports the hub `fresh`, and compiled-route.cjs returns `route` decisions. The sibling hub mcp-browser-use/ROUTER.md:110 carries the correct wording. Following the stale sentence sends t...
  - Evidence: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "bots status"` exit 0: {"hubId":"system-skilled-bots","action":"route","selectionKind":"single","targets":[{"backendKind":"bots-cli","packetId":"bots-status","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"status"}],"generation":1}
- **D-05** P2 judgment `.skilled/skills/system-skilled-bots/ROUTER.md:109`: A vault request reaches the hub and defers, but UNKNOWN_FALLBACK_CHECKLIST offers only four bot outcomes and no vault path, while README.md:47 says the operator runs `bots secret set`, `bots secret list` and `bots secret forget` directly because no mode or command runs them. 'store a secret for the bot' returns the hub with action `defer` and a checklist that names no vault step, so the operator i...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"store a secret for the bot"}' --format json` exit 0: "skillId": "system-skilled-bots", "score": 0.20453, "confidence": 0.82, "compiledRoute": {"action": "defer", "targets": []}

### S8 Skill integrated in system-skill-advisor

- **D-01** P1 judgment `.skilled/skills/system-skilled-bots/graph-metadata.json:44`: Four of the eleven new features have no operator-request vocabulary, so a probe prompt with a verb routes nowhere at stage one. `bots activity` (001), `bots routines` (002), the run path and branch a status row carries (004) and the per-bot `apps` field (007) are declared only as bare topic phrases or not at all. The explicit lane matches a declared phrase only when it appears contiguously (explic...
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/run-probes.cjs --probes <scratch>/probes.json` exit 1: fail P01 want=system-skilled-bots/status got=- fail P02 want=system-skilled-bots/status got=- fail P04 want=system-skilled-bots/status got=- fail P07 want=system-skilled-bots/author got=- STATUS=FINDINGS run-probes: pass=11 fail=4 cannot_run=0
- **PRB-01** P1 judgment: Probe P01 "show me what every bot is doing right now" expected system-skilled-bots/status; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"show me what every bot is doing right now"}' --format json` exit 0: top-1 was nothing
- **PRB-02** P1 judgment: Probe P02 "list the routine bots with their failure streak" expected system-skilled-bots/status; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"list the routine bots with their failure streak"}' --format json` exit 0: top-1 was nothing
- **PRB-03** P1 judgment: Probe P04 "show me where the bot ran and on which branch" expected system-skilled-bots/status; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"show me where the bot ran and on which branch"}' --format json` exit 0: top-1 was nothing
- **PRB-04** P1 judgment: Probe P07 "declare the apps a bot may reach" expected system-skilled-bots/author; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"declare the apps a bot may reach"}' --format json` exit 0: top-1 was nothing

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

### unchanged in range

- **D-03** P1 judgment `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json:66`: `command-metadata.json` was updated for `/bots:run` and `/bots:status` (new descriptions, argument hints and ownedSignals) but the generated command bridges were never regenerated, so the live bridge still describes the pre-014 workflow. `/bots:run` carries 3 of its 7 ownedSignals and `/bots:status` 3 of its 5, and the bridge is loaded at runtime (projection.ts:1310), so 'remember for the bot' sco... [S9, D]
  - Evidence: `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exit 1: { "status": "stale", "counts": { "commandMetadata": 31, "doctorRoutes": 36, "generated": 67, "typescriptActive": 51, "pythonActive": 57 }, "changed": [ ".skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json" ] }
- **C-3** P2 judgment `.env.example:277`: NO_COLOR is added to .env.example but is absent from ENV-REFERENCE.md, while the sibling bots variable SYSTEM_BOTS_ENQUEUE_DISABLED is carried by both (.env.example:263 and ENV-REFERENCE.md:100). NO_COLOR is operator-settable, not internal: bots.cjs:1945 reads it and passes --mono, and .env.example documents it as an operator switch. The S13 lens requires the two docs to agree, and the spec-kit dr... [S13, C]
  - Evidence: `rg -n 'NO_COLOR' .skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` exit 1: 
- **C-4** P2 judgment `.env.example:276`: The new subsection label uses box-drawing dashes ('# ── Terminal display ──') where the doctor-env contract parses a subsection only from '# --- <label> ---' (.skilled/commands/doctor/assets/doctor-env.yaml:47). So /doctor:env list files NO_COLOR under the section heading '8. HOOK KILL-SWITCHES (default enabled, session handover only on Claude Code, user-hook sync off, set truthy to DISABLE)', a h... [S13, C]
  - Evidence: `rg -n '^# ── ' .env.example` exit 0: 266:# ── Dotenv guard fingerprint key (unset by default) ── 276:# ── Terminal display ──
- **C-5** P2 judgment `README.md:299`: The scope adds the working place line: a prompt line naming the directory and branch a run works in, plus 'branch <name>' and 'worktree <path>' on a bots status row and lastRun.branch / lastRun.worktreePath in --json. It has its own feature-catalog entry (feature-catalog/working-place/working-place-line.md) and is documented in bots-status/references/status-and-inbox.md:54, but neither the root RE... [S5, C]
  - Evidence: `rg -n 'working place|working-place' README.md .skilled/skills/system-skilled-bots/README.md` exit 1: 
- **C-1** P2 judgment `.skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md:1`: The skill's changelog still holds only the v1.0.0.0 hub-wiring entry while the scope shipped ten user-visible capabilities (terminal screen, activity report, routines, shared and per-bot memory, vault, per-bot apps, per-bot skills, skill proposals, conversations, messaging channels). The newest root release note names none of them either, so no release-level document tells a reader what shipped. T... [rebutted] [S6, C]
  - Disposition: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
  - Evidence: `ls .skilled/skills/system-skilled-bots/changelog/` exit 0: v1.0.0.0.md

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### duplicate

- **B-02** P2 judgment `.skilled/skills/system-skilled-bots/bots-status/ROUTER.md:74`: The hub router advertises the status phrase 'what did the bots do' but the status packet's ACTIVITY intent only fires on 'what did the bots do today', so that prompt reaches the status packet and then matches no packet intent, returning UNKNOWN_FALLBACK instead of the activity rows. The hub and packet vocabularies were edited in the same change and were not reconciled on this phrase. [S2, B]
  - Evidence: `node -e 'const h=require("./.skilled/skills/system-skilled-bots/hub-router.json");console.log(JSON.stringify(h.vocabularyClasses["status-aliases"].keywords.filter(k=>k.includes("did the bots"))))' && ...` exit 0: ["what did the bots do"] 74: "ACTIVITY": {"weight": 4, "keywords": ["bots activity", "bot activity", "bot activity feed", "what the bot did", "what is every bot doing", "what did the bots do today", "~bot doing"]},
  - Critic override: duplicate, lane severity P2. Same defect as D-02. The hub declares "what did the bots do" (hub-router.json:71, ROUTER.md:54, graph-metadata.json:112 and :302) while bots-status/ROUTER.md:74 declares "what did the bots do today", so a hub-allowed request falls to UNKNOWN_FALLBACK at stage two. D-02 records it with the stage-two replay ("what did the bots do -> UNKNOWN_FALLBACK", "what did the bots do today -> ACTIVITY") and th...

## Env tokens

2 variables read in changed code, 0 not in .env.example.

## Probes

| Probe | Expected | Top-1 | Status |
|---|---|---|---|
| P01 | system-skilled-bots/status | - | fail |
| P02 | system-skilled-bots/status | - | fail |
| P03 | system-skilled-bots/status | system-skilled-bots/status | pass |
| P04 | system-skilled-bots/status | - | fail |
| P05 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P06 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P07 | system-skilled-bots/author | - | fail |
| P08 | system-skilled-bots | system-skilled-bots | pass |
| P09 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P10 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P11 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P12 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P13 | system-skilled-bots/schedule | system-skilled-bots/schedule | pass |
| P14 | system-skilled-bots/author | system-skilled-bots/author | pass |
| P15 | system-skilled-bots/status | system-skilled-bots/status | pass |

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/crates/bots-tui/Cargo.lock`
- `.skilled/crates/bots-tui/design/architecture.md`
- `.skilled/crates/bots-tui/design/component-inventory.md`
- `.skilled/crates/bots-tui/design/contracts.md`
- `.skilled/crates/bots-tui/design/glyph-table.md`
- `.skilled/crates/bots-tui/design/key-map.md`
- `.skilled/crates/bots-tui/design/mockups.md`
- `.skilled/crates/bots-tui/src/app.rs`
- `.skilled/crates/bots-tui/src/data.rs`
- `.skilled/crates/bots-tui/src/event.rs`
- `.skilled/crates/bots-tui/src/lib.rs`
- `.skilled/crates/bots-tui/src/main.rs`
- `.skilled/crates/bots-tui/src/model.rs`
- `.skilled/crates/bots-tui/src/terminal.rs`
- `.skilled/crates/bots-tui/src/view/banner.rs`
- `.skilled/crates/bots-tui/src/view/footer.rs`
- `.skilled/crates/bots-tui/src/view/header.rs`
- `.skilled/crates/bots-tui/src/view/overlay.rs`
- `.skilled/crates/bots-tui/src/view/panes.rs`
- `.skilled/crates/bots-tui/src/view/tabs.rs`
- `.skilled/crates/bots-tui/tests/answer_flow.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/lock.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/no_write.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/quit.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/refusal.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/support.rs`
- `.skilled/crates/bots-tui/tests/answer_flow/writes.rs`
- `.skilled/crates/bots-tui/tests/chat.rs`
- `.skilled/crates/bots-tui/tests/chat/flow.rs`
- `.skilled/crates/bots-tui/tests/chat/snapshot.rs`
- `.skilled/crates/bots-tui/tests/chat/support.rs`
- `.skilled/crates/bots-tui/tests/cli_client.rs`
- `.skilled/crates/bots-tui/tests/common/fixture.rs`
- `.skilled/crates/bots-tui/tests/common/mod.rs`
- `.skilled/crates/bots-tui/tests/end_to_end.rs`
- `.skilled/crates/bots-tui/tests/fixtures/bots`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/activity.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-empty.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-failed.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-parked.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-redacted.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-reply.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-sending.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-transcript.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/chat-unanswered.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/inbox.grant.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/inbox.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/routines.json`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/status.json`
- `.skilled/crates/bots-tui/tests/panes.rs`
- `.skilled/crates/bots-tui/tests/panes/activity.rs`
- `.skilled/crates/bots-tui/tests/panes/budget.rs`
- `.skilled/crates/bots-tui/tests/panes/chat.rs`
- `.skilled/crates/bots-tui/tests/panes/clip.rs`
- `.skilled/crates/bots-tui/tests/panes/inbox.rs`
- `.skilled/crates/bots-tui/tests/panes/markers.rs`
- `.skilled/crates/bots-tui/tests/panes/reorder.rs`
- `.skilled/crates/bots-tui/tests/panes/routines.rs`
- `.skilled/crates/bots-tui/tests/panes/sanitize.rs`
- `.skilled/crates/bots-tui/tests/panes/snapshot.rs`
- `.skilled/crates/bots-tui/tests/panes/states.rs`
- `.skilled/crates/bots-tui/tests/panes/support.rs`
- `.skilled/crates/bots-tui/tests/panes/wide.rs`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs`
- `.skilled/crates/bots-tui/tests/render_keys.rs`
- `.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/results.csv`
- `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-26--manual-testing-playbook--openbot-parity/README.md`
- `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-26--manual-testing-playbook--openbot-parity/results.csv`
- `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-26--manual-testing-playbook--openbot-parity/source.md`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-events.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-rate-limited.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-send-result.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/signal-unregistered.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-auth-test.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-channel-not-found.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-connections-open.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-frames.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-invalid-auth.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-post-message.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/slack-ratelimited.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-answer-callback.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-bad-request.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-conflict.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-delete-webhook.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-me.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-updates-empty.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-get-updates.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-send-message.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-too-many-requests.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/telegram-unauthorized.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-bad-request.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-rate-limited.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-send-message.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-failed-status.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-other-number.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-statuses.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channels/whatsapp-webhook-text.json`
- `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/osascript-stub/osascript`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/.utcp_config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/config.json`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/config.json`

