---
title: "SKD-015 -- A staged re-pin at a repository root copies none of the project's own folders"
description: "This scenario validates that repin --stage on a tree vendored at a project's repository root ends RESULT: STAGED with exit 0, copies none of the tree's .git, a project folder or a past repin-runs record into the stage, re-pins the staged copy and leaves the live tree and its run records alone."
catalog_applicable: false
version: 1.0.0.0
---

# SKD-015 -- A staged re-pin at a repository root copies none of the project's own folders

This file is the canonical operator contract for staging a re-pin of a tree whose root is also the project's repository root.

---

## 1. OVERVIEW

This scenario verifies that `repin --stage` on a tree that holds `.git/`, a project folder and an overlay folder with a past `repin-runs/` record ends `RESULT: STAGED` with exit 0, that none of those three reach the stage, that the staged copy moved to the new commit and that the live tree and its run records stay as they were.

### Why This Matters

A project that vendors Skilled at its repository root keeps its git history and its own folders beside the vendored ones. A stage that copied them would take as long as copying the whole repository and could fill the disk, while a re-pin reads none of them. A stage that copied past run records would carry backups the staged re-pin never reads. The stage is a rehearsal, so the live tree must come out of it unchanged.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a staged re-pin of a tree at a repository root stages only what the re-pin reads, ends `RESULT: STAGED` and leaves the live tree alone.
- Real user request: `stage the re-pin of the skilled copy vendored at our repo root first, and keep our .git and project folders out of the stage`
- Prompt: `stage the re-pin of the skilled copy vendored at our repo root first, and keep our .git and project folders out of the stage`
- Expected execution process: Build a pinned upstream checkout with two commits, extract the first one as the tree, make the tree a git repository with a project folder and a past run record in its overlay folder, write a manifest pinned to the first commit, stage a re-pin to the second commit into an empty folder, then check what reached the stage and what the live tree still holds.
- Expected signals: Step 12 prints `staged a copy of the tree in <the stage folder>`, then `copy 1 paths, delete 0 paths`, then `RESULT: STAGED`, and step 13 prints `0`. Step 14 prints `absent .git`, `absent specs` and `absent skilled-overlays/repin-runs/old-run`. Step 15 prints `v2`, step 16 prints `v1` and step 17 prints `old-run` alone.
- Desired user-visible outcome: The operator sees a clean rehearsal of the re-pin that copied only the vendored paths, and the repository's history, the project's folders and the live tree are untouched.
- Pass/fail: PASS if step 12 ends `RESULT: STAGED`, step 13 prints `0`, step 14 prints three `absent` lines, step 15 prints `v2`, step 16 prints `v1` and step 17 prints only `old-run`. FAIL if step 12 ends on any result other than `RESULT: STAGED`, step 13 prints a non-zero status, step 14 prints a `staged` line, the staged copy still reads `v1`, the live tree reads `v2`, or step 17 lists a second run record. SKIP when Node, git or tar is unavailable in the environment, with the error named.

---

## 3. TEST EXECUTION

### Exact Command Sequence

1. Run `T=$(mktemp -d)`.
2. Run `U=$(mktemp -d)`.
3. Run `S=$(mktemp -d)`.
4. Run `mkdir -p "$U/.skilled" && printf 'v1\n' > "$U/.skilled/README.md"`.
5. Run `git -C "$U" init -q && git -C "$U" add -A && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -m old`.
6. Run `OLD=$(git -C "$U" rev-parse HEAD)`.
7. Run `printf 'v2\n' > "$U/.skilled/README.md" && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -am new`.
8. Run `NEW=$(git -C "$U" rev-parse HEAD)`.
9. Run `git -C "$U" archive -o "$T.tar" "$OLD" && tar -xf "$T.tar" -C "$T" && rm "$T.tar"`.
10. Run `git -C "$T" init -q && mkdir -p "$T/specs/track" "$T/skilled-overlays/repin-runs/old-run" && printf 'project spec\n' > "$T/specs/track/spec.md" && printf '{}\n' > "$T/skilled-overlays/repin-runs/old-run/report.json"`.
11. Run `printf '%s\n' "{\"schemaVersion\":1,\"pin\":{\"upstream\":\"fixture\",\"checkout\":\"$U\",\"commit\":\"$OLD\"},\"layoutLinks\":[],\"overlays\":[],\"regenerate\":[],\"verifyGenerated\":[]}" > "$T/skilled-overlays/overlay-manifest.json"`.
12. Run `node .skilled/commands/doctor/scripts/overlay-engine.cjs repin --upstream "$U" --to "$NEW" --stage "$S" --root "$T"`.
13. Run `echo $?`.
14. Run `for p in .git specs skilled-overlays/repin-runs/old-run; do if [ -e "$S/$p" ]; then echo "staged $p"; else echo "absent $p"; fi; done`.
15. Run `cat "$S/.skilled/README.md"`.
16. Run `cat "$T/.skilled/README.md"`.
17. Run `ls "$T/skilled-overlays/repin-runs"`.
18. Run `rm -rf "$T" "$U" "$S"`.

| Feature ID | Feature Name | Scenario Name / Objective | Exact Prompt | Exact Command Sequence | Expected Signals | Evidence | Pass/Fail Criteria | Failure Triage |
|---|---|---|---|---|---|---|---|---|
| SKD-015 | Staging a re-pin at a repository root | Prove a staged re-pin of a tree at a repository root stages only what the re-pin reads, ends `RESULT: STAGED` and leaves the live tree alone. | `stage the re-pin of the skilled copy vendored at our repo root first, and keep our .git and project folders out of the stage` | 1. `bash: T=$(mktemp -d)` -> 2. `bash: U=$(mktemp -d)` -> 3. `bash: S=$(mktemp -d)` -> 4. `bash: mkdir -p "$U/.skilled" && printf 'v1\n' > "$U/.skilled/README.md"` -> 5. `bash: git -C "$U" init -q && git -C "$U" add -A && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -m old` -> 6. `bash: OLD=$(git -C "$U" rev-parse HEAD)` -> 7. `bash: printf 'v2\n' > "$U/.skilled/README.md" && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -am new` -> 8. `bash: NEW=$(git -C "$U" rev-parse HEAD)` -> 9. `bash: git -C "$U" archive -o "$T.tar" "$OLD" && tar -xf "$T.tar" -C "$T" && rm "$T.tar"` -> 10. `bash: git -C "$T" init -q && mkdir -p "$T/specs/track" "$T/skilled-overlays/repin-runs/old-run" && printf 'project spec\n' > "$T/specs/track/spec.md" && printf '{}\n' > "$T/skilled-overlays/repin-runs/old-run/report.json"` -> 11. `bash: printf '%s\n' "{\"schemaVersion\":1,\"pin\":{\"upstream\":\"fixture\",\"checkout\":\"$U\",\"commit\":\"$OLD\"},\"layoutLinks\":[],\"overlays\":[],\"regenerate\":[],\"verifyGenerated\":[]}" > "$T/skilled-overlays/overlay-manifest.json"` -> 12. `bash: node .skilled/commands/doctor/scripts/overlay-engine.cjs repin --upstream "$U" --to "$NEW" --stage "$S" --root "$T"` -> 13. `bash: echo $?` -> 14. `bash: for p in .git specs skilled-overlays/repin-runs/old-run; do if [ -e "$S/$p" ]; then echo "staged $p"; else echo "absent $p"; fi; done` -> 15. `bash: cat "$S/.skilled/README.md"` -> 16. `bash: cat "$T/.skilled/README.md"` -> 17. `bash: ls "$T/skilled-overlays/repin-runs"` -> 18. `bash: rm -rf "$T" "$U" "$S"` | Step 12 prints `staged a copy of the tree in <the stage folder>`, then `copy 1 paths, delete 0 paths`, then `RESULT: STAGED`, and step 13 prints `0`. Step 14 prints `absent .git`, `absent specs` and `absent skilled-overlays/repin-runs/old-run`. Step 15 prints `v2`, step 16 prints `v1` and step 17 prints `old-run` alone. | The stage report with its exit status, the three presence lines, the staged and live copies of the changed file and the live run-record listing. | PASS if step 12 ends `RESULT: STAGED`, step 13 prints `0`, step 14 prints three `absent` lines, step 15 prints `v2`, step 16 prints `v1` and step 17 prints only `old-run`. FAIL if step 12 ends on any result other than `RESULT: STAGED`, step 13 prints a non-zero status, step 14 prints a `staged` line, the staged copy still reads `v1`, the live tree reads `v2`, or step 17 lists a second run record. SKIP when Node, git or tar is unavailable in the environment, with the error named. | 1. Check that step 9 extracted the first commit, since a tree that does not match the pin makes the re-pin refuse. 2. Check that step 11 wrote the first commit as `pin.commit`, since the re-pin compares that pin with `--to`. 3. Read the engine's `stageSelection` and `copyTreeForStage`. 4. Escalate with the stage report, the presence lines, both file reads, the run listing and the exit status. |

### Evidence Review

Step 14 carries the claim this scenario exists for. The stage holds a `skilled-overlays/repin-runs/` folder of its own, because the staged re-pin writes its run record there, so the check names the past record `old-run` rather than the folder. Step 15 shows the stage is a real re-pin, since the staged copy moved to the second commit. Steps 16 and 17 show the rehearsal wrote nothing live: the tree still reads the first commit, and its run folder holds only the record it had.

---

## 4. SOURCE FILES

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Package policy and scenario index. |
| [Overlay reference](../../references/overlays.md) | What a stage copies, what it leaves out and the `RESULT: STAGED` contract. |
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | The engine under test. |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | The regression test that pins the repository-root stage. |

---

## 5. SOURCE METADATA

- Group: Overlays
- Playbook ID: SKD-015
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `overlays/repository-root-repin-stage.md`
- Prompt equality requirement: the SCENARIO CONTRACT prompt equals the 9-column table Exact Prompt cell and the root summary prompt.
