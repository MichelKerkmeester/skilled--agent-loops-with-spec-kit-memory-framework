---
title: "Goal: Phase 11: bot-identity-and-sessions"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions"
    last_updated_at: "2026-12-06T10:00:00Z"
    last_updated_by: "crate-half"
    recent_action: "Closed on the crate review r2 PASS"
    next_safe_action: "Coordinator merges both halves"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "create-goal-011-bot-identity-and-sessions"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 11: bot-identity-and-sessions

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Every bot chat session carries a title the operator can rename, every bot can carry a unique alias it is shown and addressed by, and a bot's optional `AGENTS.md` comes before every run and chat it takes part in.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | A session title comes from the conversation's first message and changes with `bots chat <bot> --rename <title>` or a Chat tab key; it shows in the Chat tab, `bots chat --list` and search results (Q160). |
| D2 | `alias` is an optional `BOT.md` key, unique within the checkout, shown on the screen, in chat replies and in notices, and `@<alias>` addresses the bot as its id does (Q161). |
| D3 | The personality file is one optional `bots/<id>/AGENTS.md` beside `BOT.md`, put before every run's prompt and every chat; the `BOT.md` body stays the task (Q162). |
| D4 | Per-bot memory gets no new work, because each bot already has its own memory file (Q159). |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `node .skilled/bin/bots.cjs chat <bot> --rename <title>` exits 0, and `node .skilled/bin/bots.cjs chat --list` then prints `<title>` for that conversation, while a new conversation lists a title taken from its first message.
- [x] Two bots in one checkout whose `BOT.md` files carry the same `alias` make `node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs <checkout-root>` exit 1 with a `FAIL:` line naming the duplicate alias.
- [x] `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0 with cases for the derived title, the rename, `@<alias>` addressing and `AGENTS.md` text placed ahead of the `BOT.md` body, each of which failed before its fix.
- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0 with cases for the Chat tab title, its rename key and the alias shown in place of the id.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored by `/create:goal` phase-add | Done | `check-goal.cjs` on this child, recorded in the commit that added this file |
| Runtime half: titles, rename, alias, `AGENTS.md` | Done | `evidence/red/` red, then green; `runtime/tests/bot-identity.vitest.ts` 15 passed |
| Runtime scenarios BOT-160 to BOT-167 | Done | `evidence/scenario-runs.md`: 16 final rows PASS on stub and pi |
| Runtime gate | Done | `evidence/gates.txt`: 1830 passed in 96 files, typecheck 0, validator 134/0, strict PASSED |
| Crate half: aliases, titles, the `t` rename, at-sign bot names | Done | `evidence/red/crate-*.txt` red, then green; `evidence/crate-gates.txt` 1198 passed in 16 targets; after review r1 1209; after review r2 `evidence/r2-crate-gates.txt` 1210 passed, 0 failed, 1 ignored in 16 targets (baseline 1209), fmt 0, clippy `-D warnings` 0, validator 155/0, strict PASSED |
| Crate scenarios BOT-170 to BOT-179 | Done | `evidence/scenario-runs.md` crate-half rows on stub and pi |
| Coordinator's review (AC-016) | Done | Crate review r2 PASS, 0 P0, 0 P1, 6 P2; P2-1, 2, 3 and 5 fixed in `116f91906a2`, P2-4 fixed in `6cf70587c1d`, P2-6 at merge |

### Deviations and findings

| Item | Note |
|------|------|
| `spec.md` filled from Q159 to Q162 before the goal | The scaffold carried no requirements, so the goal had no source; the builder deepens it |
| Criterion 1 says `bots chat --list` with no bot | The CLI needs the bot: `bots chat <bot> --list`; the scenarios and docs use that form |
| A crate full run failed a pty test five times in six | The new list read on transcript landing drew its failure over the `Ctrl+Z` notice; it is now quiet and asked once per message, and the test passes six of six |
| A rename title starting with `-` is refused by the CLI's parser | Recorded as a known limitation; the fix is in the runtime lane's `.skilled/bin/bots.cjs` |
| The brief said the key set goes from 17 to 18 | The code already held 20 keys, so it is now 21 and every doc list matches the code (ADR-002) |
<!-- /ANCHOR:log -->
