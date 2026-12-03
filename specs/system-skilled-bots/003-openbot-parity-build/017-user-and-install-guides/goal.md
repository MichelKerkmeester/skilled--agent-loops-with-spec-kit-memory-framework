---
title: "Goal: Phase 17: user-and-install-guides"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "user and install guides goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides"
    last_updated_at: "2026-11-29T13:50:21Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "017-plan-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 17: user-and-install-guides

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Give an operator an install guide and a task-led user guide for skilled bots, covering the CLI, the terminal app, the messaging clients and loop and workflow recipes, with every claim taken from the code and every non-channel example run, as phase 17 of the parent goal's OpenBot parity build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The build starts only after 015 and 016 have merged into `system-skilled-bots`: 015's registry reads `0 0` for P0 and P1 and `016-improvement-research/003-synthesis-and-peer-review/research/research.md` exists. The spec docs may be written earlier. |
| D2 | The phase writes four product files and no other: `INSTALL-GUIDE.md` and `USER-GUIDE.md` at the root of `.skilled/skills/system-skilled-bots/`, and one link line to each guide in that folder's `README.md` and `SKILL.md`. No runtime, CLI, crate, playbook, catalog, router or registry file changes. |
| D3 | `INSTALL-GUIDE.md` uses the H2 names the validator's `install_guide` class requires (OVERVIEW, PREREQUISITES, INSTALLATION, VERIFICATION) and the writing rules of `install-template.md` section 3. The template's scaffold H2 names are not used, because the class fails them. |
| D4 | `USER-GUIDE.md` is task-led. sk-doc has no user-guide class or template, so it is written from `sk-create-readme/assets/readme-template.md` and validated with `--type readme` passed explicitly. |
| D5 | Both guides are in product voice: no spec id, no `specs/` path, no phase number and no word about how the product was built. |
| D6 | Every command, flag, exit code, refusal line, printed line and key is copied from the code. A sentence the code does not back is deleted, not softened. |
| D7 | Every `bash` block outside the MESSAGING CLIENTS section is run before it is published, in a `mktemp -d` world with its own checkout, home and state root, under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY`. The real state root is never used. |
| D8 | A run uses the stub executor first on `PATH` and `runtime: {kind: cli-codex}`, stores secrets with `--store file`, and removes every launchd job it installs. The harness may add only `--repo`, `--skilled-tree`, `--store file` and a `STUB:` line to what the guide prints. |
| D9 | In MESSAGING CLIENTS the terminal transport and the host-side verbs are run. A step that needs a provider reads `Documented, not run here`. No real channel account is used. |
| D10 | A guide prints only lines the bots CLI itself prints. A line an executor or a model writes is shown as a placeholder in angle brackets. |
| D11 | LOOPS AND WORKFLOWS documents only mechanisms the runtime has, and says in plain words that a bot cannot start, queue, schedule or answer another bot. |
| D12 | The voice check is `hvr_scan.py` with no hard blocker on both guides, plus one Fable medium judgment pass per guide. The same Fable medium pass checks claims against the code, by the standing order in Q034. |
| D13 | 016's `research.md` is read for friction an operator met, so the guides explain those places well. A plan seed is never documented as a feature. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exits 0.
- [x] `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/USER-GUIDE.md --type readme` each exit 0, `git ls-files --error-unmatch .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` exits 0 and `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0.
- [x] `node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"` prints `0 true true`.
- [x] `rg -c '^\| (INSTALL|USER)-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides/evidence/claim-review.md` prints `2`.
- [x] `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md .skilled/skills/system-skilled-bots/USER-GUIDE.md` exits 0.
- [x] `rg -c -e 'INSTALL-GUIDE\.md' -e 'USER-GUIDE\.md' .skilled/skills/system-skilled-bots/README.md .skilled/skills/system-skilled-bots/SKILL.md` prints `2` for each file, and `rg -c '^### Recipe [1-5]: ' .skilled/skills/system-skilled-bots/USER-GUIDE.md` prints `5`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides` prints `RESULT: PASSED` |
| Phases 015 and 016 precondition | Done | The registry prints `0 0` and `research.md` exists at base `ba5e43cfd1b` |
| The two guides | Done | Both committed in `53c45803e70`. Round 2 claim review: 0 wrong for both, verdict publish |
| Acceptance criteria | Done | All thirteen rows Met. AC-013 was amended by operator decision 2026-11-29 to allow the two activation manifests the commit gate re-mints, and its check prints `0` |

### Deviations and findings

| Item | Note |
|------|------|
| Seven criteria carry thirteen acceptance rows | Criterion 1 is AC-001, 2 carries AC-002 and the validator half of AC-003, 3 is AC-007, 4 is AC-006, 5 is the scanner half of AC-012, 6 carries the link half of AC-011 and the recipe count of AC-009, and 7 reads every row, so AC-004, AC-005, AC-008, AC-010 and the rest of AC-003, AC-009, AC-011, AC-012 and AC-013 bind through it |
| No cap on this goal | A child goal is exempt from the 4,000 character cap, so criterion 3 writes the V-007 command out in full |
<!-- /ANCHOR:log -->
