---
title: "SD-021 -- Citation drift scan"
description: "This scenario validates the citation drift scan for `SD-021`. It focuses on the census run printing the count lines, the totals line and the dead citations with zero model calls, and writing no file."
version: 2.3.1.0
---

# SD-021 -- Citation drift scan

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `SD-021`.

---

## 1. OVERVIEW

This scenario validates the citation drift scan for `SD-021`. It focuses on the census run printing the count lines, the totals line and the dead citations with zero model calls, and writing no file.

### Why This Matters

A skill doc that cites `file.ext:line` claims something about a line of another file, and the claim goes stale the moment that file moves or shrinks. `.skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs` counts every such citation in the prose of the tracked skill docs, resolves each against the tracked files and prints the dead ones, where the target is missing on disk or the cited line sits past the file's last line. The scenario holds the run to that one job: it must name each dead citation, call no model and leave the worktree untouched.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `SD-021` and confirm the expected signals without contradictory evidence.

- Objective: prove the run prints one count line per skill folder, the totals line and one `cite dead:` line per dead citation, ends with `exit=0` and leaves the worktree unchanged
- Real user request: `Before I trust these skill docs, can you check whether their file-and-line citations still point at the right lines, and do it without calling a model?`
- Prompt: `Run the citation drift scan and tell me which file-and-line citations are dead, whether it called a model and whether it wrote any file.`
- Expected execution process: the orchestrator snapshots the worktree, runs the scan against the repository, checks the printed `cite dead:` lines against the cited files, and diffs the worktree against the snapshot
- Expected signals: one `skill <skill>: citations=<n> in_range=<n> past_end=<n> moved_in_range=<n> moved_past_end=<n> basename_only=<n> ambiguous=<n> unresolved=<n> dead=<n>` line per skill folder, then `citations=<n> in_range=<n> past_end=<n> moved_in_range=<n> moved_past_end=<n> basename_only=<n> ambiguous=<n> unresolved=<n> refused=<n> dead=<n> corpus=skills commit=<sha12>`, one `cite dead: <doc>:<line> -> <target>:<line>` line per dead citation (or none), and `exit=0`
- Desired user-visible outcome: the author sees every dead citation named by its citing and cited line, and sees that the run called no model and wrote no file
- Pass/fail: PASS if every expected signal appears, the run ends with `exit=0` and the worktree diff is empty, FAIL if the run exits non-zero, a count line or the totals line is missing, or the worktree changed

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Run the citation drift scan and tell me which file-and-line citations are dead, whether it called a model and whether it wrote any file.`

| Feature ID | Feature Name | Scenario Name / Objective | Exact Prompt | Exact Command Sequence | Expected Signals | Evidence | Pass/Fail Criteria | Failure Triage |
|---|---|---|---|---|---|---|---|---|
| SD-021 | Citation drift scan | Print the count lines and the dead citations with zero model calls and no file written | `Run the citation drift scan and tell me which file-and-line citations are dead, whether it called a model and whether it wrote any file.` | 1. `bash: SCRATCH=$(mktemp -d /tmp/cite-drift-scan.XXXXXX)` -> 2. `bash: git status --porcelain > "$SCRATCH/before.txt"` -> 3. `bash: node .skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs > "$SCRATCH/census.txt"; code=$?; cat "$SCRATCH/census.txt"; echo "exit=$code"` -> 4. `bash: grep -c '^skill ' "$SCRATCH/census.txt"` -> 5. `bash: grep '^cite dead:' "$SCRATCH/census.txt"` -> 6. `bash: git status --porcelain > "$SCRATCH/after.txt"; diff "$SCRATCH/before.txt" "$SCRATCH/after.txt"; echo "exit=$?"` -> 7. `bash: rm -rf "$SCRATCH"` | Step 3 prints one `skill <skill>: citations=<n> in_range=<n> past_end=<n> moved_in_range=<n> moved_past_end=<n> basename_only=<n> ambiguous=<n> unresolved=<n> dead=<n>` line per skill folder, then the totals line carrying `corpus=skills` and `commit=<sha12>`, one `cite dead: <doc>:<line> -> <target>:<line>` line per dead citation (or none), then `exit=0`. Step 4 prints the number of `skill` lines, which is one per skill folder read. Step 5 shows each dead citation with a target that is missing on disk or cited past its last line. Step 6 shows an empty diff and `exit=0` | The prompt, the reply text and the full output of step 3 with its exit line, the count of step 4, the `cite dead:` lines of step 5 and the diff of step 6 | PASS if every signal appears, step 3 ends with `exit=0` and step 6 shows an empty diff. FAIL if step 3 exits non-zero, a count line or the totals line is missing, a `cite dead:` target resolves in range, or step 6 shows a changed file | 1. A missing `skill` line for a skill folder means the scan skipped it, so confirm the folder holds a tracked doc with a citation in prose. 2. A `cite dead:` line whose target exists means the cited line sits past the file's last line, so read the target's line count before treating it as a scan fault. 3. A changed worktree means the run wrote a file, which the scan must never do |

### Commands

1. `bash: SCRATCH=$(mktemp -d /tmp/cite-drift-scan.XXXXXX)`
2. `bash: git status --porcelain > "$SCRATCH/before.txt"`
3. `bash: node .skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs > "$SCRATCH/census.txt"; code=$?; cat "$SCRATCH/census.txt"; echo "exit=$code"`
4. `bash: grep -c '^skill ' "$SCRATCH/census.txt"`
5. `bash: grep '^cite dead:' "$SCRATCH/census.txt"`
6. `bash: git status --porcelain > "$SCRATCH/after.txt"; diff "$SCRATCH/before.txt" "$SCRATCH/after.txt"; echo "exit=$?"`
7. `bash: rm -rf "$SCRATCH"`

### Expected

Step 3 reads every tracked skill doc at `HEAD`, takes its citations from prose only, and prints one `skill` line per skill folder with the per-skill counts, then the totals line with the `commit` it read at. A resolved target that is missing on disk, or cited past its last line, is dead and prints as `cite dead: <doc>:<line> -> <target>:<line>`. Step 4 counts the `skill` lines, so it prints one number per skill folder read. Step 5 lists the dead citations, which the operator checks against the cited files. Step 6 shows an empty diff, because the scan opens its inputs read-only and writes no file.

### Evidence

Capture the prompt and reply text and the complete output of step 3, including every `skill` line, each `cite dead:` line and the `exit=` line, with the count of step 4 and the diff and exit line of step 6.

### Pass / Fail

- **Pass**: every expected signal appears, step 3 ends with `exit=0`, each `cite dead:` line names a target that is missing or short, and step 6 shows an empty diff with `exit=0`.
- **Fail**: step 3 exits non-zero, a `skill` line or the totals line is missing, a `cite dead:` target resolves in range, or step 6 shows a changed file.

### Failure Triage

1. A missing `skill` line for a skill folder means the scan skipped it. Confirm the folder holds a tracked document with a citation in its prose, because a citation inside a fenced code block is an example and never counted.
2. A `cite dead:` line whose target exists on disk means the cited line sits past that file's last line. Read the target's line count before treating the finding as a scan fault.
3. A changed worktree means the run wrote a file. The scan must leave the tree byte-identical, so a new or edited path points at the invocation rather than the corpus.

### Optional Supplemental Checks

Run `node .skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs --moved` and confirm it adds one `cite moved: <family> <doc>:<line> -> <target>:<line> now <path> (<status>)` line per citation that resolves through the redirect table, that each named path exists, and that every other line matches the default run.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [`../manual-testing-playbook.md`](../manual-testing-playbook.md) | Root directory page and scenario summary |
| [`../../feature-catalog/document-validation/citation-drift-scan.md`](../../feature-catalog/document-validation/citation-drift-scan.md) | Feature-catalog source describing the implementation contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| [`../../shared/scripts/cite-drift-scan.mjs`](../../shared/scripts/cite-drift-scan.mjs) | The counts, the resolution and the CLI entry point |
| [`../../scripts/tests/test-cite-drift-scan.mjs`](../../scripts/tests/test-cite-drift-scan.mjs) | The extraction and resolution cases on a fixture repository |

---

## 5. SOURCE METADATA

- Group: DOCUMENT VALIDATION
- Playbook ID: SD-021
- Canonical root source: [`../manual-testing-playbook.md`](../manual-testing-playbook.md)
- Feature file path: `document-validation/citation-drift-scan.md`
