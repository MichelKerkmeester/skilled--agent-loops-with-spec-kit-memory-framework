---
title: "Contract: refusals and exit codes for the parity build"
description: "Every refusal the fifteen phases add with its phase, layer, failure class, exit code and whether it enters the runner's typed registry, plus every exit code the runtime has today."
trigger_phrases:
  - "bots refusal table"
  - "bots exit codes"
  - "refusal causes registry"
importance_tier: "important"
contextType: "implementation"
version: 1.1.1.0
---

# Refusals and exit codes

One table of every refusal the packet adds, and one table of the exit codes the runtime already has. A phase that adds, renames or reclasses a refusal edits this file in the same change, per the rule in [README.md](README.md).

Paths in citations are repository-relative. `L/` below means `.skilled/skills/system-skilled-bots/runtime/lib/` and `B/` means `specs/system-skilled-bots/003-openbot-parity-build/`, the same prefixes the plan-depth research uses.

---

## 1. EXIT CODES THAT EXIST TODAY

The runner exports six codes, and the CLI returns them. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-46]

| Code | Name in `EXIT_CODES` | Meaning | Who returns it |
|------|----------------------|---------|----------------|
| 0 | `completed` | The run completed, or the verb did what it was asked | `exitCodeFor` for a completed run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:325-326] and every verb on success |
| 1 | `runFailure` | A dispatched run failed, or the CLI caught a throw | `exitCodeFor` for a failed run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:332] and the top-level catch in the CLI [SOURCE: .skilled/bin/bots.cjs:3519-3522] |
| 2 | `usage` | The command line itself is wrong: an unknown option, a missing value, a malformed request shape | `usageExit` prints `bots: <message>` then the usage text [SOURCE: .skilled/bin/bots.cjs:307-311], and the enqueue verb maps request-shape reasons to 2 [SOURCE: .skilled/bin/bots.cjs:776-782] [SOURCE: .skilled/bin/bots.cjs:840] |
| 3 | `recursionGuard` | A failed run whose runner exit was the recursion guard | `exitCodeFor` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:332] |
| 4 | `refused` | A run refused before dispatch, or a verb whose runtime call returned a refusal | `exitCodeFor` for a refused run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:327-328] and `describeRefusal` callers such as the answer verb [SOURCE: .skilled/bin/bots.cjs:784-790] [SOURCE: .skilled/bin/bots.cjs:905-907] |
| 5 | `awaitingDecision` | The run parked a needs-you item and exited | `exitCodeFor` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:329-330] |

The definition checker keeps its own codes: 0 when every invariant passes, 1 when any `FAIL:` line printed and 2 when it stopped before auditing. [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:119] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:170] A checker invariant below therefore exits 1.

The answer verb's own returns, line by line, are drawn in the screen's answer contract and are not copied here: [state-machines.md section 4.2](../003-terminal-screen/005-answer-flow/design/state-machines.md). Every refusal from `answerItem` exits 4 there, and that rule binds the rows below that reach the answer verb.

---

## 2. LAYERS AND THE EXIT RULE

| Layer | Where it is decided | How it surfaces | Exit | Enters `REFUSAL_CAUSES` |
|-------|---------------------|-----------------|------|-------------------------|
| Definition parse | `parseDefinition` and the parsers it calls | At run time as the run refusal `definition-malformed` with the parse reason as its detail [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:51] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1109], and in the checker as `definition.<reason>` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-005] | 4 at run time, 1 in the checker | No. The parse reason is a detail of `definition-malformed` |
| Checker invariant | `bot-check.cjs` | One `FAIL: <id>: <message>` line [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:111-114] | 1 | No |
| Run refusal | `runBot` before dispatch | A run record whose exit names the cause, and no child started | 4 | Yes |
| Verb refusal | `bots.cjs` or the runtime call a verb makes | `bots: <reason>` or `bots: <reason>: <detail>` on stderr [SOURCE: .skilled/bin/bots.cjs:784-790]. Under `--json` it is one JSON object on stderr instead, as [cli-json.md](cli-json.md) section 5 says [SOURCE: .skilled/bin/bots.cjs:800-802] | 2 when `bots.cjs` refuses before any runtime call, 4 when a runtime `Result` refused | No |
| Post-run cause | `runBot` after the child exited | A named cause on the run record. The run's own outcome and exit stand | The run's own exit | No |

A refusal's detail is a fixed phrase that may carry a name, a path, a count, an exit code or an errno code. It is never captured program output, because another program's output can echo part of a secret. 008's phrases are `008-vault/design/backends.md` section 6. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/backends.md, section "2.3 The line bound"]

The exit rule for a verb refusal is the one the CLI already follows: the parser and any check `bots.cjs` makes on its own input exit 2, and a refusal that comes back from a runtime call exits 4. A new verb follows the same rule unless its row below says otherwise and gives the reason.

---

## 3. REFUSALS THE PACKET ADDS

Class is the failure class the run record carries, one of `author`, `operator`, `environment`, `hub` or `budget`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:52] A dash means the layer carries no class. `null` means a run refusal whose class is null, as `disabled` and `lease-held` are today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:56] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:64]

### 3.1 Phase 001, activity and actor

| Name or message | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|-----------------|-------|-------|------|------------------|--------|
| `bots: --as needs a tty` | Verb refusal (`answer`, `run`) | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, SC-004] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "L2: EDGE CASES"] |
| `bots: --as takes a name` | Verb refusal | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "L2: EDGE CASES"] |
| `bots: option --as needs a value` | Verb refusal | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "L2: EDGE CASES"] |
| `grant-scope-unsupported` | Verb refusal (`answer`), `--scope conversation`. Until 018.013 `--scope always` was refused the same way, and from then it gives a standing grant (section 3.20) | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-010] [SOURCE: .skilled/bin/bots.cjs:343] |
| `bots: --scope takes once, deny or always` | Verb refusal (`answer`), any other scope. 018.013 added `always` to the line | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, REQ-010] [SOURCE: .skilled/bin/bots.cjs:344] |
| `bots: <reason>` for an index that cannot be opened | Verb refusal (`activity`) | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "L2: EDGE CASES"] |
| `bots: --full-access needs a tty` | Verb refusal (`schedule install`), checked before the installer is called | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/refusals.md, section "1. THE ROWS"], R6 |
| `bots: activity takes no id` | Verb refusal (`activity`), a positional after the verb | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/refusals.md, section "1. THE ROWS"], R7 |
| `bots: activity takes no --<option>` | Verb refusal (`activity`), any option but `--json`, `--repo` and `--skilled-tree` | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/design/refusals.md, section "1. THE ROWS"], R8 |
| `child-write-refused` | Verb refusal (`answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain`, `schedule install`, `schedule uninstall`, `chat` without `--transcript`, `status --unregister` and `--rebuild`, `remember` writes, `secret set` and `forget`, every channel write, `intake listen`, `workflow approve`), a bot child's run marker is in the environment | - | 2 | No | Named here, see [answer-seam.md](answer-seam.md) step 1 |

The last two rows are the parser's existing messages for any verb, so they need only the verb's row in `VERB_SPECS` and no new code. The `activity` index failure keeps exit 1 because `bots status` already uses 1 for an index failure and the phase matches it on purpose. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/001-activity-and-actor/spec.md, section "L2: EDGE CASES"]

`child-write-refused` is the one bar that separates a bot child from the operator. A child runs as the same OS user, so the roster cannot tell the two apart, and the run marker can. It is a bar and not an authentication: a child that clears the marker is not stopped by it. The marker is `SKILLED_BOT_RUN_ID`, which `dispatch.ts` sets, or `AI_SESSION_CHILD=1`. 001 lands the check in `bots.cjs` for the verbs it has, and each later phase adds its own write verb to the same list. The read forms stay open to a child: `inbox`, `inbox --with`, `activity`, `routines`, `remember --list`, `secret list`, `channel list`, `channel roster list`, `chat --transcript`, plain `status`, `workflow check` and `ui`, whose answers spawn `bots answer` and are refused there, and a new verb is refused for a child unless it is a pure read.

### 3.2 Phase 002, routine layer

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `routine-trigger-conflict` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-002] |
| `routine-tell-with-targets` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-003] |
| `routine-starts-empty` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-008] |
| `routine-starts-multiple-cron` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-009] |
| `routine-starts-cron-not-first` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-009] |
| `routine-starts-multiple` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-009] |
| `routine-until-check-without-outcome` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-011] |
| `routine-until-shell-metacharacters` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-011] |
| `routine-floor-15-minutes` | Checker invariant, and an install refusal | - | 1 checker, 4 `bots install` | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-005] |
| `routine-fatigued` | Run refusal | `null` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, section "Files to Change"] |
| `routine-completed` | Run refusal | `null` | 4 | Yes | Decided here, see section 5 |

### 3.2.1 Phase 003, terminal screen

Numbered 3.2.1 rather than 3.3 so the sections after it keep the numbers the phase documents cite.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `ui-unavailable` | Verb refusal (`ui`), the Skilled tree holds no `.skilled/crates/bots-tui` | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/spec.md, REQ-001] |
| `ui-not-built` | Verb refusal (`ui`), the crate is present and the binary is not | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/spec.md, REQ-001] |
| `ui-contract-mismatch` | Verb refusal (`ui`), the binary's contract number differs from the verb's | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/spec.md, REQ-001] |

All three exit 4 rather than the 2 the layer rule gives a `bots.cjs` refusal, and the reason is the layer's own: the command line is valid and the failure is the environment's, which is the class exit 4 already carries for a verb whose runtime call refused. Each prints one line in the `bots: <reason>: <detail>` form, and the detail names the path or the two contract numbers.

### 3.3 Phase 004, computer exposure

Phase 004 adds no refusal. Its requirements add a prompt line and two record fields. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/004-computer-exposure/spec.md, REQ-001 and REQ-002 and REQ-003 and REQ-004 and REQ-005 and REQ-006, section "P0 - Blockers (MUST complete)"]

### 3.4 Phase 005, memory

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `memory-full` | Verb refusal (`remember`, `answer confirm`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-003] |
| `memory-entry-too-long` | Verb refusal (`remember`), checked in `bots.cjs` on its argument | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-003] |
| `memory-entry-unknown` | Verb refusal (`remember --forget`) | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-005] |
| `memory-invalid` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-010] |
| `memory-secret` | Verb refusal (`remember`, `answer confirm`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-011] |
| `memory-proposal-secret` | Post-run cause | - | The run's own, 0 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-011] |
| `remember-type-invalid` | Post-run cause | - | The run's own, 0 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, section "10. OPEN QUESTIONS"] |
| `remember-fact-too-long` | Post-run cause, the fact is longer than the memory text bound | - | The run's own, 0 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1715] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:238] |
| `review-answer-invalid` | Verb refusal (`answer`, text other than `confirm` or `reject` on a `memory-proposal` item and other than `dismiss` on a `failure-notice` item) | - | 4 | No | Named here, see section 5 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-008] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:256-257] |
| `bot-id-invalid` | Verb refusal (`remember --bot`) | - | 2 | No | Named here, see section 5 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-012] |
| `prompt-over-budget` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-015] |
| `body-secret` for a memory file | Run refusal, existing cause | `author` | 4 | Already there [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:71] | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-011] |

The prompt budget and its overflow rule are in [prompt-sections.md](prompt-sections.md).

### 3.5 Phase 006, approval grants

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `answer-not-approver` | Verb refusal (`answer`, `enable`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, section "In Scope"] |
| `item-answered-differently` for a second answer with the same text and another scope, and for the loser of a race | Verb refusal (`answer`), existing reason | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-013 and REQ-014] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:442-443] |
| `item-busy` | Verb refusal (`answer`), the item lock is held by a live process past the wait | - | 4 | No | Named here, see [answer-seam.md](answer-seam.md) step 6 |
| `action-kind-invalid` | Run failure reason after dispatch, for a run that parked a question with an `[ACTION: <kind>]` line naming no known kind. From 018.013 every token in the question is checked, not only the first [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:272-274] An `[ACTION:` opener that no `]` closes, alone or nested inside another token, fails it too with detail `unclosed`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:275-276] | - | 1, the run is failed with class `author` | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-012] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, section "L2: EDGE CASES"] |
| `grant-kind-unknown` | Verb refusal, reserved. No rule store lands in this packet, so nothing can raise it yet | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, REQ-006] |

`answer-not-approver` is named in 006's scope and built by 011, which lands the roster the check reads. Its row is section 3.10, because a row belongs to the phase that adds the refusal.

### 3.6 Phase 007, per-bot apps

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `apps-invalid` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-001] |
| `apps-unknown-server` | Checker invariant, failing closed | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-002] |
| `apps-refused` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-007] |
| `apps-unenforceable` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, REQ-005] |
| `utcp-config-missing`, `utcp-config-invalid` | Detail of `apps-refused` | `author` | 4 | No, they are details | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/007-per-bot-apps/spec.md, section "6. RISKS & DEPENDENCIES"] |
| `utcp-config-unwritten` | Detail of `apps-refused`, the filtered copy or the tree's own file could not be written | `author` | 4 | No, it is a detail | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/apps.ts:87] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1297] |
| `utcp-config-unrestored` | Detail of `apps-refused`, a reopened tree's own config could not be put back | `author` | 4 | No, it is a detail | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:905] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1403] |

### 3.7 Phase 008, vault

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `secret-no-input` | Verb refusal (`secret set`), in `bots.cjs` | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-001] |
| `secret-empty` | Verb refusal (`secret set`, `intake listen`), the vault holds an empty value | - | 2 `secret set`, 4 `intake listen` | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-010] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:317] |
| `secret-too-long` | Verb refusal (`secret set`), on the value read | - | 2 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, section "8. EDGE CASES"] |
| `secret-keychain-unavailable` | Verb refusal (`secret set`), the host has no keychain program and the store named the keychain | - | 2 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:170] [SOURCE: .skilled/bin/bots.cjs:235] |
| `secret-write-dropped` | Verb refusal (`secret set`), the read-back found no value | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-011] |
| `secret-name-invalid` | Definition parse, and a verb refusal on `secret set` | - | 4 run, 1 checker, 2 verb | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-005] |
| `secret-unknown` | Run refusal | `operator` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-006] |
| `secret-store-unreadable` | Run refusal, and a verb refusal on `secret set`, `secret list`, `secret forget` and `answer`, each printing `bots: secret-store-unreadable: <detail>` | `environment` on a run | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-017] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md, section "2. THE KNOWN-SECRET MAP"] |
| `secret-in-output` | Post-run cause. The line is redacted and the delivery withheld | - | The run's own | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/spec.md, REQ-014] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/spec.md, section "Shared Records"] |
| `bots: secret forget: <name> left the index, its <backend> value was not removed (<reason>), run forget again`, no refusal name | Failure line of `secret forget` when the index entry is gone and a backend value survived. The name is already out of the index | - | 1 | No | [SOURCE: .skilled/bin/bots.cjs:2520] |

`secret-in-output` is one cause name for the `stdout.log` scan and for 010's reply scan. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/spec.md, section "Shared Records"] It is not a refusal, because the child already ran, so it stays out of `REFUSAL_CAUSES` and the run keeps the exit its outcome gives. Its field on the run record is in [records.md](records.md).

No refusal names a short value. A value under 8 characters is stored, but no literal check matches it, and 008 accepts that residual because a real key is longer [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/threat-model.md, T9]. A later `secret-too-short` would be a new row here and a new check in 008.

### 3.8 Phase 009, skills

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `skills-duplicate` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-008] |
| `skills-name-invalid` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-008] |
| `skills-unknown` | Checker invariant | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-007] |
| `skills-too-large` | Checker invariant | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-007] |
| `skills-over-budget` | Checker invariant | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-007] |
| `skills-unreadable` | Checker invariant, the plural of the run refusal `skill-unreadable` | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:101] |
| `skill-unknown` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-002] |
| `skill-too-large` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-003] |
| `skills-over-budget` | Run refusal | `author` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-003] |
| `skill-unreadable` | Run refusal | `environment` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, section "Reliability"] |
| `skill-changed` | Run refusal | `operator` | 4 | Yes | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-011] |
| `run-record-missing` | Verb refusal (`skill propose`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/plan.md, section "Waves"] |
| `run-id-invalid` | Verb refusal (`skill propose`), a run id that is not a safe path segment. The state root and the run record raise the same name | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:389] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:851] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:333] |
| `review-already-exists` | Verb refusal (`skill propose`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, section "Reliability"] |
| `proposal-secret` | Verb refusal (`skill propose`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-009] |
| `proposal-hidden-character` | Verb refusal (`skill propose`), the draft holds a hidden direction or zero-width character | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-013] |
| `proposal-stale` | Verb refusal (`answer` on a `skill-proposal` item) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, REQ-006] |

The checker names are plural (`skills-unknown`) and the run names singular (`skill-unknown`), as the phase writes them. Both spellings are kept because the checker audits the list and the runner names the one skill. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/009-skills/spec.md, section "L2: EDGE CASES"]

### 3.9 Phase 010, conversations

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `bot-unknown` | Verb refusal (`chat`), nothing is appended | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-004] |
| `conversation-append-failed` | Verb refusal (`chat`), the append failed and the detail is the errno code | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:292] [SOURCE: .skilled/bin/bots.cjs:1235] |
| `body-secret` for a human message | Run refusal with the existing cause. Nothing is appended | `author` | 4 | Already there | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-014] |
| `prompt-over-budget` | Run refusal, 005's cause | `author` | 4 | Yes, one entry | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-009] |
| `secret-in-output` on the reply | Post-run cause, 008's name | - | The run's own | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md, REQ-014] |

### 3.10 Phase 011, messaging channels

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `channel-unlinked` | Inbound refusal. The message reaches no bot. From the CLI it is reachable only in tests | - | 4 where a verb returns it | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-003] |
| `channel-locked` | Inbound refusal, with the seconds remaining | - | 4 where a verb returns it | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-004] |
| `channel-roster-missing` | Verb refusal (`channel link`, `channel roster add --role member`) and an answer refusal on a `channel` or `channel:<name>` surface and a run-start refusal on the chat transports, answered M17 | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-003] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-005] |
| `M24`, no refusal name | Inbound refusal of a run start on the chat transports: the linked actor is not on the roster, so nothing is queued | - | Not a CLI exit | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:121] |
| `channel-roster-owner` | Verb refusal (`channel roster remove`) | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-020] |
| `channel-group-approval` | Inbound answer refusal for a group chat | - | 4 where a verb returns it | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-006] |
| `channel-signature` | Inbound refusal on the WhatsApp webhook before any parse | - | None, the webhook answers the HTTP request | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/006-daemon-and-webhook-transports/spec.md, REQ-012] |
| `HTTP 400 on a signed body that is not JSON`, no refusal name | Inbound, on the WhatsApp webhook after the signature check | - | None, the webhook answers the HTTP request | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:742] |
| `channel-daemon-unreachable` | Send refusal on the Signal transport, and the start probe refusal of `channel listen` on Signal. The queue keeps the entry | - | 4 on `channel send`, `channel drain` and `channel listen` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-signal.ts:232] [SOURCE: .skilled/bin/bots.cjs:1807] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/006-daemon-and-webhook-transports/spec.md, section "6. RISKS & DEPENDENCIES"] |
| `channel-listening` | Verb refusal (`channel listen`), the per-channel lease is held | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md, REQ-024] |
| `bots: <channel> rejected the credential`, no refusal name | Failure line of `channel listen` when the provider rejects the credential on the start probe, as a `401` from Telegram's `getMe`. The lease is released | - | 1 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/005-polling-transports/spec.md, REQ-024 and REQ-025] |
| `bots: <channel> probe failed`, no refusal name | Failure line of `channel listen` when the start probe returns a kind that is neither `secret`, `rejected` nor `unreachable`. The lease is released | - | 1 | No | [SOURCE: .skilled/bin/bots.cjs:1810] |
| `channel-config-invalid` | Verb refusal (`channel list`, `channel send`, `channel drain`, `channel listen`, `channel link`, `channel unlink`), the channel config cannot be trusted | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:299] |
| `channel-links-invalid` | Verb refusal (`channel list`, `channel send`, `channel link`, `channel unlink`), the link record cannot be trusted | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:296] |
| `channel-approvals-invalid` | Verb refusal (`channel list`), the approval index cannot be trusted | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:115] |
| `channel-busy` | Verb refusal (`channel list`, `channel link`, `channel unlink`), a state lock is still held past the wait. It is thrown, so the CLI catch prints it and exits 1 | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:507] [SOURCE: .skilled/bin/bots.cjs:2363] |
| `channel-send-secret` | Verb refusal (`channel send`), the text holds a literal of a known secret | - | 4 | No | [SOURCE: .skilled/bin/bots.cjs:1572] |
| `queue-key-invalid` | Verb refusal (`channel send`), the idempotency key is not a safe queue key | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:318] |
| `queue-entry-invalid` | Verb refusal (`channel send`), a queued entry under the same key is malformed | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:137] |
| `surface-invalid` | Answer refusal (`answer`), the surface is neither `terminal`, `channel` nor `channel:<name>` with a known channel name | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:353] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:50-54] |
| `reply-ambiguous` | Inbound reply outcome, not a refusal. A bare answer matches two or more open prompts, so the reply names them and every item stays open | - | Not a CLI exit | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:645] |
| `unsupported` | The adapter result for an undeclared operation, `retryable: false` | - | Not a CLI exit | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-001] |
| `answer-not-approver`, `item-expired` on a press | Answer refusals, existing names | - | 4 | No | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/003-link-roster-and-answer-gate/spec.md, REQ-005] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/spec.md, REQ-006] |

A rejected credential exits 1 and carries no name, as 011 chose. The secret resolved, so it is not `secret-unknown`, and the provider's answer is a runtime failure the operator fixes by storing a new value, not a refusal the runtime decides. Exit 1 is also what 011's transport children specify, so the contract and 011 agree. A later name would be a new row here and a new exit for 011.

**The drain's exit.** `channel drain` walks every due entry once. It exits 0 when no entry failed and no entry's outcome is unknown, 1 when any entry is `failed` or its outcome is `unknown` after the pass, and 4 when the verb refuses before it walks the queue, such as a queue context that does not resolve or a channel config that cannot be read, or when a drain refusal such as `channel-daemon-unreachable` stops the walk part way. Entries sent before that stop keep their outcomes. An entry that merely stays `queued`, such as a retryable send failure waiting on its backoff, changes no exit code. `channel send` exits 4 on a refusal and 1 on a send failure. This is the rule `bots drain` already follows, where a stopped drain exits 1 and a completed one exits 0. 005 REQ-024 names who runs the pass: `listen` runs it for its own channel after each inbound turn and on a fixed tick, and `bots channel drain` runs it once by hand.

`channel-unsupported` is not new. It is the evidence a delivery entry on an unknown channel already records today, and it returns for a channel target if 011 is reverted. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:142] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/004-approval-index-and-send-queue/plan.md, section "7. ROLLBACK PLAN"]

### 3.11 Phases 013 to 015

These phases test, align and review. They add no refusal. 015 narrows one existing install refusal, so its row is here.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `checker-failed` | Verb refusal | - | 4 `bots install` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:790] |

`bots install` returns `routine-floor-15-minutes` whenever the checker prints this bot's own floor line, as section 3.2 says. When the checker fails this bot, named as `bots/<id>/BOT.md` or by its bare id, on exactly one other invariant, that invariant's id is the reason and the text after `FAIL: <id>: ` of each of its lines, joined with `; `, is the detail. Two or more invariants on this bot, or failures that name only other bots, keep `checker-failed`. The exit stays 4 in every case. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:780-790]

### 3.12 The cli clarity phase of the improvements build

This phase adds no refusal. It names the path tried and the fix in the details of two install refusals that exist today.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `skilled-tree-refused` | Verb refusal | - | 4 `bots schedule install` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:716] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:722] |
| `runner-unresolved` | Verb refusal | - | 4 `bots schedule install` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:568] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:638] |

The details read:

- `skilled-tree-refused`: `<run folder reason>: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json`, or `skilled-tree-missing: <path>;` and the same fix when the path does not exist.
- `runner-unresolved`: `<path> not found; run bots from a checkout that holds .skilled/bin/bots.cjs or pass --repo <checkout>`, or `<runtime folder> has no installed dependencies; run npm ci there`.

The CLI resolves the tree from `--skilled-tree` first, then the `skilledTree` key in `bots/config.json`, then its default. [SOURCE: .skilled/bin/bots.cjs:685-689] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:245-250]

### 3.13 The declared workflows phase of the improvements build

The event start adds three definition refusals and the workflow file adds nine checker findings. None is a run refusal, so none joins `REFUSAL_CAUSES`.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `routine-event-source-unknown` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:192] |
| `trigger-events-invalid` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:201] |
| `trigger-field-invalid` | Definition parse | - | 4 run, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:205-213] |
| `workflow.file-invalid` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:75] |
| `workflow.duplicate-id` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:76] |
| `workflow.step-bot-unknown` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:77] |
| `workflow.step-precheck-mismatch` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:78] |
| `workflow.needs-unknown` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:79] |
| `workflow.needs-cycle` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:80] |
| `workflow.event-source-unknown` | Checker invariant | - | 1 checker, 1 `bots workflow check` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:81] |
| `workflow.quarantined-events` | Checker advisory | - | 0 as WARN, 1 under `--strict` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:90] |
| `workflow.seen-folder-large` | Checker advisory | - | 0 as WARN, 1 under `--strict` | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:90] |

Inside a routine, `routine-event-source-unknown` keeps its own name where every other start defect reads `routine-field-invalid`, and a top-level `trigger` gives the same name.

### 3.14 The routine clock phase of the improvements build

Both names this phase adds sit on a read or on the repository config, so neither is a run refusal and neither joins `REFUSAL_CAUSES`.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `schedule-not-cron` | Verb refusal (`schedule preview`), the bot's start is not cron or the verb is given `drain` instead of a bot id | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:216] |
| `fatigueThreshold-invalid` | Config refusal and checker invariant: the repository config holds a `fatigueThreshold` that is not a positive integer, which every config-reading verb refuses through its `readRepoConfig` call and the checker fails as `config.fatigueThreshold-invalid` | - | 4 verb, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:230-233] [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:234-236] |

`schedule-not-cron` is also the reason `recordScheduledFire` gives when the trigger a fire reads is no longer cron. That fire records it as the detail of the existing `schedule-stale` refusal, so the preview and the fire spell one condition one way. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:216] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1137]

### 3.15 The channel health phase of the improvements build

Neither name is a run refusal, so neither joins `REFUSAL_CAUSES`.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `listen-channel-invalid` | Verb refusal (`schedule install`, `schedule uninstall`), the id `listen:<channel>` names a channel no listener job runs | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/label.ts:157] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:752] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1714-1715] |
| `throttle-invalid` | Render refusal, a listener or drain job given a restart throttle that is not a positive integer. The installer always passes its fixed value, so no verb reaches it today | - | 4 where a verb returns it | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:424] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:464] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1284] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1313] |

The warning a chat link made from a group gets is a reply line beside the link reply, not a refusal, so the refusal rules do not change. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:562]

### 3.16 The channel setup phase of the improvements build

None of these is a run refusal, so none joins `REFUSAL_CAUSES`.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `bots: child-write-refused: setup runs no write inside a bot run` | Verb refusal (`channel setup`), every form `--check` included, the bar reads the words before the parser does | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs:1892] [SOURCE: .skilled/bin/bots.cjs:2181-2182] [SOURCE: .skilled/bin/bots.cjs:3265-3268] |
| `bots: setup-needs-tty: nothing changed` | Verb refusal (`channel setup` without `--check`), the host has no tty, so the pending commands print and nothing is written, the setup record included | - | 4 | No | [SOURCE: .skilled/bin/bots.cjs:2141] [SOURCE: .skilled/bin/bots.cjs:2150] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90] |
| `bots: setup-step-failed: <step>` with `: <detail>` when the step has one | The run's stop line, when a step failed or the record refused during the run. The entry of every step the run reached stays written | - | 1 | No | [SOURCE: .skilled/bin/bots.cjs:2160] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:478-481] |
| `bots: setup-waiting: <step>` with `: <detail>` when the step has one | The run's stop line, when a step waits for the operator: a declined yes, an empty prompt or an expired code | - | 5 | No | [SOURCE: .skilled/bin/bots.cjs:2162] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90] |
| `setup-record-malformed` | Verb refusal from `--check` and from the no-tty plan, and a step that stops a run: the record does not parse, its `schemaVersion` is not `1`, its `scopes` is not an object or its inner shape is wrong, the shape `records.md` gives for each scope, step entry, `undo` and `files` list | - | 4 outside a run, 1 as a failed step | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:150] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:154-176] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:210] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:212-213] [SOURCE: .skilled/bin/bots.cjs:2121-2122] |
| `setup-busy` | Verb refusal inside a run only: another setup holds `setup.lock` past the wait, so the run stops with `setup-step-failed` | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:259] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:383] |
| `hostname-invalid` | Verb refusal on `--check` and on the no-tty plan, a `--hostname` that is no host name a fetch can parse. A run prints the same line and stops with `setup-step-failed` | - | 4 outside a run, 1 as a failed step | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1032] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1050-1055] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1096-1097] |
| `tool-path-invalid` | Install refusal (`schedule install daemon:<channel>` and `schedule install tunnel:<channel>`), the host tool is neither on PATH nor given as an absolute executable path. A setup job step tests PATH itself first, so it fails the step instead | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1168] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:444-445] |
| `tunnel-kind-invalid` | Install refusal (`schedule install tunnel:<channel>`), the record holds no tunnel spec or one that is neither `quick` nor a named tunnel, and the render refusal of that spec | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1178] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:569] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1344] |
| `tunnel-name-invalid` | Render refusal, a named tunnel whose name is not `^[A-Za-z0-9][A-Za-z0-9_-]{0,62}$`, which only a record can carry | - | 4 through `bots schedule install` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:570] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:55] |
| `daemon-channel-invalid` | Verb refusal (`schedule install`, `schedule uninstall`), the id `daemon:<channel>` names a channel no daemon job serves | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/label.ts:171] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:197] |
| `tunnel-channel-invalid` | Verb refusal (`schedule install`, `schedule uninstall`), the id `tunnel:<channel>` names a channel no tunnel job serves | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/label.ts:185] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:198] |

### 3.17 The event intake phase of the improvements build

None of these is a run refusal, so none joins `REFUSAL_CAUSES`. A start refusal of `bots intake listen` exits 4 and a usage error exits 2, as section 2's layer rule gives.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `intake-body-too-large` | HTTP answer of `bots intake listen`, status 413, a body over 1048576 bytes | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:224] |
| `intake-signature-invalid` | HTTP answer of `bots intake listen`, status 401 | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:225] |
| `intake-timestamp-stale` | HTTP answer of `bots intake listen`, status 401, `linear`'s signed `webhookTimestamp` more than 60 seconds from now, either way, or missing | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:236] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:201] |
| `intake-body-invalid` | HTTP answer of `bots intake listen`, status 400 | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:231] |
| `intake-event-invalid` | HTTP answer of `bots intake listen`, status 400, no readable event name or event id | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:239] |
| `intake-not-found` | HTTP answer of `bots intake listen`, status 404 | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:384] |
| `intake-method-not-allowed` | HTTP answer of `bots intake listen`, status 405 | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:352] |
| `intake-enqueue-failed` | HTTP answer of `bots intake listen`, status 500 | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:277] |
| `intake-listen-failed` | Verb refusal (`intake listen`), the port cannot be bound | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:395] |
| `intake-provider-invalid` | Verb refusal (`schedule install intake:<provider>`), an intake id whose provider the intake does not serve, so its label `com.skilled.bots.<slug>.intake-<provider>` is never built | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/label.ts:195] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:115] |
| `intake-port-invalid` | Verb refusal (`schedule install`), a `--port` that is not a whole number from 1024 to 65535, or `--port` on an id that is not `intake:<provider>` or on another action. The installer refuses a port read from a record the same way | - | 2 from the parser, 4 from the installer | No | [SOURCE: .skilled/bin/bots.cjs:596] [SOURCE: .skilled/bin/bots.cjs:597] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1180] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1187] |
| `intake-port-taken` | Verb refusal (`schedule install intake:<provider>`), another installed intake job in the same state root, of any identity, already holds the port, or the port is 8080 or 8787, which the Signal daemon and the WhatsApp listener bind. The detail names the job that holds it | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:894] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1189] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1192] |
| `seen-prune-age-invalid` | A prune refusal the listener drops as it starts, an age that is not a positive whole number | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:294] |

### 3.18 The declared chain phase of the improvements build

None of these is a run refusal, so none joins `REFUSAL_CAUSES`. A refusal from `approveWorkflow` exits 4 and a usage error exits 2, as section 2's layer rule gives.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `bots: child-write-refused: workflow runs no write inside a bot run` | Verb refusal (`workflow approve`), every form, the id-less form included, the bar reads the words before the parser does | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs, workflowBarRefusal] |
| `bots: workflow approve needs a workflow id` | Usage error (`workflow approve` with no id) outside a bot run | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs, parseArgs] |
| `bots: enqueue --source chain is written only by the drain` | Usage error (`enqueue`), the source the drain alone writes | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs, parseArgs] |
| `workflow-id-invalid` | Verb refusal (`workflow approve`), an id that is not a lowercase workflow id | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts, approveWorkflow] |
| `workflow.<reason>` | Verb refusal (`workflow approve`), the workflow file is missing, a link, not a regular file or does not parse, with the workflow reader's reason such as `workflow.file-invalid` and its detail | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts, approveWorkflow] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, readWorkflowWithDigest] |

The chain planner's own refusals, `chain-unapproved` and `chain-hash-drift`, are no line anyone sees: the drain queues no step and the request it ran keeps its route. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/chain.ts, planChain]

### 3.19 The channel messages phase of the improvements build

Neither name is a run refusal, so neither joins `REFUSAL_CAUSES`. Each is a send error kind a transport returns, which the queue entry records under `error.kind` with `retryable: false` and `sentBeforeError: false`, so the entry ends `failed` and is never retried. Neither is a CLI refusal: `channel send` and `channel drain` print the entry as `failed` and exit 1, as the drain's exit rule in section 3.10 gives.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `whatsapp-window-closed` | Send error on the WhatsApp transport: the chat's last inbound is more than 24 hours old, so the send ends before any secret is read or any call is made. A chat with no recorded inbound is sent as before, and no template fallback is sent | - | 1 on `channel send` and `channel drain` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts, createWhatsAppTransport] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts, whatsappWindow] |
| `edit-target-missing` | Send error on the Slack and Telegram transports: an edit entry names no message to rewrite, so the send ends before any secret is read and reaches no platform | - | 1 on `channel drain` | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts, createSlackTransport] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts, createTelegramTransport] |

### 3.20 The grants and skills phase of the improvements build

None of these is a run refusal, so none joins `REFUSAL_CAUSES`. Each answer refusal is checked before the answer is written, so the item stays open and the same answer can be sent again once the cause is gone. A grant refusal writes no grant, because the grant is written before the answer. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:463-470]

| Name or message | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|-----------------|-------|-------|------|------------------|--------|
| `grant-expiry-required` | Verb refusal (`answer --scope always`), the hours are missing, below 1 or not a whole number. It is checked before the item is read, so a re-sent answer on an answered item is refused too | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:345] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:408-410] |
| `grant-expiry-over-cap` | Verb refusal (`answer --scope always`), the hours pass the 24-hour cap. The detail is the hours given | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:346] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:411] |
| `grant-answer-is-no` | Verb refusal (`answer --scope always`), the text is a NO, so no denial is stored as a grant | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:348] |
| `grant-item-unsupported` | Verb refusal (`answer --scope always`), the item is one the question gate did not raise. The detail is `kind <kind>` for a review item, `fatigue` for the fatigue question and `options` for a choice question. It is `answered` for an item already answered, because a grant is written only beside the answer that settles an open item, and `kind` for an item written before items carried a `grants` field whose question declares a kind outside the seven, so no kind can be read from it | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:391-396] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:427] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:438] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:467] |
| `grant-kind-too-wide` | Verb refusal (`answer --scope always`), the item's action kind is `other`, which covers every question the word lists cannot place (Q057) | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:413] |
| `grant-unwritten` | Verb refusal (`answer --scope always`), the grant file could not be written | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:425-429] |
| `grant-id-invalid` | Verb refusal (`grants revoke`), the id is not `<botId>.<kind>` with a safe bot id and one of the seven kinds | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518] |
| `grant-unknown` | Verb refusal (`grants revoke`), no grant has that id | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:522] |
| `grant-unrevoked` | Verb refusal (`grants revoke`), the grant file could not be removed | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:523] |
| `grants-unreadable` | Verb refusal (`grants list`), the grants folder exists but cannot be listed, so the list is not read as empty | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:496] |
| `bots: --expires needs --scope always` | Verb refusal (`answer`), only a standing grant has a length | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs:347] |
| `skill-exists` | Verb refusal (`answer` on a `skill-proposal` item), the proposal's name already held a skill when it was proposed, and a confirm never replaces one (Q051) | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:636] |
| `skill-target-unsafe` | Verb refusal (`answer` on a `skill-proposal` item), the skill folder or its `SKILL.md` is a symbolic link or not a plain folder or file | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:573-600] |
| `proposal-draft-missing` | Verb refusal (`answer` on a `skill-proposal` item), the draft file is gone | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:630] |
| `skill-unwritten` | Verb refusal (`answer` on a `skill-proposal` item), the install could not write `SKILL.md`. The answer is already written, so the same confirm sent again retries the install | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:726] |

The confirm also refuses `skill-too-large`, `proposal-hidden-character` and `proposal-secret` before the answer is written, the names section 3.8 already gives the run and the propose step. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:325-327]

### 3.21 The trigger extensions phase of the improvements build

Only `cursor-unreadable` is a run refusal, so it alone joins `REFUSAL_CAUSES`. Cron starts alone now merge into one job, so `routine-starts-multiple-cron` of section 3.2 names two or more cron starts beside another start. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:106-108]

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `cursor-invalid` | Definition parse, a `cursor` key that is not true or false | - | 4 run, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:377] |
| `cursor-needs-cron` | Definition parse, `cursor: true` on a bot whose trigger is not a cron start, a routine whose cron start sits beside an event start included | - | 4 run, 1 checker | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:381] |
| `intake-poll-team-invalid` | Verb refusal (`schedule install`, `intake listen`), a `--team` that is not 1 to 20 digits, `--team` on any id but `intake:clickup` or any provider but clickup, a team read from a record that is not digits or an `intake:clickup` install with no team while a bot holds a cron start beside its clickup event start. A poll pass refuses a bad team the same way before any request | - | 2 from the parser, 4 from the installer | No | [SOURCE: .skilled/bin/bots.cjs:598] [SOURCE: .skilled/bin/bots.cjs:641] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1195] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1206] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:359] |
| `intake-poll-failed` | A poll pass of the intake job, a provider answer that is not a success, a 429 past three retries, a body that does not parse or has another shape or a failed request. It carries no detail, so no provider text or token reaches a log. The intake job logs `bots: intake clickup poll refused intake-poll-failed`, keeps its cursor and arms the next slot | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:676] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:534] |
| `cursor-unreadable` | Run refusal before dispatch, a bot with `cursor: true` whose cursor file exists but is not a version 1 cursor: a read error other than a missing file, a body that is not JSON or not an object, a `schemaVersion` other than 1 or no cursor value. The fire is refused and the file is left byte for byte, so a newer or damaged file is never replaced. A missing file is no cursor | `operator` | 4 | Yes | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:606] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:622] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1316] |
| `intake-poll-cursor-unreadable` | A poll pass of the intake job whose ClickUp cursor file exists but is not a version 1 cursor. The pass sends no request, reads no token and leaves the file byte for byte. The intake job logs `bots: intake clickup poll refused intake-poll-cursor-unreadable` and arms the next slot. A missing file is a first pass | - | - | No | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:147] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:376] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/event-poll-clickup.ts:531] |

### 3.22 The first-run setup phase of the improvements build

`bots setup` reuses the four lines of section 3.16 and adds two usage lines. None of these is a run refusal, so none joins `REFUSAL_CAUSES`.

| Name | Layer | Class | Exit | `REFUSAL_CAUSES` | Source |
|------|-------|-------|------|------------------|--------|
| `bots: child-write-refused: setup runs no write inside a bot run` | Verb refusal (`setup`), every form `--check` included and an unknown option too, because the bar reads the words before the parser does | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs:1891-1892] [SOURCE: .skilled/bin/bots.cjs:3265-3268] [SOURCE: .skilled/bin/bots.cjs:2244-2245] |
| `bots: setup takes --check or --remove, not both` | Usage refusal (`setup`), printed with the usage text | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs:647] |
| `bots: setup takes --json only with --check` | Usage refusal (`setup`), printed with the usage text | - | 2 | No | [SOURCE: .skilled/bin/bots.cjs:648] |
| `bots: setup-needs-tty: nothing changed` | Verb refusal (`setup` without `--check`), the host has no tty. Stage one prints the two `npm ci` commands when a dependency is missing, else stage two prints every command a yes would run, and `--remove` prints none. Nothing is written, the state root and the setup record included | - | 4 | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:444-445] [SOURCE: .skilled/bin/bots.cjs:2342] [SOURCE: .skilled/bin/bots.cjs:2348] |
| `bots: setup-step-failed: <step>` with `: <detail>` when the step has one | The run's stop line. Stage one names `node`, `npm` or `deps`, and stage two names the first-run step that failed | - | 1 | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:429] [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:434] [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:473] [SOURCE: .skilled/bin/bots.cjs:2357] |
| `bots: setup-waiting: <step>` with `: <detail>` when the step has one | The run's stop line, when a step waits for the operator: any answer but a typed `yes`, except to the screen build and `brew install rust`, which are recorded `skipped` and the run goes on | - | 5 | No | [SOURCE: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:467] [SOURCE: .skilled/bin/bots.cjs:2359] |

`bots ui` keeps its `ui-not-built` line and exit 4. At a tty and outside a bot run it first offers the same `cargo build --release --locked` that setup offers, and only a typed `yes` runs it. A declined or failed build prints the line as before. [SOURCE: .skilled/bin/bots.cjs:3169-3180] [SOURCE: .skilled/bin/bots.cjs:3203-3215]

---

## 4. THE REGISTRY AFTER THE PACKET

`REFUSAL_CAUSES` holds 38 causes today. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:49-88] The packet added the thirteen below and removed none, so the registry went from 25 to 38.

| Cause | Phase | Class |
|-------|-------|-------|
| `routine-fatigued` | 002 | `null` |
| `routine-completed` | 002 | `null` |
| `prompt-over-budget` | 005 | `author` |
| `apps-refused` | 007 | `author` |
| `apps-unenforceable` | 007 | `author` |
| `secret-unknown` | 008 | `operator` |
| `secret-store-unreadable` | 008 | `environment` |
| `skill-unknown` | 009 | `author` |
| `skill-too-large` | 009 | `author` |
| `skills-over-budget` | 009 | `author` |
| `skill-unreadable` | 009 | `environment` |
| `skill-changed` | 009 | `operator` |
| `cursor-unreadable` | 018.014 | `operator` |

Every entry keeps the shape `{ reason, class }` the registry already types. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:88]

---

## 5. DECISIONS TAKEN

| Decision | Why |
|----------|-----|
| `routine-fatigued` is decided at the `disabled` check: when the `disabled` switch is set and the routine state file records `fatiguedAt`, the run is refused `routine-fatigued` instead of `disabled` | Fatigue sets the `disabled` switch, and the `disabled` check refuses before anything else could name fatigue [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1147-1149] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md, REQ-006]. Without this the name 002 requires can never be recorded |
| The `completed` switch refuses as `routine-completed`, class `null`, checked beside `disabled` | 002 adds the switch and reads it before the lease but names no cause for it [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/plan.md, section "Key Components"] |
| Definition parse names are details of `definition-malformed`, never registry entries | The runner already folds every parse refusal into that one cause [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1109] |
| `memory-full` exits 4, not 1 | Exit 1 means a run failure or a caught throw [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:41] [SOURCE: .skilled/bin/bots.cjs:3519-3522], and the screen classes exit 1 as a throw. A full file is a runtime refusal |
| `memory-entry-too-long` exits 2 | The length is checked on the argument before any file is read, which is the usage layer |
| `memory-entry-unknown` keeps the phase's exit 2 | A new verb may treat an entry id that names nothing as a bad argument. It does not reach the answer verb |
| A non-`confirm` answer on a memory proposal is refused `review-answer-invalid` with exit 4 | Every `answerItem` refusal exits 4 and the screen depends on it [SOURCE: .skilled/bin/bots.cjs:905-907]. The phase names no reason and says exit 2 [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-008] |
| An unsafe `--bot` id on `remember` is `bot-id-invalid`, exit 2 | The phase says "refused by name" and names none [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-012] |
| `memory-proposal-secret` and `remember-type-invalid` are post-run causes: the run stays `completed`, no item is written and the cause is recorded on the run record beside `secret-in-output` | The child already ran, and 005 ends a proposing run `completed` [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md, REQ-007] |
| `action-kind-invalid` ends the run failed with class `author`, exit 1 | The item is not written [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/006-approval-grants/spec.md, section "L2: EDGE CASES"], so the run cannot park. The bot author wrote the bad line |
| `item-busy` is a new answer refusal, exit 4 | The lock that [answer-seam.md](answer-seam.md) takes needs a name for a holder that is still alive |
| `secret-too-long` exits 2 and `secret-write-dropped` exits 4 | The first is a check on input read before any store is touched. The second is a runtime finding after a write |
| `secret-unknown` is class `operator`, `secret-store-unreadable` is `environment` | The operator sets the missing name. A folder that cannot be read is the host's |
| `skill-changed` is class `operator` | The operator reinstalls to record the new digest |
| `channel-signature` has no CLI exit | It is answered inside the webhook handler before any verb sees the body |
