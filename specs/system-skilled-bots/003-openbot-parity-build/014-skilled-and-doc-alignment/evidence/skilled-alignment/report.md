# Alignment report: .skilled

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: path, file set full-diff
- Target: `.skilled`, base `b04f9f9718e`
- Commits: `b04f9f9718edb971dbf4f5673221c536114a265f` to `bbf034512c4e204ee49940a8f89bf93f3439780c`, 37 first-parent commits
- Files: 373, of which 0 uncommitted or untracked
- Owners: 15
- Findings: 37 (P0 0, P1 18, P2 19), 7 literal, 0 inferred, 4 outside the scope; 4 more overturned by the critic and not counted
- Open findings: 12 (18 handed off, 7 rebutted)
- Lanes: A, B, C, D
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| S1 | Code aligns with sk-code | yes | 90 | 3 |
| S2 | Skill docs match sk-create-skill | yes | 197 | 7 |
| S3 | Feature catalog entries | yes | 285 | 1 |
| S4 | Playbooks match sk-create-manual-testing-playbook | yes | 285 | 2 |
| S5 | READMEs match sk-create-readme, root included | yes | 373 | 3 |
| S6 | Changelogs updated or created | yes | 298 | 1 |
| S7 | Skill routing is right | yes | 16 | 6 |
| S8 | Skill integrated in system-skill-advisor | yes | 16 | 1 |
| S9 | Commands aligned | yes | 15 | 3 |
| S10 | Agents aligned | no | 0 | 1 |
| S11 | Runtime mirrors | yes | 18 | 7 |
| S12 | AGENTS.md and repo rules | no | 0 | 2 |
| S13 | Env docs list every operator-settable variable | yes | 91 | 1 |
| S14 | Spec packets validate (changed-packet-validation replay) | no | 0 | 1 |
| S15 | CI parity | yes | 0 | 21 |
| S16 | Overlay folder matches its manifest and README contract | no | 0 | 2 |

## Battery

pass 210, fail 0, cannot run 0, not applicable 2

Grading: P0 when a CI step in a workflow that fires for the scope runs the same command; P1 for a skill package gate; P2 otherwise.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P2 | no | `S1-quality-gate` | 0 | 1879 |
| pass | P0 | yes | `S1-comment-hygiene` | 0 | 858 |
| not_applicable | P2 | no | `S1-package-check` | - | 0 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/sk-doc` | 0 | 1368 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-deep-loop` | 0 | 664 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skill-advisor` | 0 | 258 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots` | 0 | 392 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-author` | 0 | 106 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-run` | 0 | 114 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-schedule` | 0 | 106 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-skilled-bots/bots-status` | 0 | 121 |
| pass | P1 | no | `S2-skill-package:.skilled/skills/system-spec-kit` | 0 | 858 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/sk-doc` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-deep-loop` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skill-advisor` | 0 | 33 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots` | 0 | 33 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-author` | 0 | 34 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-run` | 0 | 34 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-schedule` | 0 | 35 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-skilled-bots/bots-status` | 0 | 33 |
| pass | P2 | no | `S2-quick-validate:.skilled/skills/system-spec-kit` | 0 | 32 |
| pass | P0 | yes | `S2-skill-root-metadata` | 0 | 5524 |
| pass | P0 | yes | `S2-skill-derived-freshness` | 0 | 29 |
| pass | P0 | yes | `S2-leaf-manifest-freshness` | 0 | 5575 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/sk-doc` | 0 | 104 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-deep-loop` | 0 | 99 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skill-advisor` | 0 | 66 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-skilled-bots` | 0 | 67 |
| pass | P2 | no | `S2-frontmatter-version:.skilled/skills/system-spec-kit` | 0 | 93 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md` | 0 | 208 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/source.md` | 0 | 221 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-deep-loop/benchmark/reports/README.md` | 0 | 438 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/README.md` | 0 | 396 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/ROUTER.md` | 0 | 208 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/SKILL.md` | 0 | 210 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/README.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md` | 0 | 189 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/source.md` | 0 | 185 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/benchmark/reports/README.md` | 0 | 216 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-author/README.md` | 0 | 209 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-author/ROUTER.md` | 0 | 227 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md` | 0 | 226 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/README.md` | 0 | 207 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/ROUTER.md` | 0 | 211 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/SKILL.md` | 0 | 221 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/approval-ladder.md` | 0 | 219 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/messaging-channels.md` | 0 | 185 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md` | 0 | 187 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-schedule/README.md` | 0 | 179 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-schedule/SKILL.md` | 0 | 178 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-schedule/references/schedule-lifecycle.md` | 0 | 173 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/README.md` | 0 | 174 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/ROUTER.md` | 0 | 176 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/SKILL.md` | 0 | 172 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/references/status-and-inbox.md` | 0 | 173 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md` | 0 | 175 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md` | 0 | 203 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/apps/per-bot-apps.md` | 0 | 215 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/conversations/bot-conversations.md` | 0 | 217 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md` | 0 | 206 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/definition/definition-checker.md` | 0 | 192 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` | 0 | 191 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/memory/bot-memory.md` | 0 | 178 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/messaging-channels.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-answer.md` | 0 | 180 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/needs-you-items.md` | 0 | 185 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/run-delivery.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md` | 0 | 171 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md` | 0 | 190 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/runs/bot-runner.md` | 0 | 188 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/runs/executor-posture-and-secret-guard.md` | 0 | 181 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/scheduling/launchd-installer.md` | 0 | 180 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/skills/bot-skills.md` | 0 | 184 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/status/status-and-inbox-report.md` | 0 | 182 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md` | 0 | 185 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md` | 0 | 181 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/feature-catalog/working-place/working-place-line.md` | 0 | 173 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md` | 0 | 1370 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md` | 0 | 2289 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/inbox-json-item-fields.md` | 0 | 1074 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md` | 0 | 3279 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-unknown-server.md` | 0 | 1082 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/channels/queue-unknown-not-retried.md` | 0 | 3215 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/at-bot-routing.md` | 0 | 1330 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md` | 0 | 2125 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-non-approver.md` | 0 | 2687 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md` | 0 | 1513 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md` | 0 | 1953 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/memory-proposal-confirm.md` | 0 | 1923 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/park-answer-scope-once.md` | 0 | 2332 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/scope-deny-and-unsupported.md` | 0 | 1487 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/skill-proposal-review.md` | 0 | 1962 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/answer-resumes-parked-run.md` | 0 | 169 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/needs-you-park-and-hold.md` | 0 | 163 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | 0 | 177 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-block-injected.md` | 0 | 2409 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/memory-bound-refuses.md` | 0 | 914 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/memory/remember-appends-and-lists.md` | 0 | 2387 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/cron-start-fires-at-computed-slot.md` | 0 | 1379 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/fatigue-after-ten-failures.md` | 0 | 730 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/floor-fifteen-minutes.md` | 0 | 824 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/routine-block-renders.md` | 0 | 1747 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/until-outcome-completes.md` | 0 | 704 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/schedule-lifecycle/schedule-install-held-and-removed.md` | 0 | 160 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-list-injects-body.md` | 0 | 2003 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/skills/skills-over-budget.md` | 0 | 2823 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md` | 0 | 170 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-stale-and-rebuild.md` | 0 | 161 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md` | 0 | 1275 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/inbox-pane-answers.md` | 0 | 1692 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md` | 0 | 1754 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md` | 0 | 2304 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-reaches-child.md` | 0 | 1777 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-set-and-list.md` | 0 | 1135 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md` | 0 | 1527 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/working-place-line.md` | 0 | 2334 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/README.md` | 0 | 173 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/lib/README.md` | 0 | 170 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/tests/README.md` | 0 | 173 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md` | 0 | 56 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/README.md` | 0 | 178 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/README.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md` | 0 | 57 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md` | 0 | 49 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md` | 0 | 49 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md` | 0 | 49 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md` | 0 | 53 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/digest/BOT.md` | 0 | 49 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md` | 0 | 54 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/nightly-digest/BOT.md` | 0 | 52 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/nightly-digest/BOT.md` | 0 | 50 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/nightly-digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/nightly-digest/BOT.md` | 0 | 51 |
| pass | P2 | no | `S2-validate-document:.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` | 0 | 169 |
| pass | P0 | yes | `S3-catalog-package` | 0 | 1408 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/sk-doc` | 0 | 45 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-deep-loop` | 0 | 50 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skill-advisor` | 0 | 82 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-skilled-bots` | 0 | 120 |
| pass | P0 | yes | `S4-playbook-package:.skilled/skills/system-spec-kit` | 0 | 217 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/sk-doc` | 0 | 35 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-deep-loop` | 0 | 33 |
| pass | P2 | no | `S4-playbook-topology:.skilled/skills/system-skilled-bots` | 0 | 36 |
| pass | P2 | no | `S5-audit-readmes` | 0 | 49675 |
| pass | P2 | no | `S5-derived-counts` | 0 | 198 |
| pass | P2 | no | `S5-readme-references` | 0 | 1758 |
| pass | P2 | no | `S6-release-coverage` | 0 | 40 |
| pass | P0 | yes | `S7-skill-graph-freshness` | 0 | 27 |
| pass | P0 | yes | `S7-parent-skill-check:.skilled/skills/system-skilled-bots` | 0 | 197 |
| pass | P0 | yes | `S7-router-intent-signals:.skilled/skills/system-skilled-bots` | 0 | 24 |
| pass | P2 | no | `S7-router-vocabulary-reach:.skilled/skills/system-skilled-bots` | 0 | 6905 |
| pass | P0 | yes | `S7-compiled-route-guard` | 0 | 91 |
| pass | P0 | yes | `S7-compiled-route-admission` | 0 | 176 |
| pass | P2 | no | `S8-advisor-status` | 0 | 102 |
| pass | P0 | yes | `S9-command-catalog` | 0 | 34 |
| pass | P2 | no | `S9-command-references` | 0 | 49 |
| pass | P2 | no | `S9-doctor-routes` | 0 | 336 |
| pass | P0 | yes | `S11-runtime-mirrors` | 0 | 297 |
| pass | P0 | yes | `S11-codex-agents` | 0 | 40 |
| pass | P0 | yes | `S11-codex-prompts` | 0 | 38 |
| pass | P0 | yes | `S11-pi-agents` | 0 | 36 |
| pass | P0 | yes | `S11-pi-prompts` | 0 | 32 |
| pass | P0 | yes | `S11-hook-registrations` | 0 | 31 |
| pass | P2 | no | `S11-codex-hooks-install` | 0 | 48 |
| pass | P2 | no | `S13-env-tokens` | 0 | 146 |
| not_applicable | P2 | no | `S15-workflow-shape` | - | 0 |
| pass | P2 | no | `S15-workflow-select` | 0 | 0 |
| pass | P2 | no | `S15-ci-report` | 0 | 98 |
| pass | P0 | yes | `S15-ci-contract-drift` | 0 | 42 |
| pass | P0 | yes | `S15-ci-divergence-ratchet` | 0 | 5590 |
| pass | P0 | yes | `S15-ci-routing-drift-guard` | 0 | 1035 |
| pass | P0 | yes | `S15-ci-deep-loop-admission` | 0 | 42 |
| pass | P0 | yes | `S15-ci-skill-graph-compiler` | 0 | 42 |
| pass | P0 | yes | `S15-ci-router-intent-signals` | 0 | 28 |
| pass | P0 | yes | `S15-ci-no-spec-imports` | 0 | 42 |
| pass | P0 | yes | `S15-ci-message-contract` | 0 | 1663 |
| pass | P0 | yes | `S15-ci-gate-inputs` | 0 | 523 |
| pass | P0 | yes | `S15-ci-rule-canary` | 0 | 28 |
| pass | P0 | yes | `S15-ci-prompt-card-sync` | 0 | 169 |
| pass | P0 | yes | `S15-ci-skill-doc-frontmatter` | 0 | 37 |
| pass | P0 | yes | `S15-ci-markdown-links` | 0 | 1722 |
| pass | P0 | yes | `S15-ci-dispatch-rules` | 0 | 3638 |
| pass | P0 | yes | `S15-ci-command-tree-parity` | 0 | 276 |
| pass | P0 | yes | `S15-ci-playbook-operator-contract` | 0 | 1388 |
| pass | P0 | yes | `S15-ci-catalog-fixtures` | 0 | 406 |
| pass | P0 | yes | `S15-ci-agent-mirror-sync` | 0 | 93 |

## Checks that could not run

None.

## CI workflows this scope triggers

- `advisory-checks.yml`: push: no path filter
- `agent-mirror-sync.yml`: pull_request: paths match .skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md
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
- `routing-registry-drift.yml`: push: paths match .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json
- `rule-canary-sync.yml`: pull_request: no path filter
- `runtime-no-spec-import.yml`: push: paths match .skilled/bin/bots.cjs
- `sk-doc-rename-harness.yml`: pull_request: paths match .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json
- `sk-doc-script-tests-filtered.yml`: pull_request: paths match .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json
- `sk-doc-script-tests.yml`: pull_request: no path filter
- `skill-advisor-stress.yml`: pull_request: paths match .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json
- `skill-doc-frontmatter.yml`: pull_request: paths match .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md
- `spec-kit-check.yml`: push: paths match .skilled/commands/README.txt
- `trigger-index-rebuild.yml`: push: no path filter

## Findings by surface

### S1 Code aligns with sk-code

- **A-01** P2 judgment `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts:1`: Seven test files this branch modified still open with `import` and carry no `// MODULE: <name>` header, which the SKILLED TypeScript checklist requires under File Header (typescript-checklist.md:44-57). The same gap is in tests/definition.vitest.ts, tests/dispatch.vitest.ts, tests/needs-you.vitest.ts, tests/posture.vitest.ts, tests/run-record.vitest.ts and tests/state-root.vitest.ts. The checklist... [handed off]
  - Disposition: seven test files carry no module header, which is test code
  - Evidence: `for f in tests/definition.vitest.ts tests/dispatch.vitest.ts tests/needs-you.vitest.ts tests/posture.vitest.ts tests/run-record.vitest.ts tests/runner.vitest.ts tests/state-root.vitest.ts; do head -3 ...` exit 0: NO-HEADER: tests/definition.vitest.ts NO-HEADER: tests/dispatch.vitest.ts NO-HEADER: tests/needs-you.vitest.ts NO-HEADER: tests/posture.vitest.ts NO-HEADER: tests/run-record.vitest.ts NO-HEADER: tests/runner.vitest.ts NO-HEADER: tests/state-root.vitest.ts EXIT=0
- **A-02** P2 judgment `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:266`: A bot that declares `apps` in a checkout whose .utcp_config.json does not parse passes preflight: bot-check.cjs reports every resolveApps refusal other than `apps-unknown-server` through `info`, and installer.ts:586 fails preflight only when `checked.exitCode !== 0`. The bot then installs and every unattended run refuses `apps-refused` (runner.ts:1337), which is the install-then-never-run failure ... [handed off]
  - Disposition: bot-check.cjs reports an unparseable connector config as info and the installer preflight passes it, which is checker code
  - Evidence: `sed -n '250,275p' .skilled/skills/system-skilled-bots/scripts/bot-check.cjs; sed -n '578,596p' .skilled/skills/system-skilled-bots/runtime/lib/installer.ts` exit 0: ... can be checked`); --- installer --- const checked = seams.checker(checkoutRoot, env); if (checked.exitCode !== 0) { const failures = checked.lines.filter((line) => line.startsWith('FAIL:')); return { ok: false, reason: 'checker-failed', detail: failures.join('; ') || `exit ${checked.exitCode}` }; }
- **F-01** P2 judgment `.skilled/crates/bots-tui/src/lib.rs:1`: The crate the hub README says is reviewed against the Rust rules does not follow two of them. No file under `src/` carries the mandatory `// MODULE:` header the Rust style guide requires (`references/rust/style-guide/overview-and-file-header.md:66`), and neither crate root declares a safety attribute: `src/lib.rs` and `src/main.rs` have neither `#![forbid(unsafe_code)]` nor `#![deny(unsafe_op_in_u... [handed off]
  - Disposition: no crate source file carries the Rust module header and neither crate root declares a safety attribute, which is crate code
  - Evidence: `rg -c '^// MODULE:' .skilled/crates/bots-tui/src/*.rs .skilled/crates/bots-tui/src/view/*.rs; rg -n '#!\[forbid|#!\[deny' .skilled/crates/bots-tui/src/*.rs; rg -n 'unsafe' .skilled/crates/bots-tui/src...` exit 0: no file carries a MODULE header; no crate-level forbid or deny attribute; unsafe at cli.rs:176 and terminal.rs:176,180,186,347
- **F-06** P2 judgment `.skilled/commands/assets/local-skilled-alignment/surface-map.yaml:44`: The scope adds a 70-file Rust crate and a CI job for it, but the surface map has no Rust surface: `code_globs` lists only TS, JS, shell and Python, and no S15 row replays the `bots-tui` job. The crate therefore gets no S1 review and no battery row, which is why the checklist gaps in F-01 and the crate's 292 tests are invisible to the gate. The workflow already has the job (`bots-runtime.yml:137-19... [rebutted]
  - Disposition: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase
  - Evidence: `rg -n 'cargo|bots-tui' .skilled/commands/assets/local-skilled-alignment/surface-map.yaml; rg -n 'bots-tui:' .github/workflows/bots-runtime.yml` exit 0: no cargo or bots-tui row in the map; bots-runtime.yml:137 'bots-tui:'

### S2 Skill docs match sk-create-skill

- **B-01** P1 judgment `.skilled/skills/system-skilled-bots/README.md:79`: The hub README still sends the reader to the crate for the terminal screen's layout and state rules, which D7 moved out of the crate into bots-status/references/terminal-screen.md. SKILL.md:134 was updated to the new pointer; README.md:79 was not, so the two hub documents now disagree and the README points at a folder that no longer holds those rules.
  - Evidence: `sed -n '79p' .skilled/skills/system-skilled-bots/README.md; rg -n 'terminal-screen\.md' .skilled/skills/system-skilled-bots/SKILL.md; ls .skilled/crates/bots-tui/design/` exit 0: ...... so read [bots-status/references/terminal-screen.md](bots-status/references/terminal-screen.md) for how the screen draws and holds its state.' | design/ = chat-mockups.md, mockups.md, README.md (design/README.md:16: 'The rest of the screen's design ... is described in the status mode reference.')
- **B-02** P1 judgment `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1`: The shipped trigger index is stale against the corpus, so the new skill docs are not reachable through the retrieval path AGENTS.md Gate 1 runs on every message. 22 documents are stale and 14 are missing from the index entirely, including 10 new system-skilled-bots feature-catalog entries and bots-status/references/terminal-screen.md. A lookup for the screen's own vocabulary returns only the phase... [handed off]
  - Disposition: the trigger index is system-spec-kit's committed artifact, rebuilt by its own chore commit, and this phase's spec lists no file of it. The top orchestrator runs the trigger-index rebuild after the merge, and 015 confirms it
  - Evidence: `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs --check` exit 1: .../routine-layer.md, feature-catalog/skills/bot-skills.md, feature-catalog/terminal-screen/terminal-screen.md, feature-catalog/vault/secret-vault.md, feature-catalog/working-place/working-place-line.md, bots-run/references/messaging-channels.md + 4 spec docs regenerate: node generate-trigger-index.mjs
- **B-03** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`: The module count is stale. The folder holds 50 modules (51 .ts files including the better-sqlite3.d.ts declaration), not 32. [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules
  - Evidence: `ls .skilled/skills/system-skilled-bots/runtime/lib/*.ts | wc -l; sed -n '15p' .skilled/skills/system-skilled-bots/runtime/lib/README.md` exit 0: 51 This folder holds the bots domain logic as 32 flat modules, one concern per file.
- **B-04** P2 judgment `.skilled/skills/system-skilled-bots/runtime/lib/README.md:45`: The section 3 FILES table lists 48 of the 50 modules. apps.ts and contract.ts have no row, so two shipped modules are unreachable from the folder's own map. [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table has no apps.ts or contract.ts row
  - Evidence: `rg -c '`apps\.ts`|`contract\.ts`' .skilled/skills/system-skilled-bots/runtime/lib/README.md` exit 1: (no matches: neither module appears anywhere in the README, while the FILES table carries 48 rows for 50 modules)
- **B-05** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:69`: The runner.ts row drops two steps from the fixed order it claims to state. runner.ts:5-6 and feature-catalog/runs/bot-runner.md both include the completed switch and the skills step; the README row omits both, so a reader gets a shorter order than the code runs. [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the runner row lacks the completed switch and the skills step
  - Evidence: `sed -n '5,6p' .skilled/skills/system-skilled-bots/runtime/lib/runner.ts; rg -n 'runner\.ts' .skilled/skills/system-skilled-bots/runtime/lib/README.md` exit 0: ...l, disable and completed switches, needs-you hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result.' README.md:69 '`runBot` runs one bot in a fixed order: approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result.'
- **B-06** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74`: The delivery.ts row states a single channel, but the module declares five. Phase 011 added telegram, slack, signal and whatsapp; the README still describes the pre-011 desktop-only shape, and feature-catalog/operator-loop/run-delivery.md already names all five. [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel
  - Evidence: `sed -n '49p' .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts; rg -n 'delivery\.ts' .skilled/skills/system-skilled-bots/runtime/lib/README.md` exit 0: delivery.ts:49 export const DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp'] as const; README.md:74 '`deliverRecord` tells a run's declared targets what happened, at most once. The one channel is `desktop`, sent through `osascript`.'
- **F-05** P2 judgment `.skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md:41`: The run mode's verb table documents `--as` for `answer` and `remember` but not for `run`, although `bots run <id> --as <name>` is advertised in `bots.cjs --help` (line 23), accepted by the shared actor check (`bots.cjs:249-264`) and passed to `runBot` (`bots.cjs:2069`). The `/bots:run` command's run step (`bots-run-auto.yaml:48`, `bots-run-confirm.yaml:48`) and its presentation contract have no `a...
  - Evidence: `rg -n 'run <id>' .skilled/bin/bots.cjs; rg -n -- '--as' .skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md; rg -n 'bots run \{bot_id\}' .skilled/commands/bots/assets/bots-...` exit 0: bots.cjs:23 'run <id> [--schedule-index <n>] [--as <name>]'; the reference's --as rows are answer (line 45) and remember (line 50) only; the auto step is 'bots run {bot_id} --repo "{repo}"'

### S4 Playbooks match sk-create-manual-testing-playbook

- **B-07** P1 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1`: No scenario covers `bots schedule install --full-access`, the only way a definition's danger-full-access sandbox is honored. The grant is documented on four surfaces (bots-schedule/SKILL.md:50,60, bots-schedule/README.md:30,33,41,56, bots-schedule/references/schedule-lifecycle.md:37,54, feature-catalog/scheduling/launchd-installer.md:38) and has a tty refusal, a reinstall-drops-the-grant rule and ... [handed off]
  - Disposition: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: schedule install --full-access has no scenario
  - Evidence: `rg -c 'full-access|full access' .skilled/skills/system-skilled-bots/manual-testing-playbook/` exit 1: (no matches across the 58 scenario files; the grant is documented in bots-schedule/SKILL.md:50,60, bots-schedule/README.md:30,33,41,56, bots-schedule/references/schedule-lifecycle.md:37,54 and feature-catalog/scheduling/launchd-installer.md:38)
- **B-08** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1`: No scenario covers the `bots channel unlink` verb. The playbook's `unlink` hits are the `channel-unlinked` refusal, not the verb, so the unlink path has no operator proof even though the link path does. [handed off]
  - Disposition: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots channel unlink has no scenario
  - Evidence: `rg -c 'channel unlink' .skilled/skills/system-skilled-bots/manual-testing-playbook/` exit 1: (no matches; the `unlink` hits in the playbook are the `channel-unlinked` refusal, not the verb)
- **F-02** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1`: No scenario covers `bots chat --conversation <name>`, the named-conversation capability the feature catalog and the run reference both describe. The flag is new in this scope (absent at the merge base) and carries a refusal (`bots: --conversation takes a safe name`) and a sharing rule (several bots share one conversation file), but the 58-scenario corpus only exercises the default conversation nam... [handed off]
  - Disposition: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: bots chat --conversation has no scenario
  - Evidence: `rg -c -- '--conversation' .skilled/skills/system-skilled-bots/manual-testing-playbook/; rg -n -- '--conversation' .skilled/skills/system-skilled-bots/feature-catalog/conversations/bot-conversations.md...` exit 0: 0 hits across the playbook; bot-conversations.md:34 names the flag and the sharing rule; cli-chat.vitest.ts:138 asserts the refusal
- **F-03** P2 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1`: The terminal screen's display surface has no scenario. The three terminal-screen scenarios cover the key table, the inbox answer and the two missing-binary refusals, but nothing exercises `bots ui --ascii`, the glyph table's ASCII fallback, the `NO_COLOR` mono palette, or the `ui-contract-mismatch` refusal. All four are new in this scope (the `ui` verb and the crate are absent at the merge base) a... [handed off]
  - Disposition: the playbook corpus is fixed at 58 scenarios by the manual testing phase, so a new scenario is outside this phase. It is a playbook coverage gap, so 015 records it as a follow-up: the bots ui display surface has no scenario
  - Evidence: `rg -c 'ascii|NO_COLOR|glyph|ui-contract-mismatch' .skilled/skills/system-skilled-bots/manual-testing-playbook/; rg -n 'ui-contract-mismatch' .skilled/bin/bots.cjs; ls .skilled/skills/system-skilled-bo...` exit 0: 0 hits; bots.cjs:1939 emits ui-contract-mismatch; terminal-screen/ holds banner-and-overlay.md, inbox-pane-answers.md, screen-refuses-without-binary.md

### S5 READMEs match sk-create-readme, root included

- **C-05** P2 literal `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md:88`: The four channel-recording counts fail `check_derived_readme_counts.py`, the S5-derived-counts battery row. The counts themselves are right (signal 4, slack 7, telegram 10, whatsapp 7), but the checker can only derive a count from a folder the claim's sentence names, and these rows name none, so it falls back to the README's own folder and finds 15 entries. The sibling `runtime/tests/README.md:179...
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_derived_readme_counts.py .skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md` exit 1: ...... line 89: numeric count for 'files': | `slack-` | Seven files: ... line 90: numeric count for 'files': | `telegram-` | Ten files: ... line 91: numeric count for 'files': | `whatsapp-` | Seven files: ... FAIL .skilled/skills/system-skilled-bots/runtime/tests/fixtures/README.md: claims=4 failures=4
  - Critic override: severity P1 to P2. The surface map's S5 comment says both README checkers fail closed and no CI workflow runs them, so a failure grades P2; C-05 is a checker failure, not a broken gate.
- **C-06** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:80`: Two state-root-relative paths are read as repository paths by `check_readme_references.py`, the S5-readme-references battery row, and fail. `answer.json` is written beside a proposal under the identity's proposals folder, and `channels/queue/` is the durable send queue under the state root; neither is a path in this checkout. The README has no `allow-ref` entry, so the row fails on two references ... [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: two code spans name state-root paths
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py .skilled/skills/system-skilled-bots/runtime/lib/README.md` exit 1: line 80: inline 'answer.json': path does not exist line 84: inline 'channels/queue/': path does not exist FAIL .skilled/skills/system-skilled-bots/runtime/lib/README.md: references=111 unresolved=2 examples=0 allowed=0
  - Critic override: severity P1 to P2. Same S5 rule: check_readme_references.py is a fail-closed checker with no CI workflow, so its failure grades P2.
- **C-09** P2 literal `.skilled/skills/system-skilled-bots/runtime/README.md:70`: The `package.json` row's "two scripts" claim fails `check_derived_readme_counts.py`. The count is correct (`typecheck` and `test`), but the checker cannot derive a script count from a JSON file, and the README has no `allow-count` entry. Pre-existing on main: the line is unchanged by this scope, so the row fails before and after.
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_derived_readme_counts.py .skilled/skills/system-skilled-bots/runtime/README.md` exit 1: line 70: numeric count for 'scripts': | `package.json` | Declares the dependency root and two scripts: ... FAIL .skilled/skills/system-skilled-bots/runtime/README.md: claims=1 failures=1
- **C-10** P2 judgment `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md:21`: The run report's File column names 58 playbook scenarios as `hub-routing/author-new-bot.md` and so on. Those files exist under `manual-testing-playbook/`, not under the report folder, so `check_readme_references.py` resolves none of them and the S5-readme-references row fails. The paths are correct as playbook-relative names; the report needs `allow-ref` entries or a playbook-relative prefix. Four...
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md` exit 1: line 21: table 'hub-routing/author-new-bot.md': path does not exist ... FAIL .skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/README.md: references=60 unresolved=58 examples=0 allowed=0
- **C-11** P2 judgment `.skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md:21`: The run report names three scenarios under `executor/` and `fanout/`, folders the deep-loop playbook no longer has: it now holds `advisor-integration/`, `compiled-routing/`, `mode-routing/`, `runtime-and-backend/`, `state-and-convergence-discipline/` and `write-containment/`. The references are stale rather than merely report-relative, so an `allow-ref` entry would hide a real drift; the report sh... [rebutted]
  - Disposition: the file is a system-deep-loop benchmark report that no bots doc names, and this phase writes only the bots docs its spec lists, so the finding is outside the phase scope
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py .skilled/skills/system-deep-loop/benchmark/reports/2026-11-28--manual-testing-playbook--executor-audit/README.md` exit 1: line 21: table 'executor/executor-audit.md': path does not exist line 22: table 'fanout/fanout-config-schema.md': path does not exist line 23: table 'executor/research-claude-config-dir.md': path does not exist FAIL ...: references=5 unresolved=3 examples=0 allowed=0

### S7 Skill routing is right

- **D-01** P1 judgment `.skilled/skills/system-skilled-bots/graph-metadata.json:44`: The hub's stage-one vocabulary is a closed list of exact phrases, so any content word outside that list dilutes the score below the 0.8 confidence threshold and the request routes nowhere. `routine bots` routes to system-skilled-bots/status at 0.582148 while `list routine bots` returns no recommendation; `what every bot is doing` routes at 0.717849 while `show what every bot is doing` returns none... [handed off]
  - Disposition: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is score...
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/run-probes.cjs --probes probes-v2.json` exit 1: pass=10 fail=9; P08 `list the installed bots with their last run and delivery` got=-, P09 `show me what every bot is doing right now grouped by state` got=-, P11 `list the routine bots with their start, outcome and failure streak` got=-, P13 `chat with the triage bot and keep the thread` got=-
- **D-02** P1 judgment `.skilled/skills/system-skilled-bots/hub-router.json:59`: run-aliases and run-workflow pin the literal word order `run the bot <id>` and `chat with the bot <id>`, so the natural English order `run <id> bot` collapses the hub's score from 0.73476 to 0.231465, and for chat and schedule it drops below mode selection entirely. A bot id is lowercase letters, digits and hyphens by the author mode's own contract, so `release-notes` is a valid id; `run the relea... [handed off]
  - Disposition: the probe phrase routes now, but a bot id between the keyword words still breaks the match: run the release-notes bot goes to sk-doc/sk-create-changelog at 0.21 over the hub at 0.180, run the triage bot scores 0.2314 and schedule the triage bot gets the hub with no mode, and matching a variable id between keyword words needs advisor scorer code
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"run the triage bot"}' --format json` exit 0: ...-bots/run 0.73476; run the triage bot -> system-skilled-bots/run 0.231465; chat with the bot triage -> run 0.642365; chat with the triage bot -> system-skilled-bots/- 0.222365; schedule the triage bot -> system-skilled-bots/- 0.222365; run the release-notes bot once now -> sk-doc/sk-create-changelog
- **D-04** P1 judgment `.skilled/skills/system-skilled-bots/SKILL.md:27`: `bots secret` ships in VERB_SPECS and in `bots.cjs --help`, and the feature catalog carries `vault/secret-vault.md`, but the verb has no mode in the hub's mode table, no entry in the run packet's verb list, no command surface and no advisor signal. It is the only one of the nineteen verbs that appears in none of the ten hub, packet and command documents, and neither hub-router.json nor graph-metad... [rebutted]
  - Disposition: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal
  - Evidence: `node -e "for each VERB_SPECS verb, test presence as 'bots <verb>' in the 5 hub/packet SKILL.md files, commands/README.txt and the 4 bots command files"` exit 0: secret absent from 10/10 doc(s); every other verb appears in at least one. signals naming secret/vault in hub-router.json + graph-metadata.json: 0
- **F-04** P1 judgment `.skilled/skills/system-skilled-bots/hub-router.json:59`: The hub's run vocabulary carries `bot memory` but not the possessive `bot's memory`, so the natural prompt `remember that the deploy window is Thursday in the bot's memory` routes to `system-spec-kit` at 0.452588 over `system-skilled-bots` at 0.451848, and the result is marked ambiguous. The same prompt without the possessive (`... in the bot memory`) routes to the hub at 0.5778, so the apostrophe...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"remember that the deploy window is Thursday in the bot'"'"'s memory"}' --format json` exit 0: system-spec-kit 0.452588, system-skilled-bots 0.451848, ambiguous true; without the possessive system-skilled-bots 0.5778, system-spec-kit 0.4526

### S8 Skill integrated in system-skill-advisor

- **PRB-01** P1 judgment: Probe P03 "run the release-notes bot once now" expected system-skilled-bots/run; top-1 was sk-doc/sk-create-changelog.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"run the release-notes bot once now"}' --format json` exit 0: top-1 was sk-doc/sk-create-changelog
- **PRB-02** P1 judgment: Probe P08 "list the installed bots with their last run and delivery" expected system-skilled-bots/status; top-1 was nothing. [handed off]
  - Disposition: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is score...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"list the installed bots with their last run and delivery"}' --format json` exit 0: top-1 was nothing
- **PRB-03** P1 judgment: Probe P09 "show me what every bot is doing right now grouped by state" expected system-skilled-bots/status; top-1 was nothing. [handed off]
  - Disposition: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is score...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"show me what every bot is doing right now grouped by state"}' --format json` exit 0: top-1 was nothing
- **PRB-04** P1 judgment: Probe P11 "list the routine bots with their start, outcome and failure streak" expected system-skilled-bots/status; top-1 was nothing. [handed off]
  - Disposition: the advisor scorer floors a prompt that opens with show or list to 0.25 (system-skill-advisor/runtime/lib/scorer/text.ts:147 and fusion.ts:408) unless the prompt names the skill id or matches a read-only command keyword (fusion.ts:627), and the /bots:status hand row in projection.ts:845 carries three keywords, so the same words without the opening verb route to the status mode and the fix is score...
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"list the routine bots with their start, outcome and failure streak"}' --format json` exit 0: top-1 was nothing
- **PRB-05** P1 judgment: Probe P13 "chat with the triage bot and keep the thread" expected system-skilled-bots/run; top-1 was nothing.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"chat with the triage bot and keep the thread"}' --format json` exit 0: top-1 was nothing
- **PRB-06** P1 judgment: Probe P15 "remember that the deploy window is Thursday in the bot's memory" expected system-skilled-bots/run; top-1 was system-spec-kit.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"remember that the deploy window is Thursday in the bot'\''s memory"}' --format json` exit 0: top-1 was system-spec-kit
- **PRB-07** P1 judgment: Probe P16 "propose a skill from the finished bot run" expected system-skilled-bots/run; top-1 was system-skilled-bots.
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"propose a skill from the finished bot run"}' --format json` exit 0: top-1 was system-skilled-bots
- **PRB-08** P1 judgment: Probe P17 "store a secret for the bot in the vault" expected system-skilled-bots/run; top-1 was system-skilled-bots. [rebutted]
  - Disposition: no mode runs bots secret by design, because set reads the value from a prompt with echo off, and the hub README and the hub ROUTER.md fallback both send a secret request to the operator's terminal
  - Evidence: `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"store a secret for the bot in the vault"}' --format json` exit 0: top-1 was system-skilled-bots

### S9 Commands aligned

- **D-03** P1 literal `.skilled/skills/system-skilled-bots/command-metadata.json:60`: Four of the eighteen owned signals the command catalog declares do not route to their own mode, and all four are absent from hub-router.json: run `manage bot channels` returns the hub with no mode, run `remember for the bot` returns the hub with no mode, run `propose a skill` returns no recommendation, and status `bot routines` returns the hub with no mode. The command declares a signal the adviso...
  - Evidence: `node -e "for each command-metadata ownedSignal, run advisor_recommend and compare the top route to the declaring mode"` exit 0: PASS 14, FAIL 4: run `manage bot channels` -> system-skilled-bots/- [not in hub-router]; run `remember for the bot` -> system-skilled-bots/- [not in hub-router]; run `propose a skill` -> NONE [not in hub-router]; status `bot routines` -> system-skilled-bots/- [not in hub-router]

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

### merged-in

- **C-12** P2 judgment `.env.example:277`: `NO_COLOR` is filed under section 8, whose header reads "HOOK KILL-SWITCHES" and whose `WHERE THESE ARE READ` paragraph says the section's switches also read `.skilled/hooks/hook-flags.env`. `NO_COLOR` is a display switch read only from the process environment by `.skilled/bin/bots.cjs:1945`, so a reader who follows the header will look for it in the wrong file. The line's own text is accurate and... [S13, C]
  - Evidence: `rg -n '^# 8\.|^# 9\.' .env.example` exit 0: 215:# 8. HOOK KILL-SWITCHES (default enabled, session handover only on Claude Code, user-hook sync off, set truthy to DISABLE) 280:# 9. HOOK LIFECYCLE

### unchanged in range

- **C-07** P1 judgment `.skilled/skills/system-skilled-bots/changelog:1`: The skill gained a large user-visible capability set in this scope (terminal screen, activity report, routines, shared and per-bot memory, secret vault, per-bot apps, per-bot skills, skill proposals, conversations, four messaging channels, working-place line) but carries no changelog entry for it. `changelog/` still holds only `v1.0.0.0.md`, whose subject is hub wiring, and `SKILL.md` still reads ... [rebutted] [S6, C]
  - Disposition: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
  - Evidence: `ls .skilled/skills/system-skilled-bots/changelog/` exit 0: v1.0.0.0.md
- **C-08** P1 judgment `.skilled/changelog/skilled/v4.2.0.0.md:1`: The open root release notes describe none of the bots parity work. `.skilled/changelog/skilled/README.md` names `v4.2.0.0.md` as the unreleased entry for the next release, and the file runs 1064 lines with no bots capability in it: every `bot` hit is the word "both". The S6 lens requires every user-visible capability the scope adds to be described in the open root release notes; the root README se... [rebutted] [S6, C]
  - Disposition: release notes and changelog entries are written at release, the doc command skips changelogs by design and this phase's spec lists no changelog file, so the finding is outside the phase scope
  - Evidence: `rg -in 'bot' .skilled/changelog/skilled/v4.2.0.0.md` exit 0: 74:> 12. `opencode-setup.sh` takes only `v2` or `check`, so `v1` and `both` are gone. 198:- That holds for skill roots too, in both directions. 378:- It names the rerun, in both research and review. (no bots capability line)
- **D-05** P2 judgment `.skilled/commands/assets/local-skilled-alignment/surface-map.yaml:276`: The S8 surface's only check is `advisor_status`, which reports graph health and never scores a prompt. The lens requires probe prompts per feature, but no check runs `run-probes.cjs`, so the battery reports pass=17 fail=0 while the probe runner reports pass=10 fail=9 on the same scope. A green S8 row is therefore not evidence that any feature routes, which is why D-01 to D-04 stayed invisible to t... [rebutted] [S8, D]
  - Disposition: the surface map is the alignment command's own operator-local asset outside this checkout's committed files, so its coverage is outside this phase
  - Evidence: `node .skilled/commands/assets/local-skilled-alignment/run-battery.cjs --scope scope-clean.json --surfaces S7,S8,S9,S11` exit 0: STATUS=OK run-battery: fired=S7,S8,S9,S11 pass=17 fail=0 cannot_run=0 not_applicable=0

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### duplicate

- **C-01** P1 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`: The folder's own module count is stale. The scope raised it from 28 to 32, but `runtime/lib/` now holds 51 `.ts` files (50 modules plus `better-sqlite3.d.ts`), and the FILES table below lists 48. No reading of the folder yields 32, so the sentence a reader uses to size the surface is wrong by 18 modules. [S5, C]
  - Evidence: `ls .skilled/skills/system-skilled-bots/runtime/lib/*.ts | wc -l` exit 0: 51
  - Critic override: duplicate, lane severity P1. B-03 records the same stale module count at the same line with the same fix; C-01 adds no new evidence.
- **C-02** P1 judgment `.skilled/skills/system-skilled-bots/runtime/lib/README.md:47`: The section 3 FILES table presents itself as the folder's file inventory but omits two modules that exist and that the scope added: `apps.ts` (per-bot apps, the only reader of the checkout's connector config) and `contract.ts` (the payload contract number the read verbs and `bots ui` share). A reader who trusts the table concludes neither module exists. The phase's own doc-alignment run recorded t... [S5, C]
  - Evidence: `for f in .skilled/skills/system-skilled-bots/runtime/lib/*.ts; do b=$(basename $f); rg -q "^\| \`$b\` \|" .skilled/skills/system-skilled-bots/runtime/lib/README.md || echo "MISSING ROW: $b"; done` exit 0: MISSING ROW: apps.ts MISSING ROW: contract.ts
  - Critic override: duplicate, lane severity P1. B-04 records the same two missing FILES rows (apps.ts and contract.ts) at the same line.
- **C-03** P1 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:69`: The `runner.ts` row states the run order without two steps the code runs: the completed switch (read beside the disable switch) and the skills resolution (between the secret check and dispatch). `runner.ts:6` states both. A reader who follows the README's order will not know a completed routine stops a run, nor that skills are resolved before dispatch. Recorded as L4-1 by the phase's doc-alignment... [S5, C]
  - Evidence: `sed -n '4,8p' .skilled/skills/system-skilled-bots/runtime/lib/runner.ts` exit 0: // Runs one bot once, in a fixed order: approval, disable and completed switches, needs-you // hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result.
  - Critic override: duplicate, lane severity P1. B-05 records the same runner-order omission (completed switch and skills step) at the same line.
- **C-04** P1 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74`: The `delivery.ts` row says "The one channel is `desktop`", but the module declares five delivery channels and four chat channels. The four chat targets never send from this module: each becomes one entry on the durable send queue that `request-drain.ts` sends. The row therefore undercounts the channels and misplaces where a chat delivery is sent. Recorded as L4-2 by the phase's doc-alignment run a... [S5, C]
  - Evidence: `rg -n 'DELIVERY_CHANNELS' -A 3 .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` exit 0: 49:export const DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp'] as const; 54:export const CHAT_CHANNELS = ['telegram', 'slack', 'signal', 'whatsapp'] as const;
  - Critic override: duplicate, lane severity P1. B-06 records the same delivery-channel undercount at the same line.

## Env tokens

2 variables read in changed code, 0 not in .env.example.

## Probes

| Probe | Expected | Top-1 | Status |
|---|---|---|---|
| P01 | system-skilled-bots/author | system-skilled-bots/author | pass |
| P02 | system-skilled-bots/author | system-skilled-bots/author | pass |
| P03 | system-skilled-bots/run | sk-doc/sk-create-changelog | fail |
| P04 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P05 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P06 | system-skilled-bots/schedule | system-skilled-bots/schedule | pass |
| P07 | system-skilled-bots/schedule | system-skilled-bots/schedule | pass |
| P08 | system-skilled-bots/status | - | fail |
| P09 | system-skilled-bots/status | - | fail |
| P10 | system-skilled-bots/status | system-skilled-bots/status | pass |
| P11 | system-skilled-bots/status | - | fail |
| P12 | system-skilled-bots/status | system-skilled-bots/status | pass |
| P13 | system-skilled-bots/run | - | fail |
| P14 | system-skilled-bots/run | system-skilled-bots/run | pass |
| P15 | system-skilled-bots/run | system-spec-kit | fail |
| P16 | system-skilled-bots/run | system-skilled-bots | fail |
| P17 | system-skilled-bots/run | system-skilled-bots | fail |
| P18 | sk-code | sk-code | pass |
| P19 | sk-git | sk-git | pass |
| P20 | sk-doc | sk-doc | pass |

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/crates/bots-tui/Cargo.lock`
- `.skilled/crates/bots-tui/Cargo.toml`
- `.skilled/crates/bots-tui/design/chat-mockups.md`
- `.skilled/crates/bots-tui/design/mockups.md`
- `.skilled/crates/bots-tui/src/app.rs`
- `.skilled/crates/bots-tui/src/cli.rs`
- `.skilled/crates/bots-tui/src/data.rs`
- `.skilled/crates/bots-tui/src/event.rs`
- `.skilled/crates/bots-tui/src/keys.rs`
- `.skilled/crates/bots-tui/src/lib.rs`
- `.skilled/crates/bots-tui/src/main.rs`
- `.skilled/crates/bots-tui/src/model.rs`
- `.skilled/crates/bots-tui/src/state.rs`
- `.skilled/crates/bots-tui/src/terminal.rs`
- `.skilled/crates/bots-tui/src/theme.rs`
- `.skilled/crates/bots-tui/src/view/banner.rs`
- `.skilled/crates/bots-tui/src/view/footer.rs`
- `.skilled/crates/bots-tui/src/view/header.rs`
- `.skilled/crates/bots-tui/src/view/mod.rs`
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
- `.skilled/crates/bots-tui/tests/common/frames.rs`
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
- `.skilled/skills/system-skilled-bots/benchmark/reports/2026-11-28--manual-testing-playbook--openbot-parity/results.csv`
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
- `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json`
- `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/generation-diagnostics.json`
- `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/phrase-variants.json`

