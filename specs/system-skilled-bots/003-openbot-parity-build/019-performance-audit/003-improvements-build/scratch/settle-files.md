# Report: settle per-file lists

The whole per-file list of one `npm-suite` run of each side of the settling reading, the third pair, the one taken at the lowest load. `before` is `51cbcfbe0e0`, the head before the runner test split was reverted, and `after` is `05610f859e3`, the head with it reverted. Test ms is the summed duration of the file's tests. Start and span are seconds from the first file's start, read from the reporter's own times. Rows are ordered by span.

## before

76 files, 1608 tests, first start to last end 305.5 s.

| File | Tests | Test ms | Start s | Span s |
|------|-------|---------|---------|--------|
| runner-grants.vitest.ts | 11 | 137458 | 2.6 | 137.5 |
| installer.vitest.ts | 113 | 107475 | 2.6 | 107.5 |
| cli-run.vitest.ts | 52 | 94248 | 2.6 | 94.2 |
| isolation.vitest.ts | 27 | 91957 | 88.7 | 92.0 |
| answer.vitest.ts | 54 | 85887 | 2.6 | 85.9 |
| race.vitest.ts | 3 | 83734 | 75.0 | 83.7 |
| runner-parking.vitest.ts | 24 | 75540 | 97.1 | 75.5 |
| secrets.vitest.ts | 50 | 75357 | 110.3 | 75.4 |
| chain.vitest.ts | 25 | 73120 | 63.2 | 73.1 |
| channel-transports.vitest.ts | 54 | 72175 | 2.6 | 72.2 |
| delivery.vitest.ts | 23 | 67346 | 136.6 | 67.3 |
| event-intake.vitest.ts | 45 | 65458 | 140.2 | 65.5 |
| runner.vitest.ts | 26 | 60281 | 2.6 | 60.3 |
| runner-context.vitest.ts | 16 | 59538 | 172.8 | 59.5 |
| cli-chat.vitest.ts | 16 | 58088 | 158.9 | 58.1 |
| first-run-setup.vitest.ts | 81 | 52166 | 180.9 | 52.2 |
| apps.vitest.ts | 20 | 43753 | 204.1 | 43.8 |
| status.vitest.ts | 43 | 43712 | 185.9 | 43.7 |
| bot-check.vitest.ts | 67 | 42399 | 229.7 | 42.4 |
| event-poll-clickup.vitest.ts | 23 | 37609 | 217.1 | 37.6 |
| channel-queue.vitest.ts | 17 | 35763 | 205.8 | 35.8 |
| channel-conformance.vitest.ts | 50 | 33856 | 232.5 | 33.9 |
| resume.vitest.ts | 6 | 31391 | 241.8 | 31.4 |
| channel-approval.vitest.ts | 18 | 30852 | 233.2 | 30.9 |
| status-index.vitest.ts | 22 | 27935 | 248.0 | 27.9 |
| queued-run.vitest.ts | 8 | 20854 | 254.8 | 20.9 |
| runner-hardening.vitest.ts | 7 | 18672 | 264.2 | 18.7 |
| approval.vitest.ts | 4 | 18576 | 266.5 | 18.6 |
| cli-channel.vitest.ts | 23 | 16093 | 272.2 | 16.1 |
| slot-accounting.vitest.ts | 10 | 13165 | 273.4 | 13.2 |
| workflow.vitest.ts | 21 | 12542 | 275.9 | 12.5 |
| run-history.vitest.ts | 9 | 11647 | 276.1 | 11.6 |
| channel-link.vitest.ts | 11 | 11534 | 287.9 | 11.5 |
| run-record.vitest.ts | 20 | 10556 | 283.1 | 10.6 |
| cli-json-error.vitest.ts | 5 | 10512 | 285.2 | 10.5 |
| retry.vitest.ts | 5 | 9064 | 286.7 | 9.1 |
| dedupe.vitest.ts | 3 | 7215 | 288.6 | 7.2 |
| approval-ladder.vitest.ts | 21 | 6777 | 288.5 | 6.8 |
| skill-proposal.vitest.ts | 16 | 6155 | 293.8 | 6.2 |
| recipe-gate.vitest.ts | 24 | 6075 | 295.4 | 6.1 |
| cli-setup.vitest.ts | 20 | 5293 | 295.9 | 5.3 |
| import-closure.vitest.ts | 14 | 5125 | 295.9 | 5.1 |
| runner-kill.vitest.ts | 1 | 4717 | 295.9 | 4.7 |
| result-ledger.vitest.ts | 4 | 4199 | 299.5 | 4.2 |
| identity.vitest.ts | 10 | 3521 | 300.0 | 3.5 |
| quarantine.vitest.ts | 2 | 3493 | 300.8 | 3.5 |
| actor.vitest.ts | 18 | 2920 | 301.2 | 2.9 |
| memory.vitest.ts | 24 | 2727 | 301.6 | 2.7 |
| setup-steps.vitest.ts | 15 | 2073 | 0.0 | 2.1 |
| cli-ui.vitest.ts | 21 | 2050 | 301.3 | 2.1 |
| state-root.vitest.ts | 18 | 1800 | 303.4 | 1.8 |
| channel-setup.vitest.ts | 41 | 1517 | 0.2 | 1.5 |
| cli-intake.vitest.ts | 12 | 1545 | 303.7 | 1.5 |
| routine-state.vitest.ts | 23 | 1414 | 0.2 | 1.4 |
| channel.vitest.ts | 9 | 1285 | 304.2 | 1.3 |
| identity-refusal.vitest.ts | 1 | 1132 | 303.9 | 1.1 |
| cli-channel-setup.vitest.ts | 9 | 553 | 0.2 | 0.6 |
| activity.vitest.ts | 5 | 580 | 304.5 | 0.6 |
| needs-you.vitest.ts | 20 | 298 | 0.0 | 0.3 |
| request-queue.vitest.ts | 14 | 290 | 0.0 | 0.3 |
| setup-bootstrap.vitest.ts | 20 | 257 | 0.2 | 0.3 |
| conversation.vitest.ts | 37 | 239 | 0.1 | 0.2 |
| repo-config.vitest.ts | 17 | 85 | 0.0 | 0.1 |
| secret-matcher.vitest.ts | 3 | 85 | 0.4 | 0.1 |
| skills.vitest.ts | 11 | 56 | 0.4 | 0.1 |
| switches.vitest.ts | 2 | 69 | 0.4 | 0.1 |
| action-kind.vitest.ts | 13 | 20 | 0.5 | 0.0 |
| cron-translator.vitest.ts | 30 | 13 | 0.6 | 0.0 |
| definition.vitest.ts | 26 | 26 | 0.6 | 0.0 |
| dispatch.vitest.ts | 35 | 42 | 0.6 | 0.0 |
| label.vitest.ts | 6 | 2 | 0.8 | 0.0 |
| posture.vitest.ts | 15 | 3 | 0.7 | 0.0 |
| request-record.vitest.ts | 6 | 4 | 0.7 | 0.0 |
| routine.vitest.ts | 17 | 11 | 0.7 | 0.0 |
| slot-lister.vitest.ts | 10 | 39 | 0.5 | 0.0 |
| suite-shape.vitest.ts | 6 | 6 | 0.7 | 0.0 |

## after

73 files, 1606 tests, first start to last end 385.5 s.

| File | Tests | Test ms | Start s | Span s |
|------|-------|---------|---------|--------|
| runner.vitest.ts | 77 | 268946 | 116.5 | 268.9 |
| installer.vitest.ts | 113 | 128643 | 3.5 | 128.6 |
| cli-run.vitest.ts | 52 | 112720 | 3.5 | 112.7 |
| channel-transports.vitest.ts | 54 | 110669 | 90.2 | 110.7 |
| answer.vitest.ts | 54 | 108999 | 3.5 | 109.0 |
| chain.vitest.ts | 25 | 92414 | 71.8 | 92.4 |
| isolation.vitest.ts | 27 | 86477 | 3.5 | 86.5 |
| race.vitest.ts | 3 | 86483 | 3.5 | 86.5 |
| cli-chat.vitest.ts | 16 | 74418 | 132.9 | 74.4 |
| event-intake.vitest.ts | 45 | 73026 | 112.9 | 73.0 |
| delivery.vitest.ts | 23 | 72752 | 90.2 | 72.8 |
| secrets.vitest.ts | 50 | 68065 | 3.5 | 68.1 |
| first-run-setup.vitest.ts | 81 | 60976 | 163.3 | 61.0 |
| apps.vitest.ts | 20 | 58597 | 164.5 | 58.6 |
| status.vitest.ts | 43 | 50422 | 186.2 | 50.4 |
| bot-check.vitest.ts | 67 | 43806 | 201.0 | 43.8 |
| channel-queue.vitest.ts | 17 | 43282 | 223.6 | 43.3 |
| event-poll-clickup.vitest.ts | 23 | 42030 | 207.5 | 42.0 |
| channel-conformance.vitest.ts | 50 | 37421 | 224.4 | 37.4 |
| channel-approval.vitest.ts | 18 | 35420 | 245.0 | 35.4 |
| resume.vitest.ts | 6 | 31293 | 236.8 | 31.3 |
| status-index.vitest.ts | 22 | 29617 | 249.7 | 29.6 |
| queued-run.vitest.ts | 8 | 22197 | 262.3 | 22.2 |
| runner-hardening.vitest.ts | 7 | 18614 | 267.1 | 18.6 |
| approval.vitest.ts | 4 | 17912 | 268.2 | 17.9 |
| cli-channel.vitest.ts | 23 | 15345 | 279.6 | 15.3 |
| run-history.vitest.ts | 9 | 14310 | 286.0 | 14.3 |
| workflow.vitest.ts | 21 | 13989 | 284.6 | 14.0 |
| slot-accounting.vitest.ts | 10 | 13331 | 280.6 | 13.3 |
| channel-link.vitest.ts | 11 | 12022 | 286.4 | 12.0 |
| cli-json-error.vitest.ts | 5 | 11656 | 295.0 | 11.7 |
| run-record.vitest.ts | 20 | 11214 | 294.0 | 11.2 |
| retry.vitest.ts | 5 | 11135 | 298.7 | 11.1 |
| skill-proposal.vitest.ts | 16 | 8725 | 305.4 | 8.7 |
| dedupe.vitest.ts | 3 | 6967 | 298.8 | 7.0 |
| quarantine.vitest.ts | 2 | 6498 | 313.2 | 6.5 |
| approval-ladder.vitest.ts | 21 | 6441 | 300.4 | 6.4 |
| cli-setup.vitest.ts | 20 | 6030 | 306.9 | 6.0 |
| import-closure.vitest.ts | 14 | 5983 | 307.0 | 6.0 |
| recipe-gate.vitest.ts | 24 | 5627 | 305.9 | 5.6 |
| memory.vitest.ts | 24 | 5425 | 314.3 | 5.4 |
| result-ledger.vitest.ts | 4 | 4862 | 311.6 | 4.9 |
| identity.vitest.ts | 10 | 4202 | 313.0 | 4.2 |
| cli-ui.vitest.ts | 21 | 4107 | 316.6 | 4.1 |
| state-root.vitest.ts | 18 | 4023 | 316.8 | 4.0 |
| cli-intake.vitest.ts | 12 | 3493 | 317.3 | 3.5 |
| actor.vitest.ts | 18 | 3302 | 313.4 | 3.3 |
| runner-kill.vitest.ts | 1 | 3189 | 310.0 | 3.2 |
| channel-setup.vitest.ts | 41 | 2799 | 0.2 | 2.8 |
| routine-state.vitest.ts | 23 | 2681 | 0.2 | 2.7 |
| setup-steps.vitest.ts | 15 | 2117 | 0.0 | 2.1 |
| cli-channel-setup.vitest.ts | 9 | 1482 | 0.2 | 1.5 |
| request-queue.vitest.ts | 14 | 1499 | 0.1 | 1.5 |
| channel.vitest.ts | 9 | 1472 | 319.8 | 1.5 |
| repo-config.vitest.ts | 17 | 1341 | 0.3 | 1.3 |
| identity-refusal.vitest.ts | 1 | 1215 | 319.9 | 1.2 |
| switches.vitest.ts | 2 | 953 | 0.6 | 1.0 |
| skills.vitest.ts | 11 | 700 | 0.9 | 0.7 |
| activity.vitest.ts | 5 | 615 | 320.9 | 0.6 |
| needs-you.vitest.ts | 20 | 519 | 0.0 | 0.5 |
| conversation.vitest.ts | 37 | 442 | 0.1 | 0.4 |
| setup-bootstrap.vitest.ts | 20 | 157 | 0.0 | 0.2 |
| secret-matcher.vitest.ts | 3 | 72 | 0.7 | 0.1 |
| action-kind.vitest.ts | 13 | 21 | 1.7 | 0.0 |
| cron-translator.vitest.ts | 30 | 13 | 1.8 | 0.0 |
| definition.vitest.ts | 26 | 17 | 1.7 | 0.0 |
| dispatch.vitest.ts | 35 | 15 | 1.7 | 0.0 |
| label.vitest.ts | 6 | 2 | 1.9 | 0.0 |
| posture.vitest.ts | 15 | 3 | 1.8 | 0.0 |
| request-record.vitest.ts | 6 | 3 | 1.8 | 0.0 |
| routine.vitest.ts | 17 | 11 | 1.8 | 0.0 |
| slot-lister.vitest.ts | 10 | 36 | 1.7 | 0.0 |
| suite-shape.vitest.ts | 4 | 5 | 1.8 | 0.0 |

