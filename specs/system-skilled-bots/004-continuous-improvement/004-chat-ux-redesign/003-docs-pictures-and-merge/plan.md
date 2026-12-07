---
title: "Implementation Plan: Docs and frames that match the redesigned chat"
description: "Correct five docs of the bots terminal screen against the code, one claim at a time, then regenerate the frame documents with write-frames.sh and check the playbook package."
trigger_phrases:
  - "docs pictures and merge plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Docs and frames that match the redesigned chat

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown docs over a Rust crate |
| **Framework** | ratatui, read only |
| **Storage** | None |
| **Testing** | `cargo test` through `design/write-frames.sh`, the playbook package validator, `validate.sh --strict` |

### Overview

Five docs change: the style README, the crate README, the components README and two playbook scenarios. Each changed claim is read against the crate's code before it is written. Then `write-frames.sh` regenerates the frame documents and reruns the suites, and the playbook validator checks the package.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready

- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done

- [ ] All acceptance criteria met
- [ ] `bash <crate>/design/write-frames.sh` exits 0 with no `still failing:` line, and the playbook validator prints `PASS` with `violations=0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Docs follow code.

### Key Components

- **The crate's code**: `src/style/metrics.rs`, `src/style/sheet.rs`, `src/components/header.rs`, `composer.rs`, `chat_status.rs` and `sidebar.rs` hold the truth each doc is read against
- **`design/write-frames.sh`**: turns the frame tests into writes, copies the documents to their packet copies and reruns the suites

### Data Flow

The code draws the frames, the tests record them and the script writes them into the design documents. The READMEs describe the same frames in words.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup measures the stale lines, Implementation corrects each doc and regenerates the frames, and Verification runs the validator, the script and strict validation.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The crate's frame and look tests, unchanged code | `cargo test` through `write-frames.sh` |
| Integration | The playbook package | `validate-playbook-package.cjs --package system-skilled-bots` |
| Manual | Each changed sentence read against its code line | `git diff` beside the code |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `cargo` and the crate's lockfile | Internal | Green | The frames cannot be regenerated |
| `node` for the validators | Internal | Green | The package and the spec cannot be checked |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A doc change states something the code does not do, or the frames change in a way no code change explains.
- **Procedure**: Revert the phase's commit with `git revert <sha>`. It holds docs only.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The build merged into `main` | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | The commit and the push |
<!-- /ANCHOR:phase-deps -->

---
