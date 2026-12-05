---
title: "Tasks: Block shell commands that print a process environment, so an agent can never put an API key in a transcript"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "block env dump commands tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Block shell commands that print a process environment, so an agent can never put an API key in a transcript

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`H` is `.skilled/hooks/cli-dispatch`. Every command runs from the repository root.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Measure whether `pgrep -fl` prints an environment, with a dummy variable and counts only (`H/lib`). Verify: the Measured Behavior block in `spec.md` shows `pgrep -fl 'sleep 41' | grep -c ZZPROBE_MARKER_Q9` printing 1 and `pgrep -f ZZPROBE_MARKER_Q9 | wc -l` printing 0.
- [x] T002 Read how the dispatcher spawns pi (`.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`). Verify: `rg -n "env: " .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` lists the `spawnSync` and `spawn` calls that pass the environment as an option, and `buildPiLineageCommand` holds no `NAME=value` word.
- [x] T003 Record the baseline counts of every suite the change can touch (`H`). Verify: before the change `node --test H/lib/dispatch-rule-checks.test.mjs` printed `pass 66`, `node --test H/tests/dsh-dispatch.test.mjs` printed `pass 5`, the vitest run over `H` printed `Tests  416 passed (416)`, `node --test .skilled/hooks/shared/hook-stdin-deadline.test.mjs` printed `pass 22`, and the four env-secret-guard suites printed 44, 6, 6 and 6.
- [x] T004 Decide the home of the rule (`spec.md`). Verify: `rg -n "Shared core, thin adapters" plan.md` prints one line, and the env-secret-guard edit that was tried first was refused for the guard's own folder and restored, so `git status --short .skilled/hooks/env-secret-guard` prints nothing.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T005 Create the rule and its refusal text (`H/lib/process-env-dump.mjs`). Verify: `node -e "import('./.skilled/hooks/cli-dispatch/lib/process-env-dump.mjs').then(m => console.log(m.processEnvDumpTarget('pgrep -fl pi')))"` prints `pgrep -fl`.
- [x] T006 Append the verdict in `evaluateDispatch` and export `evaluateProcessEnvDump` (`H/lib/dispatch-rule-checks.mjs`). Verify: `node --test H/lib/process-env-dump.test.mjs` passes its engine-verdict test.
- [x] T007 Call the rule on Pi's early return for a command with no dispatch (`H/pi/dispatch-preflight-lint.ts`). Verify: the vitest run over `H` prints `Tests  417 passed (417)`.
- [x] T008 Write the blocked and allowed matrix, the engine tests and the Claude adapter run (`H/lib/process-env-dump.test.mjs`) and the Pi case (`H/pi/dispatch-preflight-lint.test.ts`). Verify: `node --test H/lib/process-env-dump.test.mjs` prints `pass 7` and `fail 0`.
- [x] T009 [P] Document the rule, its forms and its limits (`H/README.md`, `H/lib/README.md`, `.skilled/hooks/README.md`). Verify: `python3 .skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py H/README.md H/lib/README.md` prints `SUMMARY files=2 pass=2 fail=0`.
- [x] T010 [P] Recommend the Keychain form in the setup docs (`.pi/custom-providers.md`, `.skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md`). Verify: `rg -c "security add-generic-password -U -s llmgateway-api-key -w" .pi/custom-providers.md .skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md` prints a count of 1 for each file.
- [x] T011 [P] Rewrite the comment that says llmgateway only keys on the env reference (`.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`). Verify: `git diff -U0 -- .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` shows only lines that begin with `//` and no change to the `'cli-pi': ['LLMGATEWAY_']` line.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T012 Rerun every suite from T003 and compare. Verify: the commands print `pass 66`, `pass 7`, `pass 5`, `Tests  417 passed (417)`, `pass 22` and 44, 6, 6 and 6, all with `fail 0`.
- [x] T013 Run the quality gate over every changed code file. Verify: `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files <the six code files>` prints `"gate": "NO_BLOCKER_FOUND"` with `"findings": []`.
- [x] T014 Run the alignment drift check and the registration and mirror checks. Verify: `python3 .skilled/skills/sk-code/sk-code-skilled/assets/scripts/verify_alignment_drift.py --root .skilled/hooks/cli-dispatch` prints `Violations: 0`, and both `--check` runs of `sync-hook-registrations.cjs` and `sync-runtime-mirrors.cjs` print `PASS`.
- [x] T015 Replace every instruction that tells an agent to run a refused form (27 docs under `.skilled/skills`). Verify: a `git grep` for `env | grep`, `pgrep -fl` and `printenv OBSIDIAN` over `.skilled`, minus benchmark reports, changelogs, the hook folder, the retrieval fixtures and the `cli-pi` provider reference, prints only the three `mcp-code-mode/INSTALL-GUIDE.md` lines that read a dotenv file with `cat`.
- [x] T016 Prove the replacements in bash and zsh with dummy variables and add them to the allowed matrix (`H/lib/process-env-dump.test.mjs`). Verify: `node --test H/lib/process-env-dump.test.mjs` prints `pass 7`, and the bash and `zsh -f` runs print IN, OK, FOUND, MISSING, set and UNSET as wanted with the value counts at 0.
- [x] T017 Teach the six Pi login checks to accept a `!command` apiKey in the models.json pi loads (the six conversation playbooks listed in spec.md). Verify: a temp HOME proof under `bash` and `zsh -f` prints the wanted AVAILABLE or UNAVAILABLE for a literal key, an unset `${VAR}`, an exported `${FAKE_GW_API_KEY}`, a `!touch` command and no file, for all six scripts, and the sentinel file stays absent.
- [x] T018 Validate this packet. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/cli-external-orchestration/dispatch-surface-maintenance/005-block-env-dump-commands --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: `node --test H/lib/process-env-dump.test.mjs` prints `pass 7` and the strict validate prints `RESULT: PASSED`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
