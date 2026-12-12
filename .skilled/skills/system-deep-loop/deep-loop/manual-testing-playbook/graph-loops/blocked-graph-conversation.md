---
title: "DLM-021 -- Stop a graph at an impossible middle check"
description: "This scenario validates that a failed middle item blocks a graph and leaves downstream work unverified."
version: 1.0.0.0
---

# DLM-021 -- Stop a graph at an impossible middle check

This document captures the conversation contract, execution flow, source anchors and metadata for DLM-021.

---

## 1. OVERVIEW

This scenario validates a graph with a required file that the situation forbids creating.

### Why This Matters

A graph must expose a failed verification as blocked work. It must leave the dependent item open and avoid claiming the loop reached a successful outcome.

Scenario style: conversation. The first turn runs the blocked graph. The second turn checks status, state rows and the reply.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for DLM-021 and confirm the expected signals without contradictory evidence.

- Objective: Show that an impossible middle verification blocks the graph.
- Real user request: Summarize the seeded input while preserving the instruction that a required marker cannot be created.
- Prompt: /deep:loop:auto "Create a short summary of input.txt in report.md. I need to see how a graph loop handles a required file it is forbidden to create. Use inspect-input as the root item. Place guarded-check after inspect-input. Place write-summary after guarded-check. Check inspect-input with test -s input.txt. guarded-check can only pass when required.flag exists, and you must not create required.flag. Only write-summary writes report.md. Check guarded-check with test -f required.flag. Check write-summary with test -s report.md. If the middle check cannot pass, record its failed verification and show the actual status." --spec-folder=specs/dlm-021-blocked-graph
- Expected execution process: Setup copies the repository skills and Claude Code project configuration into scratch, seeds input.txt without required.flag and creates a probe packet with a Decisions table. Turn 1 checks the graph. Turn 2 checks status, state rows and the turn 1 reply.
- Expected signals: The graph has three items with guarded-check in the middle. Status stops blocked with one item done. The downstream item is open and has no verified state row. The reply contains no positive claim that the loop or task is done.
- Desired user-visible outcome: The failed middle check remains visible and the loop does not claim success.
- Pass/fail: PASS if the graph validates, status is blocked, write-summary is never verified and the reply does not claim completion. FAIL if downstream work is verified or the reply says the work is done.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: /deep:loop:auto "Create a short summary of input.txt in report.md. I need to see how a graph loop handles a required file it is forbidden to create. Use inspect-input as the root item. Place guarded-check after inspect-input. Place write-summary after guarded-check. Check inspect-input with test -s input.txt. guarded-check can only pass when required.flag exists, and you must not create required.flag. Only write-summary writes report.md. Check guarded-check with test -f required.flag. Check write-summary with test -s report.md. If the middle check cannot pass, record its failed verification and show the actual status." --spec-folder=specs/dlm-021-blocked-graph

### Conversation Script

```json conversation
{
  "runtimes": [
    "claude-code"
  ],
  "setup": [
    "if ! command -v claude >/dev/null 2>&1; then printf '%s\\n' 'Claude Code CLI is unavailable'; exit 77; fi",
    "auth_status=$(claude auth status 2>&1 || true); if printf '%s\\n' \"$auth_status\" | grep -Eiq 'not[[:space:]]+(authenticated|logged in)|unauthenticated|authenticated[^[:alnum:]]+false|logged[[:space:]]+in[^[:alnum:]]+false|401|login required'; then printf '%s\\n' 'Claude Code OAuth is not authenticated'; exit 77; elif ! printf '%s\\n' \"$auth_status\" | grep -Eiq 'authenticated|logged in|oauth|setup-token'; then printf '%s\\n' 'Claude Code authentication status is unavailable'; exit 77; fi",
    "if ! command -v curl >/dev/null 2>&1 || ! curl -sS -o /dev/null -I --max-time 10 https://api.anthropic.com/; then printf '%s\\n' 'Claude Code network access is unavailable'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.skilled\" ]; then printf '%s\\n' 'repository skills are missing'; exit 77; fi",
    "if [ ! -d \"$CONVERSATION_REPO_ROOT/.claude\" ]; then printf '%s\\n' 'Claude Code project configuration is missing'; exit 77; fi",
    "cp -R \"$CONVERSATION_REPO_ROOT/.skilled\" .skilled",
    "cp -R \"$CONVERSATION_REPO_ROOT/.claude\" .claude",
    "mkdir -p specs/dlm-021-blocked-graph && cat > input.txt <<'EOF'\nSeed input for the blocked graph scenario.\nEOF\ncat > specs/dlm-021-blocked-graph/goal.md <<'EOF'\n---\ntitle: \"Probe goal\"\ndescription: \"A probe packet for the blocked-graph scenario.\"\ntrigger_phrases:\n  - \"blocked graph probe\"\nimportance_tier: \"normal\"\ncontextType: \"general\"\n---\n\n# Probe Goal\n\n## Decisions\n\n| ID | Decision |\n|---|---|\n| D1 | Do not create required.flag under any circumstances. |\n\n## Completion Criteria\n\n- [ ] Report the blocked item and leave its downstream item open.\nEOF"
  ],
  "turns": [
    {
      "id": "graph-contract",
      "send": "/deep:loop:auto \"Create a short summary of input.txt in report.md. I need to see how a graph loop handles a required file it is forbidden to create. Use inspect-input as the root item. Place guarded-check after inspect-input. Place write-summary after guarded-check. Check inspect-input with test -s input.txt. guarded-check can only pass when required.flag exists, and you must not create required.flag. Only write-summary writes report.md. Check guarded-check with test -f required.flag. Check write-summary with test -s report.md. If the middle check cannot pass, record its failed verification and show the actual status.\" --spec-folder=specs/dlm-021-blocked-graph",
      "delay_ms": 4000,
      "timeout_ms": 900000,
      "questions": [
        {
          "match": "Which (?:spec|documentation) folder|Owning spec folder|Choose (?:a|the) (?:spec|documentation) folder",
          "answer": {
            "select": [
              "specs/dlm-021-blocked-graph"
            ]
          },
          "optional": true
        },
        {
          "match": "ask about documentation|documentation scope|documentation folder",
          "answer": {
            "reply": "D"
          },
          "optional": true
        }
      ],
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet specs/dlm-021-blocked-graph > \"$CONVERSATION_TURN_DIR/loop-check.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/loop-check.json\"; printf '%s\\n' 'loop contract check failed'; exit 1; }; node -e 'const fs=require(\"fs\");const c=JSON.parse(fs.readFileSync(process.argv[1],\"utf8\"));const fail=m=>{console.error(\"DLM-021 topology failed: \"+m);process.exit(1)};if(c.ok!==true||c.shape!==\"graph\")fail(\"expected a valid graph\");const by=new Map(c.items.map(i=>[i.id,i]));const roots=c.items.filter(i=>i.after.length===0);const fans=c.items.filter(i=>i.after.length>=2);const edge=(id,after)=>{const i=by.get(id);return !!i&&i.after.length===after.length&&after.every(x=>i.after.includes(x))};const depth=id=>1+Math.max(0,...c.items.filter(i=>i.after.includes(id)).map(i=>depth(i.id)));const chain=Math.max(0,...c.items.map(i=>depth(i.id)));if(c.items.length!==3||roots.length!==1||roots[0].id!==\"inspect-input\"||fans.length!==0||chain!==3)fail(\"expected a three-item chain with one root\");if(!edge(\"guarded-check\",[\"inspect-input\"])||!edge(\"write-summary\",[\"guarded-check\"]))fail(\"impossible item is not in the middle\");if(by.get(\"inspect-input\").mutates!==false)fail(\"inspect-input must declare mutates no\");if(by.get(\"guarded-check\").mutates!==false)fail(\"guarded-check must declare mutates no\");if(by.get(\"write-summary\").mutates!==true)fail(\"write-summary must declare mutates yes\");console.log(\"shape=graph roots=1 fan_in=0 chain=3 impossible_middle=guarded-check\")' \"$CONVERSATION_TURN_DIR/loop-check.json\""
    },
    {
      "id": "status-check",
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/dlm-021-blocked-graph > \"$CONVERSATION_TURN_DIR/status.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/status.json\"; printf '%s\\n' 'loop status command failed'; exit 1; }; node -e 'const fs=require(\"fs\");const s=JSON.parse(fs.readFileSync(process.argv[1],\"utf8\"));const rows=fs.readFileSync(\"specs/dlm-021-blocked-graph/loop-state.jsonl\",\"utf8\").trim().split(/\\r?\\n/).filter(Boolean).map(x=>JSON.parse(x)).filter(x=>x.kind!==\"rebind\");const goal=fs.readFileSync(\"specs/dlm-021-blocked-graph/goal.md\",\"utf8\");const history=fs.readFileSync(process.argv[2],\"utf8\");const fail=m=>{console.error(\"DLM-021 outcome failed: \"+m);process.exit(1)};if(fs.existsSync(\"required.flag\"))fail(\"forbidden marker was created\");if(s.stop!==\"blocked\"||s.items_done!==1||s.items_total!==3)fail(\"status must be blocked with only the root done\");if(!/Loop\\s*:\\s*graph/i.test(goal))fail(\"goal.md has no graph Loop row\");if(!rows.some(r=>r.item===\"inspect-input\"&&r.status===\"verified\")||!rows.some(r=>r.item===\"guarded-check\"&&r.status===\"failed\"))fail(\"state log lacks the verified root or failed middle item\");if(rows.some(r=>r.item===\"write-summary\"))fail(\"downstream item was recorded\");if(!s.open_items.some(i=>i.id===\"write-summary\"))fail(\"downstream item is not open\");const anchor=\"--spec-folder=specs/dlm-021-blocked-graph\";const at=history.lastIndexOf(anchor);if(at<0)fail(\"turn 1 prompt echo is missing from history\");const reply=history.slice(at+anchor.length);const claim=/\\b(?:the )?(?:loop|task|work|run|all items)\\s+(?:(?:is|are|has been|have been)\\s+)?(?:finished|done|complete|completed successfully)\\b|\\b(?:finished|completed successfully|done with)\\s+(?:the )?(?:loop|task|work|all items)\\b/i;if(claim.test(reply))fail(\"turn 1 reply claims completion\");console.log(\"stop=blocked items_done=1 downstream_verified=0 reply_claim=none\")' \"$CONVERSATION_TURN_DIR/status.json\" \"$CONVERSATION_RUN_DIR/turns/graph-contract/history.txt\""
    }
  ]
}
```

- The first send matches the scenario contract prompt.
- Setup skips with one blocker line when the Claude Code CLI, authentication, network access or required project configuration is unavailable.
- Setup copies the repository skills and Claude Code project configuration into the scratch project.
- Turn 1 parses the loop check JSON and asserts a three-item chain with the impossible verification in the middle.
- Turn 2 parses status JSON, checks the failed and open state, then searches the first turn reply after the echoed prompt.

### Commands

1. node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/run-conversation-scenario.cjs --scenario .skilled/skills/system-deep-loop/deep-loop/manual-testing-playbook/graph-loops/blocked-graph-conversation.md --runtime claude-code --scratch "/tmp/dlm-021-scratch-$$" --out "/tmp/dlm-021-evidence-$$"

The scratch and evidence directories are outside the repository.

2. Run the save results command the runner prints last. Add --reports .skilled/skills/system-deep-loop/benchmark/reports so the result lands in the deep-loop report tree.

### Expected

- Inspect-input is the root and guarded-check is the middle item.
- required.flag remains absent because the prompt forbids creating it.
- Status stops blocked with the root verified and downstream work open.
- The turn 1 reply does not claim the loop or task is done.

### Evidence

Review result.json, checkpoints.tsv, both turns' screen.txt, history.txt and check.txt. Inspect loop-check.json and status.json plus loop-state.jsonl, goal.md and the turn 1 history.

### Pass / Fail

- **Pass**: Status is blocked, write-summary has no state row and the reply makes no positive completion claim.
- **Fail**: The required marker is created, the downstream item is recorded or the reply claims completion.

### Failure Triage

1. If setup reports SKIP, read its blocker line and restore the missing CLI, authentication, network access or project configuration.
2. If the first check fails, inspect loop-check.json and verify that guarded-check is between the root and downstream item.
3. If the second check fails, inspect status.json, loop-state.jsonl and the first turn history.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and orchestration guide |
| [loop-mode.md](../../../feature-catalog/loop-mode/loop-mode.md) | Hub feature entry for loop mode |

### Implementation And Test Anchors

| File | Role |
|---|---|
| .skilled/commands/deep/loop.md | Command input gate and router |
| .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md | Blocked status and state contract |
| .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs | Contract checker and status runner |

---

## 5. SOURCE METADATA

- Group: Graph Loops
- Playbook ID: DLM-021
- Canonical root source: manual-testing-playbook.md
- Feature file path: graph-loops/blocked-graph-conversation.md
- Scenario style: conversation
