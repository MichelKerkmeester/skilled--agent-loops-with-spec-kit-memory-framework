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
    last_updated_at: "2026-11-30T07:30:00Z"
    last_updated_by: "unit-018-015-pass-2-orchestrator"
    recent_action: "Amended the directive for pass 2, the skilled-bot names"
    next_safe_action: "Execute pass 2 against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-015"
      parent_session_id: null
    completion_pct: 90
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

**Objective:** Rename the hub's author mode to `create` cleanly, so `/bots:create`, the `bots-create/` packet and every reference carry the new name with no alias left, and close WF-06 `Waived` because no fifth hub mode is built, as phase 15 of the 018 improvements build. Then, as a second pass, give the four shipped modes the `skilled-bot-` family name, so they read as system parts beside the bots users write: each packet folder and its mode id become `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`, with no alias, while the `/bots:*` commands stay.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | No fifth hub mode is built. WF-06 closes `Waived` against Q040, which this folder's `decision-record.md` mirrors as ADR-001. |
| D2 | The author mode becomes `create` by a clean rename with no alias: mode id `create`, command `/bots:create`, command file `.skilled/commands/bots/create.md` with `bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, and packet folder `$SK/bots-create/`. D9 amends the mode id and the packet folder. |
| D3 | Folders and files move by `git mv`, so their history follows them. |
| D4 | Changelog history entries stay as written. A changelog's current entry takes the name change. `v1.0.0.0.md` is the only entry in `$SK/changelog/` and in `bots-create/changelog/`, so both take it, frontmatter trigger phrases included, because the retrieval fixtures derive phrases from them. |
| D5 | Generated files come from their own generators, never a hand edit: the leaf manifest, the command bridges, the routing baseline, the compiled routes, the runtime mirrors, the trigger index and the retrieval fixtures. |
| D6 | The guides get a mechanical name change only. No playbook scenario is added or removed, so the playbook stays at 58. |
| D7 | The WF-12 prompt check stays in 005. The hub router answers `"action":"defer"` for it until 005 adds the workflow aliases, so 015 routes the plain create prompt only. |
| D8 | `bots.cjs` names no mode, so 015 never writes it. In `runtime/lib` only `README.md` names the packet path. The `'author'` failure class in `runner.ts`, `dispatch.ts` and `run-record.ts` means the bot's author and stays. |
| D9 | Amends D2 and D7. Pass 2 renames each packet folder and its mode id to one name, with no alias: `bots-create` and `create` become `skilled-bot-creation`, `bots-run` and `run` become `skilled-bot-execution`, `bots-schedule` and `schedule` become `skilled-bot-scheduling`, and `bots-status` and `status` become `skilled-bot-status`. ADR-002 records it. |
| D10 | The commands `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status`, their command files and `bots-*-auto.yaml`, `bots-*-confirm.yaml` and `bots-*-presentation.txt` assets, the prompt mirrors, the command links and the `command-bots-*` advisor ids stay. |
| D11 | Amends D4. Each packet's `changelog/v1.0.0.0.md` is its only entry, so all four take the rename, trigger phrases included. |
| D12 | Pass 2 runs the generators in pass 1's order: the leaf manifest, the bridges, the activation manifest refresh, then `compiled-route-sync.cjs` and its finalize, the routing baseline after the sync, the seven mirror syncs and the trigger index. |
| D13 | Protected strings never change: the `bashAllowlist` entries, the `bots.cjs` verbs and record fields, the alias phrases users type, `bots/<id>/BOT.md`, the `bots-tui` crate, the canary case-id labels, the `ROUTER.md` intent keys and the synthetic `redirectFrom` fixture in `test_skill_advisor.py`. A mode id changes only as a machine value or a backticked id in a mode context. Plain-English mode words stay. |
| D14 | Spec history stays as written, and so do the stale authored `compiled/*.json` routes under `specs/sk-doc/z_archive/`, which the router never serves. The Draft children 005, 006 and 014 and the 018 parent's ownership table take the new packet path in their path and name text only. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] ``rg -l -i -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' -e '\bAuthor owns\b' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'`` prints nothing.
- [x] `node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.length,m.map(x=>x.workflowMode+'='+x.packet).join(' '))"` prints `4 skilled-bot-creation=skilled-bot-creation skilled-bot-execution=skilled-bot-execution skilled-bot-scheduling=skilled-bot-scheduling skilled-bot-status=skilled-bot-status`, `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md` exits 0, and ``rg -l -P --hidden -e '(?<![\w-])(?<!prompts/)(?<!commands/)(?<![\s`(\["]/)bots-(create|run|schedule|status)(?![-\w]|\.md)' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' --glob '!**/tests/python/test_skill_advisor.py'; find .skilled/skills/system-skilled-bots .dsh/skills .vibe/skills -maxdepth 1 -name 'bots-*'`` prints nothing.
- [x] `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a new bot that summarizes my inbox" | rg -c '"packetId":"skilled-bot-creation","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"skilled-bot-creation"'` prints `1`.
- [x] `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, `(cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots | rg -c '^OK: parent-skill-check'` prints `1`.
- [x] `for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'` prints nothing. This is a regression guard that passes today and must still pass.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md --type install_guide && python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/USER-GUIDE.md --type readme` exits 0, and `(cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck)` exits 0 with 829 tests passed.
- [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints nothing, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/acceptance-criteria.md` prints nothing.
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
| Depends on | Done | 018.017 merged as `aa8a3bbb016`, and 017 as `e96dc2fa237` |
| Build | Done for both passes | Pass 1 landed in `be2f1dea184` and merged at `bd3433033ee`. Pass 2 built on `8081b58630f`: 93 Vibe deepseek-flash workers, one file each, all `finished`, then the generators |
| Acceptance criteria | In progress | Every row reads `Met` or `Waived` except AC-022. The pass 2 review returned `revise`, both findings are fixed in `2b656d78758` and `18c9964c540`, and criterion 7 waits on the Fable re-read of those commits |
| Goal amended for pass 2 | Done | The operator chose option B on 2026-11-30: "B) Folders and mode ids". Criteria 2, 3, 6 and 7 are rewritten and unchecked until pass 2 verifies them |
| Criterion 1 amended after the pass 2 review | Done | Fable's pass 2 review found the label `/BOTS:AUTHOR` in `assets/architecture-map.html`. The first `rg` of criterion 1 now takes `-i`, so an uppercase label is caught |
| Criterion 1 amended after the pass 2 re-read | Done | The Fable re-read found "Author owns that." in `skilled-bot-execution/SKILL.md`. The third `rg` of criterion 1 now also matches `\bAuthor owns\b` |

### Deviations and findings

| Item | Note |
|------|------|
| The clean-rename check drops `package.json` and `spec-kit-docs.json` and adds a file-name check | On `ba5e43cfd1b` the task's pattern also matched npm `author` fields and a spec-kit `owner` value, and four prompt mirrors hold the old name in their file names only |
| Mirrors and bridges are checked by their `--check` scripts as well as `/doctor:runtime-mirrors` | The doctor command runs interactively, and `derive-command-bridges.cjs` reads only `--check` (`usage: derive-command-bridges.cjs [--check]`) |
| Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| Pass 2 rewrites criteria instead of adding them | `check-goal.cjs` allows three to seven criteria and the goal already held seven, so pass 2's checks replace the pass 1 lines they invalidate |
<!-- /ANCHOR:log -->
