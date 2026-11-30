---
title: "Goal: Phase 15: create-mode-rename"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "create mode rename goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-29T18:41:10Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-015"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 15: create-mode-rename

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Rename the hub's author mode to `create` cleanly, so `/bots:create`, the `bots-create/` packet and every reference carry the new name with no alias left, and close WF-06 `Waived` because no fifth hub mode is built, as phase 15 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No fifth hub mode is built. WF-06 closes `Waived` against Q040, which this folder's `decision-record.md` mirrors as ADR-001. |
| D2 | The author mode becomes `create` by a clean rename with no alias: mode id `create`, command `/bots:create`, command file `.skilled/commands/bots/create.md` with `bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, and packet folder `$SK/bots-create/`. |
| D3 | Folders and files move by `git mv`, so their history follows them. |
| D4 | Changelog history entries stay as written. A changelog's current entry takes the name change. `v1.0.0.0.md` is the only entry in `$SK/changelog/` and in `bots-create/changelog/`, so both take it, frontmatter trigger phrases included, because the retrieval fixtures derive phrases from them. |
| D5 | Generated files come from their own generators, never a hand edit: the leaf manifest, the command bridges, the routing baseline, the compiled routes, the runtime mirrors, the trigger index and the retrieval fixtures. |
| D6 | The guides get a mechanical name change only. No playbook scenario is added or removed, so the playbook stays at 58. |
| D7 | The WF-12 prompt check stays in 005. The hub router answers `"action":"defer"` for it until 005 adds the workflow aliases, so 015 routes the plain create prompt only. |
| D8 | `bots.cjs` names no mode, so 015 never writes it. In `runtime/lib` only `README.md` names the packet path. The `'author'` failure class in `runner.ts`, `dispatch.ts` and `run-record.ts` means the bot's author and stays. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] ``rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'`` prints nothing.
- [ ] `node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.length,m.map(x=>x.workflowMode).join(' '))"` prints `4 create run schedule status`, and `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt .skilled/skills/system-skilled-bots/bots-create/SKILL.md` exits 0.
- [ ] `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'` prints `1`.
- [ ] `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, `(cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots | rg -c '^OK: parent-skill-check'` prints `1`.
- [ ] `for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'` prints nothing. This is a regression guard that passes today and must still pass.
- [ ] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md --type install_guide && python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/USER-GUIDE.md --type readme` exits 0.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints nothing, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/acceptance-criteria.md` prints nothing.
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
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Pending | 018.017 has not merged. 017 merged as `e96dc2fa237` |
| Build | Pending | Nothing is renamed at `d90d0bcfd1f`. Criteria 1 to 4 fail today. Criteria 5 and 6 are regression gates that pass today and must still pass |
| Acceptance criteria | Pending | Every row of `acceptance-criteria.md` reads `Unmet` except AC-001, which reads `Waived` against ADR-001 |

### Deviations and findings

| Item | Note |
|------|------|
| The clean-rename check drops `package.json` and `spec-kit-docs.json` and adds a file-name check | On `ba5e43cfd1b` the task's pattern also matched npm `author` fields and a spec-kit `owner` value, and four prompt mirrors hold the old name in their file names only |
| Mirrors and bridges are checked by their `--check` scripts as well as `/doctor:runtime-mirrors` | The doctor command runs interactively, and `derive-command-bridges.cjs` reads only `--check` (`usage: derive-command-bridges.cjs [--check]`) |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
<!-- /ANCHOR:log -->
