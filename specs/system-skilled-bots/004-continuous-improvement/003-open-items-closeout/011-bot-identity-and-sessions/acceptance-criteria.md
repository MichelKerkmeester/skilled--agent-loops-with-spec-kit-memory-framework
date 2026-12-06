---
title: "Acceptance Criteria: Phase 11: bot-identity-and-sessions"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "bot identity acceptance criteria"
  - "session title acceptance"
  - "bot alias acceptance"
  - "bot agents md acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions"
    last_updated_at: "2026-12-06T07:30:00Z"
    last_updated_by: "runtime-half"
    recent_action: "Marked the runtime-half rows Met with evidence"
    next_safe_action: "Crate half closes AC-014 and AC-015, the review closes AC-016"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-bot-identity-and-sessions"
      parent_session_id: null
    completion_pct: 80
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_LEVEL: 3 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `011-bot-identity-and-sessions`
**Level:** 3
**Status:** In Progress
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one. `T` is `.skilled/skills/system-skilled-bots/runtime/tests`. `Pending` marks a row the crate half or the coordinator's review closes; it counts as not met.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a new conversation, When `bots chat <bot> --list` runs, Then its last column is the first human message cut at a word to 60 characters, and a first message holding a stored secret lists no title | `T/bot-identity.vitest.ts` title tests, red in `evidence/red/bot-identity-red.txt`; BOT-160 and BOT-162 PASS on stub and pi (`length=57`, `pb-secret title=none`) | Met | - |
| AC-002 | REQ-001 | Given a conversation, When `bots chat <bot> --rename <title>` runs, Then it prints `renamed <id>: <title>` with exit 0 and the title shows in `--list`, `--list --json` (`titleSource: operator`) and `--search`, and an empty, too long, secret-holding or missing-conversation rename exits 2 or 4 | `T/bot-identity.vitest.ts`, `T/cli-chat.vitest.ts`; BOT-160 PASS on stub and pi, BOT-162 `title-secret` exit 4 | Met | - |
| AC-003 | REQ-001 | Given a renamed conversation, When `--reset`, `--delete` or `--prune` removes it, Then its `<id>.title.json` goes with it | `T/bot-identity.vitest.ts` reset test; BOT-161 PASS on stub and pi | Met | - |
| AC-004 | REQ-002 | Given two bots with one `alias`, or an alias equal to an id, When `bot-check.cjs` runs, Then it fails `duplicate-alias` or `alias-id-clash` with exit 1, and a unique alias passes | `T/bot-identity.vitest.ts` checker tests; BOT-164 PASS on stub and pi | Met | - |
| AC-005 | REQ-003 | Given `alias: ada` on `pb-other`, When `@ada` is sent from the CLI, the loop, the terminal or any of the four network chats, or `bots chat ada` runs, Then the message is stored and queued under `pb-other`, and an unknown alias is refused | `T/bot-identity.vitest.ts`, `T/channel-transports.vitest.ts` (4 transports, red in `evidence/red/channel-alias-red.txt`), `T/channel-conformance.vitest.ts`; BOT-163 and BOT-165 PASS on stub and pi | Met | - |
| AC-006 | REQ-005 | Given an alias, When a CLI chat replies, Then the reply head, the working and waiting notices, the loop prompt and the terminal chat show the alias | `T/bot-identity.vitest.ts` display test; BOT-163 `ada › ` and `· ada · working…` on stub and pi | Met | - |
| AC-007 | REQ-004 | Given `bots/<id>/AGENTS.md`, When a run or chat prompt is composed, Then the file comes after the memory and before the body under its header, and a bot without the file gets the prompt it got before | `T/bot-identity.vitest.ts` placement and absent tests, `T/dispatch.vitest.ts`; BOT-166 stub `2 of 2`, pi `replies ending AHOY: 2 of 2` | Met | - |
| AC-008 | REQ-004 | Given an `AGENTS.md` over 8,192 bytes, not a regular file, or holding a secret, When a run starts or the checker runs, Then the run refuses `agents-md-too-large`, `agents-md-unreadable` or `body-secret` with exit 4 and the checker fails it | `T/bot-identity.vitest.ts`; BOT-167 PASS on stub and pi (`holds 9001 bytes, over 8192`, `run: exit=4`, `check: exit=1`) | Met | - |
| AC-009 | REQ-004 | Given an `AGENTS.md` changed after `bots enable`, When an unattended chat run starts, Then it refuses `definition-drifted` until the next approval | `T/bot-identity.vitest.ts` approval test; BOT-167 `pb-chat › failed: definition-drifted` exit 1, then exit 0 after `bots enable`, on stub and pi | Met | - |
| AC-010 | REQ-007 | Given the runtime change, When `status --json` and `chat --list --json` run, Then bot rows carry `alias`, the checkout carries `aliases`, and the list carries `alias`, `title` and `titleSource` | `T/status.vitest.ts`, `T/cli-chat.vitest.ts`, `T/bot-identity.vitest.ts`; BOT-164 `status: row=ada scope={"pb-two":"ada"}`; the contract is in `implementation-summary.md` | Met | - |
| AC-011 | REQ-006 | Given the eight runtime scenarios, When each runs on the stub and on pi GLM 5.3 Flash through a `pi-worker.sh` worker, Then each final row is PASS or a SKIP naming its blocker | `evidence/scenario-runs.md`: 16 final rows PASS; validator `scenarios=134 categories=19 operator=128 violations=0` | Met | - |
| AC-012 | REQ-007 | Given the docs, When read against the code, Then they describe the title, the rename, the alias and `AGENTS.md` | USER-GUIDE, ARCHITECTURE, `feature-catalog/conversations/bot-identity-and-titles.md`, `skilled-bot-creation/references/bot-definition.md`, `assets/bot-template.txt`, `runtime/lib/README.md` | Met | - |
| AC-013 | REQ-001 | Given the finished runtime half, When the bots gate runs under `suite-lock.sh`, Then `npm test` and `npm run typecheck` exit 0 | `evidence/gates.txt`: 96 files, 1830 passed, exit 0 (baseline 95, 1811); typecheck exit 0 | Met | - |
| AC-014 | REQ-005 | Given the crate half, When `cargo test --locked` runs, Then the Chat tab title, its rename key and the alias in place of the id are covered and it exits 0 | Crate half, worktree 656 | Pending | - |
| AC-015 | REQ-003 | Given the composer in the Chat tab, When `@<alias>` is typed, Then it completes and addresses the bot like its id | Crate half, worktree 656 | Pending | - |
| AC-016 | REQ-001 | Given both halves, When the coordinator's review runs, Then it leaves no P0 or P1 open | Coordinator's review | Pending | - |
| AC-017 | REQ-001 | Given review r1's seven findings, When each fix lands, Then the opening line shows no secret-holding title, a folder at `AGENTS.md` refuses `agents-md-unreadable` without throwing, a cut never leaves a lone surrogate, bidi and zero-width characters leave titles, list and search answer with titles withheld when the vault cannot be read, the docs name who may write `AGENTS.md`, and an unrostered `@<alias>` queues nothing | Red `evidence/r1/red-identity.txt` (5 failed, exit 1), green `evidence/r1/green-identity.txt` (20 passed, exit 0); `evidence/r1/roster-alias-mutation.txt` (the new transport test fails with the gate disabled); BOT-162 and BOT-167 r1 PASS on stub and pi; `evidence/r1/gates.txt` | Met | - |
| AC-018 | REQ-001 | Given review r2's findings, When each fix lands, Then a stored value split by a zero-width space or soft hyphen never shows in a title or a rename, a derived title holds at most 240 code units and a rename at most 320 however many combining marks a character carries, an operator title holding a value stored since the rename is shown as none, and the chat loop's comment sits above `chatLoop` | Red `evidence/r2/red-titles.txt` (3 failed, exit 1), green `evidence/r2/green-titles.txt` (23 passed, exit 0); `evidence/r2/gates.txt` | Met | - |
| AC-019 | REQ-001 | Given a conversation, When `bots chat <bot> --rename "-draft notes"` runs, Then it prints `renamed <id>: -draft notes` with exit 0 and the list shows it, while a `--rename` with no value or followed by another flag exits 2, an empty title exits 2, and `title-too-long`, `title-secret` and `conversation-missing` still exit 4 for dash-leading titles | `T/cli-chat.vitest.ts` dash-leading rename test, red `evidence/r3/red-rename-dash.txt` (1 failed, `option --rename needs a value`), green `evidence/r3/green-rename-dash.txt` (43 passed, exit 0); BOT-160 PASS on stub and pi (`runs/BOT-160-stub-r3.txt`, `runs/BOT-160-external-r3.txt`); `evidence/r3/gates.txt` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** No

AC-014, AC-015 and AC-016 wait on the crate half and the coordinator's review.
<!-- /ANCHOR:closure -->
