---
title: "Tasks: Phase 11: bot-identity-and-sessions"
description: "Three setup tasks, eight implementation tasks and thirty-six verification tasks that add bot aliases and chat session titles across the runtime and the crate, from the AGENTS.md read to the review rounds."
trigger_phrases:
  - "bot identity and sessions tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`RT` is `.skilled/skills/system-skilled-bots/runtime`. `PB` is `.skilled/skills/system-skilled-bots/manual-testing-playbook`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Run `recommend-level.sh` and upgrade the child to its level (this folder). Verify: it printed Level 3 (score 78), and `upgrade-level.sh` added `acceptance-criteria.md` and the Level 3 sections.
- [x] T002 Write ADR-001 to ADR-004 checked against the code (`decision-record.md`). Verify: `rg -n '^## ADR-00' decision-record.md` prints four lines.
- [x] T003 Write the red tests (`RT/tests/bot-identity.vitest.ts`, `RT/tests/channel-transports.vitest.ts`). Verify: `evidence/red/bot-identity-red.txt` shows 15 failed and `evidence/red/channel-alias-red.txt` 4 failed.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Session titles: derive, store, rename, list, search and remove (`RT/lib/conversation.ts`). Verify: the title tests in `bot-identity.vitest.ts` pass.
- [x] T005 `bots chat <bot> --rename <title>`, the title column, the search label and the list JSON fields (`.skilled/bin/bots.cjs`). Verify: `cli-chat.vitest.ts` and the rename tests pass.
- [x] T006 The `alias` key and its refusal (`RT/lib/definition.ts`). Verify: the alias parse tests pass.
- [x] T007 Alias resolution and display in the CLI, the loop, the terminal and the four network transports, resolved after the roster gate (`RT/lib/conversation.ts`, `RT/lib/channel-*.ts`, `.skilled/bin/bots.cjs`). Verify: the alias tests in `bot-identity.vitest.ts`, `channel-transports.vitest.ts` and `channel-conformance.vitest.ts` pass.
- [x] T008 The checker's `duplicate-alias`, `alias-id-clash` and `agents-md` findings (`scripts/bot-check.cjs`). Verify: the checker tests pass.
- [x] T009 `alias` on status bot rows and `checkout.aliases` (`RT/lib/status.ts`). Verify: `status.vitest.ts` and the status test in `bot-identity.vitest.ts` pass.
- [x] T010 `AGENTS.md` read, cap, scan, placement and approval (`RT/lib/definition.ts`, `RT/lib/runner.ts`, `RT/lib/dispatch.ts`, `RT/lib/approval.ts`, `RT/lib/run-context.ts`). Verify: the `AGENTS.md` tests pass.
- [x] T011 Bring the older shape tests to the new fields (`RT/tests/status.vitest.ts`, `conversation.vitest.ts`, `cli-chat.vitest.ts`, `definition.vitest.ts`, `channel-conformance.vitest.ts`). Verify: the touched suites print every test passed.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Docs: USER-GUIDE, ARCHITECTURE, the feature catalog, the bot-definition reference, the creation README, the template and the lib README. Verify: `rg -n 'alias' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints the key list and the alias paragraph.
- [x] T013 Author BOT-160 to BOT-167 and the root playbook entries (`PB/bot-identity/`). Verify: the validator prints `scenarios=134 categories=19 ... violations=0`.
- [x] T014 Run each scenario on the stub and on pi through `pi-worker.sh` workers. Verify: `evidence/scenario-runs.md` holds a row per run.
- [x] T015 Gate: full `npm test` under `suite-lock.sh`, typecheck, validator, strict validation. Verify: `evidence/gates.txt`: 96 files, 1830 passed, exit 0; typecheck exit 0; validator 134/0; strict `RESULT: PASSED`.
- [x] T016 Commit the runtime half in the worktree. Verify: `git log -1` names this child in its `Spec:` trailer. Evidence: `git log --oneline --grep 'Spec: system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions' 741e5c3f4a9` lists `df00d6c4a42`, `ce6d4b4efe8`, `4670429fab7` and `759840e7abe`.
- [x] T018 Review r1 P1-1: the chat loop's opening line checks its title against every stored value (`.skilled/bin/bots.cjs` `chatOpeningLine`, `RT/lib/conversation.ts` `titleSecrets`). Verify: red `evidence/r1/red-identity.txt`, green `evidence/r1/green-identity.txt`.
- [x] T019 Review r1 P2-1: a folder, link or unreadable `AGENTS.md` is approved as `unreadable`, never thrown (`RT/lib/approval.ts`). Verify: the same red and green files.
- [x] T020 Review r1 P2-2 and P2-3: titles cut on grapheme boundaries and drop bidi, direction-mark, zero-width-space and byte-order-mark characters (`RT/lib/conversation.ts`). Verify: the same red and green files.
- [x] T021 Review r1 P2-4: `--list` and `--search` answer with every title withheld when the vault cannot be read (`.skilled/bin/bots.cjs`). Verify: the same red and green files.
- [x] T022 Review r1 P2-5: `bot-definition.md` on who may write `AGENTS.md`, ARCHITECTURE pointers. Verify: `rg -n 'The runtime never writes it' .skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md` prints one line.
- [x] T023 Review r1 P2-6: an actor the roster does not name sends `@<alias>` on each network transport and nothing is queued (`RT/tests/channel-transports.vitest.ts`). Verify: 4 passed, and the mutation check in `evidence/r1/roster-alias-mutation.txt` fails it.
- [x] T024 BOT-162 covers the opening line and the withheld list; BOT-162 and BOT-167 rerun on stub and pi. Verify: `evidence/scenario-runs.md` r1 rows.
- [x] T025 Review r1 gate. Verify: `evidence/r1/gates.txt`: 96 files, 1839 passed, exit 0; typecheck exit 0; validator 134/0; strict `RESULT: PASSED`.
- [x] T026 Review r2 N1: titles and renames scan the text as typed and with format characters dropped (`RT/lib/conversation.ts`). Verify: red `evidence/r2/red-titles.txt`, green `evidence/r2/green-titles.txt`.
- [x] T027 Review r2 N2: derived titles hold at most 240 code units, renames refuse over 320, a stored title reads back within 320 (`RT/lib/conversation.ts`). Verify: the same red and green files.
- [x] T028 Review r2 N3: the chat loop comment sits above `chatLoop`, and `chatOpeningLine` has its own (`.skilled/bin/bots.cjs`). Verify: `rg -n -B5 '^async function chatLoop' .skilled/bin/bots.cjs` shows the loop comment.
- [x] T029 Review r2 hardening: an operator title is checked again at display and hidden once it holds a stored value (`RT/lib/conversation.ts`). Verify: the same red and green files.
- [x] T030 Review r2 gate. Verify: `evidence/r2/gates.txt`: 96 files, 1842 passed, exit 0; typecheck exit 0; validator 134/0; strict `RESULT: PASSED`.
- [x] T017 Crate half: Chat tab titles, the rename key, the alias in place of the id and `@<alias>` in the composer (`RT/bots-tui`). Verify: `cargo test --locked` exits 0. Evidence: `evidence/crate-gates.txt`, 16 targets, 1198 passed, 0 failed, 1 ignored, exit 0.
- [x] T031 Crate red first: the alias, title, rename and at-sign cases in `RT/bots-tui/tests/chat/identity.rs`. Verify: `evidence/red/crate-identity-red.txt` 21 failed, then green.
- [x] T032 Crate alias sites found after the first green: the Routines row, the detail heads, the ask row, the last reply, the answer head, the welcome block (`RT/bots-tui/src/`). Verify: `evidence/red/crate-more-sites-red.txt`, `crate-detail-heads-red.txt`, `crate-welcome-red.txt`, each red then green.
- [x] T033 Crate list read on transcript landing, quiet and once per message (`RT/bots-tui/src/update/chat.rs`). Verify: `evidence/red/crate-list-on-landing-red.txt`, `crate-quiet-list-red.txt`; `ui_32_an_orphaned_screen_keeps_running_after_ctrl_z` 6 of 6 after, 1 of 6 before.
- [x] T034 Crate docs: the crate README and module READMEs, USER-GUIDE section 6, the status reference, the feature catalog, the playbook pages that quote the Chat status bar, and ADR-005. Verify: `rg -n 't title' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints the key row.
- [x] T035 Author BOT-170 to BOT-179 and the root playbook entries (`PB/bot-identity/screen-*.md`). Verify: validator `scenarios=155 categories=19 operator=149 violations=0`.
- [x] T036 Run BOT-170 to BOT-179 on the stub and on pi through `pi-worker.sh` workers. Verify: `evidence/scenario-runs.md` crate-half rows.
- [x] T037 Crate gate: full `cargo test --locked` under `suite-lock.sh`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`. Verify: `evidence/crate-gates.txt`.
- [x] T038 Crate review r1 fixes: the rename prompt stays on the conversation shown, aliases trusted only when unique, paste, narrow prompt, picker id, list read never quiet, write confirmations name alias and id, linear title cleaner. Verify: `evidence/red/crate-r1-red.txt` 10 failed, then the locked run 1209 passed.
- [x] T039 Crate review r1 docs: ADR-005, crate and module READMEs, USER-GUIDE, catalog, BOT-171 and BOT-175. Verify: validator `scenarios=155 violations=0`.
- [x] T040 Crate review r1 reruns of BOT-171 and BOT-175 on stub and pi through `pi-worker.sh`. Verify: `evidence/scenario-runs.md` r5 and r6 rows PASS.
- [x] T041 Crate review r2 P2-1 and P2-2: the identity test section is named for what it covers, the ten cases drop the round label, and the shared-alias case expects the at-sign list to open (`RT/bots-tui/tests/chat/identity.rs`). Verify: `cargo test --locked --test chat identity::` 39 passed in `116f91906a2`.
- [x] T042 Crate review r2 P2-3: `chat_search_line` no longer builds the old 48-cell rename text (`RT/bots-tui/src/layout/chat.rs`). Verify: the full locked run passes.
- [x] T043 Crate review r2 P2-5: the quiet-minute PTY test budgets at the quiet pace (11) and cleans up before it judges (`RT/bots-tui/tests/pty_smoke.rs`). Verify: it passes with 8 calls; `evidence/r2-crate-quiet-pace-mutation.txt` fails it at 13 with the quiet pace set to five seconds.
- [x] T044 Crate review r2 P2-4, by coordinator ruling: the trusted alias map is built once per read into `State::aliases` and `bot_alias` is one lookup (`RT/bots-tui/src/state/identity.rs`, `src/state/mod.rs`, `src/update/reads.rs`). Verify: red `evidence/red/crate-r2-alias-map-red.txt`, green `evidence/r2-crate-alias-map-green.txt` 40 passed; release frame at 200 aliased bots 12.0 ms before, 0.84 ms after.
- [x] T045 Crate review r2 gate. Verify: `evidence/r2-crate-gates.txt`: 16 targets, 1210 passed, 0 failed, 1 ignored, exit 0; fmt and clippy 0; validator 155/0; strict `RESULT: PASSED`.
- [x] T046 A title that starts with `-` can be set: `rename` joins `FREE_TEXT_OPTIONS`, and a `--rename` with no value or followed by another flag still exits 2 (`.skilled/bin/bots.cjs`, `RT/tests/cli-chat.vitest.ts`). Verify: red `evidence/r3/red-rename-dash.txt` (1 failed, `option --rename needs a value`), green `evidence/r3/green-rename-dash.txt` (43 passed).
- [x] T047 Docs and BOT-160 name the dash-leading title, and BOT-160 reruns on the stub and on pi (`USER-GUIDE.md`, `feature-catalog/conversations/bot-identity-and-titles.md`, `PB/bot-identity/chat-title-and-rename.md`). Verify: `evidence/scenario-runs.md` dash-leading rows PASS; `evidence/r3/gates.txt`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: every scenario row in `evidence/scenario-runs.md` is PASS or a SKIP naming its blocker
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Decision Record**: See `decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A blocked task is marked `[B]` with its blocker, and the half it belongs to cannot hand off while it is open.
<!-- /ANCHOR:protocol -->

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: REQ-001 to REQ-007.
- [x] CHK-002 [P0] Technical approach defined in plan.md and `decision-record.md`.
- [x] CHK-003 [P1] Dependencies available: start commit `04a241ef5e1` holds child 005.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm run typecheck` exits 0.
- [x] CHK-011 [P0] The touched suites print no failure.
- [x] CHK-012 [P1] Every new refusal has a named reason: `title-empty`, `title-too-long`, `title-secret`, `conversation-missing`, `alias-invalid`, `alias-ambiguous`, `agents-md-too-large`, `agents-md-unreadable`.
- [x] CHK-013 [P1] Each feature lives in the module that owns its data; no new module.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] The runtime-half rows of `acceptance-criteria.md` are Met with evidence.
- [x] CHK-021 [P0] BOT-160 to BOT-167 run on the stub and on pi.
- [x] CHK-022 [P1] Edge cases tested: blank and oversized `AGENTS.md`, a long first message, an empty and a too-long rename, a missing conversation.
- [x] CHK-023 [P1] Error scenarios validated: secret in a title, alias clash, ambiguous alias, approval drift.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets; a title and an `AGENTS.md` are scanned against every stored value and the token prefixes.
- [x] CHK-031 [P0] Input validation: the alias grammar, the title length caps and the `AGENTS.md` regular-file and size checks.
- [x] CHK-032 [P1] An `AGENTS.md` changed after the approval refuses unattended runs `definition-drifted` (BOT-167).
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks and the decision record name the same fields and verbs.
- [x] CHK-041 [P1] Code comments carry the reason, with no ephemeral ids.
- [x] CHK-042 [P2] The lib README names titles, aliases and `readAgentsFile`.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Worker state lives under the gitignored `.skilled/skills/.state/vibe-runs/011-scen/`.
- [x] CHK-051 [P1] The upgrade backup folder was moved into `.state` and removed with `clean-path.sh`.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 9/9 |
| P1 Items | 11 | 11/11 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-06
<!-- /ANCHOR:summary -->

---
