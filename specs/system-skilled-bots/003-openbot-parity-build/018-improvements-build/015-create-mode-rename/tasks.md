---
title: "Tasks: Phase 15: create-mode-rename"
description: "Ten tasks: one setup task, six build tasks in waves W1 to W3 and three tail tasks in W4 to W6, each with a command that proves it."
trigger_phrases:
  - "create mode rename tasks"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-29T18:41:10Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Wrote the task list"
    next_safe_action: "Start W1 once 017 has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-tasks-015"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 15: create-mode-rename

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
F=$N/015-create-mode-rename
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints a `no test for <row>` line for each row with no named test and nothing when every row has one.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] The rename inventory on the merged code: run the clean-rename check and write its output to `scratch/rename-inventory.txt` (`$F/scratch/rename-inventory.txt`). Verify: REQ-002 `rg -c . $F/scratch/rename-inventory.txt` prints at least `46`.
- [x] T002 [W2] [P] The `git mv` of the command file, its assets and `bots-author/`, then the registry, router, `command-metadata.json`, hub `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json` (`.skilled/commands/bots/create.md`, `.skilled/commands/bots/assets/bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, `$SK/bots-create/`, `$SK/mode-registry.json`, `$SK/hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json`). Verify: REQ-003 `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt` exits 0, and REQ-004 `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0.
- [x] T003 [W2] [P] The advisor sources: `command-prompts.jsonl`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts`, `scorer/projection.ts` and the compiled-routing canary fixture (`.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl`, `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/scoring-compatibility.json`, `runtime/scripts/skill_advisor.py`, `runtime/lib/command-attach.ts`, `runtime/lib/scorer/projection.ts` and `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json`). Verify: REQ-007 `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, and `(cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0.
- [x] T004 [W2] [P] The prose: feature catalog, playbook pages, the two changelog entries, `/doctor:bots` and its assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides (`$SK/feature-catalog/feature-catalog.md`, `feature-catalog/definition/bot-definition-contract.md`, `feature-catalog/hub-routing/four-mode-hub-routing.md`, `$SK/manual-testing-playbook/bot-authoring/author-and-check-bot.md`, `manual-testing-playbook/hub-routing/author-new-bot.md`, `$SK/changelog/v1.0.0.0.md`, `$SK/bots-create/changelog/v1.0.0.0.md`, `.skilled/commands/doctor/bots.md` with `doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml` and `doctor-bots-presentation.txt`, `$RT/lib/README.md`, `$SK/scripts/README.md`, `.skilled/commands/README.txt`, `.skilled/skills/README.txt`, `$SK/INSTALL-GUIDE.md`, `$SK/USER-GUIDE.md`, `README.md`, `$SK/manual-testing-playbook/manual-testing-playbook.md`, `$SK/bots-status/references/terminal-screen.md`, `$SK/feature-catalog/definition/definition-checker.md` and `$SK/bots-create/references/bot-definition.md`). Verify: REQ-005 ``rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'`` prints nothing, and REQ-010 `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0.
- [x] T005 [W3] The generators, in order: `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --write $SK`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs`, `node .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/capture-command-routing-baseline.mjs --write`, `node .skilled/bin/compiled-route-sync.cjs`, the seven mirror sync scripts without `--check`, and `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs` (`$SK/leaf-manifest.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-routing-baseline.json`, the compiled routes, `.codex/prompts/bots-create.md`, `.pi/prompts/bots-create.md`, `.dsh/prompts/bots-create.md`, `.vibe/prompts/bots-create.md`, the command links `.claude/commands/bots/author.md`, `.cursor/commands/bots-author.md`, `.claude/commands/bots/create.md` and `.cursor/commands/bots-create.md`, the skill links `.dsh/skills/bots-author`, `.vibe/skills/bots-author`, `.dsh/skills/bots-create` and `.vibe/skills/bots-create`, `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `runtime/cli/retrieval/fixtures/corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json`). Verify: REQ-005 the clean-rename check prints nothing, REQ-006 `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'` prints `1`, REQ-007 `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3` and `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, REQ-008 `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`, REQ-009 the mirror check prints nothing and `/doctor:runtime-mirrors` reports every surface in sync, and REQ-010 `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0.
- [x] T006 [W2] Rename the mode, its command and its folder in `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html`, and move the rename connection's tag from `[planned: create-mode-rename]` to `[built: create-mode-rename]`. Verify: the clean-rename check prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z2 Fable 5.2 medium, one pass. Read `git diff <Base>..HEAD` against the REQ rows, the build goal's D1 to D6, every D-row of this child and the child-write bar. Write `evidence/review.md` with rows `| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |`. Verify: `ls $F/evidence/review.md` exits 0.
- [x] Z3 Vibe, one worker per file group. One commit per finding, each with a test that fails when the fix is reverted. Fable medium re-reads each fix commit and adds its row. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [x] Z4 Orchestrator. Run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Pass 2: the skilled-bot names

The operator chose scope B on 2026-11-30: "B) Folders and mode ids". Each packet folder and its mode id take one name, `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`, and the `/bots:*` commands stay (D9 to D14, ADR-002). The V-ids below live in `acceptance-criteria.md`.

- [x] T007 Record `Base2: <sha>` in `$F/implementation-summary.md` and re-run the pass 2 Measured Behavior block of spec.md. Verify: `sed -n 's/^Base2: //p' $F/implementation-summary.md` prints a sha, and the registry still prints `create=bots-create run=bots-run schedule=bots-schedule status=bots-status`.
- [x] T008 [W1] Write `$F/scratch/pass-2-inventory.txt` by running the fenced regex block of section 2.1 of `scratch/pass-2-plan.md` as written. Verify: REQ-011.
- [x] T009 [W2] Orchestrator: `git mv` the four packet folders and the eight `.dsh/skills/bots-*` and `.vibe/skills/bots-*` links. Then one Vibe worker per hub file: `mode-registry.json`, `hub-router.json`, `command-metadata.json`, `description.json`, `graph-metadata.json`, `SKILL.md` and `ROUTER.md`. Verify: V-017 prints the mapped line.
- [x] T010 [W2] [P] One Vibe worker per packet file: each packet's `SKILL.md`, `README.md`, `ROUTER.md` and `changelog/v1.0.0.0.md`, and `skilled-bot-status/references/terminal-screen.md`. Verify: V-018 prints `4`.
- [x] T011 [W2] [P] One Vibe worker per command file, command asset and `/doctor:bots` file, packet paths only, no file renamed. Verify: V-014 lists no file under `.skilled/commands`, and AC-003's `ls` exits 0.
- [x] T012 [W2] [P] One Vibe worker per doc file: the hub `README.md`, both guides, `ARCHITECTURE.md`, `assets/architecture-map.html`, the feature catalog pages, the playbook pages, `runtime/lib/README.md`, `scripts/README.md`, the root `README.md`, `.skilled/skills/README.txt` and the three `bots-tui` READMEs. Verify: V-014 and V-019 list none of them, and REQ-017.
- [x] T013 [W2] [P] One Vibe worker each for `runtime/tests/cli-run.vitest.ts`, `durable-directory-manifest.json` and the authored canary under `specs/sk-doc/z_archive/`. Verify: `(cd $RT && npm test && npm run typecheck)` exits 0 with 829 passed.
- [x] T014 [W3] Orchestrator, generators in D12's order. Verify: V-009, V-014, V-015, V-016, V-019 and REQ-016.
- [x] T015 [W2] [P] One Vibe worker per file for the plans of 005, 006 and 014 and the 018 parent `spec.md`, path and name text only. Verify: V-020 prints nothing.
- [x] Z5 Fable 5.2 medium, one pass over `git diff <Base2>..HEAD`, adding rows to `evidence/review.md`. Verify: AC-022.
- [x] Z6 Vibe fix workers, one commit per finding, as Z3. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] Z7 Orchestrator: gates, acceptance rows and the "Pass 2" section of `implementation-summary.md`. Verify: AC-013 and AC-023.

| Wave | Workers | Tasks |
|---|---|---|
| W1 | orchestrator | T007, T008 |
| W2 | one Vibe worker per file, all files disjoint | T009 to T013 and T015, after the orchestrator's `git mv` |
| W3 | orchestrator | T014 |
| W4 to W6 | as pass 1 | Z5, Z6, Z7 |

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 the rename inventory on the merged code: run the clean-rename check and write its output to `scratch/rename-inventory.txt` | REQ-002 |
| W2 | 3 | T002 the `git mv` of the command file, its assets and `bots-author/`, then the registry, router, `command-metadata.json`, hub `SKILL.md`, `README.md`, `ROUTER.md`, `description.json` and `graph-metadata.json`. T003 the advisor sources: `command-prompts.jsonl`, `scoring-compatibility.json`, `skill_advisor.py`, `command-attach.ts`, `scorer/projection.ts` and the compiled-routing canary fixture. T004 the prose: feature catalog, playbook pages, the two changelog entries, `/doctor:bots` and its assets, `runtime/lib/README.md`, `scripts/README.md`, both `README.txt` indexes and both guides. T006 the mode, its command and its folder in `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html`, and the rename connection's tag moved from `[planned: create-mode-rename]` to `[built: create-mode-rename]` | REQ-003, REQ-004 |
| W3 | 1 | T005 the generators, in order: `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --write $SK`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs`, `node .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/capture-command-routing-baseline.mjs --write`, `node .skilled/bin/compiled-route-sync.cjs`, the seven mirror sync scripts without `--check`, and `node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs` | REQ-005 to REQ-010 |
| W4 to W6 | 1 | Z2, Z3, Z4 | Tail verifies |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe and then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] **C1** The clean-rename check prints nothing: ``rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'`` prints nothing.
- [x] **C2** REQ-001 joined with REQ-003 and REQ-004: `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints `4`, `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt` exits 0, `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0.
- [x] **C3** REQ-006: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'` prints `1`.
- [x] **C4** REQ-007 joined with REQ-008: `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, `(cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`.
- [x] **C5** The mirror check prints nothing: `for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'` prints nothing. This is a regression guard that passes today and must still pass.
- [x] **C6** S5 joined with REQ-010: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide && python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0.
- [x] **C7** S6 joined with S7: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the rows table, D1 to D8, REQ-001 to REQ-010 and the Measured Behavior block.
- **Plan**: `plan.md` holds the implementation phases, the quality gates, the testing strategy, the dependencies and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-013, the rows that decide whether this phase may close.
- **Goal**: `goal.md` holds the seven completion criteria that decide done.
- **Parent packet**: `../spec.md` holds the 018 improvements build, its nineteen children and the build waves W19 to W34.
- **Build spec**: `../../spec.md` holds the 003 openbot parity build, the phase parent that holds this packet.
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

- [x] CHK-001 [P0] No task line reads `[B]` when the phase closes: `rg -c '^- \[ \] T[0-9]{3} \[B\]' $F/tasks.md` prints nothing
- [x] CHK-002 [P1] A P1 item left undone names its approval in `$F/implementation-summary.md`
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the base commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] 018.017 and 017 have merged and the registry still names the old mode, as the Measured Behavior block holds: `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `author run schedule status`
- [x] CHK-005 [P1] T001's inventory lists at least 46 files: `rg -c . $F/scratch/rename-inventory.txt` prints at least `46`
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-006 [P0] D3's moves left no old file name: `rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'` prints nothing
- [x] CHK-007 [P0] D5's generated files came from their generators, never a hand edit: `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0. This is a regression guard that passes today and must still pass.
- [x] CHK-008 [P0] REQ-008 passes: `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`. This is a regression guard that passes today and must still pass.
- [x] CHK-009 [P1] REQ-007's routing slice holds after the baseline is recaptured: `(cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts)` exits 0
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-010 [P0] REQ-001 passes: `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints `4`. This is a regression guard that passes today and must still pass.
- [x] CHK-011 [P0] REQ-004 passes: `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0
- [x] CHK-012 [P0] REQ-006 passes: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'` prints `1`
- [x] CHK-013 [P0] Every acceptance row reads `Met` or `Waived`: `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing
- [x] CHK-014 [P1] REQ-002 passes: `rg -c . $F/scratch/rename-inventory.txt` prints at least `46`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-015 [P0] Z2's review records one row per finding with its commit, its regression test and whether that test fails when the fix is reverted: `ls $F/evidence/review.md` exits 0
- [x] CHK-016 [P0] Z3 leaves no open failure: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing
- [x] CHK-017 [P1] Z2's review records a pass: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-018 [P0] The child-write bar refuses every write verb inside a bot run (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [x] CHK-019 [P0] D8 leaves the `'author'` failure class in place, because it means the bot's author: `rg -l "'author'" $RT/lib/runner.ts $RT/lib/dispatch.ts $RT/lib/run-record.ts` lists all three files
- [x] CHK-020 [P1] D8 leaves `bots.cjs` untouched, because it names no mode: `rg -c 'bots:create' $B` prints nothing. This is a regression guard that passes today and must still pass.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-021 [P0] This child has no Z1, because the rename is itself the surface sync and REQ-005 proves it: the clean-rename check prints nothing
- [x] CHK-022 [P0] REQ-010 passes: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0
- [x] CHK-023 [P0] D4's two current changelog entries took the name change, frontmatter trigger phrases included: `rg -c 'bots:create' $SK/changelog/v1.0.0.0.md $SK/bots-create/changelog/v1.0.0.0.md` prints two lines
- [x] CHK-024 [P1] D6 keeps the playbook at 58 scenarios: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-025 [P1] The phase changes only the files the Files list names, which Z2's `git diff <Base>..HEAD` reads
- [x] CHK-026 [P1] The moved paths sit where the Files list puts them: `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt $SK/bots-create/SKILL.md` exits 0
- [x] CHK-027 [P1] T001's inventory sits in the scratch folder: `ls $F/scratch/rename-inventory.txt` exits 0
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 22 | 10 of 10 done for pass 1, 11 of 12 done for pass 2, Z7 waits on the Fable re-read of the two fix commits |
| REQ rows | 18 | 18 of 18 done |
| Acceptance rows | 23 | 22 Met or Waived, AC-022 open until Fable re-reads the two fix commits |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---
