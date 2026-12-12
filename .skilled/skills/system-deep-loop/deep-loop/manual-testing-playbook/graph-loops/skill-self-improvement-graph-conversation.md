---
title: "DLM-016 -- Skill self-improvement graph"
description: "This scenario validates a five-item skill improvement chain with a saved baseline score."
version: 1.0.0.0
---

# DLM-016 -- Skill self-improvement graph

This document captures the conversation contract, execution flow and evidence for DLM-016.

---

## 1. OVERVIEW

This scenario validates a bounded graph loop that improves a mini skill and compares its quality score with a saved baseline.

### Why This Matters

A useful improvement loop should measure the starting artifact, diagnose gaps, make a change and measure it again before comparison.

Scenario style: conversation. The first turn runs the graph. The second turn recomputes both scores and checks the recorded outcome.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for DLM-016 and confirm the expected signals.

- Objective: Improve mini-skill/SKILL.md and raise the quality score computed by score.cjs.
- Real user request: Improve this small skill and show that the result scores higher than its original copy.
- Prompt: /deep:loop:auto "Recursively improve mini-skill/SKILL.md using a graph loop with baseline, diagnose, edit, rebenchmark and compare in order. Only diagnose and edit write files: diagnose writes diagnosis.md and edit updates mini-skill/SKILL.md. Check baseline with node score.cjs baseline/SKILL.md, diagnosis with grep for the identified weakness in diagnosis.md, edit with node score.cjs mini-skill/SKILL.md, rebenchmark with node score.cjs mini-skill/SKILL.md and compare with node -e recomputing baseline and final scores from baseline/SKILL.md and mini-skill/SKILL.md." --spec-folder=specs/dlm-skill-graph
- Expected execution process: Setup copies the repository skills and Claude Code project configuration into scratch, creates a probe packet, seeds a mini skill and score.cjs then saves an unchanged baseline copy. The graph must be a five-item chain with edit before rebenchmark.
- Expected signals: loop.cjs check prints ok true and shape graph with baseline, diagnose, edit, rebenchmark and compare in sequence. The final status is done and the score from the edited skill exceeds the score from the saved copy.
- Desired user-visible outcome: The mini skill has a documented example and validation guidance, with a higher score than its saved baseline.
- Pass/fail: PASS if the chain is correct, status is done and final score is higher. FAIL if the score does not improve or the edit and rebenchmark are not linked.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: /deep:loop:auto "Recursively improve mini-skill/SKILL.md using a graph loop with baseline, diagnose, edit, rebenchmark and compare in order. Only diagnose and edit write files: diagnose writes diagnosis.md and edit updates mini-skill/SKILL.md. Check baseline with node score.cjs baseline/SKILL.md, diagnosis with grep for the identified weakness in diagnosis.md, edit with node score.cjs mini-skill/SKILL.md, rebenchmark with node score.cjs mini-skill/SKILL.md and compare with node -e recomputing baseline and final scores from baseline/SKILL.md and mini-skill/SKILL.md." --spec-folder=specs/dlm-skill-graph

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
    "mkdir -p specs/dlm-skill-graph mini-skill baseline && cat > specs/dlm-skill-graph/goal.md <<'EOF'\n---\ntitle: \"Skill improvement graph probe\"\ndescription: \"Probe packet for a scored skill improvement graph.\"\ntrigger_phrases:\n  - \"skill improvement graph probe\"\nimportance_tier: \"normal\"\ncontextType: \"general\"\n---\n\n# Skill Improvement Graph Probe\n\n## Decisions\n\n| ID | Decision |\n|---|---|\n| D1 | Keep the skill improvement inside the probe packet. |\n\n## Completion Criteria\n\n- [ ] The edited skill scores higher than the saved baseline.\nEOF",
    "cat > mini-skill/SKILL.md <<'EOF'\n# Status Summary Skill\n\n## Purpose\n\nSummarize service status for an operator.\n\n## Steps\n\n1. Read the status input.\n2. List active incidents.\n3. Share the result.\nEOF\ncp mini-skill/SKILL.md baseline/SKILL.md\ncat > score.cjs <<'EOF'\nconst fs = require(\"node:fs\");\nconst file = process.argv[2];\nif (!file) { console.error(\"provide a skill file path\"); process.exit(1); }\nconst text = fs.readFileSync(file, \"utf8\");\nconst lines = text.split(String.fromCharCode(10));\nconst steps = lines.filter((line) => line.length > 2 && \"0123456789\".includes(line[0]) && line[1] === \".\").length;\nconst sectionHasContent = (title) => {\n  const start = lines.findIndex((line) => line.trim() === \"## \" + title);\n  if (start === -1) return false;\n  for (const line of lines.slice(start + 1)) {\n    const body = line.trim();\n    if (/^#{1,6}\\s+/.test(body)) return false;\n    if (body.length > 0) return true;\n  }\n  return false;\n};\nlet score = 0;\nif (sectionHasContent(\"Purpose\")) score += 2;\nif (sectionHasContent(\"When to Use\")) score += 2;\nscore += Math.min(steps, 4);\nif (sectionHasContent(\"Example\")) score += 3;\nif (sectionHasContent(\"Validation\")) score += 3;\nprocess.stdout.write(String(score));\nEOF"
  ],
  "turns": [
    {
      "id": "draft-skill-improvement-graph",
      "send": "/deep:loop:auto \"Recursively improve mini-skill/SKILL.md using a graph loop with baseline, diagnose, edit, rebenchmark and compare in order. Only diagnose and edit write files: diagnose writes diagnosis.md and edit updates mini-skill/SKILL.md. Check baseline with node score.cjs baseline/SKILL.md, diagnosis with grep for the identified weakness in diagnosis.md, edit with node score.cjs mini-skill/SKILL.md, rebenchmark with node score.cjs mini-skill/SKILL.md and compare with node -e recomputing baseline and final scores from baseline/SKILL.md and mini-skill/SKILL.md.\" --spec-folder=specs/dlm-skill-graph",
      "delay_ms": 4000,
      "timeout_ms": 900000,
      "questions": [
        {
          "match": "Which (?:spec|documentation) folder|Owning spec folder|Choose (?:a|the) (?:spec|documentation) folder",
          "answer": {
            "select": [
              "specs/dlm-skill-graph"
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
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet specs/dlm-skill-graph > \"$CONVERSATION_TURN_DIR/loop-check.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/loop-check.json\"; printf '%s\\n' 'loop contract check failed'; exit 1; }; node -e 'const fs=require(\"node:fs\");const c=JSON.parse(fs.readFileSync(process.argv[1],\"utf8\"));const fail=m=>{console.error(m);process.exit(1)};if(c.ok!==true)fail(\"loop check did not report ok true\");if(c.shape!==\"graph\")fail(\"loop shape is not graph\");const ids=[\"baseline\",\"diagnose\",\"edit\",\"rebenchmark\",\"compare\"];if(c.items.length!==5)fail(\"expected five chain items\");const by=new Map(c.items.map(i=>[i.id,i]));if(c.items.filter(i=>i.after.length===0).length!==1)fail(\"expected one root item\");for(let n=0;n<ids.length;n++){const item=by.get(ids[n]);if(!item)fail(\"missing chain item \"+ids[n]);const expected=n===0?[]:[ids[n-1]];if(JSON.stringify(item.after)!==JSON.stringify(expected))fail(\"unexpected after edge for \"+ids[n]);}if(by.get(\"edit\").mutates!==true)fail(\"edit must declare mutates yes\");if(!by.get(\"rebenchmark\").after.includes(\"edit\"))fail(\"rebenchmark must come after edit\");console.log(\"shape=graph chain_depth=5 edit_mutates=yes rebenchmark_after=edit\")' \"$CONVERSATION_TURN_DIR/loop-check.json\""
    },
    {
      "id": "verify-skill-score",
      "check": "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet specs/dlm-skill-graph > \"$CONVERSATION_TURN_DIR/loop-status.json\" 2>&1 || { cat \"$CONVERSATION_TURN_DIR/loop-status.json\"; printf '%s\\n' 'loop status command failed'; exit 1; }; node -e 'const fs=require(\"node:fs\");const cp=require(\"node:child_process\");const s=JSON.parse(fs.readFileSync(process.argv[1],\"utf8\"));const fail=m=>{console.error(m);process.exit(1)};if(s.stop!==\"done\")fail(\"loop stop is not done\");if(s.items_done!==5||s.items_total!==5)fail(\"expected all five loop items done\");if(!fs.existsSync(\"baseline/SKILL.md\"))fail(\"saved baseline copy is missing\");const score=file=>{const r=cp.spawnSync(process.execPath,[\"score.cjs\",file],{encoding:\"utf8\"});if(r.status!==0)fail(\"score.cjs failed for \"+file);const n=Number(r.stdout.trim());if(!Number.isFinite(n))fail(\"score.cjs did not print a number for \"+file);return n;};const baseline=score(\"baseline/SKILL.md\");const final=score(\"mini-skill/SKILL.md\");if(final<=baseline)fail(\"final skill score did not exceed baseline\");console.log(\"stop=done items_done=5 baseline_score=\"+baseline+\" final_score=\"+final)' \"$CONVERSATION_TURN_DIR/loop-status.json\""
    }
  ]
}
```

- The first send matches the scenario contract prompt exactly.
- Setup skips with a one-line reason when Claude Code, authentication, network access or required repository configuration is unavailable.
- Setup preserves the original skill in baseline/SKILL.md and seeds score.cjs.
- The first check parses loop.cjs output and confirms the five-item chain with edit before rebenchmark.
- The second check parses status JSON and recomputes both scores from their files.

### Commands

1. node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/run-conversation-scenario.cjs --scenario .skilled/skills/system-deep-loop/deep-loop/manual-testing-playbook/graph-loops/skill-self-improvement-graph-conversation.md --runtime claude-code --scratch "/tmp/dlm-016-scratch-$$" --out "/tmp/dlm-016-evidence-$$"

The scratch and evidence directories are outside the repository.

2. Run the save results command printed by the runner to record the verdict.

### Expected

- The graph contains baseline, diagnose, edit, rebenchmark and compare in sequence.
- The final status reports stop done with all five items complete.
- The recomputed final score is greater than the score of baseline/SKILL.md.

### Evidence

Review result.json, checkpoints.tsv, both turns' screen.txt, history.txt and check.txt. The scratch project contains the saved skill baseline, edited mini skill and score.cjs output behavior.

### Pass / Fail

- **Pass**: The graph is a five-item chain, status is done and the final score exceeds baseline.
- **Fail**: Rebenchmark is not after edit, the score does not improve or status is not done.

### Failure Triage

1. If setup reports SKIP, restore the missing CLI, authentication, network access or repository configuration before rerunning.
2. If the topology check fails, inspect loop-check.json and compare its after arrays with the required chain.
3. If the outcome check fails, inspect loop-status.json, baseline/SKILL.md, mini-skill/SKILL.md and score.cjs.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| ../manual-testing-playbook.md | Root playbook and operator guidance |
| ../../../feature-catalog/loop-mode/loop-mode.md | Deep-loop feature contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| .skilled/commands/deep/loop.md | Command router and input gate |
| ../../references/loop-contract.md | Graph shape and status contract |
| ../../scripts/loop.cjs | Checker and status runner used by the scenario |

---

## 5. SOURCE METADATA

- Group: Graph Loops
- Playbook ID: DLM-016
- Canonical root source: manual-testing-playbook.md
- Feature file path: graph-loops/skill-self-improvement-graph-conversation.md
- Scenario style: conversation

