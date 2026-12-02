# Review Record

The Z2 review of this unit ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or under a mutant. The revert and mutant outputs are kept in the worktree under `.skilled/skills/.state/vibe-runs/018-019/gates/z3/`. A verdict of `pending` waits for the re-review.

## Round one

The Z2 review read `git diff ce58a78e8d9..4a3d927be12` and returned VERDICT revise with 1 P1 and 5 P2 plus one observation outside the findings. It killed 52 of 60 mutants. The review is `.skilled/skills/.state/openbot-build/review-018-019-r1.md` in the primary checkout.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 4a3d927be12 | Whole-diff review of the unit after the surface set, with 1 P1 and 5 P2 | The row tests, then one test per finding below | Yes | fable | medium | revise |
| 1f304b22c23 | r1-1 P1: the run resolved `skilledTree` once before the config step wrote it, so the build and the drain install used the stale tree | `FS-03 a skilledTree the config step writes is the tree later steps use` in `cli-setup.vitest.ts` | Yes. Three mutants fail it: a tree read once in the CLI, a tree read once in the step table and a job seam built once. A whole revert also removes the test's job seam and would reach the real installer, so it was not run | - | - | pending |
| e0f6112103e | r1-2 P2: a step entry with no `undo` passed the shape check and `--remove` threw | Three `refuses an inner shape` rows in `setup-steps.vitest.ts` and `FS-09 a record entry with no undo is refused by name` in `cli-setup.vitest.ts` | Yes. Reverting `setup-steps.ts` fails 6 | - | - | pending |
| 4f668d780d2 | r1-3 P2: a declined screen build, a declined `brew install rust` or a host with neither cargo nor brew stopped the run before the channel questions | The `FS-07` cases for a declined build, a declined brew install and neither tool in `first-run-setup.vitest.ts` | Yes. Reverting `first-run-setup.ts` fails 7. The ruling is ADR-002 | - | - | pending |
| 7ab290e6a7a | r1-4 P2: seven guards of the surface turn had no test | `FS-01 guards refuse before any work` in `cli-setup.vitest.ts` and `a build that exits non-zero is not used even when a binary appears` in `cli-ui.vitest.ts` | Yes. Each of the seven mutants fails its test | - | - | pending |
| 31406d572b0 | r1-5 P2: the operator-facing pages did not name `bots setup` | None, docs. The catalog validator passes | Not applicable, docs | - | - | pending |
| 32b32a410aa | r1-6 P2: the contracts gave the old malformed rule | None, a contract page | Not applicable, docs | - | - | pending |
| 7aa93100693 | r1 observation: a drain job installed and never enabled was adopted and later uninstalled | `an installed drain job that was never enabled is found, and remove leaves it` in `first-run-setup.vitest.ts` and `reads a held job as present` in `installer.vitest.ts` | Yes. Reverting `first-run-setup.ts` and `channel-setup.ts` fails both | - | - | pending |
| ce0d96d705f | Coordinator ruling on the r1 observation: a run killed between the drain install and its enable left a held job the rerun read as found | `a run killed between install and enable is finished by the rerun, and remove uninstalls the job`, `a drain job the operator disabled after setup finished is not enabled again`, `a refused enable takes the install back` and `a record that cannot be written takes the install back` in `first-run-setup.vitest.ts`, with `a held drain job reads found through the CLI job seam` in `cli-setup.vitest.ts` | Yes. A whole revert fails the killed-run and the unwritable-record cases, and each of seven mutants fails its test | - | - | pending |
