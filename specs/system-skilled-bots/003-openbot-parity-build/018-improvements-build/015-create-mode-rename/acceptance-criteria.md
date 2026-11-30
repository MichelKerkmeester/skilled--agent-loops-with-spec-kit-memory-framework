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
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-015-create-mode-rename"
      parent_session_id: null
    completion_pct: 0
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
| AC-007 | REQ-007 | Given the advisor corpus, When it is read after the baseline is recaptured, Then it names `/bots:create`, the bridges match the commands and the routing slice holds | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `3`, `node .skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/derive-command-bridges.cjs --check` exits 0, and `cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 | Met | - |
| AC-008 | REQ-008 | Given the hub, When its own check runs, Then it passes | V-008 below prints `1` | Met | - |
| AC-009 | REQ-009 | Given the runtime mirrors and the compiled routes, When they are checked, Then they carry the new name with no drift | `ls .codex/prompts/bots-create.md .pi/prompts/bots-create.md .dsh/prompts/bots-create.md .vibe/prompts/bots-create.md` exits 0, `test -L .claude/commands/bots/create.md && test -L .cursor/commands/bots-create.md && test -L .dsh/skills/bots-create && test -L .vibe/skills/bots-create && ! test -L .claude/commands/bots/author.md && ! test -L .cursor/commands/bots-author.md && ! test -L .dsh/skills/bots-author && ! test -L .vibe/skills/bots-author` exits 0, and V-009 below prints nothing, and `/doctor:runtime-mirrors` reports every surface in sync | Met | - |
| AC-010 | REQ-010 | Given both guides, When their classes are validated after the name change, Then both still pass | `rg -c -F '/bots:create' $SK/USER-GUIDE.md` prints at least `1`, and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` and `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` each exit 0 | Met | - |
| AC-011 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Met | - |
| AC-012 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Met | - |
| AC-013 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Met | - |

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

Every row is `Met`, and AC-001 is `Waived` against ADR-001.
<!-- /ANCHOR:closure -->
