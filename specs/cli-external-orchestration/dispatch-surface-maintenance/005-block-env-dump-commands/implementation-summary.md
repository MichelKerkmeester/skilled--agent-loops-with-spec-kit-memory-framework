---
title: "Implementation Summary"
description: "Every runtime's Bash preflight now refuses a shell command that prints a process environment, and the cli-pi docs move the LLM Gateway key into the macOS Keychain."
trigger_phrases:
  - "block env dump commands implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/dispatch-surface-maintenance/005-block-env-dump-commands"
    last_updated_at: "2026-12-05T12:00:00Z"
    last_updated_by: "claude"
    recent_action: "Built and verified the environment dump rule and the Keychain docs"
    next_safe_action: "Operator reviews the diff and commits it, then decides the two open questions in spec.md"
    blockers: []
    key_files:
      - ".skilled/hooks/cli-dispatch/lib/process-env-dump.mjs"
      - ".skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-block-env-dump-commands"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-block-env-dump-commands |
| **Completed** | 2026-12-05 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

An agent can no longer print a key from a process environment. The Bash preflight of every runtime now refuses `ps` with an environment flag, `pgrep` or `pkill` with `-l` and `-f`, bare `env` and `printenv`, `export -p`, `declare` and `typeset` listings, a bare `set` and `/proc/<pid>/environ`, and the refusal names `pgrep -f <pattern>` and `kill -0 <pid>` as the safe routes.

### Block shell commands that print a process environment, so an agent can never put an API key in a transcript

The leak had one cause. On macOS `pgrep -fl` prints each match with its environment, so an exported `LLMGATEWAY_API_KEY` reached the transcript. The dispatcher did not put it on an argument list: it hands the environment to the child through the `env` option of the spawn call. The recorded measurement is in `spec.md`.

The rule sits in the dispatch engine, which every runtime's Bash preflight already runs, so it applies to every shell command and not only to a dispatch. On the key itself, the cli-pi docs now recommend the Keychain form that `.pi/models.json` already uses, so the key is in no environment for any listing to print.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/hooks/cli-dispatch/lib/process-env-dump.mjs` | Created | The rule, its tokenizer and its refusal text |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` | Modified | `evaluateDispatch` appends the verdict, and `evaluateProcessEnvDump` exports it alone |
| `.skilled/hooks/cli-dispatch/pi/dispatch-preflight-lint.ts` | Modified | Pi calls the rule on its early return for a command with no dispatch |
| `.skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` | Created | Blocked and allowed matrix, engine verdict and one Claude adapter run |
| `.skilled/hooks/cli-dispatch/pi/dispatch-preflight-lint.test.ts` | Modified | One Pi case |
| `.skilled/hooks/cli-dispatch/README.md` | Modified | The rule, its forms, its limits and its switch |
| `.skilled/hooks/cli-dispatch/lib/README.md` | Modified | File table, topology, ownership row and validation counts |
| `.skilled/hooks/README.md` | Modified | One tree comment |
| `.pi/custom-providers.md` | Modified | Section 3 recommends the Keychain form, the setup command and the reason |
| `.skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md` | Modified | The llmgateway credential paragraph |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modified | Comment only |
| 27 docs under `.skilled/skills` (cli-opencode, cli-devin, cli-codex, cli-cursor, cli-pi, mcp-code-mode, mcp-notion, mcp-obsidian, mcp-aside-devtools, mcp-chrome-devtools, sk-code and sk-doc) | Modified | Each instruction the rule now refuses became a name-only, count-only or pid-only form |
| `.skilled/hooks/cli-dispatch/lib/process-env-dump.mjs` and its test | Modified again | The refusal also names the awk name search, and the allowed matrix holds the nine replacement forms |
| 6 Pi conversation playbooks (cli-pi goal-hook and session-lifecycle-bridges, mcp-code-mode route guard, sk-code unknown fallback, sk-doc leftover placeholder and no observed failure) | Modified | The Pi login check also accepts a provider in `${PI_CODING_AGENT_DIR:-$HOME/.pi/agent}/models.json` whose `apiKey` starts with `!`. A `grep -Eq` reads the file through its symlink, so the command never runs and no value prints. The skip message now reads `Pi login unavailable: no auth.json, provider API key or command apiKey in models.json` |
| `.pi/models.json` | Coordinator's change, not edited here | The `apiKey` reads `!security find-generic-password -s llmgateway-api-key -w` |
| `specs/cli-external-orchestration/dispatch-surface-maintenance/graph-metadata.json` | Modified by `create.sh` | Adds this packet to `children_ids` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The rule was built and tested in a scratch copy first, because a saved hook edit runs for every session at once. It was first written inside the dotenv guard, where the tokenizer already lived. That guard refused an edit to its own README, which showed that an agent may not change it, so the two files already written there were restored to their committed text and the rule moved to the dispatch engine. The baseline counts were taken before the first edit, and every suite was rerun after the last one. A scan of every fenced shell block and shell script in the repository, 10,125 blocks, found 31 distinct lines the rule refuses. Each was an intended `env | grep` or `ps eww` form, a bash array assignment or a line of code from another language.

Nothing was committed, pushed or staged.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Extend the dispatch engine, not add a separate guard | Its adapters already run on every Bash call in every runtime and already deny on `block`, so one verdict covers Claude, Codex, Cursor, Devin, DSH, OpenCode and Vibe. A separate guard would need its own registration for each runtime. |
| Copy a cut-down tokenizer from the dotenv guard | The guard's helpers are private and its folder refuses an agent's edits, so they cannot be exported. The engine's own helpers split no commands and read no substitutions. |
| Refuse `printenv NAME` too | No rule on the name can tell a safe variable from a secret one, and `echo "$NAME"` or a set-check does the safe jobs. |
| Skip here-document bodies unless a shell reads them | A `cat <<'EOF'` that documents these commands is data, and refusing it would stop an agent from writing the docs about the rule. |
| Keep the `LLMGATEWAY_` pass-through | A machine still on an exported key and DeepSeek Harness need it, and the brief said to leave the behavior alone. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` | PASS: tests 7, pass 7, fail 0 (new) |
| `node --test .skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs` | PASS: 66 before, 66 after |
| `node --test .skilled/hooks/cli-dispatch/tests/dsh-dispatch.test.mjs` | PASS: 5 before, 5 after |
| `npx vitest run --config .skilled/hooks/vitest.config.ts .skilled/hooks/cli-dispatch` | PASS: 416 before, 417 after |
| `node --test .skilled/hooks/shared/hook-stdin-deadline.test.mjs` | PASS: 22 before, 22 after |
| The four env-secret-guard suites | PASS: 44, 6, 6 and 6 before and after, files unchanged |
| `node .skilled/skills/sk-code/sk-code-quality/scripts/quality-gate.cjs --files <six code files>` | `NO_BLOCKER_FOUND`, no findings |
| `python3 .skilled/skills/sk-code/sk-code-skilled/assets/scripts/verify_alignment_drift.py --root .skilled/hooks/cli-dispatch` | PASS, Violations: 0 |
| `sync-hook-registrations.cjs --check` and `sync-runtime-mirrors.cjs --check` | PASS, PASS |
| `check_readme_references.py` and `check_derived_readme_counts.py` over the two cli-dispatch READMEs | PASS, PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **The rule reads command text only.** Inline code such as `python3 -c 'import os; print(os.environ)'`, a script file that dumps the environment, `echo "$NAME"` and an operand run by a wrapper outside the list, such as `timeout 5 env`, get past it. Keeping the key out of the environment, as the Keychain form does, is the cover for those.
2. **The switch can be set from a file in the checkout.** `SYSTEM_DISPATCH_GUARD_DISABLED` also resolves from `hook-flags.env`, which an agent can write. The dotenv guard reads its switch from the environment only.
3. **The Codex adapter reads only a string command, and the OpenCode plugin does nothing without a skills folder.** A Codex argument array and a vendored tree without one are not covered.
4. **A bash array assignment such as `cmd=(env)` reads as a bare `env` and is refused.**
5. **Historical records keep the old forms.** `specs/`, `benchmark/reports/`, the `daemon-off-proof.json` fixture, the changelogs, a test in `trigger-index-rebuild-workflow.vitest.ts` that probes for a leak on purpose, and the session-handover playbooks that describe a receiver's own `printenv` still show a refused form. None is an instruction an agent runs through the Bash tool.
6. **`compgen -e` is not the replacement.** zsh has no `compgen` (exit 127 under `zsh -f`), so the docs use an awk name listing, which runs the same in both shells.
7. **The Pi login check reads text, not the key.** It accepts `auth.json`, any `*_API_KEY` variable or a `models.json` provider whose `apiKey` starts with `!`. A `!command` that fails at request time still reads as a login, and a `${VAR}` reference counts only when its variable name ends in `_API_KEY`.
<!-- /ANCHOR:limitations -->

---
