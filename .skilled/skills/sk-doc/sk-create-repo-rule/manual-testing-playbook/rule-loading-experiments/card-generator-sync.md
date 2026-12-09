---
title: "RRX-004 -- Card generator sync"
description: "This scenario validates the card generator sync for `RRX-004`. It focuses on idempotent card generation in a copy, the drift check catching an orphan card, a normal run deleting it, and the corpus checker's card sync check on both the copy and the live repository."
stage: routing
version: 1.0.2.0
---

# RRX-004 -- Card generator sync

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `RRX-004`.

---

## 1. OVERVIEW

This scenario validates the card generator sync for `RRX-004`. It focuses on idempotent card generation in a copy, the drift check catching an orphan card, a normal run deleting it, and the corpus checker's card sync check on both the copy and the live repository.

### Why This Matters

Cards are generated from the rule files and never edited by hand, because a hand-kept copy drifts the first time a rule changes. The session-prime hook injects every card into the session brief, so a stale card is text every session receives. That promise holds only if three things hold together. A second generation run must change nothing, or every run rewrites files and hides real drift in noise. The `--check` mode must fail on any card no rule backs, or a deleted rule leaves a card that still rides in every brief. And the corpus checker must hold the committed cards in the live repository equal to what their rules render today.

The scenario is deterministic and needs no executor. It works in a copy under a temporary directory, and the live repository is only read.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `RRX-004` and confirm the expected signals without contradictory evidence.

- Objective: prove card generation is idempotent, the drift check fails on an orphan, a normal run removes it, and card sync passes on the copy and on the live repository's committed cards
- Real user request: `Make sure the rule card generator does not drift or leave stale cards behind.`
- Prompt: `Generate rule cards in a copy of the rule set and prove the generator is idempotent, its check catches an orphan card, and the live repo's committed cards still match their rules.`
- Expected execution process: `AGENTS.md`, the rules without their cards and the skill references the rules link to are copied to a temporary root, `build-rule-cards.cjs --root` generates the cards twice, `--check` passes, a planted orphan makes `--check` fail, a normal run deletes the orphan, and `check-repo-rules.cjs` runs on the copy and then on the live repository.
- Expected signals: `written=3` then `unchanged=3`, `RESULT: PASSED (0 card problems)`, `cards/orphan-rule.md: orphaned` with `RESULT: FAILED (1 card problems)` and exit 1, `deleted=1`, and `card sync - cards=3 every card matches its rule` with `RESULT: PASSED (7/7 checks)` on both the copy and the live repository.
- Desired user-visible outcome: the operator trusts that cards can only ever equal what the rules render today, in the copy and in what the live repository commits.
- Pass/fail: PASS if every signal above is observed with the stated exit codes, FAIL if the second run writes anything, the orphan passes `--check`, the normal run leaves the orphan, or the live repository fails card sync.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Generate rule cards in a copy of the rule set and prove the generator is idempotent, its check catches an orphan card, and the live repo's committed cards still match their rules.`

| Feature ID | Feature Name | Scenario Name / Objective | Exact Prompt | Exact Command Sequence | Expected Signals | Evidence | Pass/Fail Criteria | Failure Triage |
|---|---|---|---|---|---|---|---|---|
| RRX-004 | Card generator sync | Verify card generation is idempotent, `--check` fails on an orphan, a normal run deletes it, and card sync passes on a copy and on the live repository | `Generate rule cards in a copy of the rule set and prove the generator is idempotent, its check catches an orphan card, and the live repo's committed cards still match their rules.` | 1. `bash: C=$(mktemp -d) && X=.skilled/skills/sk-doc/sk-create-repo-rule/scripts && H=.skilled/skills/sk-doc/sk-create-with-human-voice/references && U=.skilled/skills/sk-code/shared/references/universal && mkdir -p "$C/.skilled/repo-rules" "$C/$H" "$C/$U" && cp AGENTS.md "$C/" && cp .skilled/repo-rules/*.md "$C/.skilled/repo-rules/" && cp "$H/hvr-rules.md" "$C/$H/" && cp "$U/evidence-and-proof.md" "$C/$U/"` -> 2. `bash: node "$X/build-rule-cards.cjs" --root "$C"` -> 3. `bash: node "$X/build-rule-cards.cjs" --root "$C"` -> 4. `bash: node "$X/build-rule-cards.cjs" --root "$C" --check` -> 5. `bash: printf '# Card: Orphan\n' > "$C/.skilled/repo-rules/cards/orphan-rule.md"` -> 6. `bash: node "$X/build-rule-cards.cjs" --root "$C" --check` -> 7. `bash: node "$X/build-rule-cards.cjs" --root "$C"` -> 8. `bash: node "$X/check-repo-rules.cjs" --root "$C"` -> 9. `bash: node "$X/check-repo-rules.cjs"` -> 10. `bash: rm -rf "$C"` | Step 2: `cards=3 written=3 unchanged=0 deleted=0`. Step 3: `written=0 unchanged=3`. Step 4: `RESULT: PASSED (0 card problems)`, exit 0. Step 6: `cards/orphan-rule.md: orphaned`, `RESULT: FAILED (1 card problems)`, exit 1. Step 7: `unchanged=3 deleted=1`. Step 8: `card sync - cards=3 every card matches its rule`, `RESULT: PASSED (7/7 checks)`. Step 9: the same two lines for the live repository | Output and exit status of steps 2 through 9 | PASS if every step prints its expected line with the stated exit code. FAIL if step 3 writes a card, step 6 exits 0, step 7 deletes nothing, or step 8 or step 9 fails card sync | 1. If step 3 writes cards, rendering is not deterministic, so diff a card across the two runs. 2. If step 8 fails rule links rather than card sync, the copy is missing a file a rule links to, so compare step 1 with the rule bodies. 3. If step 9 fails card sync, a rule changed without a rebuild, so run the generator in the live repository and commit the cards with the rule |

### Commands

Run every step in one shell from the repository root, so `$C` and `$X` persist between steps.

1. `bash: C=$(mktemp -d) && X=.skilled/skills/sk-doc/sk-create-repo-rule/scripts && H=.skilled/skills/sk-doc/sk-create-with-human-voice/references && U=.skilled/skills/sk-code/shared/references/universal && mkdir -p "$C/.skilled/repo-rules" "$C/$H" "$C/$U" && cp AGENTS.md "$C/" && cp .skilled/repo-rules/*.md "$C/.skilled/repo-rules/" && cp "$H/hvr-rules.md" "$C/$H/" && cp "$U/evidence-and-proof.md" "$C/$U/"`
2. `bash: node "$X/build-rule-cards.cjs" --root "$C"`
3. `bash: node "$X/build-rule-cards.cjs" --root "$C"`
4. `bash: node "$X/build-rule-cards.cjs" --root "$C" --check`
5. `bash: printf '# Card: Orphan\n' > "$C/.skilled/repo-rules/cards/orphan-rule.md"`
6. `bash: node "$X/build-rule-cards.cjs" --root "$C" --check`
7. `bash: node "$X/build-rule-cards.cjs" --root "$C"`
8. `bash: node "$X/check-repo-rules.cjs" --root "$C"`
9. `bash: node "$X/check-repo-rules.cjs"`
10. `bash: rm -rf "$C"`

### Expected

Step 1 copies `AGENTS.md`, the rule files without their `cards/` folder, and the skill references the rules link to. Without those references, step 8 fails the rule links check with unresolved links, which tests the copy rather than the cards.

Step 2 prints `[rule-cards] cards=3 written=3 unchanged=0 deleted=0 dir=.skilled/repo-rules/cards`. The count is the number of rule files, so it follows the live rule set. Step 3 prints `written=0 unchanged=3 deleted=0`, proving a rerun touches nothing. Step 4 prints `[rule-cards] RESULT: PASSED (0 card problems)` and exits 0.

Step 6 prints `[rule-cards] cards/orphan-rule.md: orphaned` and `[rule-cards] RESULT: FAILED (1 card problems)` and exits 1. The check mode only reports and writes nothing, so the orphan is still present. Step 7, a normal run, prints `unchanged=3 deleted=1`, removing the card no rule backs.

Step 8 prints all seven checks passing, with `7/7 PASS card sync - cards=3 every card matches its rule`, and `RESULT: PASSED (7/7 checks)`. Step 9, on the live repository, prints the same two lines, proving the committed cards match their rules.

### Evidence

Capture the output and exit status of steps 2 through 9. The step 3 line and the step 6 exit status are the central evidence: one proves idempotence, the other proves an orphan cannot pass silently.

### Pass / Fail

- **Pass**: step 2 writes every card, step 3 writes none, step 4 passes, step 6 fails with exit 1 naming the orphan, step 7 deletes exactly one card, and steps 8 and 9 both pass 7 of 7 with cards matching.
- **Fail**: step 3 writes a card, step 6 exits 0, step 7 leaves the orphan, or step 8 or step 9 fails card sync.

### Failure Triage

1. Writes on step 3 mean rendering depends on something other than the rule text, such as directory order or line endings. Diff one card between the two runs.
2. A step 8 failure on rule links means step 1 missed a file a rule links to. A failure on card sync means the generator and the checker render differently, and both use the same `renderCard`, so check for a local edit to either script.
3. A step 9 failure on card sync means a live rule changed without a rebuild. Rebuild the cards and commit them with the rule, never edit a card by hand.
4. `--root` must point at a directory holding a rules directory. Any other root exits 2 with `no .skilled/repo-rules or repo-rules directory found at <root>`.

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
| [`scripts/build-rule-cards.cjs`](../../scripts/build-rule-cards.cjs) | Primary implementation anchor, `renderCard`, `cardDrift` and `writeCards` |
| [`scripts/check-repo-rules.cjs`](../../scripts/check-repo-rules.cjs) | Check 7, card sync |
| [`test_build_rule_cards.py`](../../../scripts/tests/test_build_rule_cards.py) | Byte-identical regeneration, 7 of 7 after generating, card sync drift, and `--check` writing nothing |

---

## 5. SOURCE METADATA

- Group: RULE LOADING EXPERIMENTS
- Playbook ID: RRX-004
- Canonical root source: [`manual-testing-playbook.md`](../manual-testing-playbook.md)
- Feature file path: `rule-loading-experiments/card-generator-sync.md`
