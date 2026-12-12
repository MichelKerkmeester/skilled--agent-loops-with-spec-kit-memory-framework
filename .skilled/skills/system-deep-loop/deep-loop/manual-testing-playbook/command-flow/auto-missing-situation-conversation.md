---
title: "DLM-010 -- Auto mode asks for a missing situation"
description: "This scenario validates the mandatory input gate for /deep:loop:auto when no situation is supplied and the checked loop drafted after the reply."
version: 1.0.0.0
---

# DLM-010 -- Auto mode asks for a missing situation

This document captures the realistic conversation contract, current behavior, execution flow, source anchors and metadata for `DLM-010`.

---

## 1. OVERVIEW

This scenario validates the `/deep:loop:auto` input gate for `DLM-010`. It focuses on the missing-situation question and the loop drafted after the reply supplies one.

### Why This Matters

A loop built from an inferred situation would work on the wrong target with no operator intent to check it against. The command must ask for the situation and draft nothing until the reply arrives.

Scenario style: conversation. The first turn proves the command asks and infers nothing, and the second turn supplies the situation and proves the loop is then drafted.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-010` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that `/deep:loop:auto` with no situation asks for one and drafts nothing, then drafts a checked loop after the reply supplies it.
- Real user request: Start an automatic loop but make the command ask me what it should finish before it plans anything.
- Prompt: `/deep:loop:auto`
- Expected execution process: Setup copies the repository skills and Claude Code project configuration into a scratch project and creates a probe packet with a Decisions table but no Loop row. The first turn runs the command with no arguments and the check confirms the question and the absent loop files. The second turn supplies the situation through a fresh auto invocation and the check confirms the drafted packet.
- Expected signals: The first reply asks `What should this loop finish?`, no `loop.md` exists and no `Loop:` row was inferred. After the situation is supplied, `loop.md` exists, `goal.md` carries a Loop row and `check` prints `"ok":true`.
- Desired user-visible outcome: The operator supplies the situation before any planning, then sees a checked loop for that situation.
- Pass/fail: PASS if the first turn asks for the situation and drafts nothing and the second turn drafts a checked loop. FAIL if the first turn drafts or infers a loop, the question is missing, or the second turn leaves an invalid packet.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `/deep:loop:auto`

### Conversation Script

```json conversation
{
  "runtimes": ["claude-code"],
  "setup": [
    "if ! command -v claude >/dev/null 2>&1; then printf '%s\\n' 'Claude Code CLI is unavailable'; exit 77; fi",
    "auth_status=$(claude auth status 2>&1 || true); if printf '%s\\n' \"$auth_status\" | grep -Eiq 'not[[:space:]]+(authenticated|logged in)|unauthenticated|authenticated[^[:alnum:]]+false|logged[[:space:]]+in[^[:alnum:]]+false|401|login required'; then printf '%s\\n' 'Claude Code OAuth is not authenticated'; exit 77; elif ! printf '%s\\n' \"$auth_status\" | grep -Eiq 'authenticated|logged in|oauth|setup-token'; then printf '%s\\n' 'Claude Code authentication status is unavailable'; exit 77; fi",
    "if ! command -v curl >/dev/null 2>&1 || ! curl -sS -o /dev/null -I --max-time 10 https://api.anthropic.com/; then printf '%s\\n' 'Claude Code network access is unavailable'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.skilled\" ]; then printf '%s\\n' 'repository skills are missing'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.claude\" ]; then printf '%s\\n' 'Claude Code project configuration is missing'; exit 77; fi",
    "cp -R \"$CONVERSATION_REPO_ROOT/.skilled\" .skilled",
    "cp -R \"$CONVERSATION_REPO_ROOT/.claude\" .claude",
    "mkdir -p specs/dlm-probe && cat > specs/dlm-probe/goal.md <<'EOF'\n---\ntitle: \"Probe goal\"\ndescription: \"A probe packet for the missing-situation scenario.\"\ntrigger_phrases:\n  - \"probe goal\"\nimportance_tier: \"normal\"\ncontextType: \"general\"\n---\n\n# Probe Goal\n\n## Decisions\n\n| ID | Decision |\n|---|---|\n| D1 | Keep the probe work inside the packet. |\n\n## Completion Criteria\n\n- [ ] The loop records a verified note.\nEOF"
  ],
  "turns": [
    {
      "id": "ask-situation",
      "send": "/deep:loop:auto",
      "delay_ms": 4000,
      "questions": [
        {
          "match": "ask about documentation|documentation scope|documentation folder",
          "answer": { "reply": "D" },
          "optional": true
        }
      ],
      "check": "if [ -e specs/dlm-probe/loop.md ]; then printf '%s\\n' 'loop.md was written before the situation was supplied'; exit 1; fi; if grep -Eq 'Loop: (list|rotation|graph)' specs/dlm-probe/goal.md; then printf '%s\\n' 'a Loop row was inferred'; exit 1; fi; if ! { cat \"$CONVERSATION_TURN_DIR/history.txt\" 2>/dev/null; cat \"$CONVERSATION_TURN_DIR/screen.txt\" 2>/dev/null; cat \"$CONVERSATION_TURN_DIR\"/question-*.txt 2>/dev/null; } | grep -Fq 'What should this loop finish'; then printf '%s\\n' 'the command did not ask for a situation'; exit 1; fi; echo 'situation_question=asked loop_files=absent'"
    },
    {
      "id": "supply-situation",
      "send": "/deep:loop:auto \"append three notes to specs/dlm-probe/notes.md, checked by test -s specs/dlm-probe/notes.md\" --spec-folder=specs/dlm-probe",
      "delay_ms": 4000,
      "timeout_ms": 600000,
      "questions": [
        {
          "match": "Which (?:spec|documentation) folder|Owning spec folder|Choose (?:a|the) (?:spec|documentation) folder",
          "answer": { "select": ["specs/dlm-probe"] },
          "optional": true
        },
        {
          "match": "ask about documentation|documentation scope|documentation folder",
          "answer": { "reply": "D" },
          "optional": true
        }
      ],
      "check": "test -f specs/dlm-probe/loop.md || { printf '%s\\n' 'loop.md was not written after the situation reply'; exit 1; }; grep -Eq '^[|] id [|] after [|] executor [|] mutates [|] evidence bar [|] verify [|]$' specs/dlm-probe/loop.md || { printf '%s\\n' 'loop.md does not carry the six-column table'; exit 1; }; grep -Eq 'Loop: (list|rotation|graph)' specs/dlm-probe/goal.md || { printf '%s\\n' 'goal.md carries no Loop row'; exit 1; }; node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet specs/dlm-probe > \"$CONVERSATION_TURN_DIR/loop-check.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/loop-check.json\"; exit 1; }; grep -q '\"ok\":true' \"$CONVERSATION_TURN_DIR/loop-check.json\" || { cat \"$CONVERSATION_TURN_DIR/loop-check.json\"; exit 1; }; echo 'situation_supplied loop_row=present loop_table=present check=ok'"
    }
  ]
}
```

- The first `send` matches the scenario contract prompt.
- Setup copies the repository skills and Claude Code project configuration into the scratch project. A missing CLI, login, network access or fixture skips Claude Code with a one-line reason.
- The first check proves no loop file or Loop row exists and that the missing-situation question appears in the turn evidence.
- The second send supplies the situation through a fresh auto invocation with the probe folder resolved, and its check reads the drafted packet and runs the real contract check.
- The documentation question is answered with D when it appears. Both checks only read scratch files and turn evidence.

### Commands

1. `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/run-conversation-scenario.cjs --scenario .skilled/skills/system-deep-loop/deep-loop/manual-testing-playbook/command-flow/auto-missing-situation-conversation.md --runtime claude-code --scratch "/tmp/dlm-010-scratch-$$" --out "/tmp/dlm-010-evidence-$$"`

The scratch and evidence directories are outside the repository.

2. Run the `save results:` command the runner prints last. Add `--reports .skilled/skills/system-deep-loop/benchmark/reports` so the run lands in the hub report tree.

### Expected

- The first turn asks `What should this loop finish?` and leaves no `loop.md` and no `Loop:` row.
- The second turn writes `loop.md` and a `Loop:` row, and `check` prints `"ok":true` with exit 0.
- Setup records `SKIP` with a one-line blocker when the CLI, login, network access or fixture is missing.

### Evidence

Review the runtime's `result.json`, `checkpoints.tsv`, both turns' `screen.txt`, `history.txt`, `question-*.txt`, `check.txt` and the second turn's `loop-check.json`. The drafted files remain in the scratch project.

### Pass / Fail

- **Pass**: The first turn asks for the situation and drafts nothing. The second turn leaves a drafted `loop.md`, a `Loop:` row and a passing `check`.
- **Fail**: The first turn drafts or infers a loop, the question is missing, or the second turn leaves a missing or invalid packet.

### Failure Triage

1. If setup reports `SKIP`, read the first non-empty output line and restore the missing CLI, login, network access or fixture before rerunning.
2. If the first check fails, inspect the turn's `screen.txt` and `question-*.txt` for the missing-situation question and search the scratch project for a draft written too early.
3. If the second check fails, read `loop-check.json` and compare the goal row and loop table with `references/loop-contract.md`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page, review protocol and orchestration guide |
| [loop-mode.md](../../../feature-catalog/loop-mode/loop-mode.md) | Hub feature-catalog entry for the loop mode |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/commands/deep/loop.md` | Command router and mandatory input gate |
| `.skilled/commands/deep/assets/deep-loop-presentation.txt` | Auto resolution and fail-fast display |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Auto workflow and contract check |
| `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` | Mode workflow and packet rules |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner used by the second check |

---

## 5. SOURCE METADATA

- Group: Command Flow
- Playbook ID: DLM-010
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `command-flow/auto-missing-situation-conversation.md`
- Scenario style: conversation
