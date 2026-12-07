# Review Iteration 1

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 1 of 3, status `complete`
- Session: `fanout-deepseek-1796345003084-kjg7y1`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimension: **correctness** (D1)
- Focus coverage: this iteration reviewed the operator focus in the correctness dimension. Each concrete claim was read against the code rather than taken from prose: the `enqueue` verb row and its source rule (`run-queue-and-answer.md:43` vs `bots.cjs:396-415`), the secret prompt's read and abort path (`USER-GUIDE.md:2451-2479` vs `bots.cjs:2535,2561,2591`), the `bots ui` build offer and its three refusal lines (`bots.cjs:3186-3250` vs `INSTALL-GUIDE.md:302,314-318`), the drain back-off numbers (`USER-GUIDE.md:970-972` vs `installer.ts:1908,1920-1935`), the approval word lists (`approval-ladder.md:48-55` vs `action-kind.ts:34-51`), and every fenced `bots ...` command line in the eleven scope docs against `parseArgs`. The five code changes the focus names were each traced: change 1 is documented in `USER-GUIDE.md` but missing from the execution packet's verb table (finding 1); changes 2, 3, 4 and 5 are recorded under Confirmed-Clean Surfaces and Edge Cases with the code line each was checked against.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:37-88` — the verb table, its per-verb refusals and the exit-code section
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2448-2482` — the secret section, its store rules and the refusal list
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:960-975` — the drain job and its back-off
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1975-2015,2380-2400` — the queue recipes, the duplicate rule and the source refusals
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/approval-ladder.md:33-57` — the four rungs, the six kinds and their word lists
- `.skilled/skills/system-skilled-bots/SKILL.md:20-45` — the mode table, the verb ownership claims and the workflow check claim
- `.skilled/skills/system-skilled-bots/README.md:17-80` — the surface-to-mode claims and the navigation table
- `.skilled/bin/bots.cjs:34-190` — the `USAGE` contract, option tables and the exit-code line
- `.skilled/bin/bots.cjs:237-262` — `VERB_SPECS`, the per-verb id counts and option sets
- `.skilled/bin/bots.cjs:396-415` — `checkEnqueue`
- `.skilled/bin/bots.cjs:553-620` — `parseArgs` and its verb branches
- `.skilled/bin/bots.cjs:2458-2596` — `secretVerb`, `readSecretValue`, `secretPromptBytes`, `readSecretFromPrompt`, `normalizeSecretValue`
- `.skilled/bin/bots.cjs:3186-3250` — `uiBuildOffer` and `uiVerb`
- `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:19-51` — `ACTION_KINDS` and `ACTION_WORDS`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:179-240,1908-1935` — the label grammar, the throttle constants and `drainBackoffSeconds`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:105-134,230-232` — `DEFAULT_FATIGUE_THRESHOLD` and its validation
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:140-142,535` — `queueFolders` and the quarantine fallback id

## Findings - New

### P0 Findings

None. No doc claim in this iteration contradicts a behavior a reader would rely on to the point of a correctness failure.

### P1 Findings

None.

### P2 Findings

1. **The run-mode verb table shows `bots enqueue --source <name>` as an open value and never names the three source names the CLI now refuses** -- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43` -- The row documents `bots enqueue <id> --source <name> (--event-id <id> | --key <key>)` and says only "Queues one run request. An event sent twice is a duplicate". The parser refuses three source names before the request is built: `chain`, `answer` and `git-commit` each exit 2 with a line naming the producer (`bots.cjs:407-411`). The same `checkEnqueue` also refuses a second positional word with `unexpected argument: <word>` (`bots.cjs:403`), and neither refusal appears in the row or in the file's exit-code section (`run-queue-and-answer.md:77-85`).
    - Finding class: `stale-refusal-contract`
    - Scope proof: the finding cites one scope file (the execution packet's reference) and one out-of-scope code file used only as the contradicting evidence, which is the declared focus rule for doc-vs-code mismatches.
    - Affected surface hints: `bots enqueue`, the execution packet's verb table, `bots.cjs` `checkEnqueue`, and any workflow doc that builds a request with a source name.
    - Case: a script author follows the row and runs `bots enqueue triage --source answer --key item-abc` to queue a resume-shaped request. The CLI exits 2 with `bots: enqueue --source answer is written only by bots answer` and queues nothing, while the USER-GUIDE section that does document the refusal (`USER-GUIDE.md:2394`) is a different file the execution packet does not route to from this row.

2. **The secret prompt's abort keys are undocumented, so a Ctrl+D after typing is recorded and reported as no input** -- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2474` -- The secret section documents two read paths: a prompt with echo off and one piped line. The prompt loop treats byte `0x03` (Ctrl+C) and byte `0x04` (Ctrl+D) as an abort wherever they appear, discards every byte already read, and returns `bots: secret-no-input: <name>` with exit 2 (`bots.cjs:2561-2563`, `bots.cjs:2591`). The refusal list attributes `secret-no-input` to an empty pipe only ("An empty pipe prints `bots: secret-no-input: <name>` and exits 2", `USER-GUIDE.md:2474`), and no scope doc names the abort keys for this prompt; the only Ctrl+C/Ctrl+D lines in the scope set describe the chat loop (`USER-GUIDE.md:788`).
    - Finding class: `missing-documented-refusal`
    - Scope proof: the finding quotes a line of a scope file and the code line that adds behavior the line's own refusal list does not cover; no target file is modified.
    - Affected surface hints: `bots secret set`, the vault prompt, the refusal table in `USER-GUIDE.md` section 9.2 and the `secret-no-input` row a script matches on.
    - Case: an operator runs `bots secret set demo`, types the value at the echo-off prompt, and presses Ctrl+D the way the chat loop accepts it. The prompt aborts, the typed value is gone, and the CLI prints `bots: secret-no-input: demo` with exit 2 -- the same line, and the same exit, the doc reserves for "the pipe was empty", so a reader debugging it looks at the pipe rather than the key they pressed.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2474`, `.skilled/bin/bots.cjs:407`, `.skilled/bin/bots.cjs:2561`.
  - Summary: the doc claims checked this iteration agree with the code except the two recorded findings; the enqueue source rule and the prompt abort are the only two divergences found across the verb table, the secret section, the drain back-off numbers, the approval word lists and the fenced command examples.
- `checklist_evidence` (**core**) -- status `notApplicable`, applicable: false, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/SKILL.md:1` (the review target is a set of doc files, not a spec packet with `checklist.md` or `implementation-summary.md`).
  - Summary: no packet checklist exists for a files target; the protocol is recorded as not applicable this iteration and is re-checked at synthesis against the spec packet that owns this review.

## Integration Evidence

Checked and named because the findings route through them:

- `.skilled/bin/bots.cjs` — the CLI front door: `parseArgs`/`checkEnqueue` own every refusal a doc row can contradict, and `USAGE` is the CLI's own contract text.
- `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts` — the approval ladder's word lists, which `approval-ladder.md:48-55` reproduces.
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` — the throttle and back-off constants that `USER-GUIDE.md:970-972` states.
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` — `DEFAULT_FATIGUE_THRESHOLD`, the default `status-and-inbox.md:82` states.

## Edge Cases

- **Ambiguity: which file owns the enqueue contract.** The hub `SKILL.md:27` assigns `bots enqueue` to the execution mode, whose reference is `run-queue-and-answer.md`. `USER-GUIDE.md:2394` documents the refusals correctly. Chosen interpretation: the packet reference is the contract a mode loads, so its omission is reported even though a second doc is current; the two docs disagree, which is itself the defect for a reader who follows the packet.
- **Change 2, the drained-request id suffix.** `request-queue.ts:535` now strips `.json` from the fallback id (`name.slice(0, -REASON_SUFFIX.length).replace(/\.json$/, '')`). The scope docs describe the quarantined line as `quarantined <identity> <reason> <count> <id,id,...>` (`status-and-inbox.md:62`) and the drain line as `<request-id> quarantined: <reason>` (`USER-GUIDE.md:689`) without claiming a suffix, so no doc contradicts the new behavior. Confirmed clean, not a finding.
- **Change 4, `bots secret list` writes no state.** `secretVerb` handles `list` before `ensureIdentityState` (`bots.cjs:2494-2503`, comment: "The list is a read, so only set and forget make the state folders"). No scope doc claims the list creates the state root; `INSTALL-GUIDE.md:657` lists it among the reads that stay open. Confirmed clean.
- **Change 5, a setup record's job undo needs its id.** `setup-steps.ts:153-176` refuses a record whose known undo kind lacks its field (`UNDO_FIELD_BY_KIND`). The scope docs describe the record only as "holds secret names and never a value" (`USER-GUIDE.md:2655`) and "records the undo" (`INSTALL-GUIDE.md:144`), never its field shape, so there is no doc claim to contradict. Recorded as an edge case rather than a finding: the stricter record shape is undocumented, which is a gap without a contradicted line.
- **Version authority is out of scope for this dimension.** `SKILL.md:16` claims the hub version matches the newest `changelog/` entry and that the hub metadata files carry the same value; `README.md:8` carries `1.0.18.0` while `changelog/` holds only `v1.0.0.0.md`. That is a doc-vs-file cross-reference question, deferred to the traceability iteration rather than reported here.

## Confirmed-Clean Surfaces

- `SKILL.md:44` — "`bots workflow check` runs the same checker and prints only the workflow file lines" matches `bots.cjs:3110-3112` (`WORKFLOW_CHECKER` is `scripts/bot-check.cjs`, and the verb keeps the workflow lines).
- `SKILL.md:39` — `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp` and `intake:<provider>` ids for install, enable, disable and uninstall match `installer.ts:179-199` and the label grammar in `label.ts:34-58`.
- `approval-ladder.md:48-55` — every word in the six kind lists matches `ACTION_WORDS` in `action-kind.ts:34-51` word for word, and the table order matches `ACTION_KINDS` (`action-kind.ts:19`).
- `USER-GUIDE.md:970-972` — the drain throttle of 60 seconds and the back-off of 300 seconds doubling to 3,600 match `DRAIN_THROTTLE_SECONDS` (`installer.ts:1908`) and `drainBackoffSeconds` (`installer.ts:1930-1935`).
- `status-and-inbox.md:82` — `fatigueThreshold` defaulting to 10 matches `DEFAULT_FATIGUE_THRESHOLD` (`repo-config.ts:105`).
- `run-queue-and-answer.md:67` — "a hand-typed `bots run <id> --schedule-index <n>` exits 2" matches `bots.cjs:3367-3368`, which refuses the flag unless the scheduled-fire environment marker is set.
- `schedule-lifecycle.md:56` — `intake-port-taken` naming the holder with exit 4 matches `installer.ts:1189-1192` and `installerRefusal` (`bots.cjs:2649-2652`), which maps every installer refusal but `install-step-failed` to exit 4.
- Every fenced `bots ...` command line in the eleven scope docs was extracted and handed to `parseArgs`; every command line parsed without an error. The only errors reported were prose that happens to sit inside a text fence (`USER-GUIDE.md:1096`, `USER-GUIDE.md:1133`, `ARCHITECTURE.md:421`, `ARCHITECTURE.md:499`, `ARCHITECTURE.md:703`), not commands.

## Ruled Out

- **`ARCHITECTURE.md:439` claiming an empty drain still creates the state folders.** The fast path calls `queueFolders`, which calls `ensureIdentityState` (`request-queue.ts:140-142`), so the folders are made before the early return at `bots.cjs:870`. The claim holds; no finding.
- **`status-and-inbox.md:107` omitting `--bell` from the flags `bots ui` forwards.** `uiVerb` does forward `--bell` (`bots.cjs:3244`), but the doc line is a positive statement about `--mono` and `--ascii` rather than a closed list, and `USAGE` documents `--bell` (`bots.cjs:171-174`). Recorded as wording, not a contradiction, per the focus rule against style findings.
- **`INSTALL-GUIDE.md:302` building without `--locked` while the CLI's own offer uses `--locked`.** The unqualified command still builds the same crate; the guide states the offered command with `--locked` at `:145` and `:316`. Deferred to the maintainability iteration as a consistency question rather than a correctness contradiction.
- **A stale `secret-keychain-unavailable` exit class in the docs.** `SECRET_USAGE_REASONS` (`bots.cjs:235`) still maps that reason to exit 2, but no scope doc prints the reason, so there is no doc line to contradict.

## Next Focus

- Dimension: traceability (D3)
- Focus area: `ARCHITECTURE.md`'s line anchors into `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`, the version-authority claim in `SKILL.md:16` against `README.md` and `changelog/`, and the packet cross-references the five mode tables make
- Reason: iteration 1 covered the behavior claims; the largest unchecked surface is the set of 124 `bots.cjs` line citations in `ARCHITECTURE.md`, which a reader uses to find where behavior lives
- Rotation status: correctness reviewed; security, traceability and maintainability remain
- Blocked/productive carry-forward: productive -- reading an error-line quote against the code line that emits it found both findings, so error lines and refusal lists are the highest-yield pattern
- Required evidence: doc line plus the code line or file that contradicts it, for every finding
- Recovery note: none

Review verdict: PASS
