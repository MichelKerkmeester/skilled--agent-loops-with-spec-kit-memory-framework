# Review intake

One line per review-store row routed to this phase. A row is a lead, so each was read against its cited file first. The spec-folder design files of earlier phases are the build's history and stay unchanged, so a part that asks to edit one is declined with that reason. A part whose fix is runtime, test or crate code is handed to 015.

- RB-001: declined every part names 002's spec-folder design files (state-machines.md section 3, mockups.md section 5 and design/records.md section 1), which stay unchanged as the build's history
- RB-002: declined 004's design/prompt-line.md section 4 and spec.md REQ-007 are spec-folder history
- RB-004: fixed .skilled/skills/system-skilled-bots/runtime/tests/README.md (the cli-ui.vitest.ts row) | handed_off 015 (the runtime/lib/README.md contract.ts row, because this phase writes nothing under runtime/lib/, and the literal contract `1` that status.ts and activity.ts print is code) | the identity row filter and the quit_does_not_wait_for_answer test are crate code, handed_off 015
- RB-005: fixed .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md (the reference states the bands, the stale label in the header and the row marker as the crate code has them), and the crate's design/architecture.md left the crate
- RB-006: declined the 005 spec Risks row is spec-folder history
- RB-007: fixed specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md (section 3 sample kind `post`) and the two contract goldens contracts/fixtures/run-record.additions.json and needs-you-item.final.json | declined the design/refusals.md parts (006 spec-folder history) | the leaf-manifest.json note is met by the generator run in this phase
- RB-008: declined 003.005's AC-021 text, state-machines.md 4.2, its test counts and its literal greps are spec-folder history
- RB-010: fixed contracts/refusals.md section 3.6 (utcp-config-unwritten and utcp-config-unrestored) and contracts/records.md (the posture.apps rule) | fixed .skilled/skills/system-skilled-bots/scripts/fixtures/README.md (already found as L4-7) | handed_off 015 (the runtime/lib/README.md apps.ts row, already found as L4-4, and apps.vitest.ts reading goldens from the spec folder, which is test code) | declined 007's state-machines.md 4.1 and design/refusals.md (history)
- RB-011: fixed contracts/records.md section 12 (the pending code `failures` key) and contracts/refusals.md section 3.10 (channel-config-invalid, channel-links-invalid, surface-invalid and channel-busy) | declined the spec edge case and the T024 and SC-001 verify text (011.003 history)
- RB-014: fixed contracts/refusals.md section 3.7 (secret-keychain-unavailable) and section 3.4 (remember-fact-too-long) | declined CHK-001, the plan grep, design/backends.md and the FIXTURE recipe (008 spec-folder history)
- RB-016: fixed contracts/refusals.md section 3.10 (the drain exits 1 only on a failed or unknown entry, and channel-approvals-invalid, channel-send-secret, queue-key-invalid, queue-entry-invalid and reply-ambiguous) | declined the message catalog placement, the spec edge case and the 011.003 and 011.004 task text (011 spec-folder history)
- RB-018: fixed .skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md (the exit table gains bots skill propose) and contracts/records.md section 9 (the answer.json table) | handed_off 015 (contract goldens for the new answer.json and sent records and a skills-unreadable fixture, because a golden earns its place only beside a test that reads it) | declined the task literal drift (009 history)
- RB-021: declined 010.002's REQ-012 and AC-012 wording and its AC commands are spec-folder history
- RB-022: fixed .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md (the footer reads `Enter type` with no bot chosen) and design/architecture.md left the crate | handed_off 015 (the crate design/mockups.md frame must stay byte-equal to its spec-folder source, which stays unchanged, so it changes only with that source, already found as L2-11) | the send stderr temp file left on quit is crate code, handed_off 015
- RB-025: fixed contracts/records.md section 14 (the sent record, the platform-failed error kind and the delivered rule) and contracts/refusals.md section 3.10 (channel-daemon-unreachable on channel listen, exit 4, and the HTTP 400 row for a signed WhatsApp body that is not JSON) | runtime/tests/fixtures/README.md already lists channels/ | declined the T009 and T015 task literal drift (011.006 history)
- RB-072: fixed contracts/refusals.md (rows for channel-config-invalid, channel-links-invalid, conversation-append-failed, secret-keychain-unavailable, run-id-invalid and skills-unreadable, and the two failure lines with no name)
- RB-085: fixed .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md (the palette entries and the narrow footer as keys.rs has them) and design/architecture.md left the crate | declined the 010 mockups disagreement (history)
- RB-095: handed_off 015: the budget check composes a different prompt than the run, which is runtime code
- RB-096: handed_off 015: the chat loop never prints a resumed run's answer, which is runtime code
- RB-100: declined 003's goal criterion 6 and 001's decision-record.md are spec-folder history
- RB-101: fixed .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md (the activity payload is described from the shipped fixture) and design/contracts.md left the crate
- RB-103: handed_off 015: the chat send reads TMPDIR through env::temp_dir, which is crate code

## Leads from the manual testing run

- BOT-023: fixed .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md (the expected-signals summary reads `needs-you`)
- BOT-033: lead, no longer proves a link code being consumed. Recorded for 015. The scenario text changes only if the doc run reports it
- BOT-047: lead, its fixed prompt names a bot that never ran. Recorded for 015. The scenario text changes only if the doc run reports it
