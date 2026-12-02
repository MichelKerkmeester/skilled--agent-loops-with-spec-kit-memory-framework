---
title: "Tasks: Phase 16: guide-refresh"
description: "Twelve tasks in six waves, from the setup gate and the surface notes through the block runs, the two guides, the example runs and the Fable pass, to the fixes and the close."
trigger_phrases:
  - "guide refresh tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
last_updated_by: "018-016-orchestrator"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 16: guide-refresh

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

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/016-guide-refresh
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints nothing when every row has a test.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on, 018.017, 018.018, 018.019 and 017, has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] [P] Orchestrator: REQ-001 and `Base:` (`$F/implementation-summary.md`). Verify: REQ-001, `rg -l '\| Unmet \|' $N/0{01,02,03,04,05,06,07,08,09,10,11,12,13,14,15,17,18,19}-*/acceptance-criteria.md | rg -c --include-zero .` prints `0`, and `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] T002 [W1] [P] `scratch/surface.md`: the merged `bots --help`, every refusal name, the crate key table, and `scratch/delta.md` from the section map (`$F/scratch/`). Verify: `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1`.
- [x] T003 [W1] [P] The inventory (IO-36) (`$P/013-manual-testing-scenarios/scratch/scenario-inventory.md`). Verify: REQ-011, the command below prints `0`.

  ```bash
  node -e "const f=require('fs'),D='specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/',r=new Map(f.readFileSync(D+'results.csv','utf8').split('\n').slice(1).filter(Boolean).map(l=>{const c=l.split(',');return [c[0],c[2]]})),bad=f.readFileSync(D+'scenario-inventory.md','utf8').split('\n').filter(l=>/^\| BOT-\d{3} \|/.test(l)).filter(l=>{const c=l.split('|').map(s=>s.trim());return r.has(c[1])&&c[c.length-2]!==r.get(c[1])});console.log(bad.length)"
  ```
- [x] T004 [W2] Run every block serially, the intake and tunnel probes included (`$F/evidence/transcripts/`). Verify: `ls $F/evidence/transcripts/*.txt | rg -c .` prints at least `49`.
- [x] T005 [W3] [P] The install guide, sequential section briefs (`$SK/INSTALL-GUIDE.md`) and the setup additions in spec.md. Verify: REQ-002, `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0, and `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10`. This is a regression guard that passes today and must still pass.
- [x] T006 [W3] [P] The user guide, sequential section briefs (`$SK/USER-GUIDE.md`) and the setup additions in spec.md. Verify: REQ-003, `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0, and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`. REQ-005, `bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" '$SK'/USER-GUIDE.md '$SK'/INSTALL-GUIDE.md || echo "missing $s"; done'` prints nothing. REQ-010, `rg -c '^### Recipe [1-7]: ' $SK/USER-GUIDE.md` prints `7`, and 017's V-008 command over this folder's transcripts prints `clean`.
- [x] T007 [W4] [P] `evidence/example-runs.md` (`$F/evidence/example-runs.md`). Verify: REQ-007, the command below prints `0 true true`.

  ```bash
  node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"
  ```
- [x] T008 [W4] [P] The Fable medium pass per guide (`$F/evidence/claim-review.md`, `$F/evidence/voice.md`). Verify: REQ-008, `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `2`.
- [x] T009 [W5] Fixes, one worker per guide, rerunning any changed block (`$SK/INSTALL-GUIDE.md`, `$SK/USER-GUIDE.md`). Verify: REQ-004, `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c '\| publish \|$' $F/evidence/voice.md` prints `2`. REQ-006, 017's V-005 command, with `S+'scripts/setup-bootstrap.cjs'`, `S+'scripts/recipe-instantiate.cjs'` and `.skilled/commands/bots/create.md` added to its code list, prints a third number of `0`. REQ-009, `rg -c '^exit=0$' $F/evidence/transcripts/tunnel-up.txt` and `rg -c '^exit=1$' $F/evidence/transcripts/tunnel-down.txt` each print `1`, and `rg -c -F '/healthz' $SK/USER-GUIDE.md` prints at least `1`.
- [x] T010 [W4] [P] The Fable medium pass over the architecture map against the merged code (`$F/evidence/claim-review.md`), with a row for `ARCHITECTURE.md`. Verify: REQ-012, V-012 prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z4 Orchestrator: run the gates, mark acceptance rows, write `implementation-summary.md`. The coordinator sets the 018 map status at merge. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 (orchestrator) REQ-001 and `Base:`. T002 `scratch/surface.md`: the merged `bots --help`, every refusal name, the crate key table, and `scratch/delta.md` from the section map. T003 the inventory (IO-36) | REQ-011, and `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1` |
| W2 | 1 | T004 run every block serially, the intake and tunnel probes included | T004's verify prints at least `49` |
| W3 | 2 | T005 the install guide, sequential section briefs. T006 the user guide, sequential section briefs | REQ-002, REQ-003, REQ-005, REQ-010 |
| W4 | 1 | T007 `evidence/example-runs.md`. T008 the Fable medium pass per guide. T010 the Fable medium pass over the architecture map | REQ-007 |
| W5 | 2 | T009 fixes, one worker per guide, rerunning any changed block | REQ-004, REQ-006, REQ-008, REQ-009 |
| W6 | 1 | Z4 | S7 |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] REQ-002 and REQ-003 as one criterion: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0, `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0, `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10` and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] REQ-004: `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c '\| publish \|$' $F/evidence/voice.md` prints `2`.
- [x] REQ-005: `bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" '$SK'/USER-GUIDE.md '$SK'/INSTALL-GUIDE.md || echo "missing $s"; done'` prints nothing.
- [x] REQ-007: the command below prints `0 true true`.

  ```bash
  node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"
  ```
- [x] REQ-008: `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `2`.
- [x] REQ-011: the command below prints `0`.

  ```bash
  node -e "const f=require('fs'),D='specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/',r=new Map(f.readFileSync(D+'results.csv','utf8').split('\n').slice(1).filter(Boolean).map(l=>{const c=l.split(',');return [c[0],c[2]]})),bad=f.readFileSync(D+'scenario-inventory.md','utf8').split('\n').filter(l=>/^\| BOT-\d{3} \|/.test(l)).filter(l=>{const c=l.split('|').map(s=>s.trim());return r.has(c[1])&&c[c.length-2]!==r.get(c[1])});console.log(bad.length)"
  ```
- [x] S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the rows, the decisions D1 to D10, the requirements REQ-001 to REQ-012 and the measured behavior.
- **Plan**: `plan.md` holds the implementation phases, the testing strategy and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-013 and the labelled command fences.
- **Goal**: `goal.md` holds the objective, the decisions and the completion criteria that decide done.
- **Parent phase spec**: `../spec.md` holds the 018 build's nineteen phases and its build waves, and `../goal.md` holds its decisions D1 to D9.
- **Parent packet spec**: `../../spec.md` holds the 003 openbot parity build that 018 belongs to.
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

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A blocked task stays `[B]` and its REQ row stays `Unmet`. No P0 item closes on a partial run.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] T000 wrote the start commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-002 [P0] Every earlier child is closed: REQ-001's check prints `0`
- [x] CHK-003 [P1] `$F/scratch/surface.md` holds the merged `bots --help` and the crate key table: `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1`
- [x] CHK-004 [P1] `$F/scratch/delta.md` holds the section map's delta note: `ls $F/scratch/delta.md` exits 0
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Neither guide holds a spec id, a `specs/` path or phase talk (D3): `rg -c --include-zero -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e 'this phase' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` prints `0` for each file
- [x] CHK-011 [P0] Every refusal name and `--flag` in the guides exists in the code: REQ-006's check prints a third number of `0`
- [x] CHK-012 [P1] The install guide keeps its ten H2 sections and the user guide its twelve (D2): `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10` and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] CHK-013 [P1] A `Waived` row is not documented (D6): `rg -c -F 'Waived' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` prints nothing. This is a regression guard: the guides pass it today and must still pass after the refresh.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every `bash` block has a row in `$F/evidence/example-runs.md`: REQ-007's check prints `0 true true`
- [x] CHK-021 [P0] Every block ran: `ls $F/evidence/transcripts/*.txt | rg -c .` prints at least `49`
- [x] CHK-022 [P0] The tunnel precheck exits 0 when the intake answers and 1 when it does not: `rg -c '^exit=0$' $F/evidence/transcripts/tunnel-up.txt` and `rg -c '^exit=1$' $F/evidence/transcripts/tunnel-down.txt` each print `1`
- [x] CHK-023 [P1] Seven recipes, and no launchd job left behind: `rg -c '^### Recipe [1-7]: ' $SK/USER-GUIDE.md` prints `7`, and 017's V-008 command over this folder's transcripts prints `clean`
- [x] CHK-024 [P1] Every inventory verdict matches its results row: REQ-011's check prints `0`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-030 [P0] Every finding from the Fable pass is fixed, one worker per guide: REQ-008's check prints `2`
- [x] CHK-031 [P0] A changed block is run again after its fix: `ls $F/evidence/transcripts/*.txt | rg -c .` prints at least `49`
- [x] CHK-032 [P1] One Fable medium pass per guide is recorded (D9): `rg -c -e '^\| INSTALL-GUIDE\.md \|' -e '^\| USER-GUIDE\.md \|' $F/evidence/claim-review.md` prints `2`
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-040 [P0] The child-write bar refuses every write verb: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [x] CHK-041 [P0] The intake is run for real against loopback with signed fixture posts (D5): `ls $F/evidence/transcripts/ | rg -c 'intake'` prints at least `1`
- [x] CHK-042 [P1] A provider-bound step reads `Documented, not run here` (D5): `rg -c -F 'Documented, not run here' $SK/USER-GUIDE.md` prints at least `1`. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] CHK-043 [P1] No guide or evidence file holds a key or a token: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md $F/evidence` prints nothing
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-050 [P0] The install guide passes its class and the contract test (REQ-002): `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, and `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] CHK-051 [P0] The user guide passes its class (REQ-003): `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] CHK-052 [P0] Neither guide holds a hard voice blocker (REQ-004): `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0. This is a regression guard: the guides pass it today and must still pass after the refresh.
- [x] CHK-053 [P1] The surface sync Z1 owes is this child's own work, so every built surface is named (REQ-005): `bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" '$SK'/USER-GUIDE.md '$SK'/INSTALL-GUIDE.md || echo "missing $s"; done'` prints nothing
- [x] CHK-054 [P1] The inventory's Verdict column is copied from `results.csv` (D10, REQ-011): REQ-011's check prints `0`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-060 [P1] The child writes only the two guides, the inventory file and its own folder (D1): `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE" HEAD` lists no other path, apart from the carve-out `ARCHITECTURE.md` and `assets/architecture-map.html`, which the coordinator changed on this branch in `a1994ed2cc4`, `0a65d361b25`, `77b1332d982` and `1f1a2061c45`. D1 binds the unit, and the shared-file table of the parent spec gives those two files to each child that changes a connection
- [x] CHK-061 [P1] The `mktemp -d` world and the surface and delta notes live in `$F/scratch/`: `ls $F/scratch/` lists `world.sh`, `surface.md` and `delta.md`
- [x] CHK-062 [P1] The transcripts, the example runs, the voice scan and the claim review live in `$F/evidence/`: `ls $F/evidence/` lists `example-runs.md`, `voice.md`, `claim-review.md` and `transcripts/`
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 12 | 12 of 12 done |
| REQ rows | 12 | 12 of 12 done |
| Acceptance rows | 13 | 13 of 13 done |

**Verification Date**: 2026-12-02
<!-- /ANCHOR:summary -->

---
