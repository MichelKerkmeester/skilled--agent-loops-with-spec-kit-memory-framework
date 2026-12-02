---
title: "Working place line"
description: "Tells every run which checkout or worktree it works in, which branch that directory is on and where its run folder is, and records the branch and the tree on the run record."
trigger_phrases:
  - "working place line"
  - "which branch a bot runs on"
  - "bot branch and worktree"
  - "where a bot run works"
version: 1.0.1.0
---

# Working place line

## 1. OVERVIEW

Tells every run which checkout or worktree it works in, which branch that directory is on and where its run folder is, and records the branch and the tree on the run record.

An operator reading a run's prompt sees one line naming the directory the child starts in, so a report about work that landed somewhere else is caught at the source. The same two values reach the run record and the status row, so the prompt, the record and `bots status` cannot tell three different stories.

---

## 2. HOW IT WORKS

`workingPlaceLine` builds one line from three values: the directory the child starts in, the branch that directory is on and the run folder. A directory on a branch reads `Your working place is <path> on branch <branch>. This run's folder is <folder>.` A directory with no branch drops the clause and reads `Your working place is <path>. This run's folder is <folder>.` The line is one block of the prompt, after the spec-folder line and before the checkout line, and a caller that passes no working place gets no line at all.

The runner resolves the directory and the branch once, then hands the same pair to the record and to the prompt. A shared run works in the checkout and reads its branch with `git rev-parse --abbrev-ref HEAD`. A worktree run works in the tree it made and takes the branch the tree was created on. A detached HEAD, an empty answer and a git that cannot answer all read as no branch, so the line drops the clause rather than naming the literal `HEAD`, and a git that cannot answer never refuses the run.

A resumed run keeps its parked prompt, so the runner places the current line into it rather than rebuilding the prompt. A parked prompt with no line gains one after its spec-folder line, a parked line naming the same directory is replaced because a resume always has a new run folder, and a parked line naming another directory is refused as `resume-item-invalid`. The record carries `evidence.branch` and `evidence.worktreePath`: a shared run records the checkout's branch and a null tree, a worktree run records the tree and its branch, and a run refused before dispatch records neither. `bots status` appends `branch <name>` and `worktree <path>` to a row whose last run recorded them, and `bots status --json` carries `lastRun.branch` and `lastRun.worktreePath` on every row as a string or null.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | Builds the line from its prefix, branch clause and folder marker, and places it in the prompt |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | Resolves the directory and the branch once, places the line in a parked prompt and records both |
| `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts` | Shared | Reads the checkout's branch and maps a detached HEAD to no branch |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | Shared | Carries `evidence.branch` and `evidence.worktreePath` and validates them |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Shared | Appends the `branch` and `worktree` parts to a status row |
| `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` | Shared | Stores both fields in the run summary and reads an absent key as null |
| `.skilled/bin/bots.cjs` | Script | The `status` verb and its `--json` flag, which print the two fields |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts` | Vitest | Both line shapes, the absent case and the line's position in the prompt |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-parking.vitest.ts` | Vitest | The shared branch, a detached HEAD, an unreadable branch, a refusal and the three resume cases |
| `.skilled/skills/system-skilled-bots/runtime/tests/isolation.vitest.ts` | Vitest | A worktree run's line and the tree a refusal keeps |
| `.skilled/skills/system-skilled-bots/runtime/tests/run-record.vitest.ts` | Vitest | A record carrying both fields round-trips |
| `.skilled/skills/system-skilled-bots/runtime/tests/status.vitest.ts` | Vitest | The two row parts, the two JSON keys and an index built before the fields |
| `.skilled/skills/system-skilled-bots/runtime/tests/status-index.vitest.ts` | Vitest | Both fields in the stored run summary |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor/` | Fixture | Writes the prompt it received to a receipt, so the line is read without a model |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/working-place-line.md` | Manual playbook | The line for a shared run, a worktree run and a detached checkout, plus its agreement with the record |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/working-place/status-branch-and-worktree.md` | Manual playbook | The two status parts, the two JSON keys and the row that records neither |

---

## 4. SOURCE METADATA

- Group: Working Place
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `working-place/working-place-line.md`

Related references:
- [../runs/worktree-isolation.md](../runs/worktree-isolation.md) - the tree a worktree run works in and the branch it is made on
- [../runs/run-record-and-result-ledger.md](../runs/run-record-and-result-ledger.md) - the record that carries the branch and the tree
- [../status/status-and-inbox-report.md](../status/status-and-inbox-report.md) - the status row that prints both
