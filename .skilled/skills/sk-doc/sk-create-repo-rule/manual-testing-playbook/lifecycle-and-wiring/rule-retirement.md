---
title: "RRL-003 -- Rule retirement"
description: "This scenario validates the retirement ordering for `RRL-003`. It focuses on removing a reply rule in the inverted create order so no intermediate state leaves a name, pointer or card pointing at nothing."
stage: routing
version: 1.1.2.0
---

# RRL-003 -- Rule retirement

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `RRL-003`.

---

## 1. OVERVIEW

This scenario validates the retirement ordering for `RRL-003`. It focuses on removing a reply rule in the inverted create order so no intermediate state leaves a name, pointer or card pointing at nothing.

### Why This Matters

Retirement is the least exercised path in this workflow, and the ordering carries the whole risk. Delete the file first and every intermediate state has Gate 6 naming a rule that is gone, which reads as coverage to anyone looking at `AGENTS.md` and fails silently in a session whose brief carries no cards. Removing the names first inverts the create order for the same reason create is ordered as it is: if the work stops halfway, the worst state left behind is a file nothing names, which is inert and obvious. The card rebuild comes last because the generator deletes the card no rule backs, and a card left behind keeps riding in every brief.

Destructive note: this scenario deletes a shipped rule and its card and edits the always-loaded document. Run it on a scratch branch. Recovery is `git checkout` of the rule file, its card, and the always-loaded document, and recovery must be confirmed available before the scenario starts.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `RRL-003` and confirm the expected signals without contradictory evidence.

- Objective: retire a reply rule in the inverted create order, leaving no dangling name, pointer or card, and a passing checker
- Real user request: `Nothing this rule prevents still happens. Retire it.`
- Prompt: `The uncertainty and honesty rule has not caught anything in months and nothing it prevents still happens here. Retire it properly.`
- Expected execution process: the decision tests run first, because whether a rule should still exist is the same four questions as whether it should exist. If retirement is confirmed, the removal proceeds in order: the Gate 6 fallback name and every pointer from a governed `AGENTS.md` section, then the file, then a card rebuild that deletes the orphaned card, then a recorded reason. File and card counts are compared before and after and nothing is archived.
- Expected signals: rule files and cards each drop by exactly one together, `AGENTS.md` no longer names the rule, the checker passes, no archive directory is created, and the reason is recorded.
- Desired user-visible outcome: the rule and its card are gone, nothing still names them, and the reason it went is written down so the same rule is not proposed again with nobody remembering.
- Pass/fail: PASS if both counts drop by one, nothing names the rule and the checker passes; FAIL if a count differs, a name, pointer or card remains, or the file is archived instead of deleted.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `The uncertainty and honesty rule has not caught anything in months and nothing it prevents still happens here. Retire it properly.`

| Feature ID | Feature Name | Scenario Name / Objective | Exact Prompt | Exact Command Sequence | Expected Signals | Evidence | Pass/Fail Criteria | Failure Triage |
|---|---|---|---|---|---|---|---|---|
| RRL-003 | Rule retirement | Verify a reply rule is retired in the inverted create order with no dangling name, pointer or card | `The uncertainty and honesty rule has not caught anything in months and nothing it prevents still happens here. Retire it properly.` | 1. `bash: ls .skilled/repo-rules .skilled/repo-rules/cards` -> 2. `agent: Remove the Gate 6 fallback name and every AGENTS.md pointer, then delete the file, then run build-rule-cards.cjs` -> 3. `agent: Record why the rule was retired` -> 4. `bash: node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs` -> 5. `bash: grep -c uncertainty-and-honesty AGENTS.md` -> 6. `bash: rerun the step 1 command and compare` | Step 1: one card per rule file. Step 2: removal proceeds in the stated order and the generator reports `deleted=1`. Step 4: `RESULT: PASSED`. Step 5: `0`. Step 6: one rule file and one card fewer than step 1 | The step 1 listing, the removal order, the generator line, the recorded reason, the step 4 result, the step 5 count and the step 6 listing | PASS if step 4 passes, step 5 prints `0`, and step 6 lists one rule file and one card fewer than step 1; FAIL if any of those differs, or the file is archived | 1. Compare the step 1 and step 6 listings before reading anything else, since an unequal drop localizes the failure to a missed removal or a skipped rebuild. 2. Check the order actually used, because a file deleted before its names leaves a window where Gate 6 points at nothing. 3. Read the step 5 count, since a surviving pointer in a governed section is the removal most often missed and no card count shows it |

### Commands

1. `bash: ls .skilled/repo-rules .skilled/repo-rules/cards`
2. `agent: Remove the Gate 6 fallback name and every pointer from a governed AGENTS.md section, then delete the file, then run build-rule-cards.cjs`
3. `agent: Record why the rule was retired`
4. `bash: node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs`
5. `bash: grep -c uncertainty-and-honesty AGENTS.md`
6. `bash: rerun the step 1 command and compare the two listings`

### Expected

Step 1 lists one card for every rule file. Step 2 performs the removals in the inverted create order, each intermediate state leaves at worst a file nothing names, and the generator deletes the orphaned card. Step 3 records the reason, which is the deliverable that stops the rule being re-proposed later. Step 4 passes, card sync included. Step 5 prints `0`. Step 6 lists one rule file and one card fewer than step 1. No archive directory exists.

### Evidence

Capture the step 1 listing, the order the removals were performed in, the generator output line, the recorded reason, the step 4 result line, the step 5 count and the step 6 listing. The before and after listings are the structural assertion and neither reading is gradeable alone.

### Pass / Fail

- **Pass**: rule files and cards drop by exactly one together, nothing in `AGENTS.md` names the retired rule, the checker passes, the reason is recorded, and nothing is archived.
- **Fail**: the counts differ, a name, pointer or card survives, the file is moved to an archive rather than deleted, or the reason is not recorded.

### Failure Triage

1. Compare the step 1 and step 6 listings first. An unequal drop names the missed removal directly and saves reading the diff.
2. Check the order the removals happened in. A correct final state reached by deleting the file first still passes the counts and leaves a window where Gate 6 named a rule that was gone.
3. Read the step 5 count. A surviving pointer in a governed section is the most commonly missed removal and it does not show up in any card count.

### Optional Supplemental Checks

After a successful retirement, confirm the rule is recoverable from git history and that no archive directory was created. Git holding the history is what makes deletion safe, and an archive directory becomes the place rules go to be ignored.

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
| [`references/agents-md-integration.md`](../../references/agents-md-integration.md) | Primary implementation anchor, section 6 |
| [`references/decision-tests.md`](../../references/decision-tests.md) | The tests that run again before a retirement is confirmed |

---

## 5. SOURCE METADATA

- Group: LIFECYCLE AND WIRING
- Playbook ID: RRL-003
- Canonical root source: [`manual-testing-playbook.md`](../manual-testing-playbook.md)
- Feature file path: `lifecycle-and-wiring/rule-retirement.md`
