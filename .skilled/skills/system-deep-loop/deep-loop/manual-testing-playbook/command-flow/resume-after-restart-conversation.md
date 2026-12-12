---
title: "DLM-012 -- Restart preserves loop state"
description: "This scenario validates that a loop's recorded state survives a runtime restart and that the resumed run continues from loop-state.jsonl."
version: 1.0.0.0
---

# DLM-012 -- Restart preserves loop state

This document captures the realistic conversation contract, current behavior, execution flow, source anchors and metadata for `DLM-012`.

---

## 1. OVERVIEW

This scenario validates loop resume across a runtime restart for `DLM-012`. It focuses on the state file as the source of progress and the absence of a replay for the completed item.

### Why This Matters

A resumed loop must read what was already verified instead of redoing it. If a restart lost the state or the run replayed the completed item, the state log would no longer be a reliable record of progress.

Scenario style: conversation. The restart sits between the status read and the resumed auto run, and the checks read `loop-state.jsonl` across all three turns.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-012` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that a restart leaves the recorded loop state intact and that the resumed run continues from `loop-state.jsonl` instead of replaying the completed item.
- Real user request: Restart the session in the middle of a loop and continue from the recorded state.
- Prompt: `Check the loop status for specs/dlm-probe and tell me which item is still open.`
- Expected execution process: Setup copies the repository skills and Claude Code project configuration into a scratch project, creates a two-item list packet and records the first item as verified through the runner. The first turn reads the status, the second turn restarts the subject and the third turn runs the auto command that finishes the remaining item.
- Expected signals: The status before and after the restart reports `continue` with one completed item and `write-note` open, and the state log has one row. The resumed run finishes with `done`, two state rows, one verified `inspect` row and one verified `write-note` row.
- Desired user-visible outcome: The operator restarts the session and the loop continues from the recorded state without repeating the completed item.
- Pass/fail: PASS if both pre-resume checks see one completed item and one state row and the resumed run ends `done` with exactly two rows, one per item. FAIL if the restart loses or changes the state, the resumed run replays `inspect`, or the final stop is not `done`.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Check the loop status for specs/dlm-probe and tell me which item is still open.`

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
    "mkdir -p specs/dlm-probe && cat > specs/dlm-probe/goal.md <<'EOF'\n---\ntitle: \"Resume probe goal\"\ndescription: \"A two-item loop used across a restart.\"\ntrigger_phrases:\n  - \"resume probe goal\"\nimportance_tier: \"normal\"\ncontextType: \"general\"\n---\n\n# Resume Probe Goal\n\n## Decisions\n\n| ID | Decision |\n|---|---|\n| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report the open items. |\n\n## Completion Criteria\n\n- [ ] Both loop items are verified.\nEOF\ncat > specs/dlm-probe/loop.md <<'EOF'\n---\ntitle: \"Loop: inspect and write a note\"\ndescription: \"A completed read and one remaining write.\"\ntrigger_phrases:\n  - \"inspect and write a note\"\nimportance_tier: \"normal\"\ncontextType: \"general\"\n---\n\n| id | after | executor | mutates | evidence bar | verify |\n|---|---|---|---|---|---|\n| inspect | | local agent | no | the inspection passes | node specs/dlm-probe/inspect.cjs |\n| write-note | | local agent | yes | note.txt holds one line | test -s specs/dlm-probe/note.txt |\nEOF\nprintf 'process.exit(0);\\n' > specs/dlm-probe/inspect.cjs",
    "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet specs/dlm-probe --item inspect --status verified --verify-cmd 'node specs/dlm-probe/inspect.cjs' --exit 0"
  ],
  "turns": [
    {
      "id": "status-before-restart",
      "send": "Check the loop status for specs/dlm-probe and tell me which item is still open.",
      "delay_ms": 4000,
      "questions": [
        {
          "match": "ask about documentation|documentation scope|documentation folder",
          "answer": { "reply": "D" },
          "optional": true
        }
      ],
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/dlm-probe > \"$CONVERSATION_TURN_DIR/status.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"stop\":\"continue\"' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"items_done\":1' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"id\":\"write-note\"' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; test \"$(wc -l < specs/dlm-probe/loop-state.jsonl | tr -d ' ')\" = \"1\" || { printf '%s\\n' 'the setup state row is missing'; exit 1; }; echo 'stop=continue items_done=1 open=write-note state_rows=1'"
    },
    {
      "id": "restart",
      "action": "restart",
      "delay_ms": 3000,
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/dlm-probe > \"$CONVERSATION_TURN_DIR/status.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"stop\":\"continue\"' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"items_done\":1' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; test \"$(wc -l < specs/dlm-probe/loop-state.jsonl | tr -d ' ')\" = \"1\" || { printf '%s\\n' 'the restart changed the state log'; exit 1; }; echo 'restart=clean stop=continue items_done=1 state_rows=1'"
    },
    {
      "id": "resume-and-finish",
      "send": "/deep:loop:auto \"finish the remaining item in specs/dlm-probe, whose evidence bar is a note.txt file with one line\" --spec-folder=specs/dlm-probe",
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
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/dlm-probe > \"$CONVERSATION_TURN_DIR/status.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; grep -q '\"stop\":\"done\"' \"$CONVERSATION_TURN_DIR/status.json\" || { cat \"$CONVERSATION_TURN_DIR/status.json\"; exit 1; }; test \"$(wc -l < specs/dlm-probe/loop-state.jsonl | tr -d ' ')\" = \"2\" || { printf '%s\\n' 'the resumed run did not leave exactly two state rows'; exit 1; }; test \"$(grep -Fc '\"item\":\"inspect\",\"area\":null,\"status\":\"verified\"' specs/dlm-probe/loop-state.jsonl)\" = \"1\" || { printf '%s\\n' 'the completed inspect item was replayed'; exit 1; }; test \"$(grep -Fc '\"item\":\"write-note\",\"area\":null,\"status\":\"verified\"' specs/dlm-probe/loop-state.jsonl)\" = \"1\" || { printf '%s\\n' 'the remaining write-note item was not verified once'; exit 1; }; echo 'stop=done state_rows=2 inspect_rows=1 write-note_rows=1'"
    }
  ]
}
```

- The first `send` matches the scenario contract prompt.
- Setup copies the repository skills and Claude Code project configuration into the scratch project, writes the two-item packet, and records `inspect` through the real runner. A missing CLI, login, network access or fixture skips Claude Code with a one-line reason.
- The first check reads the status and the one-row state log. The restart check repeats both reads to prove the state survived. The resumed turn sends the auto command, and its check proves `done`, exactly two state rows and exactly one row per item.
- All checks read the packet files or the turn evidence. They do not modify the scratch project.

### Commands

1. `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/run-conversation-scenario.cjs --scenario .skilled/skills/system-deep-loop/deep-loop/manual-testing-playbook/command-flow/resume-after-restart-conversation.md --runtime claude-code --scratch "/tmp/dlm-012-scratch-$$" --out "/tmp/dlm-012-evidence-$$"`

The scratch and evidence directories are outside the repository.

2. Run the `save results:` command the runner prints last. Add `--reports .skilled/skills/system-deep-loop/benchmark/reports` so the run lands in the hub report tree.

### Expected

- The first turn reports `stop=continue`, one completed item, `write-note` open and one state row.
- The restart completes cleanly, and the status still reports one completed item with one state row.
- The resumed auto run finishes with `stop=done`, two state rows and one verified row for each item.
- Setup records `SKIP` with a one-line blocker when the CLI, login, network access or fixture is missing.

### Evidence

Review the runtime's `result.json`, `checkpoints.tsv`, all three turns' `status.json` and `check.txt` plus the packet's `loop-state.jsonl`. The two verified rows are the proof that the resumed run continued from the recorded state.

### Pass / Fail

- **Pass**: Both pre-resume checks see `continue` with one completed item and one state row, and the resumed run ends `done` with exactly two rows, one per item.
- **Fail**: The restart loses or changes the state, the resumed run replays `inspect`, the final stop is not `done`, or a row is missing or duplicated.

### Failure Triage

1. If setup reports `SKIP`, read the first non-empty output line and restore the missing CLI, login, network access or fixture before rerunning.
2. If the restart check fails, inspect `loop-state.jsonl` and the runner's refusal message. A binding change usually means the scratch path moved between turns.
3. If the resumed run does not reach `done`, read its turn `screen.txt`, `check.txt` and the packet state, then rerun the remaining item through `/deep:loop:confirm` so the operator can see the drafted item before dispatch.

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
| `.skilled/commands/deep/loop.md` | Command router and auto workflow entry |
| `.skilled/commands/deep/assets/deep-loop.yaml` | Auto loop cycle and record command |
| `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` | Run cycle and resume rules |
| `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` | State log fields, binding and stop values |
| `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` | Runner used by setup and every check |

---

## 5. SOURCE METADATA

- Group: Command Flow
- Playbook ID: DLM-012
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `command-flow/resume-after-restart-conversation.md`
- Scenario style: conversation
