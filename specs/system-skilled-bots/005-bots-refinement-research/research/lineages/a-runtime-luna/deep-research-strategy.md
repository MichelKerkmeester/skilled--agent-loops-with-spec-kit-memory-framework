---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Where can state-file rewrites, queue moves, runner exit paths or unbounded stores lose, repeat or hide work? Covers plan Q2, Q3, Q6, Q9 and Q10.
- [x] Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.
- [ ] Can two unattended launchd or systemd launches for one bot race the slot snapshot write before the per-bot lease is acquired?
- [x] Can a failed post-commit enqueue for a commit SHA be retried safely without creating duplicate requests?
- [x] For needs-you notices, which queued, uncertain, or failed channel-send states remain visible to the operator?
- [ ] What operator-supported recovery or deletion path exists for quarantined requests, and which records can be pruned without losing actionable work?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
No source, command, test, or spec edits. No tests, builds, or live bots. Do not reopen 001, 003, or 004 decisions or fixes unless HEAD evidence contradicts them. Do not expand beyond current bot runtime failures. Keep all generated artifacts inside the a-runtime-luna lineage.

---

## 5. STOP CONDITIONS
Run 12 iterations unless the workflow reaches an unrecoverable state, three consecutive failed iterations, or the 120 minute duration cap. Convergence is telemetry only under stopPolicy max-iterations.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Can a failed post-commit enqueue for a commit SHA be retried safely without creating duplicate requests?
- For needs-you notices, which queued, uncertain, or failed channel-send states remain visible to the operator?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- following each writer to its call site separated atomic replacement from serialization and exposed that scheduled slot accounting precedes the run lease. (iteration 1)
- following the enqueue result from queue code to the hook exposed that the hook discards the exact failure signal the CLI produces. (iteration 2)
- following the source key through request construction, hashing and the exclusive seen marker exposed the exact duplicate sequence. (iteration 3)
- following the hold branch through record creation and both read surfaces showed where the missed slot and open item remain visible. (iteration 4)
- following each folder from its writer to its readers and the shared retention planner separated a safely prunable completed archive from quarantine records that may still represent recoverable work. (iteration 5)
- following the failure to both its scheduler log and the status projection showed that the event is not lost, but its health is absent from the primary operator view. (iteration 6)
- comparing the installer and both renderers showed multiple cron expressions share one job, which narrows the race question without assuming scheduler behavior outside the repository. (iteration 7)
- following the same SHA through the queue's ordered writes distinguished a retry that can enqueue from one that only returns duplicate. (iteration 8)
- following the item and run ids across the queue, run record and status output showed where the outcome was retained and where the item view dropped it. (iteration 9)
- comparing the two renderers with the backend tests separated an intentional host difference from an implementation gap. (iteration 10)
- Reading the predicate used for the chat attention count beside the inbox row predicate surfaced a concrete state mismatch that a broad symbol search obscured. (iteration 11)
- Reading the router, selected workflow, presentation contract and CLI exit-code reference together let me check whether the user-visible result stays connected to the runtime outcome. (iteration 12)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the scheduler-specific overlap is not established by the state writer alone. (iteration 1)
- the test and playbook evidence establish expected behavior and manual triage, but do not cover a failed enqueue command with no request written. (iteration 2)
- code proves which checkout the drain runs from, but repository evidence does not establish whether that checkout mismatch is a user-visible error in the held worktree case. (iteration 3)
- the local code proves delivery routing intent, but channel-specific send outcomes still need a separate pass. (iteration 4)
- the code exposes quarantine summaries but no supported recovery or pruning workflow, so it cannot establish a safe retention horizon. (iteration 5)
- the current status model intentionally separates non-bot service jobs, so it does not expose intake state as a bot row. (iteration 6)
- atomic replacement only guarantees complete files; the repository does not demonstrate whether a second scheduled invocation can reach the same read-modify-write window. (iteration 7)
- the existing queue tests do not inject the final rename failure, so this boundary is established from the implementation and the held 004 decision rather than a failure test. (iteration 8)
- the terminal screen and chat frontend were outside this pass, so their item-level presentation remains unknown. (iteration 9)
- repository tests use seams and golden files, so they cannot confirm how a supported host scheduler behaves at runtime. (iteration 10)
- The first search over guessed TypeScript chat paths failed because the proposed filenames were absent; the initial Rust search was also too broad and its output was truncated. (iteration 11)
- None of the reviewed sources showed a failure; this pass closes only the `/bots:run` result surface and does not generalize to the other three commands. (iteration 12)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A blanket lock recommendation based only on short synchronous read-modify-write windows. No unattended collision was proven in this pass. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A blanket lock recommendation based only on short synchronous read-modify-write windows. No unattended collision was proven in this pass.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A blanket lock recommendation based only on short synchronous read-modify-write windows. No unattended collision was proven in this pass.

### A blind quarantine cap; the request may remain useful for recovery, and the code evidence does not establish a safe deletion point. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A blind quarantine cap; the request may remain useful for recovery, and the code evidence does not establish a safe deletion point.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A blind quarantine cap; the request may remain useful for recovery, and the code evidence does not establish a safe deletion point.

### A broad search across guessed `runtime/lib/chat.ts` and `runtime/lib/conversation*.ts` paths failed because those files do not exist. Narrowing to the Rust inbox and attention modules exposed the relevant predicate split. No further search on the guessed paths is recommended. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: A broad search across guessed `runtime/lib/chat.ts` and `runtime/lib/conversation*.ts` paths failed because those files do not exist. Narrowing to the Rust inbox and attention modules exposed the relevant predicate split. No further search on the guessed paths is recommended.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A broad search across guessed `runtime/lib/chat.ts` and `runtime/lib/conversation*.ts` paths failed because those files do not exist. Narrowing to the Rust inbox and attention modules exposed the relevant predicate split. No further search on the guessed paths is recommended.

### A new recommendation to namespace resume request IDs: the current behavior matches the held 004 limitation, and no new evidence overturns its operator-question status. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A new recommendation to namespace resume request IDs: the current behavior matches the held 004 limitation, and no new evidence overturns its operator-question status.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new recommendation to namespace resume request IDs: the current behavior matches the held 004 limitation, and no new evidence overturns its operator-question status.

### A separate alert for every scheduled slot held by the same unanswered item; the existing item and recorded refusal expose the blocker. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A separate alert for every scheduled slot held by the same unanswered item; the existing item and recorded refusal expose the blocker.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A separate alert for every scheduled slot held by the same unanswered item; the existing item and recorded refusal expose the blocker.

### Adding a new exit-5 or exit-6 result message to `/bots:run`; the existing presentation already distinguishes each outcome and names its next step. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: Adding a new exit-5 or exit-6 result message to `/bots:run`; the existing presentation already distinguishes each outcome and names its next step.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a new exit-5 or exit-6 result message to `/bots:run`; the existing presentation already distinguishes each outcome and names its next step.

### Adding launchd parity for systemd calendar catch-up or interval timers. The current difference is explicit in the renderer and pinned by tests, and no failure evidence contradicts it. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Adding launchd parity for systemd calendar catch-up or interval timers. The current difference is explicit in the renderer and pinned by tests, and no failure evidence contradicts it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding launchd parity for systemd calendar catch-up or interval timers. The current difference is explicit in the renderer and pinned by tests, and no failure evidence contradicts it.

### Automatically pruning seen markers from timestamp-free sources; the marker is their only replay defense and the 004 decision holds that at-most-once behavior. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Automatically pruning seen markers from timestamp-free sources; the marker is their only replay defense and the 004 decision holds that at-most-once behavior.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Automatically pruning seen markers from timestamp-free sources; the marker is their only replay defense and the 004 decision holds that at-most-once behavior.

### No direct cross-checkout drain test surfaced in the searched runtime test files; the held behavior remains unverified as a failure. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: No direct cross-checkout drain test surfaced in the searched runtime test files; the held behavior remains unverified as a failure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No direct cross-checkout drain test surfaced in the searched runtime test files; the held behavior remains unverified as a failure.

### No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched; status currently groups quarantine records for reporting. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched; status currently groups quarantine records for reporting.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched; status currently groups quarantine records for reporting.

### No intake-specific health row or persistent startup result is present in the status report shape inspected; the existing failure evidence is the scheduler's log file. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: No intake-specific health row or persistent startup result is present in the status report shape inspected; the existing failure evidence is the scheduler's log file.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No intake-specific health row or persistent startup result is present in the status report shape inspected; the existing failure evidence is the scheduler's log file.

### No repository evidence found that simulates launchd or systemd starting the same scheduled job twice while its slot snapshot is being written. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: No repository evidence found that simulates launchd or systemd starting the same scheduled job twice while its slot snapshot is being written.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: No repository evidence found that simulates launchd or systemd starting the same scheduled job twice while its slot snapshot is being written.

### None. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### None. The code and CLI paths answered the state mapping question. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: None. The code and CLI paths answered the state mapping question.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None. The code and CLI paths answered the state mapping question.

### None. The run command's router, workflow and presentation assets were present and internally aligned for the reviewed exit outcomes. -- BLOCKED (iteration 12, 1 attempts)
- What was tried: None. The run command's router, workflow and presentation assets were present and internally aligned for the reviewed exit outcomes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None. The run command's router, workflow and presentation assets were present and internally aligned for the reviewed exit outcomes.

### Recommending a blanket snapshot lock solely because `recordScheduledFire` is a synchronous read-modify-write; the strategy marks that approach BLOCKED without a proven unattended collision. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Recommending a blanket snapshot lock solely because `recordScheduledFire` is a synchronous read-modify-write; the strategy marks that approach BLOCKED without a proven unattended collision.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending a blanket snapshot lock solely because `recordScheduledFire` is a synchronous read-modify-write; the strategy marks that approach BLOCKED without a proven unattended collision.

### Recommending a scheduler lock based on the unproven same-job overlap hypothesis. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Recommending a scheduler lock based on the unproven same-job overlap hypothesis.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending a scheduler lock based on the unproven same-job overlap hypothesis.

### Recommending that the marker be removed or replayed after a failed rename; the 004 at-most-once decision still governs that behavior. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Recommending that the marker be removed or replayed after a failed rename; the 004 at-most-once decision still governs that behavior.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Recommending that the marker be removed or replayed after a failed rename; the 004 at-most-once decision still governs that behavior.

### Reopening or changing send retry and at-most-once behavior. This pass found a visibility gap and no delivery-state decision in the targeted 004 decision-record search. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Reopening or changing send retry and at-most-once behavior. This pass found a visibility gap and no delivery-state decision in the targeted 004 decision-record search.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reopening or changing send retry and at-most-once behavior. This pass found a visibility gap and no delivery-state decision in the targeted 004 decision-record search.

### Repeating the runtime/CLI search for quarantine recovery or pruning APIs. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Repeating the runtime/CLI search for quarantine recovery or pruning APIs.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Repeating the runtime/CLI search for quarantine recovery or pruning APIs.

### Repeating the strategy's recovery/prune-API search, which is listed as exhausted. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Repeating the strategy's recovery/prune-API search, which is listed as exhausted.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Repeating the strategy's recovery/prune-API search, which is listed as exhausted.

### The 003 decision-record search found no state rewrite, slot snapshot or lock decision that supersedes the 004 hold. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The 003 decision-record search found no state rewrite, slot snapshot or lock decision that supersedes the 004 hold.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 003 decision-record search found no state rewrite, slot snapshot or lock decision that supersedes the 004 hold.

### The broad search of 001/003/004 scheduler decision text did not expose a decision contradicted by current renderer or test evidence. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: The broad search of 001/003/004 scheduler decision text did not expose a decision contradicted by current renderer or test evidence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The broad search of 001/003/004 scheduler decision text did not expose a decision contradicted by current renderer or test evidence.

### The hypothesis that routine fatigue only flips a hidden switch: the code writes a needs-you item before setting the fatigue state and disabled switch. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The hypothesis that routine fatigue only flips a hidden switch: the code writes a needs-you item before setting the fatigue state and disabled switch.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The hypothesis that routine fatigue only flips a hidden switch: the code writes a needs-you item before setting the fatigue state and disabled switch.

### The post-commit test harness covers the normal enqueue, disabled and no-Node paths, but no failure injection for a nonzero enqueue command result was found in the reviewed test cases. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The post-commit test harness covers the normal enqueue, disabled and no-Node paths, but no failure injection for a nonzero enqueue command result was found in the reviewed test cases.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The post-commit test harness covers the normal enqueue, disabled and no-Node paths, but no failure injection for a nonzero enqueue command result was found in the reviewed test cases.

### The queue test covers a failure writing the temp request and a normal duplicate resend, but no failure injection for the marker-then-rename window was found. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: The queue test covers a failure writing the temp request and a normal duplicate resend, but no failure injection for the marker-then-rename window was found.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The queue test covers a failure writing the temp request and a normal duplicate resend, but no failure injection for the marker-then-rename window was found.

### Treating `unknown` as a separate stored state named `uncertain`; the queue records uncertain outcomes as `unknown`. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Treating `unknown` as a separate stored state named `uncertain`; the queue records uncertain outcomes as `unknown`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `unknown` as a separate stored state named `uncertain`; the queue records uncertain outcomes as `unknown`.

### Treating event-intake startup failures as fully silent; the CLI writes the refusal to the job's stdout/stderr log path. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating event-intake startup failures as fully silent; the CLI writes the refusal to the job's stdout/stderr log path.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating event-intake startup failures as fully silent; the CLI writes the refusal to the job's stdout/stderr log path.

### Treating every enqueue failure as retryable; the post-marker rename failure leaves a dedupe marker without an inbox request. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Treating every enqueue failure as retryable; the post-marker rename failure leaves a dedupe marker without an inbox request.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating every enqueue failure as retryable; the post-marker rename failure leaves a dedupe marker without an inbox request.

### Treating multiple routine cron starts as multiple scheduler jobs; they are merged into one bot label and one systemd service/timer pair. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Treating multiple routine cron starts as multiple scheduler jobs; they are merged into one bot label and one systemd service/timer pair.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating multiple routine cron starts as multiple scheduler jobs; they are merged into one bot label and one systemd service/timer pair.

### Treating the existing channel listener health row as coverage for event intake; status only iterates configured chat channels. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating the existing channel listener health row as coverage for event intake; status only iterates configured chat channels.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the existing channel listener health row as coverage for event intake; status only iterates configured chat channels.

### Treating the matching needs-you counts in the Chat status line and inbox row as proof that both surfaces use the same pending-answer predicate; `waiting_items` and `is_open` are separate implementations. -- BLOCKED (iteration 11, 1 attempts)
- What was tried: Treating the matching needs-you counts in the Chat status line and inbox row as proof that both surfaces use the same pending-answer predicate; `waiting_items` and `is_open` are separate implementations.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the matching needs-you counts in the Chat status line and inbox row as proof that both surfaces use the same pending-answer predicate; `waiting_items` and `is_open` are separate implementations.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A blanket lock recommendation based only on short synchronous read-modify-write windows. No unattended collision was proven in this pass. (iteration 1)
- The 003 decision-record search found no state rewrite, slot snapshot or lock decision that supersedes the 004 hold. (iteration 1)
- The hypothesis that routine fatigue only flips a hidden switch: the code writes a needs-you item before setting the fatigue state and disabled switch. (iteration 2)
- The post-commit test harness covers the normal enqueue, disabled and no-Node paths, but no failure injection for a nonzero enqueue command result was found in the reviewed test cases. (iteration 2)
- A new recommendation to namespace resume request IDs: the current behavior matches the held 004 limitation, and no new evidence overturns its operator-question status. (iteration 3)
- No direct cross-checkout drain test surfaced in the searched runtime test files; the held behavior remains unverified as a failure. (iteration 3)
- A separate alert for every scheduled slot held by the same unanswered item; the existing item and recorded refusal expose the blocker. (iteration 4)
- None. (iteration 4)
- A blind quarantine cap; the request may remain useful for recovery, and the code evidence does not establish a safe deletion point. (iteration 5)
- Automatically pruning seen markers from timestamp-free sources; the marker is their only replay defense and the 004 decision holds that at-most-once behavior. (iteration 5)
- No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched; status currently groups quarantine records for reporting. (iteration 5)
- No intake-specific health row or persistent startup result is present in the status report shape inspected; the existing failure evidence is the scheduler's log file. (iteration 6)
- Treating event-intake startup failures as fully silent; the CLI writes the refusal to the job's stdout/stderr log path. (iteration 6)
- Treating the existing channel listener health row as coverage for event intake; status only iterates configured chat channels. (iteration 6)
- No repository evidence found that simulates launchd or systemd starting the same scheduled job twice while its slot snapshot is being written. (iteration 7)
- Recommending a blanket snapshot lock solely because `recordScheduledFire` is a synchronous read-modify-write; the strategy marks that approach BLOCKED without a proven unattended collision. (iteration 7)
- Treating multiple routine cron starts as multiple scheduler jobs; they are merged into one bot label and one systemd service/timer pair. (iteration 7)
- Recommending that the marker be removed or replayed after a failed rename; the 004 at-most-once decision still governs that behavior. (iteration 8)
- The queue test covers a failure writing the temp request and a normal duplicate resend, but no failure injection for the marker-then-rename window was found. (iteration 8)
- Treating every enqueue failure as retryable; the post-marker rename failure leaves a dedupe marker without an inbox request. (iteration 8)
- None. The code and CLI paths answered the state mapping question. (iteration 9)
- Reopening or changing send retry and at-most-once behavior. This pass found a visibility gap and no delivery-state decision in the targeted 004 decision-record search. (iteration 9)
- Treating `unknown` as a separate stored state named `uncertain`; the queue records uncertain outcomes as `unknown`. (iteration 9)
- Adding launchd parity for systemd calendar catch-up or interval timers. The current difference is explicit in the renderer and pinned by tests, and no failure evidence contradicts it. (iteration 10)
- Recommending a scheduler lock based on the unproven same-job overlap hypothesis. (iteration 10)
- Repeating the runtime/CLI search for quarantine recovery or pruning APIs. (iteration 10)
- The broad search of 001/003/004 scheduler decision text did not expose a decision contradicted by current renderer or test evidence. (iteration 10)
- A broad search across guessed `runtime/lib/chat.ts` and `runtime/lib/conversation*.ts` paths failed because those files do not exist. Narrowing to the Rust inbox and attention modules exposed the relevant predicate split. No further search on the guessed paths is recommended. (iteration 11)
- Repeating the strategy's recovery/prune-API search, which is listed as exhausted. (iteration 11)
- Treating the matching needs-you counts in the Chat status line and inbox row as proof that both surfaces use the same pending-answer predicate; `waiting_items` and `is_open` are separate implementations. (iteration 11)
- Adding a new exit-5 or exit-6 result message to `/bots:run`; the existing presentation already distinguishes each outcome and names its next step. (iteration 12)
- None. The run command's router, workflow and presentation assets were present and internally aligned for the reviewed exit outcomes. (iteration 12)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
- Which queue and chain failure windows remain after cycle 06? (iteration 1)
- Which stores lack a bounded retention path? (iteration 1)
- Which run-record, routine and registered-root writers can overlap without an operator? (iteration 1)
- Can two unattended scheduler launches for one bot reach slot accounting before either holds the per-bot lease? (iteration 1)
- Does a failed post-commit enqueue have a safe, idempotent retry path for the same commit? (iteration 2)
- Where do event intake and launchd/systemd failures appear in status or operator channels? (iteration 2)
- Does an open needs-you item that suppresses scheduled slots expose the reason to the operator? (iteration 2)
- Does a same-identity drain from a checkout with a different bot definition produce an operator-visible wrong run? (iteration 3)
- Which runner exit or refusal paths leave no useful status record? (iteration 3)
- Which state stores lack a bounded retention path? (iteration 3)
- Where do event-intake and scheduler backend failures appear in status or operator channels? (iteration 4)
- Does each configured delivery surface make a needs-you item visible when its send is queued, uncertain, or fails? (iteration 4)
- What operator-facing record explains the runner's other refusal and exit paths? (iteration 4)
- Which other stores named in Q6, including conversations, memory, activity, channel queues and agent logs, lack a bound and prune caller? (iteration 5)
- Is there a supported operator recovery or removal path for a quarantined request before any retention policy is chosen? (iteration 5)
- Does each configured delivery surface make a needs-you notice visible when its send is queued, uncertain or failed? (iteration 6)
- Where do scheduler backend failures appear in `bots status` or another operator-facing surface? (iteration 6)
- Which launchd and systemd scheduler differences can cause a missed or repeated run under the documented calendar, restart, hold and read-back behaviors? (iteration 6)
- Can repository tests or documentation establish same-job scheduler overlap without relying on external platform assumptions? (iteration 7)
- Which documented systemd calendar, restart, disabled-hold and catch-up behaviors intentionally differ from launchd? (iteration 7)
- Does launchd or systemd read-back expose a failed or repeated scheduled service invocation in `bots status`? (iteration 7)
- Does the scheduler status surface expose failed or repeated scheduled jobs? (iteration 8)
- Does the Rust terminal screen or chat flow expose delivery outcomes for the specific needs-you item it displays? (iteration 9)
- How do the documented systemd calendar, restart, disabled-hold and catch-up behaviors differ from launchd? (iteration 9)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
Frontier node F-2-008 (depth 2, scope .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, status.ts and bots CLI): What operator-supported recovery or deletion path exists for quarantined requests, and which records can be pruned without losing actionable work?

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Packet plan: specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md. Read-first history: specs/system-skilled-bots/004-continuous-improvement/cycles.md and implementation-summary.md; .skilled/skills/system-skilled-bots/ARCHITECTURE.md; the 001, 003 and 004 decision records; prior reference-repo research. Target areas include runtime state and queue, chain recovery, retention, event intake, launchd/systemd, runners and routines. No resource map exists at the parent packet. Sibling lineages contain the same research topic, but this lineage uses its own state only.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 12
- Convergence threshold: 0.05
- Per-iteration budget: [from config.maxToolCallsPerIteration] tool calls, [from config.maxMinutesPerIteration] minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: [from config.lineage.generation]
- Started: 2026-12-09T21:45:48.000Z
