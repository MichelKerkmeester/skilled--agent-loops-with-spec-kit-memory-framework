---
title: "Implementation Plan: Open work loop for bots refinement research"
description: "Plan to reconcile the build records, verify the documented behavior, update the catalog and playbook, then run evidence-gated review cycles until convergence."
trigger_phrases:
  - "open work loop plan"
  - "bots refinement implementation plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 11: open-work-loop

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript, Node.js, shell and Rust |
| **Framework** | Vitest and Cargo |
| **Storage** | Existing bots state and JSON fixtures, isolated in a disposable checkout |
| **Testing** | Vitest, Cargo tests, manual playbook scenarios and the terminal app |

### Overview
First, verify the supplied build and close the two phase records from observed test and live-check results. Then correct confirmed scorer and architecture drift, reconcile the feature catalog and playbook, and run every changed scenario in an isolated checkout. Finally, repeat the six-area review loop, apply only fixes that meet the evidence bar, run all five gates for each change and stop at the first documented convergence condition.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The working branch is `worktrees/671-bots-refinement-research`, and `03be0cd9913` is an ancestor of its current head. Verify: `git branch --show-current` prints the branch name and `git merge-base --is-ancestor 03be0cd9913 HEAD` exits 0.
- [ ] A disposable checkout uses the build commit and an isolated bot state root. Verify: `git rev-parse --short HEAD` prints `03be0cd9913`, and `git status --short` prints nothing before setup.
- [ ] The executor routes and local test toolchains are available. Verify: `node --version`, `cargo --version` and the selected CLI smoke checks exit 0.

### Definition of Done
- [ ] All acceptance criteria are met or a P2 limitation has a recorded evidence-bar reason. Verify: every AC row is `Met` or has a supported waiver.
- [ ] The bots runtime suite passes. Verify: `cd .skilled/skills/system-skilled-bots/runtime && npm test` prints passing Vitest totals and exits 0.
- [ ] The bots terminal app gates pass. Verify: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`, `cargo fmt --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --check` and `cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings` exit 0.
- [ ] The post-commit leg passes. Verify: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: N passed, 0 failed` and exits 0.
- [ ] Every new or changed scenario has a command, captured output and verdict in the cycle record. Verify: each scenario entry in `cycles.md` has all three fields.
- [ ] Every closed cycle has a commit on the named branch, and the converged branch is pushed. Verify: `git log --oneline` lists each cycle commit and the remote contains the converged head.

<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Evidence-gated repeat loop

### Key Components
- **Stage 1 closer**: reconciles prior phase records only after their tests and live checks produce evidence.
- **Behavior map**: keeps the feature catalog, manual playbook and current code aligned.
- **Cycle runner**: fans out a review for one area, applies evidence-backed fixes, runs gates and appends the cycle record.

### Data Flow
Build state and reproduction evidence enter the packet. Review findings are ranked and checked against the decision records. A failing-first test or observed scenario proves each accepted change. The main session reruns the five gates, writes the cycle and scenario evidence, commits the closed cycle and checks convergence before continuing.

<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/hub-router.json` and `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts` | Router vocabulary and phrase scoring | Update the scorer only after reproducing the plural false match | `bots run` routes to run and `bots runs` routes to status with a regression test |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `.skilled/bin/bots.cjs` | CLI verb reference and its source | Refresh stale line citations | Each cited function or verb exists at the cited current line |
| `.skilled/skills/system-skilled-bots/runtime/lib/` and `.skilled/skills/system-skilled-bots/runtime/tests/` | Runtime behavior and regression tests | Update only for evidence-backed failures | A failing-first test passes after the smallest fix |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/` | Terminal app behavior and design frames | Update only for evidence-backed UI failures | Cargo tests and the approved frame comparisons pass |
| `.skilled/skills/system-skilled-bots/feature-catalog/`, `.skilled/skills/system-skilled-bots/manual-testing-playbook/` and `.skilled/commands/bots/` | User-facing behavior documentation and command assets | Align each surface with the shipped build | Catalog and playbook searches find every required behavior and the command drift test passes |
| `specs/system-skilled-bots/005-bots-refinement-research/` and related phase folders | Planning and completion records | Reconcile only from observed evidence | Every task and completion statement has a result in its owning record |

Required inventories:
- Same-class producers: `rg -n --fixed-strings "bots run" .skilled/skills/system-skilled-bots .skilled/skills/system-skilled-advisor/runtime/lib/scorer`.
- Consumers of changed symbols: `rg -n --fixed-strings "bots run" .skilled/skills/system-skilled-advisor/runtime .skilled/skills/system-skilled-bots`.
- Matrix axes: singular `bots run` versus plural `bots runs`, case and punctuation, RUN versus STATUS destination, direct request versus quoted or negated mention.
- Algorithm invariant: a phrase match ends at a word boundary. `bots runs` must not satisfy the `bots run` keyword, while the singular phrase still routes to run. Check direct, quoted and punctuated forms before and after the smallest scorer change.

<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

- **Setup**: Verify the branch and build baseline, capture the phase 004 payload result, read the dependent phase records and prepare a disposable checkout.
- **Implementation**: Close the records, run the three live checks, fix confirmed scorer and documentation drift, update the playbook and catalog, then evaluate accepted limitations.
- **Verification**: Run every changed scenario, all five gates and the six-area review loop until a convergence condition is recorded.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Runtime regressions, scorer phrase boundaries and command asset drift | Bots runtime Vitest, advisor scorer Vitest and command-assets Vitest |
| Integration | Three `/bots` routes, payload parity and post-commit enqueue behavior | Disposable checkout, `node .skilled/bin/bots.cjs` and the hook harness |
| Manual | Every new or changed playbook scenario and each requested chat exchange | Playbook command blocks, `node .skilled/bin/bots.cjs chat` and the terminal app |

<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Node.js and the installed bots runtime dependencies | Internal | Expected available | Runtime tests cannot establish the payload or behavior result |
| Rust toolchain and the locked bots-tui dependencies | Internal | Expected available | Terminal tests and UI gates remain unverified |
| cli-codex and a DeepSeek Flash route | External executor routes | Must be checked before use | Review work stays open if the selected route is unavailable |
| Disposable checkout with isolated bot state | Internal setup | Required | Live checks must not run against the operator's active state |

<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A change fails its targeted regression, any required gate is red or the diff includes work outside the listed scope.
- **Procedure**: Keep the cycle open, repair the failing change or revert that cycle's commit, rerun the affected check and all five gates, then record the final output before closing it. Push only after convergence.

<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:loop-rules -->
## 8. LOOP EXECUTION RULES

### Executors

- Use GPT Luna at max effort on the fast tier through `cli-codex` by default.
- Use DeepSeek Flash at max effort through `cli-mistral-vibe` (alias `deepseek-flash`) or `cli-opencode` on the OpenCode Go provider when the orchestrator judges it a better fit, including the required wide review fan-out for each cycle.
- Use Opus at medium effort only for a UI task after GPT Luna and DeepSeek each get it wrong twice.
- Record every switch away from the default and the reason in `cycles.md`.

### Review, Fix and Verification

- The main session verifies every worker result by checking its export or exit status, reviewing the diff, rerunning the affected tests, checking comment hygiene and running strict validation.
- A fix needs a concrete failure, path and line evidence, an explanation of why the existing guard misses it, the smallest change and a check against the decision records. Record anything short of that as an observation.
- Run all five gates for each change: bots runtime Vitest, bots-tui Cargo tests, `cargo fmt --check`, clean `cargo clippy` and the post-commit-leg test.
- Never put a spec path, phase number or identifier in a code comment.

### Rotation and Convergence

Rotate through runtime logic and CLI commands, docs and guides, slash commands and assets, CLI UX, tests, then terminal app UI and UX. Run a DeepSeek review fan-out on the selected area. Rank findings P0, P1 or P2. Commit each closed cycle on `worktrees/671-bots-refinement-research`. Stop after one full six-cycle rotation with no fix passing the evidence bar, or after two consecutive cycles find no P0 or P1. The loop runs at most 12 cycles. A cycle whose P0 and P1 count does not fall from the cycle before it, in the same area, stops the loop and asks the operator. Findings still open at a stop are recorded in `cycles.md` as follow-ups. Push the branch only after the loop stops.

<!-- /ANCHOR:loop-rules -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The supplied build commit and existing phase records | Implementation begins with a verified baseline |
| Implementation | Setup evidence and the approved payload decision | Verification begins after fixes and documents are ready |
| Verification | Implementation outputs, disposable checkout and cycle log | Packet closure and branch push |

<!-- /ANCHOR:phase-deps -->

---

