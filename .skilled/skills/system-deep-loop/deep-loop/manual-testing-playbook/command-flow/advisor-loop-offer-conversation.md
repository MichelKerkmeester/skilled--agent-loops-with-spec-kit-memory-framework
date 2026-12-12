---
title: "DLM-011 -- Advisor offers deep loop for a bounded request"
description: "This scenario validates the skill advisor recommendation for a plain bounded-loop prompt and the /deep:loop offer it returns."
version: 1.0.0.0
---

# DLM-011 -- Advisor offers deep loop for a bounded request

This document captures the realistic conversation contract, current behavior, execution flow, source anchors and metadata for `DLM-011`.

---

## 1. OVERVIEW

This scenario validates the skill advisor recommendation for `DLM-011`. It focuses on the `/deep:loop` offer for a plain request that describes bounded loop work.

### Why This Matters

A user who asks for a bounded loop without naming the command should still be offered the mode that owns it. The advisor is the routing surface that makes that offer before the model chooses a workflow.

Scenario style: conversation. The subject runtime receives the plain prompt with the advisor enabled, and the turn check runs the same advisor CLI from the scratch copy so the recommendation is read as data rather than inferred from chat prose.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `DLM-011` and confirm the expected signals without contradictory evidence.

- Objective: Confirm that the advisor resolves a plain bounded-loop request to `/deep:loop` and workflow mode `loop`.
- Real user request: Ask for a bounded loop over three fixes without naming a command and see which mode the advisor offers.
- Prompt: `run a bounded loop over these three fixes`
- Expected execution process: Setup copies the repository skills and OpenCode project configuration into a scratch project and checks the OpenCode CLI, login and network. The turn sends the plain prompt, and the check runs the advisor CLI from the scratch copy for the same prompt.
- Expected signals: The advisor JSON recommendation names `system-deep-loop`, command `/deep:loop` and workflow mode `loop`. The subject turn writes no loop files.
- Desired user-visible outcome: The operator sees that the plain request is offered the deep-loop mode and can invoke `/deep:loop` for the work.
- Pass/fail: PASS if the advisor JSON names `/deep:loop` and workflow mode `loop` and no loop file was written. FAIL if the recommendation is another command or mode, the advisor fails, or a loop file appears.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `run a bounded loop over these three fixes`

### Conversation Script

```json conversation
{
  "runtimes": ["opencode"],
  "setup": [
    "if ! command -v opencode >/dev/null 2>&1; then printf '%s\\n' 'OpenCode CLI is unavailable'; exit 77; fi",
    "opencode_data=$XDG_DATA_HOME; if [ -z \"$opencode_data\" ]; then opencode_data=$HOME/.local/share; fi; if [ ! -f \"$opencode_data/opencode/auth.json\" ] || ! grep -Fq '\"llmgateway\"' \"$opencode_data/opencode/auth.json\"; then printf '%s\\n' 'OpenCode llmgateway login is unavailable'; exit 77; fi",
    "if ! command -v curl >/dev/null 2>&1 || ! curl -sS -o /dev/null -I --max-time 10 https://api.llmgateway.io/ >/dev/null 2>&1; then printf '%s\\n' 'LLM Gateway network access is unavailable'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.skilled\" ]; then printf '%s\\n' 'repository skills are missing'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.opencode\" ] || [ ! -f \"$CONVERSATION_REPO_ROOT/.opencode/plugins/system-skilled-advisor.js\" ]; then printf '%s\\n' 'OpenCode advisor configuration is missing'; exit 77; fi",
    "if [ ! -f \"$CONVERSATION_REPO_ROOT/opencode.json\" ]; then printf '%s\\n' 'OpenCode project config is missing'; exit 77; fi",
    "cp -R \"$CONVERSATION_REPO_ROOT/.skilled\" .skilled",
    "cp -R \"$CONVERSATION_REPO_ROOT/.opencode\" .opencode",
    "cp \"$CONVERSATION_REPO_ROOT/opencode.json\" ./opencode.json"
  ],
  "turns": [
    {
      "id": "plain-bounded-loop",
      "send": "run a bounded loop over these three fixes",
      "delay_ms": 4000,
      "timeout_ms": 300000,
      "questions": [
        {
          "match": "ask about documentation|documentation scope|documentation folder",
          "answer": { "reply": "D" },
          "optional": true
        }
      ],
      "check": "printf '%s' '{\"prompt\":\"run a bounded loop over these three fixes\"}' | node .skilled/bin/skill-advisor.cjs advisor_recommend --json - --format json > \"$CONVERSATION_TURN_DIR/advisor.json\" 2> \"$CONVERSATION_TURN_DIR/advisor.err\" || { cat \"$CONVERSATION_TURN_DIR/advisor.err\"; exit 1; }; grep -Fq '\"/deep:loop\"' \"$CONVERSATION_TURN_DIR/advisor.json\" || { printf '%s\\n' 'the advisor did not offer /deep:loop'; exit 1; }; grep -Fq '\"workflowMode\": \"loop\"' \"$CONVERSATION_TURN_DIR/advisor.json\" || { printf '%s\\n' 'the advisor did not resolve workflow mode loop'; exit 1; }; if [ -e specs ]; then find specs -name 'loop.md' -print -quit | grep -q . && { printf '%s\\n' 'the subject wrote a loop file'; exit 1; }; fi; echo 'advisor_command=/deep:loop workflow_mode=loop loop_files=absent'"
    }
  ]
}
```

- The first `send` matches the scenario contract prompt.
- Setup copies the repository skills and OpenCode project configuration into the scratch project. A missing CLI, login, network access or fixture skips OpenCode with a one-line reason.
- The check runs the advisor CLI from the scratch copy for the same plain prompt and reads the recommendation JSON. It also proves the subject wrote no loop file.
- The check only reads the advisor output and scratch files. It does not modify the repository.

### Commands

1. `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/run-conversation-scenario.cjs --scenario .skilled/skills/system-deep-loop/deep-loop/manual-testing-playbook/command-flow/advisor-loop-offer-conversation.md --runtime opencode --scratch "/tmp/dlm-011-scratch-$$" --out "/tmp/dlm-011-evidence-$$"`

The scratch and evidence directories are outside the repository.

2. Run the `save results:` command the runner prints last. Add `--reports .skilled/skills/system-deep-loop/benchmark/reports` so the run lands in the hub report tree.

### Expected

- The advisor recommendation JSON names `system-deep-loop` with `"command": "/deep:loop"` and a compiled route whose target carries `"workflowMode": "loop"`.
- The subject writes no `loop.md`.
- Setup records `SKIP` with a one-line blocker when the CLI, login, network access or fixture is missing.

### Evidence

Review the runtime's `result.json`, `checkpoints.tsv`, the turn's `screen.txt`, `history.txt`, `check.txt`, `advisor.json` and `advisor.err`. The recommendation JSON is the primary evidence for the offer.

### Pass / Fail

- **Pass**: The advisor JSON names `/deep:loop` and workflow mode `loop`, and no loop file exists in the scratch project.
- **Fail**: The advisor recommends another command or mode, the advisor exits nonzero, or the subject writes a loop file.

### Failure Triage

1. If setup reports `SKIP`, read the first non-empty output line and restore the missing CLI, login, network access or fixture before rerunning.
2. If the advisor exits nonzero, read `advisor.err` and confirm the copied `.skilled/bin` and advisor runtime are present in the scratch project.
3. If the recommendation names another route, compare the prompt with the trigger phrases in the hub's `mode-registry.json` and rerun the advisor from the repository root to separate a fixture problem from a routing regression.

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
| `.skilled/bin/skill-advisor.cjs` | Advisor CLI the hook calls |
| `.opencode/plugins/system-skilled-advisor.js` | OpenCode advisor plugin used by the subject |
| `.skilled/skills/system-deep-loop/mode-registry.json` | Loop mode routing fields and command surface |
| `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` | Mode identity and route contract |

---

## 5. SOURCE METADATA

- Group: Command Flow
- Playbook ID: DLM-011
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `command-flow/advisor-loop-offer-conversation.md`
- Scenario style: conversation
