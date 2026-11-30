---
title: "Goal: Phase 16: guide-refresh"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "guide refresh goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
    last_updated_at: "2026-11-29T18:41:11Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-016"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 16: guide-refresh

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Both guides describe what 018 built, with every block run again and every claim read against the code, as phase 16 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | It builds last and writes only the two guides, the inventory file and its own folder. |
| D2 | The install guide keeps its ten H2 sections and the user guide its twelve. New material lands as H3 under an existing H2. |
| D3 | Product voice: no spec id, no `specs/` path, no phase talk. Every literal is copied from the merged code. |
| D4 | Every `bash` block of both guides is run again on the merged code in a `mktemp -d` world, using a copy of 017's `scratch/world.sh`. This folder's `evidence/example-runs.md` holds one row per block as the guides now stand. |
| D5 | A provider-bound step reads `Documented, not run here`. The intake is run for real against loopback with signed fixture posts. `setup --check` blocks run for real in the `mktemp -d` world. An interactive setup is run under the test pty with every answer `no`. Provider steps stay `Documented, not run here`. |
| D6 | A feature appears only if its verb or key is in the merged code. A `Waived` row is not documented. |
| D7 | The tunnel subsection sits under `## 8. LOOPS AND WORKFLOWS`. Its precheck is the D7 precheck in `spec.md`. |
| D8 | Recipes 6 and 7 are added as `### Recipe 6: A review that starts when a task changes status` and `### Recipe 7: A chain the drain follows`. |
| D9 | One Fable medium pass per guide checks every claim against the code and the voice. |
| D10 | The inventory's Verdict column is copied from `results.csv`. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0, `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/USER-GUIDE.md --type readme` exits 0, `rg -c '^## [0-9]\. ' .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` prints `10` and `rg -c '^## [0-9]+\. ' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints `12`. This is a regression guard that passes today and must still pass.
- [ ] `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md .skilled/skills/system-skilled-bots/USER-GUIDE.md` exits 0, and `rg -c '\| publish \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/voice.md` prints `2`.
- [ ] `bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" .skilled/skills/system-skilled-bots/USER-GUIDE.md .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md || echo "missing $s"; done'` prints nothing, and `rg -c '\[planned:' .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/assets/architecture-map.html` prints nothing.
- [ ] `node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"` prints `0 true true`.
- [ ] `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| (fable \| medium|opus \| high) \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| (fable \| medium|opus \| high) \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/claim-review.md` prints `2`.
- [ ] `node -e "const f=require('fs'),D='specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/',r=new Map(f.readFileSync(D+'results.csv','utf8').split('\n').slice(1).filter(Boolean).map(l=>{const c=l.split(',');return [c[0],c[2]]})),bad=f.readFileSync(D+'scenario-inventory.md','utf8').split('\n').filter(l=>/^\| BOT-\d{3} \|/.test(l)).filter(l=>{const c=l.split('|').map(s=>s.trim());return r.has(c[1])&&c[c.length-2]!==r.get(c[1])});console.log(bad.length)"` prints `0`.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Pending | 018.001 to 018.015 and 018.017 to 018.019 have not merged. 017 merged as `e96dc2fa237` |
| Build | Pending | Nothing is refreshed at `d90d0bcfd1f`. The refresh checks fail today. Criterion 1 is a regression gate that passes today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` |

### Deviations and findings

| Item | Note |
|------|------|
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
