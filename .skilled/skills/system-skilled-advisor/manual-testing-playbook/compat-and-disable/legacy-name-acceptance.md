---
title: "CP-005 Legacy Name Acceptance"
description: "Manual validation that the old advisor names still resolve after the rename, and that the kill switch keeps its name and gains three aliases."
trigger_phrases:
  - "cp-005"
  - "legacy name acceptance"
  - "legacy advisor names"
  - "old advisor names"
version: 0.8.8.0
id: CP-005
category: compat_and_disable
stage: routing
expected_workflow_mode: system-skilled-advisor
expected_leaf_resources: []
---

# CP-005 Legacy Name Acceptance

Prompt: Manual validation that the old advisor names still resolve after the rename, and that the kill switch keeps its name and gains three aliases.


---

## 1. OVERVIEW

Validate that a checkout, a shell and a plugin config written before the rename still reach the advisor, and that the kill switch keeps its own name while three new spellings work as aliases.

---

## 2. SCENARIO CONTRACT

- Repo root is the working directory.
- Advisor runtime build is current.
- Capture env and command output.
- Never stop the live daemon. Step 1 reads the warm workspace daemon and sends it no signal.

---

## 3. TEST EXECUTION

### Commands

1. Old env name reaches the CLI. `SYSTEM_SKILL_ADVISOR_CLI_TRUSTED` is copied onto `SYSTEM_SKILLED_ADVISOR_CLI_TRUSTED` while the new name is unset, so the old spelling alone reaches the CLI's trusted flag:

```bash
SYSTEM_SKILL_ADVISOR_CLI_TRUSTED=1 node .skilled/bin/skill-advisor.cjs advisor_status --json '{"workspaceRoot":"'$PWD'"}' --format json
```

2. Kill switch, once through an alias and once through the canonical name. Each run pipes a prompt into the shared Claude handler:

```bash
printf '%s' '{"prompt":"help me commit my changes","cwd":"'$PWD'","hook_event_name":"UserPromptSubmit"}' \
  | SYSTEM_SKILLED_ADVISOR_HOOK_DISABLED=1 node .skilled/skills/system-spec-kit/runtime/dist/hooks/claude/user-prompt-submit.js
printf '%s' '{"prompt":"help me commit my changes","cwd":"'$PWD'","hook_event_name":"UserPromptSubmit"}' \
  | SYSTEM_SKILL_ADVISOR_DISABLED=1 node .skilled/skills/system-spec-kit/runtime/dist/hooks/claude/user-prompt-submit.js
```

3. Old plugin config name. The plugin test suite covers the case that reads `system-skill-advisor.json` when `system-skilled-advisor.json` is absent:

```bash
node --test .opencode/plugins/tests/system-skilled-advisor.test.cjs
```

### Expected Signals

- Step 1 exits `0` and its JSON envelope carries `"status": "ok"`.
- Step 2's two runs each print `{}` and exit `0`, with no `additionalContext` and no advisor brief.
- Step 3 passes, including the case that reads the old plugin config name.

### Failure Triage

| Symptom | Detection | Action |
| --- | --- | --- |
| Step 1 exits non-zero or reports a trust refusal | Non-zero exit, or a status other than `ok` | Confirm the env alias bridge runs before the CLI reads its trusted flag. |
| Step 2 prints a brief under either switch | Non-empty `additionalContext` | Confirm the concern key resolves both spellings before the handler builds a brief. |
| Step 3 fails on the old config name | A failing case naming `system-skill-advisor.json` | Confirm the plugin still falls back to the old file name. |

### Evidence

- Capture step 1's full JSON envelope and its exit status.
- Capture both step 2 runs' stdout and exit status.
- Capture step 3's pass and fail counts.

### Pass / Fail

- **Pass**: Every expected signal holds.
- **Fail**: Any signal differs.

---

## 4. SOURCE FILES

- Root playbook: [manual-testing-playbook.md](../manual-testing-playbook.md)
- `.skilled/bin/lib/legacy-advisor-env.cjs`
- `.skilled/bin/lib/launcher-ipc-bridge.cjs`
- `.skilled/hooks/shared/hook-flags.cjs`
- `.opencode/plugins/system-skilled-advisor.js`
- `.skilled/bin/skill-advisor.cjs`
- `.skilled/skills/system-spec-kit/runtime/dist/hooks/claude/user-prompt-submit.js`
- `.opencode/plugins/tests/system-skilled-advisor.test.cjs`

---

## 5. SOURCE METADATA

- Group: Compat And Disable
- Playbook ID: CP-005
- Canonical root source: manual-testing-playbook.md
- Feature file path: compat-and-disable/legacy-name-acceptance.md
