# Stage 1 Assessment — Open Work Loop

## Review summary

- Overall assessment: REQUESTED_CHANGES
- Recommendation: REQUESTED_CHANGES
- Advisory score: 92/100
- Files reviewed: `request-queue.ts`, `conversation.ts`, `bots.cjs`, bots-tui state, update, layout, CLI and key modules, `write-frames.sh`, the named phase specs and decision records, and `research/combined-synthesis.md`.
- Baseline used: `sk-code` review floor and default lens, including `review-core.md` sections 2–8 and the security, code-quality, fix-completeness and test-quality checklists.
- Surface evidence used: UNKNOWN. The quality-gate resolver was not run under this assessment's command restriction, so the review is baseline-only and applies no inferred surface overrides.
- Quality gate evidence: absent.
- Rule sources: `.skilled/skills/sk-code/sk-code-review/references/review-core.md`, `.skilled/skills/sk-code/sk-code-review/assets/security-checklist.md`, `.skilled/skills/sk-code/sk-code-review/assets/code-quality-checklist.md`, `.skilled/skills/sk-code/sk-code-review/assets/fix-completeness-checklist.md`, `.skilled/skills/sk-code/sk-code-review/assets/test-quality-checklist.md`, and the cited phase decisions. Overrides: none. Refused: none. Ignored: none. Conflicts: none.
- Path convention: `bots-tui/...` and `runtime/...` resolve under `.skilled/skills/system-skilled-bots/`; phase specs and `research/...` resolve under `specs/system-skilled-bots/005-bots-refinement-research/` unless a longer path is shown.

Score breakdown: correctness 26/30, security 25/25, patterns 18/20, maintainability 13/15, performance 10/10. The score is advisory; the open P1 finding determines the status.

## Findings

### P0 - Critical

None.

### P1 - High

1. **Chat send can hide the quarantine cause behind a last-chat warning.**

   - Case: a user sends a chat message while the `last-chat.json` write fails, but the queue and drain still run and quarantine the request. The CLI writes the nonfatal last-chat warning first at `.skilled/bin/bots.cjs:1533-1534`, then writes the quarantine reason at `.skilled/bin/bots.cjs:1588-1589`. The TUI's `cli_line` returns the first `bots:` line at `bots-tui/src/cli/write.rs:328-333`, and the send error uses that selected line at `bots-tui/src/cli/write.rs:447-457`. The user sees the metadata warning instead of why the request was quarantined.
   - Why the guard misses it: the selector filters out executor chatter by prefix, but treats multiple CLI-authored `bots:` lines as interchangeable and stops at the first one. `recordLastChat` deliberately catches a failed write and allows the already queued send to continue (`runtime/lib/conversation.ts:480-490`).
   - Smallest change: in `cli_line`, prefer a `bots:` line containing ` quarantined: `, falling back to the current first-`bots:` behavior when no quarantine line exists. This keeps the producer's existing diagnostics and surfaces the cause line required by `003-chat-exit/spec.md:61,133`.
   - Proving test: add a focused `cli_line` test with a last-chat warning followed by a quarantine line; assert the quarantine line is selected. Also assert the current first-line fallback when no quarantine line is present. The test should use the same two-line stderr sequence produced by the branches above.
   - Decision check: this changes only TUI selection. It preserves the CLI's quarantine-cause line and does not change the accepted send or quarantine behavior in `003-chat-exit`.

Adversarial self-check:

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
| --- | --- | --- | --- | --- |
| 1 | P1 | The user still sees a real warning, and the two failures require separate state and request paths. | Both branches are reachable independently; the displayed warning conceals the failed request's outcome, and the existing contract requires the cause to be shown. | Confirmed, P1 |

### P2 - Suggestion

None.

## Item assessments

### 1. Answer drafts for closed items — KEEP

`bots-tui/src/state/mod.rs:312` holds answer drafts in process state. `bots-tui/src/update/lists.rs:333-340` stores a nonempty answer when the next-item walk leaves a prompt, while `bots-tui/src/update/overlay.rs:57-63` restores and removes it when that item is reopened. There is no cleanup when a later inbox read shows the item closed, so a closed item's text can remain in memory until the TUI exits. No user-visible failure or unbounded growth is demonstrated by the evidence. The smallest candidate would prune drafts against the open item IDs after a successful inbox read, but phase `006-answer-send-safety/spec.md:87` explicitly leaves pruning out of scope and says this phase adds none. KEEP avoids reversing that accepted choice.

### 2. Resend key after editing the same conversation — KEEP

`bots-tui/src/layout/chat.rs:197-199` shows the resend key when `notice_target` still matches the shown bot and conversation. Editing the shared draft does not clear that target, but Enter sends the current visible draft; the key does not silently send the old refused text. The smallest candidate would clear `notice_target` on the first draft edit. Phase `006-answer-send-safety/spec.md:88` explicitly accepts the key remaining while the operator composes in that conversation, so the proposed change would conflict with the accepted behavior.

### 3. Same-SHA enqueue retry after rename failure — KEEP

`runtime/lib/request-queue.ts:211-229` creates the exclusive seen marker before renaming the temp request. If the rename fails, the catch removes the temp file but keeps the marker; a later retry sees that marker and reports duplicate (`:218-227`). A user can hit this when the enqueue rename fails and then manually retries the same commit SHA. The smallest candidate would remove that marker only in the caught rename-failure branch, with a test that injects one rename failure and proves a retry of the same SHA enqueues. That would alter the at-most-once choice: `007-commit-hook-trace/spec.md:99,171` records the marker rule and explicitly leaves same-SHA retry as a limitation. The current phase authorizes reassessment, not reversal of that decision, so criterion (e) fails.

### 4. Terminal title waiting count lags until inbox poll — KEEP

`bots-tui/src/update/reads.rs:214` refreshes `open_count` only on an Inbox read; `bots-tui/src/app.rs:636-643` retitles from that cached value, and `reads.rs:72-73` schedules the next poll after five or ten seconds. The title can therefore be stale until that poll. The smallest candidate would recompute the cached count on the answer/send transition, but `009-screen-cues/spec.md:104,179` explicitly accepts the lag until the next poll. No blocked action or incorrect list state is shown.

### 5. Quarantine cause hidden by a last-chat write warning — FIX

The reproducing path and selector are Finding 1. A nonfatal `recordLastChat` failure writes a first `bots:` line and does not stop the send (`runtime/lib/conversation.ts:480-490`, `.skilled/bin/bots.cjs:1533-1534`). If the queued request is quarantined, `sendMessage` writes the cause on a later `bots:` line (`.skilled/bin/bots.cjs:1588-1589`). `bots-tui/src/cli/write.rs:328-333` selects only the first such line, so the screen misses the cause. The smallest change and proving test are stated in Finding 1. It leaves the producer's required quarantine line intact and does not change the phase's accepted outcome contract.

### 6. `design/write-frames.sh` and packet design copies — KEEP for this assessment

The script has no dry-run option. It runs frame-writing Cargo tests with `BOTS_FRAMES_WRITE=1` (`write-frames.sh:25-27`), which can regenerate the crate's `design/mockups.md` and `design/chat-mockups.md`, then copies those into `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/chat-mockups.md` (`:20-21,29-41`). It then runs the regular test set (`:46-58`).

The script describes itself as the manual sync after an intended glyph or width change. Running it would be the intended sync operation after such a change, but it is not right in this assessment: there is no dry form, it writes four design artifacts, and the allowed write surface is this report only. I did not compare the source and packet copies byte-for-byte because the permitted command set excludes a file comparison command. KEEP here means do not execute the script under this task's scope; it does not claim the copies match.

### 7. Observations O18, O9 and O19–O22

**O18 — Ctrl+C on theme list and detail: KEEP.** The observation is recorded at `research/combined-synthesis.md:295`. The earlier decision says Ctrl+C remains unbound in the new modes where Esc closes (`specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:1953`); the theme key map exposes Esc for restoring the preview (`bots-tui/src/keys/theme.rs:48-52`). A Ctrl+C mapping would reverse that accepted choice. No blocked user path is shown while Esc remains available.

**O9 — unpinned screen failure state: KEEP.** The observation is at `research/combined-synthesis.md:286`; the mockup already depicts the failed read note and CLI reason (`bots-tui/design/mockups.md:538-546`). The evidence identifies a test coverage gap, not an observed wrong screen state or user failure. The smallest candidate is a focused failure-frame assertion, but phase 010's accepted decision drops O9 (`decision-record.md:198`), and the present evidence does not justify reopening it.

**O19 — next-waiting clears the Inbox filter and stores no return tab: KEEP.** The observation is at `research/combined-synthesis.md:299`. `bots-tui/src/update/lists.rs:348-356` clears the filter before selecting the target because a row filter could hide it, then opens that item on Inbox. A return stack could preserve the prior tab and filter, but no data or action is shown lost; phase 010 dropped O19 (`decision-record.md:198`).

**O20 — error page keeps only the first stderr line: KEEP.** The observation is at `research/combined-synthesis.md:300`. `bots-tui/src/cli/parse.rs:145-152,186-192` confirms the first-line behavior. The read paths inspected do not establish a second, actionable repair line that the error page hides: for example, `bots.cjs:3482-3492` emits per-routine read warnings, while its JSON path still returns the routines payload and success (`:3520-3522`). The smallest candidate would aggregate read stderr, but no concrete failure for this error-page path is evidenced; phase 010 dropped O20 (`decision-record.md:198`). This is separate from the chat-write case in Finding 1.

**O21 — no recovery key on the no-rows error page: KEEP.** The observation is at `research/combined-synthesis.md:298`. The Inbox footer has `r refresh` (`bots-tui/src/keys/shell.rs:282-288`), and polling schedules another read in five or ten seconds (`bots-tui/src/update/reads.rs:72-73`). Adding the key to the error pane could make recovery more prominent, but the user already has manual and automatic recovery; phase 010 dropped O21 (`decision-record.md:198`).

**O22 — timeout and exit failures use different prefixes: KEEP.** The observation is at `research/combined-synthesis.md:299`. `bots-tui/src/cli/read.rs:75-80` labels a read timeout `bots-ui:`, while `bots-tui/src/cli/parse.rs:145-152` labels a command exit `bots:`. Both identify different failure sources and preserve the useful call and outcome. Unifying the wording is the smallest candidate, but only a style difference is established; phase 010 dropped O22 (`decision-record.md:198`).

## Positive observations

The answer draft and resend-target code preserve the typed text and tie the resend cue to the conversation. The queue's seen-marker behavior is explicit and matches the previously accepted at-most-once rule. The quarantine producer already emits the reason; the defect is the TUI's first-line selection when a separate warning precedes it.

## Iteration plan and next steps

No removals are recommended. The one change that passes the evidence bar is the targeted quarantine-line preference in `cli_line`, with the focused selection test described in Finding 1. No source change or runtime test was made as part of this assessment.

| Item | Verdict | One-line reason |
| --- | --- | --- |
| 1. Closed answer drafts | KEEP | No concrete user failure; phase 006 explicitly leaves drafts unpruned. |
| 2. Edited draft retains resend key | KEEP | Enter sends the visible draft; phase 006 explicitly accepts the cue while composing. |
| 3. Same-SHA enqueue retry | KEEP | Concrete limitation, but phase 007 explicitly keeps the at-most-once marker behavior. |
| 4. Waiting count lags | KEEP | The cached count updates on poll, as phase 009 explicitly accepts. |
| 5. Quarantine cause hidden by last-chat warning | FIX | First-`bots:` selection hides the later quarantine line; prefer that cause line and test the two-line case. |
| 6. Run `write-frames.sh` | KEEP | No dry-run; execution writes generated and packet design files outside this assessment. |
| O18. Ctrl+C on theme screens | KEEP | Esc is available and the earlier decision leaves Ctrl+C unbound. |
| O9. Failure screen unpinned | KEEP | The mockup shows the failure state; only a test gap is established. |
| O19. Next-waiting clears filter | KEEP | Clearing reveals the target and no lost action is evidenced. |
| O20. Error page first stderr line | KEEP | No actionable second read-error line is shown to be hidden. |
| O21. Error page recovery key | KEEP | Inbox exposes `r refresh` and polling retries automatically. |
| O22. Timeout/exit wording differs | KEEP | Both prefixes identify their actual failure source; only wording differs. |

Not checked: the quality-gate resolver and runtime test suites were not run under the dispatch's command restriction. The frame-copy files were not compared byte-for-byte; `write-frames.sh` has no dry-run, and running it would write beyond this report's scope.

Review status: REQUESTED_CHANGES
