---
title: "Implementation Plan: Terminal app UI/UX testing scenarios and conversations for bots-ui"
description: "Inventory the built bots-ui surface, then have llmgateway workers draft one playbook scenario per brief, read and check each file, drive a sample in a real pty under tmux, seed six fixture transcripts and run one live smoke on a scratch state root."
trigger_phrases:
  - "terminal uiux scenarios plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Terminal app UI/UX testing scenarios and conversations for bots-ui

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown playbook scenarios, JSON fixtures, the Rust `bots-ui` binary as the system under test |
| **Framework** | sk-doc's manual-testing-playbook package contract |
| **Storage** | A throwaway world per scenario: checkout, state root, skilled tree and account folder under the system temp folder |
| **Testing** | `validate-playbook-package.cjs`, a JSON shape check for the fixtures, tmux-driven pty runs of sampled scenarios |

### Overview
An inventory of the built screen comes first, drafted by a DeepSeek worker and checked against the source. Each scenario is then drafted by one llmgateway worker (DeepSeek V4.1 Flash or GLM 5.3 Flash) from a short brief and a shared worker guide, read in full, corrected and committed by scenario group. A tmux session drives the real binary to confirm the strings a scenario quotes.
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
- [ ] `validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with the new count and `violations=0`
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
One file per scenario, registered in one root index, in the package's existing operator-scenario format.

### Key Components
- **The world block**: one bash block that builds the binary, a throwaway checkout with a `pb-chat` bot, a scratch state root and skilled tree, and the `penv`, `pbots` and `pui` helpers.
- **The stand-in reply**: an executable `$W/bin/codex` that prints `$W/reply.md`, first on PATH, so a scenario scripts a markdown, slow or failing reply with no model call.
- **The seeded conversation**: a fixture transcript written as JSON lines into the world's `conversations/pb-chat.jsonl`, which the real CLI and the screen read back.

### Data Flow
The operator opens `bots-ui`, which runs the real `bots` CLI against the world. A chat send runs the stub or the stand-in executor, the runtime appends the turns to the world's conversation file, and the next read draws them.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Every scenario's quoted strings are searched in `.skilled/crates/bots-tui/src`. A sample of scenarios is driven in a tmux pty against the release binary, and the captured frames are compared with the scenario's expected lines. The live smoke runs once, on a scratch state root, through llmgateway GLM 5.3 Flash.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

The llmgateway workers in the state folder, the release `bots-ui` binary built from this worktree, and tmux for the pty runs.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Revert the lane's commits. The scenarios, fixtures and amendments are documentation and test data only, and no runtime or crate source changes.
<!-- /ANCHOR:rollback -->

---
