---
title: "Tasks: Phase 19.3: improvements-build"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "performance improvements tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 19.3: improvements-build

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: the command prints the expected output`

Every command runs from the repository root. Export the variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/019-performance-audit; C=$N/003-improvements-build; C1=$N/001-measure-and-audit; C2=$N/002-synthesis; H=$C1/scratch/harness; RT=.skilled/skills/system-skilled-bots/runtime; L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T000 Confirm the gates are open (`$C2/research/research.md`, the 018 acceptance files). Verify: `rg -c '^Final verdict: PASS$' $C2/research/peer-review.md` prints `1`, `rg -c '^Approved rows: ' $C2/research/research.md` prints `1`, `rg -c '\| Unmet \|' $C2/acceptance-criteria.md` prints nothing, and `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing. Record the head and the 018.009 follow-up's merge sha under `### Probes` in `implementation-summary.md`. If any check fails, stop.
- [ ] T001 Fill the Approved rows table (`$C/spec.md` section 3) with one row per id on 002's `Approved rows:` line: its Opportunity from 002's ranked table, its harness case from its plan seed, its Baseline median from `$C1/scratch/baseline.md`, its Re-measure median from `$C2/scratch/remeasure.md`, its Unit, and `-` in After median and Verdict. Verify: `diff <(rg '^Approved rows: ' $C2/research/research.md | rg -o 'PF-[0-9]{2}' | sort) <(rg -o '^\| PF-[0-9]{2} ' $C/spec.md | rg -o 'PF-[0-9]{2}' | sort)` prints nothing.
- [ ] T002 Add one build task per approved row to Phase 2 of this file (`$C/tasks.md`), numbered T101 upward, each naming the row's files, its change from its plan seed and its test named `describe('PF-nn ` in a Vitest file or `fn pf_nn_` in the crate, with a verify that runs that one test. Verify: `rg -c '^- \[ \] T1[0-9]{2} ' $C/tasks.md` prints the number of rows in the Approved rows table.
- [ ] T003 Only when the line reads `Approved rows: none`: add `$C/decision-record.md` with `ADR-001` naming the Q id on 002's `Decision:` line, mark AC-002 to AC-008 `Waived` against `ADR-001` and go to T011. Verify: `rg -c '^### ADR-001' $C/decision-record.md` prints `1`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Build

T002 adds one task per approved row here, numbered T101 upward. Each runs as one Vibe brief per file, at most 4 workers at once, as `plan.md` section 3 says.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verify

- [ ] T004 Run the after measurement (`$C/scratch/after.md`): for each approved row's harness case and each case its files touch, `node $H/measure.mjs --case <id> --runs 3 --out $C/scratch --name after`, with every case through the suite lock that `measure.mjs` takes around each run itself as `$C1/plan.md` section 3 says, so no outer `bash $L` wraps it, then `node $H/measure.mjs --report --out $C/scratch --name after`, and fill After median and Verdict in the Approved rows table by the verdict rule in `plan.md` section 3: `better` only when the after median beats the Re-measure median in the metric's direction by more than the larger max-minus-min spread of the two sets, with both taken at a 1-minute load within 2.0 of each other. When the two loads differ by more than 2.0, re-run the case on 002's recorded head in a detached worktree beside the after run, and record both under `### Verdicts`, the re-run in the row's Re-measure columns and the after run in its After columns. The re-run: from the repository root, `R0=$PWD; T=$(mktemp -d)/base; git worktree add --detach "$T" <002 head> && git -C "$R0" ls-files -o -i --exclude-standard --directory | rg '(^|/)node_modules/$' | while read -r d; do d=${d%/}; [ -d "$T/$(dirname "$d")" ] && ln -s "$R0/$d" "$T/$d"; done`. For a screen case, `bash $L "$T" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml`. Then, for attempt n, `(cd "$T" && node $H/measure.mjs --case <id> --runs 3 --out "$R0/$C/scratch" --name rerun-n)` and `node $H/measure.mjs --case <id> --runs 3 --out $C/scratch --name after-n` back to back, then `node $H/measure.mjs --report --out $C/scratch` with `--name rerun-n` and with `--name after-n`. The row's Re-measure columns come from `rerun-n.md` and its After columns from `after-n.md`, and finally `git worktree remove --force "$T"`. If the two loads still differ by more than 2.0 after a second attempt, that row's Verdict reads `waived` in the Approved rows table and under `### Verdicts`, against an ADR in `decision-record.md` that names its id and records both loads. Write one row per approved row under `### Verdicts` in `$C/implementation-summary.md` with the header `| ID | Case | Metric | Re-measure median | After median | Margin | Re-measure load | After load | Verdict |`, each median, margin and load a bare number. Verify: `rg -c '^\| PF-[0-9]{2} \|' $C/spec.md` prints the same number as `rg -c '^\| PF-[0-9]{2} \|([^|]+\|){6} (better|waived) \|$' $C/spec.md`, and `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|' $C/scratch/after.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|([^|]+\|){3} ([3-9]|[1-9][0-9]+) \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $C/scratch/after.md`, and `node -e "const b=String.fromCharCode(124),r=require('fs').readFileSync('$C/implementation-summary.md','utf8').split('\n').filter(l=>l.startsWith(b+' PF-')).map(l=>l.split(b).map(s=>s.trim()));console.log(r.every(c=>c[9]==='waived'||(Math.abs(c[7]-c[8])<=2&&c[4]-c[5]>c[6]&&c[9]==='better')))"` prints `true`.
- [ ] T005 Check every row has a named test (`$RT/tests/`, `.skilled/crates/bots-tui/`). Verify: `for r in $(rg -o '^\| PF-[0-9]{2} ' $C/spec.md | rg -o 'PF-[0-9]{2}'); do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" $RT/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing.
- [ ] T006 Run the runtime and crate gates through the suite lock. Verify: `bash $L "$PWD/$RT" npm test && (cd $RT && npm run typecheck) && bash $L "$PWD" cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- [ ] T007 [P] Check the child-write bar. Verify: `bash -c 'W=$(mktemp -d) && mkdir -p $W/home $W/state $W/root && git init -q $W/repo && git -C $W/repo -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m seed && rg -c "^bots: child-write-refused" <(for v in "run x" drain "intake listen x" "workflow approve x" setup; do HOME=$W/home XDG_STATE_HOME=$W/state SKILLED_BOTS_STATE_ROOT=$W/root SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v --repo $W/repo </dev/null 2>&1; done)'` prints `5`.
- [ ] T008 [P] Check the playbook. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- [ ] T009 Run the Z2 review of the phase diff (`$C/evidence/review.md`) on Fable 5.2 medium, or on Opus 5.5 high when Fable is out (Q049), one row per review ending `| fable | medium | pass |`, `| opus | high | pass |` or `| fail |`. Verify: `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $C/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $C/evidence/review.md` prints nothing.
- [ ] T010 Fix each review finding in one Vibe brief per file and re-review each fix commit on Opus 5.5 high (`$C/evidence/review.md`). Verify: T009's two commands print the same as before, with no new `| fail |` row.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Close

- [ ] T011 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, or `Waived` per T003, record each row's before and after numbers in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] Every approved row reads `better` and the runtime and crate gates pass
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q054 in `../../decision-record.md`, and the approval decision named on 002's `Decision:` line
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

A P0 item blocks the close. A P1 item needs a recorded reason to stay open.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T000's checks passed
- [ ] CHK-002 [P0] T001's `diff` printed nothing
- [ ] CHK-003 [P1] T002 added one task per row
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] T005 prints nothing
- [ ] CHK-011 [P0] No new test calls the real `launchctl`, `brew`, keychain or network, read by hand at the review
- [ ] CHK-012 [P1] A row that changes how parts connect updated the architecture map in the same commit
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every acceptance row reads `Met` or `Waived`
- [ ] CHK-021 [P0] T004's two count pairs are equal
- [ ] CHK-022 [P0] T006 exits 0
- [ ] CHK-023 [P0] T007 prints `5`
- [ ] CHK-024 [P1] T008 prints `PASS`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding of a review phase. Its own review findings close in T010.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No key or token sits in `$C`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $C` prints nothing
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] `implementation-summary.md` records each row's before and after numbers
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The phase writes only the files its tasks name and this folder
- [ ] CHK-051 [P1] `scratch/` holds only `.gitkeep` and the after files at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | 0/9 |
| P1 Items | 6 | 0/6 |
| P2 Items | 0 | 0/0 |

**Verification Date**: Not yet run
<!-- /ANCHOR:summary -->

---
