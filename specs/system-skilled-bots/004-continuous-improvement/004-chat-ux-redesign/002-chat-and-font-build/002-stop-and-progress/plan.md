---
title: "Implementation Plan: Stop a chat send and show its progress"
description: "Scopes the runtime stop to one run, makes the chat send end its own run on SIGTERM and report its steps on stderr, and makes the screen send that signal on Esc and show the steps, each test first."
trigger_phrases:
  - "stop and progress plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Stop a chat send and show its progress

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript and Node for the runtime and CLI, Rust 2021 for the `bots-tui` crate |
| **Framework** | Node `child_process`, ratatui on crossterm |
| **Storage** | The run lease side files and run records under the state root |
| **Testing** | `npm test` (node:test), `cargo test --locked` |

### Overview
The stop reuses the runtime's own path: a stop file beside the run's lease, read by the run's control timer, which ends the executor's process group and records the stop. The only runtime change is a run id on `requestStop`. The chat send learns its run from the lease side file that names its request, and the screen only ever signals the child it started.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented: `spec.md` sections 2 and 3
- [x] Success criteria measurable: `spec.md` section 5
- [ ] Dependencies identified and checked: the lease side file of a live stub run names its request id

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `npm test`, `npm run typecheck` and `cargo test --locked` exit 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Signal, then the run's own stop path.

### Key Components
- **`run-control.ts` `requestStop`**: takes an optional run id and writes the stop file for that run only.
- **`bots.cjs` chat send**: on SIGTERM looks up its run through `sideFilesNaming(requestId)`, asks it to stop, waits up to its stop wait and exits. While the run is live it reads `readRunProgress` once a second and writes a step line when the event type changes.
- **`cli/write.rs` chat send**: waits with `try_wait` in poll steps instead of a blocking `wait`, reads new progress lines from its stderr file, and on a stop flag sends SIGTERM, then kills the group if the child outlives the stop wait.
- **`keys/chat.rs`**: Esc maps to a new stop action when a send is pending, and to leave otherwise.

### Data Flow
Esc sets the send's stop flag. The send worker signals its child. The CLI asks its run to stop. The run's control timer ends the executor and records the stop. The CLI exits, the worker reports a stopped send, the screen draws the turn as stopped and rereads the transcript. Progress runs the same way in reverse: run log, CLI step line, stderr file, worker, working line.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `requestStop` callers | The `stop` verb stops every live run of a bot | unchanged: it passes no run id | The existing stop tests stay green |
| `without_progress` in `cli/write.rs` | Drops the fixed progress line from a send's stderr | update: drops every step line | A unit test with three step lines and one warning |
| Chat playbook scenarios that read the working line | Expect `is working…` | update if their text changes | `rg -n "working…" manual-testing-playbook` |
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the test counts and reads the event words a stub run and one real executor run write. Implementation lands the scoped stop, the CLI's handler and step lines, then the screen's wait, Esc and working line, each with its failing test first. Verification reruns both suites, runs the stop and progress on the stub in tmux and runs the two scenarios on an external executor. `tasks.md` holds the ordered work.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The scoped stop, the step map, the step filter, the Esc mapping with and without a pending send | `npm test`, `cargo test --locked` |
| Integration | A chat send to a stub executor that sleeps, stopped by SIGTERM, with a second run of the bot left alive | node:test with a stub executor |
| Manual | Esc on a live send and the working line's steps, in the release binary on the stub, and two scenarios on an external executor | tmux, the executor CLI |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The lease side file naming its request | Internal | Green | The send cannot find its own run |
| A shipped executor that writes JSON events | External | Yellow | The step map falls back to `working` |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: Esc stops a run the screen did not start, or a landed reply is lost from the transcript.
- **Procedure**: Revert this phase's commits on the worktree branch with `git revert`. The runtime change is additive, so the `stop` verb is unaffected.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 001 closed | Implementation |
| Implementation | The event words read in setup | Verification |
| Verification | Every implementation task | Phase 003 of this parent |
<!-- /ANCHOR:phase-deps -->

---

