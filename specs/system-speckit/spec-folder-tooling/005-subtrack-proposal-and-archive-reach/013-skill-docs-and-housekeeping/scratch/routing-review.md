# Review of the phase 009 routing change

Verdict: ACCEPT. Routing is not changed by this phase.

Reviewer: Fable 5.2 at high effort through claude2, read-only (plan mode, review agent), on operator decision Q025. The brief, the diff and the advisor runs it was given are reproduced below. The orchestrator checked five of its citations against the tree (listed at the end).

## Advisor runs on the current tree (top skill first)

Run with `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"..."}' --format json` from the worktree root. The first three are the archive-search and sub-track prompts the requirement names. The fourth is a review prompt kept as a control.

```text
### PROMPT: quote a phrase from archived spec packets about ledger reconciliation
[{"skill":"system-spec-kit","confidence":0.82,"score":0.369541,"uncertainty":0.12}]
### PROMPT: search the archived spec packets for where the trigger index rebuild was decided
[{"skill":"system-spec-kit","confidence":0.95,"score":0.806537,"uncertainty":0.12}]
### PROMPT: propose a sub-track grouping for the flat system-speckit track
[{"skill":"system-spec-kit","confidence":0.82,"score":0.477417,"uncertainty":0.18}]
### PROMPT: review the findings in the deep review report for packet 005
[{"skill":"system-deep-loop","confidence":0.9428,"score":0.786663,"uncertainty":0.12},{"skill":"system-spec-kit","confidence":0.82,"score":0.488313,"uncertainty":0.22},{"skill":"sk-code","confidence":0.8486,"score":0.611396,"uncertainty":0.12}]
```

Top skills: system-spec-kit (0.82), system-spec-kit (0.95), system-spec-kit (0.82); control: system-deep-loop (0.94).

## Diff of 0701a31ae5 outside specs/

```diff
commit 0701a31ae5d402745c8888c22ba2c3ebcda28bfa
Author: Michel Kerkmeester <82775228+MichelKerkmeester@users.noreply.github.com>
Date:   Sat Nov 14 09:41:36 2026 +0100

    fix(system-skill-advisor): stop the archive search signal scoring on review prompts
    
    The system-spec-kit signal "find a phrase in archived spec packets" matched
    "findings", which the advisor adds to every prompt that says review, so a
    review prompt with no archive content was won by spec-kit on that match.
    The signal now reads "quote a phrase in archived spec packets": no word in
    it sits inside findings or research, and it uses none of find, search or
    locate. The spec-kit score for that review prompt now equals its score with
    the signal removed, and an archive lookup prompt still routes to spec-kit.
    
    The skill graph is recompiled with its writer. The scorer baseline is
    recaptured with its writer: full corpus top-1 goes from 161 to 160, the one
    row being that review prompt, whose earlier win was the accidental match.
    
    Spec: system-speckit/spec-folder-tooling/005-subtrack-proposal-and-archive-reach/009-proposal-search-and-routing
    Commit-Id: 0014000

diff --git a/.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/scorer-eval-baseline.json b/.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/scorer-eval-baseline.json
index 4a9784ba6f..45c90381bc 100644
--- a/.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/scorer-eval-baseline.json
+++ b/.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/scorer-eval-baseline.json
@@ -1,7 +1,7 @@
 {
   "schemaVersion": 1,
   "capturedAt": "2026-10-11",
-  "capturedAtSha": "edf921316c",
+  "capturedAtSha": "a30d7c01e8",
   "corpusSha256": "sha256:4146b002802d010e4d9d3ddf4c07b0738e59a55fab590b2c51e1ed3d4da1e115",
   "holdoutSha256": "sha256:e8c637d3f59fbba18521c78bc238c5c86dc60d9f8b40c2c921c42ac49766a4cf",
   "ambiguitySha256": "sha256:62423738cab74cf499d98f2e835e8e78c25e2b57e3c1b6994d8a2bd0bfb88491",
@@ -12,9 +12,9 @@
   },
   "metrics": {
     "full_corpus_top1": {
-      "correct": 161,
+      "correct": 160,
       "total": 195,
-      "accuracy": 0.8256
+      "accuracy": 0.8205
     },
     "unknown_count": {
       "value": 13
diff --git a/.skilled/skills/system-spec-kit/graph-metadata.json b/.skilled/skills/system-spec-kit/graph-metadata.json
index 343d02b3ef..36d214709d 100644
--- a/.skilled/skills/system-spec-kit/graph-metadata.json
+++ b/.skilled/skills/system-spec-kit/graph-metadata.json
@@ -108,7 +108,7 @@
     "renumber a spec packet",
     "validate the archived spec packets",
     "packets under z_archive",
-    "find a phrase in archived spec packets"
+    "quote a phrase in archived spec packets"
   ],
   "derived": {
     "trigger_phrases": [
```

## Reviewer brief

```text
ROLE: You are an independent reviewer of one skill-advisor routing change. Nobody has judged it yet.

REPOSITORY ROOT: /Users/michelkerkmeester/worktrees/public/378-relocate-restore-fixes. Read files there.
GATE 3 IS PRE-RESOLVED. You are read-only and write nothing, so ask no documentation question. Nobody is at a prompt.

THE CHANGE: commit 0701a31ae5. Its message and full diff outside specs/ are in /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/71bf64cd-38aa-49d3-90c7-925ac95b4fa9/scratchpad/routing-diff.txt. It edits one system-spec-kit routing signal in .skilled/skills/system-spec-kit/graph-metadata.json ("find a phrase in archived spec packets" became "quote a phrase in archived spec packets"), recompiles skill-graph.json, and recaptures scorer-eval-baseline.json with full-corpus top-1 going from 161 to 160.

ADVISOR RUNS on the current tree, top skill first, are in /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/71bf64cd-38aa-49d3-90c7-925ac95b4fa9/scratchpad/advisor-runs.txt.

ACCEPTED ALREADY, do not reopen: decision Q014 accepts that sub-track requests naming a skill track keep routing to that skill.

ANSWER THESE, each with file:line citations:
1. Does an archive-search prompt still route to system-spec-kit after the change? Use the advisor runs and the signal text.
2. Was the old match on "findings" really the cause of the review-prompt win, and is it gone?
3. Is the 161 to 160 baseline change only that one review-prompt row? Check the baseline diff.
4. Does the new wording risk stealing or losing any other prompt family? Name one concrete prompt if so.

RETURN: a verdict line, ACCEPT or DEFECT, then one short paragraph per question. For a DEFECT, name the file, the line and the smallest fix.
```

## Reviewer return

**Verdict: ACCEPT** — all four claims in the commit hold; one non-blocking P2 on the new word "quote".

Paths below are relative to `.skilled/skills/`; `RA` is `system-skill-advisor/runtime/scripts/routing-accuracy`. I replayed the scorer in memory with the old signal, the new signal and no signal, under the baseline's own regime (filesystem projection, pinned date 2026-10-11).

**1. Archive-search prompts still route to system-spec-kit.** The live runs show the search prompt at 0.95 and the "quote a phrase" prompt at 0.82, both system-spec-kit (`advisor-runs.txt:3-4`, `:1-2`). In my replay, four archive-lookup phrasings also stay on system-spec-kit, including the literal old phrase "find a phrase in archived spec packets". The route does not come from the new signal (`system-spec-kit/graph-metadata.json:111`): each of these prompts scores the same with that line deleted. Its neighbours at `:109-110` and the shared words carry it. The literal old phrase drops from 0.8145 to 0.3865 fused score but stays top-1.

**2. Yes, "findings" was the cause, and it is gone.**
- **Mechanism:** the lexical lane expands "review" to "findings" (`system-skill-advisor/runtime/lib/scorer/lanes/lexical.ts:18`, `:50-52`). A prompt word of four or more letters that contains a skill word earns a 0.45 partial hit (`system-skill-advisor/runtime/lib/scorer/text.ts:136-137`), and "findings" contains "find".
- **Sole source:** the old signal was the only place "find" appeared in system-spec-kit's lexical words. That set now holds "quote" and no "find".
- **Effect on the review prompt:** system-spec-kit's lexical score goes 0.625 → 0.58 and its fused score 0.5886 → 0.576, both equal to the no-signal values. The 0.045 gap is exactly one 0.45 partial hit over ten prompt words.

**3. Yes, exactly one row, though the baseline diff alone cannot show it.** The diff changes only `capturedAtSha` and `full_corpus_top1` 161 → 160 (`RA/scorer-eval-baseline.json:4`, `:15-17`); it carries no row ids. The replay names the row:
- **The row:** `rr-iter3-135` (`RA/labeled-prompts.jsonl:130`), "Review the routing packet and create a follow-up task list only if the evidence is weak." Gold is system-spec-kit; it went from system-spec-kit to sk-code.
- **Why the review bucket did not move:** the row is in `mixed_ambiguous`, and the review bucket counts only `true_read_only` rows (`RA/capture-scorer-eval-baseline.mjs:197`).
- **Other sets:** holdout stays 50/66 and ambiguity 21/24. The command and doctor corpora show no top-3 change across 254 rows.
- **Reproducibility:** recomputing the baseline at HEAD without writing matches the committed file apart from the sha.
- **Context:** the earlier recapture `4cfcc62fc9` moved 160 → 161 when the archive signals landed, so this returns to the prior number. The row is still labelled system-spec-kit, so it now counts as a real miss, as it did before those signals existed.

**4. Nothing is lost; one narrow steal exists (P2).**
- **Losing:** no corpus row and no archive, find, search or locate probe changes top-1 between the new signal and no signal.
- **Stealing:** "quote" is now a system-spec-kit lexical word, so any prompt containing quote, quotes or quoted adds a little to its score. Concrete prompt: "Build a tiny script that counts how many prompts mention `/speckit:resume` and quote the exact line" routes to system-spec-kit; with the signal deleted, or with "cite" instead of "quote", it routes to sk-code. The base row's gold is sk-code (`RA/labeled-prompts.jsonl:65`).
- **How often:** appending a "quote" clause to all 285 labelled, holdout and ambiguity rows flipped at most 4 per suffix. That one was the only wrong steal I saw; the others shown moved between system-spec-kit and its own save command. Six unrelated quote prompts, such as "fix the smart quotes in the README", kept their top skill.
- **Why P2:** the prompt is constructed and already names a spec-kit command, and no labelled row regresses.
- **Optional fix:** delete `system-spec-kit/graph-metadata.json:111` and recompile. Top-1 on all 285 rows is identical with the line gone, so it currently earns nothing except on prompts that say "quote". I did not recompute the other baseline metrics for that variant.

Not checked: the live advisor path beyond the four supplied runs; the sk-code review-mode load and resolver step (skipped for this narrow routing question); the commit's `specs/` changes. My replays created empty temp directories under `$TMPDIR` and wrote nothing in the repository. The working tree also has uncommitted doc edits from another session, none in the scored inputs.

Review status: APPROVED

## Orchestrator checks of the review

- `system-spec-kit/graph-metadata.json:111` holds `"quote a phrase in archived spec packets"`, the signal under review.
- `system-skill-advisor/runtime/lib/scorer/lanes/lexical.ts:18` maps `review` to `findings`, and `:50-52` adds each synonym to the prompt words.
- `system-skill-advisor/runtime/lib/scorer/text.ts:136-137` gives a 0.45 partial hit when a prompt word of four or more letters contains a skill word.
- `routing-accuracy/labeled-prompts.jsonl:130` is `rr-iter3-135`, the review prompt the reviewer names, in the `mixed_ambiguous` bucket.
- The four advisor runs above were made by the orchestrator, not the reviewer.

## Decision

The change is accepted as shipped. The reviewer's P2, that the word "quote" can pull a constructed prompt toward system-spec-kit, is recorded and not fixed here: the verdict is ACCEPT, no labelled row regresses, and removing the signal is a routing change the operator has not asked for. B8 stays an accepted miss under decision Q014.
