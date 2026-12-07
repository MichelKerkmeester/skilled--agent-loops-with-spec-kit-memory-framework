---
title: "Tasks: Phase 19.1: measure-and-audit"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "performance audit tasks"
  - "measure and audit tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 19.1: measure-and-audit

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

Every command runs from the repository root. Export the variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/019-performance-audit/001-measure-and-audit; R=$C/research; B=$C/scratch; H=$B/harness; L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `C` is this phase's folder, `R` its research folder, `B` its scratch folder, `H` the harness and `L` the suite lock.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the head and the machine under `### Probes` in `$C/implementation-summary.md`, one row each named Head, Load, Machine, Node and Cargo, from `git rev-parse --short=11 HEAD`, `uptime`, `sysctl -n hw.ncpu hw.memsize`, `node --version` and `cargo --version`. Verify: `rg -c '^\| (Head|Load|Machine|Node|Cargo) \|' $C/implementation-summary.md` prints `5`.
- [x] T002 Probe the Fable dispatch (`plan.md` section 3, Executor facts). Verify: `claude -p --model claude-fable-5-2 --effort high "Reply with OK" </dev/null 2>&1` prints `OK`, and a `Fable dispatch` row under `### Probes` records the reply, the model and the effort. If the CLI answers `unrecognized_model` or does not return, stop: the run does not start.
- [x] T003 [P] Vibe preflight (`.vibe/config.toml`). Verify: `command -v vibe` exits 0, `vibe --version </dev/null` prints `vibe 3.1.2`, `/usr/bin/security find-generic-password -s ai.mistral.vibe -a MISTRAL_API_KEY >/dev/null` exits 0 and `rg -A1 '^alias = "deepseek-flash"$' .vibe/config.toml` prints `thinking = "max"`. If one fails, run the Vibe group on the fallback route from the start, as `plan.md` section 7 step two says, and record it under `### Lineage fallbacks`.
- [x] T004 [P] Confirm the run starts fresh (`$R`). Verify: `ls $R` exits 1.
- [x] T005 Build the release screen once through the suite lock (`.skilled/crates/bots-tui/target/release/bots-ui`). Verify: `bash $L "$PWD" cargo build --release --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0 and `ls .skilled/crates/bots-tui/target/release/bots-ui` exits 0.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Measure

- [x] T006 Write the case table (`$H/cases.json`): a JSON array with one object per minimum case of `plan.md` section 3, The harness, each with `id`, `surface`, `metrics`, `kind` (`oneshot` or `soak`), `argv` and `lock` (true for every case, because the plan runs every case through the suite lock). Verify: `node -e "const ids=require('./$H/cases.json').map(x=>x.id);console.log(['cli-help','cli-status-json','cli-drain-empty','bot-run-stub','queue-drain-10','soak-intake-idle','soak-listener-idle','ui-idle','ui-inbox-large','ui-redraw','ui-dead-tty','npm-suite','cargo-suite','chain-file'].every(i=>ids.includes(i)))"` prints `true`.
- [x] T007 Write the harness (`$H/measure.mjs`) and its pty helper (`$H/pty-open.py`) as `plan.md` section 3 describes them. Verify: `node $H/measure.mjs --case cli-help --runs 2 --out "$(mktemp -d)"` exits non-zero and names the three-run floor, `node $H/measure.mjs --case cli-help --runs 3 --out "$(mktemp -d)"` exits 0, and `rg -c -e launchctl -e 'brew ' -e '/usr/bin/security' -e 'https?://' -e LaunchAgents $H` prints nothing.
- [x] T008 Run the five `runtime` cases at three runs each through the suite lock (`$B/baseline.jsonl`). Verify: `rg -c '"surface":"runtime"' $B/baseline.jsonl` prints at least `15`.
- [x] T009 Run the two `jobs` cases at three runs each through the suite lock (`$B/baseline.jsonl`). Verify: `rg -c '"surface":"jobs"' $B/baseline.jsonl` prints at least `6`, and `rg -c '"leftover":\[[0-9]' $B/baseline.jsonl` prints nothing.
- [x] T010 Run the four `screen` cases at three runs each through the suite lock, `ui-dead-tty` among them, and write under `### Dead-tty residual` in `$C/implementation-summary.md` the pty mechanism, whether a SIGHUP arrived, whether the screen exited after the pty master closed and the CPU it held (`$B/baseline.jsonl`). Verify: `rg -c '"surface":"screen"' $B/baseline.jsonl` prints at least `12`, `rg -c '^### Dead-tty residual$' $C/implementation-summary.md` prints `1`, and `rg -c '"leftover":\[[0-9]' $B/baseline.jsonl` prints nothing.
- [x] T011 Run the three `suites` cases at three runs each through the suite lock (`$B/baseline.jsonl`), and add a `Chain fix` row under `### Probes` in `$C/implementation-summary.md` that records whether the head holds the 018.011 chain follow-up of Q056. Verify: `rg -c '"surface":"suites"' $B/baseline.jsonl` prints at least `9`.
- [x] T012 Render the baseline (`$B/baseline.md`) with `node $H/measure.mjs --report --out $B`. Verify: `for s in runtime jobs screen suites; do rg -c "^\| [a-z0-9-]+ \| $s \|" $B/baseline.md; done` prints four counts each at least `1`, `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|' $B/baseline.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| (runtime|jobs|screen|suites) \|([^|]+\|){3} ([3-9]|[1-9][0-9]+) \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $B/baseline.md`, and `node -e "const os=require('os'),l=require('fs').readFileSync('$B/baseline.jsonl','utf8').trim().split('\n').map(JSON.parse);console.log(l.length>0&&l.every(r=>r.stateRoot.startsWith(os.tmpdir())))"` prints `true`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Run

- [x] T013 Run the dry run (`plan.md` section 3, Dry-run preview). Verify: the command with `--dry-run` appended prints a preview whose `fable` entry's args read `--model claude-fable-5-2 --permission-mode bypassPermissions` and `--effort high` with `iterations: 1`, whose `vibe` entry reads `command: null` with a note ending "so the preview does not build it", whose `aggregate_budget.upper_bound.per_lineage[].base_cost_units` reads `vibe` 12 and `fable` 1 and whose `aggregate_budget.upper_bound.estimated_cost_units` reads 13, as the 016 record in `../../016-improvement-research/001-app-and-logic-improvements/plan.md` reads its preview. A `Dry run` row under `### Probes` records its `topic_digest`, and `git status --porcelain` reads the same before and after.
- [x] T014 Run the one command in `plan.md` section 3 from the repository root (`$R/`). Verify: `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort||'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations default vibe cli-mistral-vibe deepseek-flash - 12, fable cli-claude-code claude-fable-5-2 high 1`, or after the fallback the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 12` in place of the `vibe` entry, and `node -e "const fs=require('fs'),d='$R/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `13 1 13`. Under `## How It Was Delivered` in `implementation-summary.md`, add a `### Dispatches` table with the header `| Lineage | Executor | Model | Effort | Iterations | Outcome |`, one row per folder under `$R/lineages/`, read as the precedent's T007 says, the Vibe effort written `max`. Then verify: `rg -c '^\| fable \| cli-claude-code \| claude-fable-5-2 \| high \| 1 \|' $C/implementation-summary.md` prints `1`, and `rg -c -e '^\| vibe \| cli-mistral-vibe \| deepseek-flash \| max \| 12 \|' -e '^\| pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017 \| max \| 12 \|' $C/implementation-summary.md` prints `1`. When a lineage failed or ended short, follow `plan.md` section 7 and run this verify again.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:phase-4 -->
## Phase 4: Synthesis and Close

- [x] T015 Check the ranked table (`$R/research.md`). Verify: `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, and `rg -c '^\| PF-[0-9]{2} \|([^|]*[^| ][^|]*\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\| PF-[0-9]{2} \|' $R/research.md`.
- [x] T016 Check each row's area, value, cost and evidence (`$R/research.md`). Verify: `rg -c '^\| PF-[0-9]{2} \|[^|]+\| (runtime|jobs|screen|suites) \| [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c -e '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*SOURCE: [^|]+:[0-9]' -e '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*https?://' -e '^\| PF-[0-9]{2} \|([^|]+\|){4}[^|]*baseline' $R/research.md` each print the row count, and `for a in runtime jobs screen suites; do if ! rg -q "^\| PF-[0-9]{2} \|[^|]+\| $a \|" $R/research.md; then echo "no row for $a"; fi; done` prints nothing.
- [x] T017 [P] Check the sources are cited (`$R/research.md`). Verify: `rg -c 'scratch/baseline.md' $R/research.md`, `rg -c 'https?://' $R/research.md`, `rg -c '.skilled/crates/bots-tui/' $R/research.md` and `rg -c 'system-skilled-bots/runtime/' $R/research.md` each print at least `1`.
- [x] T018 [P] Check the exclusions (`$R/research.md`). Verify: `rg -c --include-zero -i '^\| PF-[0-9]{2} \|.*(desktop app|skip list|browser computer|starts? another bot|queues? another bot|schedules? another bot|answers? another bot|bot-to-bot)' $R/research.md` prints `0`, and each row is read by hand at the close.
- [x] T019 [P] Check nothing was written outside this folder (`$C/`). Verify: `ls $R/research.md` exits 0, and `git status --porcelain | rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/(graph-metadata|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata|description)[.]json$'` prints `0`.
- [x] T020 Close the phase (`acceptance-criteria.md`, `implementation-summary.md`, `tasks.md`). Mark each acceptance row `Met` with its evidence, name the top three rows by id in `implementation-summary.md` and tick each task whose verify passed. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:phase-4 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `$B/baseline.md` covers all four surfaces and `$R/research.md` holds the ranked table, and the merged registry records thirteen iterations
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent phase**: `../spec.md` and `../goal.md`
- **Parent decision**: Q054 in `../../decision-record.md`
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

- [x] CHK-001 [P0] T002 printed `OK` and T003 passed before the run
- [x] CHK-002 [P0] `rg -c -- '--spec-folder=[^ ]+ --stop-policy=max-iterations' $C/plan.md` prints `1` and `rg -c -- '--depth-mode=' $C/plan.md` prints nothing, so the run records depth mode `default`
- [x] CHK-003 [P1] T004's `ls $R` exited 1
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] The harness names no host call: T007's `rg` prints nothing
- [x] CHK-011 [P1] Every `[SOURCE: path:line]` tag resolves in T020's validation
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every acceptance row reads `Met`
- [x] CHK-021 [P0] T014's count prints `13 1 13`
- [x] CHK-022 [P0] T012's two baseline counts are equal and T012's `node -e` prints `true`
- [x] CHK-023 [P1] T015 and T016 print equal row counts
- [x] CHK-024 [P1] T017 prints at least `1` for each source
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No key or token sits in `$C`: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $C` prints nothing (Observed 2026-12-02: the only match is this line's own pattern at `tasks.md:163`, and the same `rg` with `-g '!tasks.md'` prints nothing.)
- [x] CHK-031 [P0] Every harness child ran with temp `HOME`, `XDG_STATE_HOME` and `SKILLED_BOTS_STATE_ROOT`, per T012's `node -e`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `rg -c 'claude-fable-5-2' $C/spec.md $C/plan.md $C/tasks.md $C/acceptance-criteria.md` prints a count for each file
- [x] CHK-041 [P1] `implementation-summary.md` names the top three rows
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The phase writes only inside `$C/` apart from generated metadata
- [x] CHK-051 [P1] `scratch/` holds only `.gitkeep`, the harness and the baseline files at the close
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 8 | 8/8 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---
