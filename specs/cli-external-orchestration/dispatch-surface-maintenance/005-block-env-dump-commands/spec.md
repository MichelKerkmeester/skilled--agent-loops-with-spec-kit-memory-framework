---
title: "Feature Specification: Block shell commands that print a process environment, so an agent can never put an API key in a transcript"
description: "A research agent ran pgrep -fl and the LLM Gateway key landed in its transcript. The preflight now refuses every shell command that prints a process environment, and the cli-pi docs move the key into the macOS Keychain."
trigger_phrases:
  - "block env dump commands"
  - "block shell commands that print a process environment"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Block shell commands that print a process environment, so an agent can never put an API key in a transcript

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P0 |
| **Status** | Complete |
| **Created** | 2026-12-05 |
| **Branch** | `main` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
On 2026-12-04 a research agent ran `pgrep -fl` to check whether pi was still running, and the output listed the LLM Gateway key, so the key landed in the session transcript. The only guard was a sentence in agent briefs, and no hook looked at the command.

### Purpose
No agent in this repository can print an API key from a process environment again, because the preflight refuses the command before it runs and the key no longer sits in an environment at all.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
A dummy process, started with a dummy variable in its environment and nothing on its argument list, was matched three ways. Each line below prints a count and never a command line.

```text
$ (ZZPROBE_MARKER_Q9=dummyvalue123 sleep 41 &)
$ pgrep -f ZZPROBE_MARKER_Q9 | wc -l
       0
$ pgrep -f 'sleep 41' | wc -l
       1
$ pgrep -fl 'sleep 41' | grep -c ZZPROBE_MARKER_Q9
1
$ pgrep -fl 'sleep 41' | grep -c dummyvalue123
1
$ pgrep -l sleep | grep -c ZZPROBE_MARKER_Q9
0
```

The first line shows that `-f` matches against arguments only. The third and fourth lines show that `pgrep -fl` prints the environment, value included, next to the command line. The last line shows that `-l` without `-f` does not. So macOS `pgrep -fl` itself printed the key. The dispatcher did not put it on an argument list: `fanout-run.cjs` (`runLineageProcess`) and `executor-audit.ts` (`spawnSync` and `spawn`) pass the environment through the `env` option of the spawn call, and `buildPiLineageCommand` builds the argument list as `-p --offline --model <selector> [--tools ...] [--thinking ...] <prompt>`, with no assignment in it.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Refuse every shell command that prints a process environment, for every runtime whose Bash preflight runs the dispatch engine.
- Name `pgrep -f <pattern>`, `kill -0 <pid>` and a set-check in the refusal, so the agent that asked has a safe route.
- Recommend the Keychain `!security` form of the llmgateway `apiKey` in the cli-pi setup docs, with the one-line setup and the reason.
- Rewrite the `executor-audit.ts` comment that says llmgateway keys only on `${LLMGATEWAY_API_KEY}`, leaving the pass-through as it is.
- Replace every skill, playbook and install-guide instruction that tells an agent to run a form the rule now refuses (`env | grep`, `printenv NAME`, `pgrep -fl`) with a name-only or count-only form that runs the same in bash and zsh.

### Out of Scope
- The `.pi/models.json` change to the `!security` form - the coordinator made it, and this packet records it and leaves it alone.
- The `env-secret-guard` folder - it refuses an agent's edits to itself, so the rule lives in the dispatch engine and a person can fold the two tokenizers together later.
- Inline code and script files that dump an environment from inside - the rule reads command text only.
- Changing the `LLMGATEWAY_` pass-through behavior - a machine still on an exported key needs it, and so does DeepSeek Harness.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/hooks/cli-dispatch/lib/process-env-dump.mjs` | Create | The rule: a tokenizer cut down from the dotenv guard, the per-program checks and the refusal text |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` | Modify | `evaluateDispatch` appends the verdict for every command, and `evaluateProcessEnvDump` exports it alone |
| `.skilled/hooks/cli-dispatch/pi/dispatch-preflight-lint.ts` | Modify | Call `evaluateProcessEnvDump` on the early return for a command with no dispatch |
| `.skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` | Create | The blocked and allowed matrix, the engine verdict and one run of the Claude preflight |
| `.skilled/hooks/cli-dispatch/pi/dispatch-preflight-lint.test.ts` | Modify | One Pi case for a non-dispatch dump and a pid lookup |
| `.skilled/hooks/cli-dispatch/README.md`, `.skilled/hooks/cli-dispatch/lib/README.md`, `.skilled/hooks/README.md` | Modify | Document the rule, its forms, its limits and its tests |
| `.pi/custom-providers.md` | Modify | Section 3 recommends the Keychain form, the setup command and the reason |
| `.skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md` | Modify | The llmgateway credential paragraph recommends the Keychain form |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modify | Comment only |
| 27 skill docs (the cli-opencode, cli-devin, cli-codex, cli-cursor, cli-pi, mcp-code-mode, mcp-notion, mcp-obsidian, mcp-aside-devtools, mcp-chrome-devtools, sk-code and sk-doc playbooks, references, feature catalog and install guide) | Modify | Each refused instruction becomes an awk name listing piped to `grep`, a `[ -n "${NAME+x}" ]` test, `pgrep -f` or a `ps -ww -o pid=,command= -p` listing |
| 6 conversation playbooks (cli-pi goal-hook and session-lifecycle-bridges, mcp-code-mode route guard, sk-code unknown fallback, sk-doc leftover placeholder and no observed failure) | Modify | The Pi login check also accepts a provider in the loaded `models.json` whose `apiKey` starts with `!`, read as text and never run |
| `.pi/models.json` | Coordinator's, not edited here | The `apiKey` now reads `!security find-generic-password -s llmgateway-api-key -w` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The preflight refuses `ps` with an environment flag, `pgrep` or `pkill` with `-l` and `-f` in any order, bare `env` and `printenv` (piped or not), `export -p`, `declare` and `typeset` listings, a bare `set`, and `/proc/<pid>/environ`, through chains, substitutions, quote tricks and `bash -c`. | `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` prints `pass 7` and `fail 0`. |
| REQ-002 | The preflight still allows `env VAR=x cmd`, `env -u X cmd`, `env -i ... cmd`, `pgrep -f pattern`, `pgrep -l pattern`, `ps -p PID -o pid=`, `kill -0 PID`, `set -e` and a here-document that only mentions these words. | The same suite passes its allowed-matrix test. |
| REQ-003 | The refusal names `pgrep -f <pattern>` for process ids and `kill -0 <pid>` for liveness. | The same suite asserts both strings in the Claude preflight's deny reason. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-004 | The Pi preflight refuses a dump in a command with no dispatch, and the suites that existed before still pass. | `npx vitest run --config .skilled/hooks/vitest.config.ts .skilled/hooks/cli-dispatch` prints `Tests  417 passed (417)`. |
| REQ-005 | The cli-pi setup docs recommend the Keychain form with the one-line setup and the reason. | `rg -n "security add-generic-password -U -s llmgateway-api-key -w" .pi/custom-providers.md .skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md` prints one line per file. |
| REQ-006 | The `executor-audit.ts` comment no longer says llmgateway only keys on the env reference, and the pass-through is unchanged. | `git diff` of that file shows comment lines only. |
| REQ-007 | No instruction outside the historical records tells an agent to run a form the rule refuses, and each replacement works in bash and zsh without printing a value. | A `git grep` for `env | grep`, `pgrep -fl` and `printenv OBSIDIAN` over `.skilled`, minus benchmark reports, changelogs, the hook folder and the test fixtures, prints only three lines that read a dotenv file with `cat`. The replacement forms pass the allowed matrix in the test suite. |
| REQ-008 | The six Pi login checks count a provider in the models.json pi loads (`PI_CODING_AGENT_DIR` or `~/.pi/agent`, through its symlink) whose `apiKey` starts with `!` as a login, without running the command or printing a value. A literal key, an unset `${VAR}` and a missing file still read as no login. | A temp HOME with a fake models.json in four shapes plus no file, run under `bash` and `zsh -f` against the script text lifted from each playbook, printed only AVAILABLE or UNAVAILABLE, and the sentinel file a `!touch` command would create stayed absent. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: The Claude preflight, fed `pgrep -fl pi` as a Bash call, prints a `permissionDecision` of `deny` that names `[process-env-dump]`. Fed `pgrep -f pi`, it prints nothing.
- **SC-002**: The hook suites that ran before this change pass with unchanged counts, and each new test passes.
- **SC-003**: `validate.sh` on this folder with `--strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The shell tokenizer, copied and cut down from `env-secret-guard` | Low: the two copies can drift | The test matrix pins this copy, and Open Questions names the dedupe for a person to do |
| Risk | A hook change goes live for every session on the shared tree the moment it is saved | Medium: a false positive would stop a peer's ordinary command | Built and tested in a scratch copy first, then a scan of every fenced shell block in the repository found only intended refusals and two bash-array and non-shell lines |
| Risk | The dispatch-guard switch can be set in `hook-flags.env`, a file in the checkout | Medium: an agent could write it | Recorded as a limit. The dotenv guard reads its switch from the environment only, and moving this rule there needs a person |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- Should a person fold the tokenizer in `process-env-dump.mjs` and the one in `env-secret-guard` into one shared module? An agent cannot, because that guard refuses edits to its own folder.
- The recorded results in `specs/`, `benchmark/reports/`, the `daemon-off-proof.json` fixture and the changelogs still show `env | grep` and `pgrep -fl` as history. Leave them, or does the operator want them rewritten?
<!-- /ANCHOR:questions -->

---

