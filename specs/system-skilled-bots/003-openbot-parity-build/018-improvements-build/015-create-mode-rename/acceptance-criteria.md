---
title: "Acceptance Criteria: Phase 15: create-mode-rename"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "create mode rename acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-29T18:41:10Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Closed pass 2 with every row Met or Waived"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-015-create-mode-rename"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 15: create-mode-rename

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste this block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/015-create-mode-rename
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the hub registry, When it is read, Then it keeps four modes because no fifth hub mode is built, and the row closes `Waived` against Q040 | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.length)"` prints `4`, a regression guard that passes today and must still pass | Waived | ADR-001 |
| AC-002 | REQ-002 | Given the merged code, When T001 runs, Then it lists every file that names the mode | `rg -c . $F/scratch/rename-inventory.txt` prints at least `46` | Met | - |
| AC-003 | REQ-003 | Given the command folder, When it is listed, Then the command is `/bots:create` with its three assets | `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt` exits 0 | Met | - |
| AC-004 | REQ-004 | Given the hub registry and the skill root, When both are read, Then the mode id is `create` and the packet folder is `bots-create/` | `node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode).join(' '))"` prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0 | Met | - |
| AC-005 | REQ-005 | Given the repository, When it is searched outside the changelogs, Then no file names the old mode and no file name holds `bots-author` | V-005 below prints nothing | Met | - |
| AC-006 | REQ-006 | Given a plain create request, When it is routed, Then it reaches the mode | V-006 below prints `1` | Met | - |
| AC-007 | REQ-007 | Given the advisor corpus, When it is read after the baseline is recaptured, Then it names `/bots:create`, the bridges match the commands and the routing slice holds | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skilled-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, and `cd .skilled/skills/system-skilled-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 | Met | - |
| AC-008 | REQ-008 | Given the hub, When its own check runs, Then it passes | V-008 below prints `1` | Met | - |
| AC-009 | REQ-009 | Given the runtime mirrors and the compiled routes, When they are checked, Then they carry the new name with no drift | `ls .codex/prompts/bots-create.md .pi/prompts/bots-create.md .dsh/prompts/bots-create.md .vibe/prompts/bots-create.md` exits 0, `test -L .claude/commands/bots/create.md && test -L .cursor/commands/bots-create.md && test -L .dsh/skills/bots-create && test -L .vibe/skills/bots-create && ! test -L .claude/commands/bots/author.md && ! test -L .cursor/commands/bots-author.md && ! test -L .dsh/skills/bots-author && ! test -L .vibe/skills/bots-author` exits 0, and V-009 below prints nothing, and `/doctor:runtime-mirrors` reports every surface in sync | Met | - |
| AC-010 | REQ-010 | Given both guides, When their classes are validated after the name change, Then both still pass | `rg -c -F '/bots:create' $SK/USER-GUIDE.md` prints at least `1`, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0 | Met | - |
| AC-011 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Met | - |
| AC-012 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Met | - |
| AC-013 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Met | - |
| AC-014 | REQ-011 | Given the base, When T008 runs, Then it lists every live file that names a mode packet | `rg -c . $F/scratch/pass-2-inventory.txt` prints at least `79` | Met | - |
| AC-015 | REQ-012 | Given the registry and the skill root, When both are read, Then each packet folder and its mode id carry one new name | V-017 below prints the mapped line, and V-018 below prints `4` | Met | - |
| AC-016 | REQ-013 | Given the repository, When it is searched outside the changelogs and spec history, Then no file, folder or link names an old packet or an old mode id | V-014 and V-019 below print nothing | Met | - |
| AC-017 | REQ-014 | Given the runtime folders, When their links are tested, Then the skill links carry the new names and the command surfaces stay | V-015 below exits 0, and V-009 prints nothing | Met | - |
| AC-018 | REQ-015 | Given a plain create request, When it is routed, Then the route names `skilled-bot-creation` as packet and mode | V-016 below prints `1` | Met | - |
| AC-019 | REQ-016 | Given pass 1's surfaces, When their checks re-run, Then none regresses | AC-003's `ls` exits 0, AC-007's checks pass, V-008 prints `1`, `cd $RT && npm test` passes 829 of 829 and `cd $RT && npm run typecheck` exits 0 | Met | - |
| AC-020 | REQ-017 | Given the playbook and guides, When validated, Then they pass | AC-011's validator prints `PASS` with `scenarios=58` and `violations=0`, and AC-010's guide validators exit 0 | Met | - |
| AC-021 | REQ-018 | Given the Draft siblings and the 018 parent, When searched, Then none names an old packet path | V-020 below prints nothing | Met | - |
| AC-022 | Gate | Given the pass 2 diff, When Fable medium reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Met | - |
| AC-023 | Gate | Given the goal, When `check-goal.cjs` runs on this folder and on the 018 parent, Then both pass | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $F` and `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $N` each print `RESULT: PASSED (5/5 checks)` | Met | - |

AC-002 to AC-013 were observed at `bd3433033ee`, the pass 1 merge, after its review fixes. Pass 2 renames the packet folders, the mode ids and the skill links, so AC-004's `create run schedule status` and `ls $SK/bots-create/SKILL.md`, AC-006's `"workflowMode":"create"` and AC-009's `.dsh/skills/bots-create` and `.vibe/skills/bots-create` links name pass 1 values. AC-015 to AC-018 check those surfaces now.

Evidence observed on 2026-11-30 in the worktree, after the review fixes:

- AC-002: the inventory holds 102 lines.
- AC-003: the `ls` exits 0.
- AC-004: the registry prints `create run schedule status`, and `ls $SK/bots-create/SKILL.md` exits 0.
- AC-005: V-005 prints nothing.
- AC-006: V-006 prints `1`.
- AC-007: the corpus count prints `3`, the bridges `--check` exits 0 and the routing slice passes 12 of 12 with exit 0.
- AC-008: V-008 prints `1`.
- AC-009: the four prompt mirrors exist, the link test exits 0 and V-009 prints nothing.
- AC-010: `/bots:create` appears once in `USER-GUIDE.md`, and both guide validators exit 0 with 0 issues.
- AC-011: the validator prints `PASS` with `scenarios=58` and `violations=0`.
- AC-012: `evidence/review.md` holds one `| fable | medium | pass |` row and no `| fail |` row.
- AC-013: strict validation prints `RESULT: PASSED`, and no row reads `Unmet`.

Pass 2 evidence observed on 2026-11-30 in the worktree, before the review:

- AC-014: `scratch/pass-2-inventory.txt` holds 137 lines.
- AC-015: V-017 prints `skilled-bot-creation=skilled-bot-creation=skilled-bot-creation skilled-bot-execution=skilled-bot-execution=skilled-bot-execution skilled-bot-scheduling=skilled-bot-scheduling=skilled-bot-scheduling skilled-bot-status=skilled-bot-status=skilled-bot-status`, the four packet `SKILL.md` files exist and V-018 prints `4`.
- AC-016: V-014 and V-019 print nothing, and pass 1's V-005 still prints nothing.
- AC-017: V-015 exits 0, and V-009 prints nothing.
- AC-018: V-016 prints `1`.
- AC-019: AC-003's `ls` exits 0, the corpus count prints `3`, bridges `--check` exits 0, the routing slice passes 12 of 12, V-008 prints `1`, `npm test` passes 829 of 829 in 57 files and `npm run typecheck` exits 0.
- AC-020: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`, and both guide validators exit 0.
- AC-021: V-020 prints nothing.
- AC-023: `check-goal.cjs` prints `RESULT: PASSED (5/5 checks)` on this folder and on the 018 parent, which reports `packet_budget=ok` at 3997 characters.
- AC-022: `evidence/review.md` holds 2 rows that end `| fable | medium | pass |`, pass 1's whole-diff row and the third-round re-read of `a7d70d6c04d`, and `rg -c '\| fail \|$'` on it prints nothing.

**V-005.** The clean-rename check over the repository, which prints nothing when no file outside a changelog names the old mode and no file name holds `bots-author`.

```bash
rg -l -e 'bots:author' -e 'bots-author' -e '"author"' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/changelog/**' --glob '!**/node_modules/**' --glob '!**/package.json' --glob '!**/spec-kit-docs.json'; rg --files .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe --glob '!**/node_modules/**' --glob '!**/changelog/**' | rg 'bots-author'; rg -n -e 'author modes?\b' -e 'routes? to `?author\b' -e '`author` (mode|signal)' -e 'to author\.' -e 'is `author`' README.md .skilled/skills/system-skilled-bots .skilled/commands/bots .skilled/commands/doctor --glob '!**/changelog/**' --glob '!**/benchmark/**' --glob '!**/node_modules/**'
```

**V-006.** The compiled route for a plain create prompt, which prints `1` when the route carries `"workflowMode":"create"`.

```bash
node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"workflowMode":"create"'
```

**V-008.** The hub's own parent-skill check, which prints `1` when it reports `OK: parent-skill-check`.

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'
```

**V-009.** The seven mirror sync scripts and the compiled-route sync in their `--check` form, which print nothing when every surface is in sync.

```bash
for s in codex/sync-prompts pi/sync-prompts-pi dsh/sync-prompts-dsh vibe/sync-prompts-vibe dsh/sync-skills-dsh vibe/sync-skills-vibe runtime-mirrors/sync-runtime-mirrors; do node .skilled/skills/system-spec-kit/runtime/cli/$s.cjs --check >/dev/null 2>&1 || echo "drift $s"; done; node .skilled/bin/compiled-route-sync.cjs --check >/dev/null 2>&1 || echo 'drift compiled-routes'
```

**V-014.** The pass 2 packet clean check. It prints nothing when no live file outside a changelog names an old packet folder and no folder or link holds one. The `(?<![\w-])` lookbehind skips the canary case-id label, the slash and prompt forms skip the command mirrors, and the advisor test's synthetic `redirectFrom` fixture is globbed out (D13).

```bash
rg -l -P --hidden -e '(?<![\w-])(?<!prompts/)(?<!commands/)(?<![\s`(\["]/)bots-(create|run|schedule|status)(?![-\w]|\.md)' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots/fixtures --glob '!**/node_modules/**' --glob '!**/changelog/**' --glob '!**/tests/python/test_skill_advisor.py'; find .skilled/skills/system-skilled-bots .dsh/skills .vibe/skills -maxdepth 1 -name 'bots-*'
```

**V-015.** The skill links moved and the command surfaces stayed. It exits 0.

```bash
for n in skilled-bot-creation skilled-bot-execution skilled-bot-scheduling skilled-bot-status; do test -L .dsh/skills/$n && test -L .vibe/skills/$n || exit 1; done; for n in create run schedule status; do test -L .claude/commands/bots/$n.md && test -L .cursor/commands/bots-$n.md && ls .codex/prompts/bots-$n.md .pi/prompts/bots-$n.md .dsh/prompts/bots-$n.md .vibe/prompts/bots-$n.md >/dev/null || exit 1; done
```

**V-016.** The routed packet and mode for a plain create request. It prints `1`.

```bash
node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a new bot that summarizes my inbox" | rg -c '"packetId":"skilled-bot-creation","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"skilled-bot-creation"'
```

**V-017.** The registry map. It prints `skilled-bot-creation=skilled-bot-creation=skilled-bot-creation skilled-bot-execution=skilled-bot-execution=skilled-bot-execution skilled-bot-scheduling=skilled-bot-scheduling=skilled-bot-scheduling skilled-bot-status=skilled-bot-status=skilled-bot-status`.

```bash
node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.map(x=>[x.workflowMode,x.packet,x.packetSkillName].join('=')).join(' '))"
```

**V-018.** D11's changelog entries. It prints `4` when each packet's current entry names its new packet.

```bash
for n in creation execution scheduling status; do rg -l "skilled-bot-$n" .skilled/skills/system-skilled-bots/skilled-bot-$n/changelog/v1.0.0.0.md; done | rg -c .
```

**V-019.** The pass 2 mode-id clean check, keyed on structure and never on the bare word, because the bare verbs are protected (D13). The `rg` part needs `-U`, because the canary spreads its mode arrays over several lines. All three parts print nothing.

```bash
rg -l -U -P --hidden --glob '!**/node_modules/**' --glob '!**/tests/python/test_skill_advisor.py' -e '"(workflowMode|ownerMode|publicMode)"\s*:\s*"(create|run|schedule|status)"|"(expectedModes|expectedIntents)"\s*:\s*\[[^\]]*"(create|run|schedule|status)"|workflowMode` is `(create|run|schedule|status)`|(routes|lands) (to|on) `(create|run|schedule|status)`|the `(create|run|schedule|status)` mode|hub.s `(create|run|schedule|status)` signal|^(expected_intent|expected_workflow_mode):\s*(create|run|schedule|status)\s*$|^\s*-\s*workflow_mode:\s*(create|run|schedule|status)\s*$' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots/fixtures
node -e "const r=require('./.skilled/skills/system-skilled-bots/hub-router.json'),d=require('./.skilled/skills/system-skilled-bots/description.json'),ids=['create','run','schedule','status'],re=/^(create|run|schedule|status)-/;const bad=[...Object.keys(r.routerSignals),...r.routerPolicy.tieBreak].filter(k=>ids.includes(k)).concat(Object.keys(r.vocabularyClasses).filter(k=>re.test(k)),(d.keywords||[]).filter(k=>ids.includes(k)).map(k=>'description:'+k));if(bad.length)console.log(bad.join(' '))"
rg -c -U -P "'system-skilled-bots': \{\s*'(create|run|schedule|status)'" .skilled/skills/system-skilled-advisor/runtime/lib/command-attach.ts
```

**V-020.** The Draft siblings and the 018 parent name no old packet path.

```bash
rg -l -P 'bots-(create|run|schedule|status)/' $N/005-recipe-gallery $N/006-declared-workflows $N/014-trigger-extensions $N/spec.md
```

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every row is `Met`, and AC-001 is `Waived` against ADR-001. Pass 2's review returned `revise` with 1 P1 and 1 P2, a second round found one more P1, and all three are fixed in `2b656d78758`, `18c9964c540` and `a7d70d6c04d`. The third round passed with 0 findings.
<!-- /ANCHOR:closure -->
