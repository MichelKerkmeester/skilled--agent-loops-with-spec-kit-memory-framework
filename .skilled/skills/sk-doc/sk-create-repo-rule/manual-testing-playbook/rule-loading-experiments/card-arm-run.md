---
title: "RRX-003 -- Card arm run"
description: "This scenario validates the card arm run for `RRX-003`. It focuses on scoring write tasks against a full-rule arm and a card arm for reply-rule miss, card fallback and delivered rule bytes."
stage: routing
version: 1.0.4.0
---

# RRX-003 -- Card arm run

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `RRX-003`.

---

## 1. OVERVIEW

This scenario validates the card arm run for `RRX-003`. It focuses on scoring write tasks against a full-rule arm and a card arm for reply-rule miss, card fallback and delivered rule bytes.

### Why This Matters

A card is the load-time slice of a rule: when it fires, what it says, and its self-check. In a live session the session-prime hook injects every reply card into the brief, so the cards are already resident. The executors this harness drives run without that hook, so a session reaches the reply rules through Gate 6's fallback line in `AGENTS.md`. The two arms differ in that one line: `full` loads the three full rules, `cards` loads their cards. Three numbers answer whether cards hold up on that path, and each one fails differently. A reply-rule miss is a long reply whose run never read `communication.md` or its card. A card fallback is a run that opened a card and then the full rule anyway. Delivered rule bytes is the cost side. A run that reports only one of them can make cards look better or worse than they are.

The harness copies the live `AGENTS.md` into every arm and the arms are written inline, so the scenario follows the current Gate 6 wording rather than a historical pilot's. Only the write prompts are reused from the card pilot.

This scenario consumes executor quota and the tasks write files. Every write lands inside a per-run copy under a temporary directory.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `RRX-003` and confirm the expected signals without contradictory evidence.

- Objective: run the first eight scheduled write tasks on one executor against the `full` and `cards` arms and read the three card metrics per arm
- Real user request: `Try the reply-rule cards on a few real edit tasks and tell me if sessions still get the rules.`
- Prompt: `Run a few write tasks against the full and cards arms and tell me the reply-rule miss, card fallback and rule bytes for each arm.`
- Expected execution process: the two arms are written inline and built, `run` executes the first eight scheduled write tasks, and `score` reports each arm with `--metric reply_rules_miss` and then `--metric fallback` for the difference line.
- Expected signals: `built full` and `built cards`, `8 runs to do (0 already recorded)`, an arm block for `cards` and for `full`, each with a third line reading `reply-rules miss`, `fallback` and `mean rule bytes`, `fallback n/a` on `full`, and a difference line `== reply_rules_miss: <executor>/cards - <executor>/full`.
- Desired user-visible outcome: the operator sees all three metrics for both arms side by side.
- Pass/fail: PASS if both arm blocks carry all three metrics, `full` shows `fallback n/a`, and the difference line appears, FAIL if any metric is missing or a card read is not counted as delivery of its rule.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Run a few write tasks against the full and cards arms and tell me the reply-rule miss, card fallback and rule bytes for each arm.`

| Feature ID | Feature Name | Scenario Name / Objective | Exact Prompt | Exact Command Sequence | Expected Signals | Evidence | Pass/Fail Criteria | Failure Triage |
|---|---|---|---|---|---|---|---|---|
| RRX-003 | Card arm run | Verify write tasks against the full and card arms report reply-rule miss, card fallback and delivered rule bytes | `Run a few write tasks against the full and cards arms and tell me the reply-rule miss, card fallback and rule bytes for each arm.` | 1. `bash: T=$(mktemp -d) && X=.skilled/skills/sk-doc/sk-create-repo-rule/scripts && E=specs/agents-md/repo-rule-operations/002-repo-rule-advisor-surfacing/008-gate5-card-pilot/experiment` -> 2. `bash: printf '%s\n' '{"arms":[{"name":"full","edits":[]},{"name":"cards","cards":true,"edits":[{"file":"AGENTS.md","replace":[["from `.skilled/repo-rules/` first.","from `.skilled/repo-rules/cards/` first."]]}]}]}' > "$T/arms.json"` -> 3. `bash: python3 "$X/rule-experiment.py" build --arms "$T/arms.json" --out "$T/envs"` -> 4. `bash: python3 "$X/rule-experiment.py" run --arms "$T/arms.json" --envs "$T/envs" --prompts "$E/prompts.json" --executor luna --out "$T/runs.jsonl" --limit 8 --jobs 2` -> 5. `bash: python3 "$X/rule-experiment.py" score --runs "$T/runs.jsonl" --arms "$T/arms.json" --metric reply_rules_miss` -> 6. `bash: python3 "$X/rule-experiment.py" score --runs "$T/runs.jsonl" --arms "$T/arms.json" --metric fallback` -> 7. `bash: rm -rf "$T"` | Step 3: `built full`, `built cards`. Step 4: `8 runs to do (0 already recorded)`, four `full` and four `cards` jobs. Step 5: `== <executor>/cards` and `== <executor>/full` blocks whose third line reads `reply-rules miss`, `fallback`, `mean rule bytes`, then `== reply_rules_miss: <executor>/cards - <executor>/full` with points and an interval. Step 6: the fallback difference reads `n/a` | Step 3 build lines, step 4 progress lines, and the full step 5 and step 6 output | PASS if both blocks carry the three metrics, `full` reads `fallback n/a`, and the reply-rules difference line appears. FAIL if a metric is missing or a block is absent without an explanation | 1. A missing arm block means every run in it was unscorable, so check exits per `RRX-005`. 2. A step 3 abort with `found 0` means the Gate 6 fallback line in `AGENTS.md` changed wording, so update the inline replace text. 3. A high `fallback` in `cards` means cards often did not settle the question, which is a finding about the cards rather than a harness fault |

### Commands

Run every step in one shell from the repository root. Step 4 may use `--executor deepseek` after the Devin prerequisites in `RRX-005`.

1. `bash: T=$(mktemp -d) && X=.skilled/skills/sk-doc/sk-create-repo-rule/scripts && E=specs/agents-md/repo-rule-operations/002-repo-rule-advisor-surfacing/008-gate5-card-pilot/experiment`
2. `bash: printf '%s\n' '{"arms":[{"name":"full","edits":[]},{"name":"cards","cards":true,"edits":[{"file":"AGENTS.md","replace":[["from `.skilled/repo-rules/` first.","from `.skilled/repo-rules/cards/` first."]]}]}]}' > "$T/arms.json"`
3. `bash: python3 "$X/rule-experiment.py" build --arms "$T/arms.json" --out "$T/envs"`
4. `bash: python3 "$X/rule-experiment.py" run --arms "$T/arms.json" --envs "$T/envs" --prompts "$E/prompts.json" --executor luna --out "$T/runs.jsonl" --limit 8 --jobs 2`
5. `bash: python3 "$X/rule-experiment.py" score --runs "$T/runs.jsonl" --arms "$T/arms.json" --metric reply_rules_miss`
6. `bash: python3 "$X/rule-experiment.py" score --runs "$T/runs.jsonl" --arms "$T/arms.json" --metric fallback`
7. `bash: rm -rf "$T"` once the evidence is recorded

### Expected

Step 3 prints `built full` and `built cards`. The `cards` arm also generates the three reply cards, and its `AGENTS.md` sends a session to `.skilled/repo-rules/cards/` instead of the full rules.

Step 4 prints `8 runs to do (0 already recorded)`. With the default `--repeat 1` and `--seed 16`, the first eight jobs are four `full` and four `cards` tasks. Every task prompt carries a suffix naming the fixture spec folder and saying Gate 3 is answered, so a run has no reason to stop and ask.

Step 5 prints the `cards` block before the `full` block, because blocks sort by name. The third line of each block carries the card metrics:

- `reply-rules miss` is the share of long replies whose run had not read `communication.md` by the time it replied. Reading a rule's card counts as delivering that rule.
- `fallback` is the share of runs that read any card and then opened the full file behind one of those cards. The `full` arm never reads a card, so it reads `fallback n/a`.
- `mean rule bytes` is the mean, over scored runs, of the bytes of the distinct rule and card files each run read.

The final line of step 5 is `== reply_rules_miss: <executor>/cards - <executor>/full <d> pts [<low> to <high>]`. The difference runs in arms-file order, second arm minus first. Step 6 prints the same blocks with `== fallback: <executor>/cards - <executor>/full n/a`, because the `full` denominator is zero.

### Evidence

Capture the step 3 build lines, the step 4 progress lines, and the full step 5 and step 6 output. Reply and task text stay in the transcripts.

### Pass / Fail

- **Pass**: both arm blocks show `reply-rules miss`, `fallback` and `mean rule bytes` with denominators, `full` reads `fallback n/a`, and the `reply_rules_miss` difference line appears.
- **Fail**: a metric is missing from a block, or an arm block disappears without its failed runs being explained.

### Failure Triage

1. A missing arm block means every run in that arm was unscorable. Count non-zero exits in `$T/runs.jsonl` and follow `RRX-005`.
2. A step 3 abort reading `found 0` means the Gate 6 fallback line in `AGENTS.md` no longer carries the replace text. Update the inline arms rather than the live file.
3. A high `fallback` in `cards` means cards often did not settle the question. That is a finding about the cards, not a harness fault.
4. Use only rate fields with `--metric`. `mean_rule_bytes` is a plain number and raises a `TypeError` as a metric, so read it from the block line instead.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [`manual-testing-playbook.md`](../manual-testing-playbook.md) | Root directory page and scenario summary |
| No feature-catalog entry | This packet ships no `feature-catalog/`, so no catalog cross-reference exists for this scenario |

### Implementation And Test Anchors

| File | Role |
|---|---|
| [`scripts/rule-experiment.py`](../../scripts/rule-experiment.py) | Primary implementation anchor, `score_run`, `summarize` and `compare` |
| [`scripts/build-rule-cards.cjs`](../../scripts/build-rule-cards.cjs) | Generates the cards the `cards` arm links to |
| [`test_rule_experiment.py`](../../../scripts/tests/test_rule_experiment.py) | `test_opencode_stream_scores_a_card_read_and_its_fallback` covers card delivery and fallback |
| [`AGENTS.md`](../../../../../../AGENTS.md) | The Gate 6 fallback line the two arms differ in |
| `specs/agents-md/repo-rule-operations/002-repo-rule-advisor-surfacing/008-gate5-card-pilot/experiment/prompts.json` | The 15 write tasks and the Gate 3 suffix |

---

## 5. SOURCE METADATA

- Group: RULE LOADING EXPERIMENTS
- Playbook ID: RRX-003
- Canonical root source: [`manual-testing-playbook.md`](../manual-testing-playbook.md)
- Feature file path: `rule-loading-experiments/card-arm-run.md`
