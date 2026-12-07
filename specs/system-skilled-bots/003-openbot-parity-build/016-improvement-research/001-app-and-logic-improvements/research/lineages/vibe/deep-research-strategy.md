---
title: Deep Research Strategy - vibe lineage
description: Runtime strategy file for the vibe fan-out lineage of the app-and-logic-improvements research run.
trigger_phrases:
  - "deep research strategy"
  - "app and logic improvements research"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - vibe lineage

## 1. OVERVIEW

### Purpose

Persistent brain for this fan-out lineage. Records what to investigate, what worked, what failed, and where to focus next. Read at every iteration.

### Usage

- **Init:** populated with Topic, Key Questions, Known Context, and Research Boundaries from config.
- **Per iteration:** the leaf reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration.

### Question Injection Surface

Use `research/lineages/vibe/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with `id`, `text`, `source`, `origin`, `injectedAtIteration` and `promotedQuestionId`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

---

## 2. TOPIC
Find further app UI, UX and general skilled-bots logic improvement opportunities after the OpenBot parity build, covering the bots-tui terminal screen, the bots CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels. Read three sources. First, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main, for gaps still open after the build. Second, web search on comparable bot, agent-scheduler and terminal UI tools. Third, the run results in specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch and the review findings in specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review, for friction the operator met. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids IO-01 upward in rank order of value against cost, Value as High, Medium or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point?
- [x] Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer?
- [x] Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first?
- [x] What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose?
- [x] How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No desktop app, no research skip list, no browser computer per bot (frozen parent decisions D1 to D6).
- No recommendation may let a bot start, queue, schedule or answer another bot.
- No product file is changed by this research; findings only.

---

## 5. STOP CONDITIONS
- Iteration cap reached: 10 iterations (config.stopPolicy = max-iterations).
- Three trailing failed iterations.
- Max duration reached: 120 minutes from config.createdAt.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Which bots CLI verbs, messages, exit codes and help texts caused operator friction in the 013 manual test runs and the 015 review findings, and what is the smallest change that removes each friction point?
- Where do the skilled bots approvals, needs-you items and activity feed still fall short of OpenBot approvals and activity, and which runtime logic changes would make an approval faster and safer to answer?
- Which gaps remain between OpenBot memory and automatic learning and the skilled bots memory, skills and skill proposal logic, and which improvements would a small team notice first?
- What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose?
- How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the 013 failure ledger before the CLI source turned the source read into a targeted check of five named surfaces, so each finding landed on a line that the operator had actually exercised. (iteration 1)
- reading OpenBot's approvals document first gave a four-rung and four-scope yardstick, so each skilled bots gap landed as a named missing rung or scope rather than a vague shortfall. (iteration 2)
- reading OpenBot's review surface before the skilled bots modules made the provenance and batch-control gaps visible as missing fields and missing verbs rather than as vague differences. (iteration 3)
- counting the error sites and the distinct prefixes turned a vague "errors are prose" observation into a measurable consolidation task, and the web sources supplied the target shape. (iteration 4)
- reading the one refusal in the same block that already names its fix gave a concrete in-repo template, so the recommendation is a copy of an existing pattern rather than a new convention. (iteration 5)
- reading the verb before the crate made the contract visible as a version-string handshake plus a flag translation, which is a much smaller surface than the crate's ten thousand lines suggest. (iteration 6)
- reading the state interface before the verb made the missing last-run field obvious, and the verb then showed exactly what it costs — a per-bot streak recomputation. (iteration 7)
- reading the stored answer shape before the answer function settled the question in one step, because the surface is absent from the interface and no amount of reading the call sites could add it back. (iteration 8)
- reading the record's interfaces in full before any verb made the omissions visible as absences in a closed list, which is stronger evidence than a search that finds nothing. (iteration 9)
- reading the screen's view modules as a set made the contrast with the CLI a single comparison rather than ten separate observations, because every pane carries its own empty-state constant. (iteration 10)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the 015 registry's P2 rows carry no claim text, so the registry alone could not rank CLI friction; the fix ledger had to carry that role. (iteration 1)
- the activity feed has no staleness field at all, so the triage finding had to rest on the group vocabulary rather than on a missing computation. (iteration 2)
- the memory module has no eviction path at all, so the cap finding had to rest on the refusal rule rather than on a missing computation. (iteration 3)
- the exit-code finding overlaps iteration 1's, so it was kept only as the mapping half of the envelope question rather than as a new discovery. (iteration 4)
- the CLI has no config verb at all, so the persistence half of the question had to be answered from the repo config shape and the web precedents rather than from an existing command. (iteration 5)
- the crate has no cache or debounce, so the refresh-cost finding had to rest on the worker's job model rather than on a measured latency. (iteration 6)
- the missed-run question could only be answered by absence, so the finding rests on the state shape rather than on a line that says no. (iteration 7)
- the first web query returned an empty result set because the search tool returns a keyed map rather than a list, so the shape had to be inspected before the snippets could be read. (iteration 8)
- iteration 8's non-approver claim survived because the USAGE text was read before the implementation; re-reading the implementation this iteration caught it, so the lesson is to read the implementation before the help text. (iteration 9)
- the screen could not be observed running because the binary is not built here, so the findings rest on source and the limitation is recorded rather than glossed. (iteration 10)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it.

### Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order.

### Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract.

### Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes.

### Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design.

### Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb.

### Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend.

### Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records.

### Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index.

### Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder.

### Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration.

### Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one.

### Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard.

### Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb.

### Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary.

### Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead.

### Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field.

### Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field.

### Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity.

### Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix.

### Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it.

### Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation.

### Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep.

### Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding.

### Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line.

### Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own.

### Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding.

### Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap.

### Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix.

### Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Reading the 015 review report for CLI friction as a primary source: the report's CLI mentions are P2 notes on already-fixed rows, so the fix ledger and the 013 transcripts carried the evidence instead. (iteration 1)
- Searching the 015 registry for a CLI-specific finding class: the registry stores `file` and `severity` but no claim text for the P2 rows, so it cannot be used to rank CLI friction on its own. (iteration 1)
- Treating the `checker-failed` naming mismatch as an open opportunity: the fix ledger shows it landed, so it was demoted to a confirmation finding. (iteration 1)
- Reading the activity feed as a triage surface: it groups by state only, so it cannot rank by staleness without a new field. (iteration 2)
- Searching `needs-you.ts` for an expiry notification path: none exists, so the silent-expiry finding stands on the absence of a writer rather than on a specific line. (iteration 2)
- Treating the missing rungs 2 to 4 as a defect: the module's own header states they are unimplemented because no store supplies them, so the opportunity is to add the store, not to fix a bug. (iteration 2)
- Looking for a cross-run analysis entry point in `skill-proposal.ts`: every exported function takes one `runId`, so no cross-run path exists to extend. (iteration 3)
- Reading the memory block label as a gap: the block is explicitly labelled untrusted data that cannot change a run's posture, which is stronger than OpenBot's equivalent and is a strength to keep. (iteration 3)
- Treating the memory cap as a defect: the module states the refusal is deliberate, so the opportunity is an eviction or promotion policy, not a larger cap. (iteration 3)
- Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract. (iteration 4)
- Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes. (iteration 4)
- Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one. (iteration 4)
- Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order. (iteration 5)
- Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration. (iteration 5)
- Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard. (iteration 5)
- Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design. (iteration 6)
- Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding. (iteration 6)
- Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix. (iteration 6)
- Adding a missed-run catch-up that fires the skipped runs: that would let a bot start work on its own schedule, which the parent goal's frozen decision forbids, so the opportunity is to report the miss rather than to replay it. (iteration 7)
- Looking for a last-run field in the routine state: the state file has no time field other than the three event stamps, so the last-run time has to come from the run records. (iteration 7)
- Reading the fatigue threshold as a defect: the 013 run confirms it fires as designed, so the opportunity is configurability and a better question, not a fix. (iteration 7)
- Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index. (iteration 8)
- Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it. (iteration 8)
- Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation. (iteration 8)
- Looking for a verb that lists run records: the USAGE block has no such verb, and `status` and `activity` both read the derived index rather than the records folder. (iteration 9)
- Reading `--unregister` as a delete: the printed line is explicit that nothing was deleted, so the opportunity is a count of hidden rows, not a change to the verb. (iteration 9)
- Reading the absent `endedAt` as a data-loss bug: `dispatchedAt` plus `elapsedMinutes` reconstructs the end well enough for a single run, so the opportunity is a printed duration rather than a new stored field. (iteration 9)
- Looking for a CLI equivalent of the screen's empty-state teaching: no verb prints a second explanatory line, so the gap is uniform across the CLI rather than local to one verb. (iteration 10)
- Reading the `ui-not-built` refusal as a defect: shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command and a fallback, not a bundled binary. (iteration 10)
- Reading the banner's hand-rolled pluralisation as a bug: two cases plus an early return is correct for a count that is never negative, so it is recorded as a shape note rather than an opportunity. (iteration 10)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
resource-map.md not present; skipping coverage gate

### Bounded Context Snapshot

- Source pointers: `.skilled/crates/bots-tui`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/`, `specs/system-skilled-bots/context/OpenBot-main`.
- Reuse candidates: the 013 manual-testing scratch runs and the 015 deep-review findings registry.
- Integration points: bots-tui screens, bots CLI verbs, runtime lib modules for approvals, routines, memory, skills, conversations and channels.
- Constraints and risks: read-only on the product; frozen decisions D1 to D6; no bot-to-bot start, queue, schedule or answer.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/lineages/vibe/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-11-29T16:23:21.568Z
