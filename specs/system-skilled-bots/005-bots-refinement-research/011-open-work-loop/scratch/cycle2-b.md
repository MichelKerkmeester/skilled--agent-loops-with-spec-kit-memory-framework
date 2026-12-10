# Review cycle 2, part B: the two guides and the four mode packets against the code

Scope: `USER-GUIDE.md`, `INSTALL-GUIDE.md`, and the `SKILL.md`, `ROUTER.md`, `README.md` and
`references/` of `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and
`skilled-bot-status`, read against `.skilled/bin/bots.cjs` and
`.skilled/skills/system-skilled-bots/runtime/lib/`.

## Code Review Summary

**Files reviewed**: 21 documents in scope. 11 read end to end (both guides' install sections, the four `SKILL.md`, `bot-definition.md`, `approval-ladder.md`, `messaging-channels.md`, `run-queue-and-answer.md`, `schedule-lifecycle.md`, `status-and-inbox.md`), and `USER-GUIDE.md` read in the sections the findings name plus every command, message and numeric bound it carries. The remaining 10 were swept mechanically only (four `ROUTER.md`, four `README.md`, `terminal-screen.md`, and the parts of `USER-GUIDE.md` no sweep reached).
**Overall assessment**: REQUESTED_CHANGES
**Baseline used**: sk-code (`sk-code-review`), `references/review-core.md` sections 2 to 8
**Surface evidence used**: SKILLED
**Quality gate evidence**: absent
**Advisory score**: 89/100
Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/skill-authoring.md. Overrides: review.todo-tracking replace from hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none

The override row and both checklists are comment and code-shaped, and the resolver marks every
comment check not applicable on these Markdown files, so no row changed a finding here.

## How each claim was verified

Read-only, and nothing in the reviewed tree was changed.

1. Every `bots ...` and `node .skilled/bin/bots.cjs ...` command in all 21 documents (549 spans) was parsed with the CLI's own exported `parseArgs`. After dropping prose mentions and filling placeholders, every remaining documented command parses. No wrong verb, sub-verb or flag name exists in the corpus.
2. Every `bots: <reason>` name in the corpus (91 distinct) was matched against the runtime sources. All 91 exist, including the ones built through `describeRefusal` and the whole-literal ones in `bots.cjs`.
3. Every relative Markdown link across the 21 documents (81) resolves on disk.
4. Every setup, status, activity, inbox, routines, runs, grants, schedule, channel and intake output shape quoted in the guides was compared with its formatter.
5. Numeric bounds and defaults were checked against their constants: `timeoutSeconds` 900/3600, `continue` 1..10, `--expires` 1..24, `drainLanes` 1..8, retention 1000/200/100/200, `fatigueThreshold` 10, `EVENT_TYPES_MAX` 20, field path 1..8 segments, `SKILL_MAX_BYTES` 16,384, `SKILLS_TOTAL_MAX_BYTES` 20,480, `ALIAS_MAX` 32, `AGENTS_MD_MAX_BYTES` 8,192, `WHATSAPP_SECRET_MAX` 48, intake port 1024..65535 and 47800, chain cap 8, `MEMORY_LIMITS.text` 400.
6. The two named leads were reproduced by calling the runtime itself (`parseRepoConfig`, `parseArgs`).

## Findings

### P1 - High

1. `INSTALL-GUIDE.md:134` The setup walk has thirteen steps, not twelve: the `font` step is missing from the step table, both sample outputs and the `--json` document.
   - Case: on macOS with no Nerd Font installed, `bots setup --check` renders `firstRunSteps()` (`.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1131`), which includes `fontStep()` between `screen` and the channel offers (`first-run-setup.ts:1141`). `fontStep.check()` returns `{ state: 'missing', detail: FONT_INSTALL }` on darwin (`first-run-setup.ts:1044`), `firstRunSettled` does not count `missing` as settled (`first-run-setup.ts:439-441`), and `checkExit` therefore returns 1 (`setup-steps.ts:484-486`). A reader who finished every documented step sees a thirteenth row, `font missing: brew install --cask font-jetbrains-mono-nerd-font`, and an exit the guide told them means failure.
   - Sites: `INSTALL-GUIDE.md:98-109` (first sample, 12 rows), `:134` ("The twelve steps"), `:139-146` (table ends at `channel:whatsapp`), `:419-430` (second sample, 12 rows), `:435` ("The twelve rows"), `:451` (the 12-step `--json` document), and `USER-GUIDE.md:2834` ("The steps run in this order: `state`, `config`, `bot`, `checker`, `job:drain`, `commit-trigger`, `tool:cargo`, `screen`, then one question per channel").
   - User impact: the check is the guide's own gate ("**Check:** `bots setup --check` exits 0 once every row reads `done`, `skipped` or `unavailable`", `INSTALL-GUIDE.md:170`), so the guide teaches a passing install as a failing one. Worse, `bots setup` will ask a typed yes for `brew install --cask font-jetbrains-mono-nerd-font` (`first-run-setup.ts:1055`), a host change no page announces: `font` appears nowhere in `INSTALL-GUIDE.md`, and once in `USER-GUIDE.md` (`:1163`, about `--nerd-font`). `bots setup --remove` also leaves that font installed, because the step records `undo: null` (`first-run-setup.ts:1048`, `:1058`), so the §7 list of what a removal leaves behind has no entry for it.
   - Finding class: instance-only
   - Scope proof: `firstRunSteps` returns 9 fixed steps plus `CONFIGURED_CHANNELS.map(...)` (`first-run-setup.ts:1131-1146`), and `fontStep` is step 9 of 9. The four packet documents never mention setup steps, so the drift is confined to these two guides and these six sites.
   - Recommended fix: insert the `font` row into both sample outputs and the JSON between `screen` and `channel:telegram`. Add a table row whose ask is `  brew install --cask font-jetbrains-mono-nerd-font` then `Type yes to run them: `, whose no records `skipped: operator said no to the font install`, and which reads `unavailable: the font is read from the macOS font folders only` off macOS. Change "twelve" to "thirteen" at `:134` and `:435`. Add `font` after `screen` at `USER-GUIDE.md:2834`. Add the font to §7's "what a removal leaves behind".

2. `INSTALL-GUIDE.md:505` The `retention` row gives `seenMarkerDays` a default of `null`, which reads as a value the file may set, but the parser refuses `null` for that key, so a reader who writes the documented default is refused.
   - Case: `bots/config.json` = `{"retention":{"seenMarkerDays":null}}`. `readPositiveIntegerBlock` (`.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:158-171`) rejects it at `repo-config.ts:168` with `retention.seenMarkerDays-invalid: expected a positive integer`, and every verb that reads the config then refuses before dispatch (`bots.cjs:1616-1618` and `:2784-2786`, exit 4). Reproduced by calling the runtime: `seenMarkerDays null -> refused retention.seenMarkerDays-invalid: expected a positive integer`, `seenMarkerDays 30 -> ok`, `retention: {} -> ok` with `seenMarkerDays: null`.
   - User impact: the guide's next paragraph (`INSTALL-GUIDE.md:511`) names exactly this key as the example of a bad value, so the table and the text contradict each other, and the reader who follows the table breaks every run in the repository with a refusal word they were told was the default. `null` is the value of `DEFAULT_RETENTION.seenMarkerDays` (`repo-config.ts:103`), and "keeps every marker" is what an *absent* key yields, not what the file may say.
   - Finding class: instance-only
   - Scope proof: only `INSTALL-GUIDE.md` carries the retention table, and `USER-GUIDE.md` and the four packets name retention without listing keys.
   - Recommended fix: change the Default cell to `absent, which keeps every marker` and add ", and a value set here is a positive whole number of days", so the row matches `:511`.

### P2 - Suggestion

3. `INSTALL-GUIDE.md:505` The same row lists five retention keys and omits `doneRequestsPerIdentity`, which the file accepts.
   - Case: `parseRepoConfig({retention:{doneRequestsPerIdentity:5}})` returns ok with 5 applied, because the key is in `DEFAULT_RETENTION` (`repo-config.ts:102`) and the unknown-key guard only refuses names absent from the defaults (`repo-config.ts:167`). Reproduced: `doneRequestsPerIdentity 5 -> ok retention={...,"doneRequestsPerIdentity":5,"seenMarkerDays":null}`.
   - User impact: a reader bounding queue growth cannot discover the key, and the list reads as exhaustive.
   - Finding class: instance-only
   - Recommended fix: add `doneRequestsPerIdentity` after `closedNeedsYouPerIdentity`, with its default `200`.

4. `.skilled/bin/bots.cjs:35` (the USAGE synopsis) with `USER-GUIDE.md` and the packets: a bare `--` is never documented, and a dash-led value is refused without it.
   - Case: `bots remember "-note: see the log"` fails `bots: unknown option: -note: see the log`, exit 2, because `parseArgs` reads any `-` token as an option (`bots.cjs:634-641`). `bots remember -- "-note: see the log"` parses to `args: ["-note: see the log"]`, which `parseArgs` accepts at `bots.cjs:628-630`. The same holds for `bots answer <item-id> <text>`. An option value that is exactly `-h`, `--help`, `--` or `--<known option>` has no escape at all: `missingValue` (`bots.cjs:342-347`) refuses it even on a free-text option (`FREE_TEXT_OPTIONS`, `bots.cjs:329`), so `bots chat digest --message --help` fails `bots: option --message needs a value` while `--message "the --help flag is broken"` is accepted. All five cases reproduced through `parseArgs`.
   - User impact: the documents present `<text>`, `<fact>` and `<key>` as arbitrary, so a reader whose text starts with a dash meets a usage error no page explains and cannot work around from the docs. The reach is thin, which is why this is P2: the refused option values are the bare tokens, and a sentence of text that merely contains one is accepted.
   - Finding class: class-of-bug
   - Scope proof: `parseArgs` is the only argument reader, so one sentence in USAGE and one in each guide's `answer`/`remember`/`chat` paragraph covers every verb.
   - Recommended fix: add to USAGE's synopsis and to `USER-GUIDE.md` §4's `answer`, `remember` and `chat --message` paragraphs: "a word that starts with `-` is read as an option unless a bare `--` comes before it, and a value that is exactly `-h`, `--help`, `--` or a known option name is refused". Keep the second clause, because no flag escapes it.

5. `skilled-bot-creation/references/bot-definition.md:81` The checker's workflow prefixes are given as `workflow`, `workflow-steps` and `workflow.<reason>`, but `workflow-chain` is a fourth.
   - Case: `WORKFLOW_LINE` matches `workflow|workflow-steps|workflow-chain|workflow\.[a-z-]+` (`.skilled/bin/bots.cjs:3557`), and `USER-GUIDE.md:2571` prints `INFO: workflow-chain: bots/<workflow-id>.workflow.yaml: the drain follows 8 of its 9 steps from <id> and refuses the rest, because the step cap is 8`. `workflow-chain` carries a hyphen, so the documented `workflow.<reason>` shape does not cover it.
   - User impact: a reader who filters `bots workflow check` output from this sentence drops the one line that explains why the rest of a nine-step file never runs.
   - Finding class: instance-only
   - Recommended fix: add `workflow-chain` to that list.

## Positive highlights

The documentation is unusually accurate against the code, and most of the sweep found nothing:

- All 549 documented command spans parse through the CLI's own parser, including the placeholder-filled forms.
- All 91 `bots: <reason>` names exist in the runtime, and every exit-code table matches `EXIT_CODES` and the `SETUP_EXIT` map.
- Every output shape quoted for `bots status`, `activity`, `inbox`, `inbox --json --with`, `routines --json`, `runs`, `grants list`, `channel list --json` (including `windows` and `notApprover`) and `setup --check --json` matches its formatter, column for column and key for key.
- Every numeric bound in finding-less claims checks out, and the nuance that is easy to get wrong (port 1..65535 for `intake listen` against 1024..65535 for `schedule install intake:<provider>`) is stated correctly in both places.

## Removal/Iteration Plan

Nothing to remove. This is a read-only review: no file in the reviewed tree was modified, and no fix was applied.

## Next Steps

1. Fix finding 1 in `INSTALL-GUIDE.md` (six sites) and `USER-GUIDE.md:2834`, and add the font step's `--remove` behaviour to §7.
2. Fix finding 2's Default cell so it stops contradicting `INSTALL-GUIDE.md:511`.
3. Fix finding 3 by adding the sixth retention key.
4. Decide finding 4: either document `--` and the refused option tokens, or accept it as recorded in `cycles.md` cycle 01 and close it with a note.
5. Fix finding 5's prefix list.

Both known leads hold. `seenMarkerDays: null` (finding 2) is the load-bearing one: it is not a wording nit, because the value is refused by the parser that the same page quotes. Finding 4 is real but narrow, and cycle 01 already recorded it as a held observation, so promoting or closing it is the operator's call.

Not checked: `terminal-screen.md` (855 lines of key, glyph, pane and geometry claims) and the four `ROUTER.md` files and four packet `README.md` files were swept for commands, broken links and message names only, not read. The Rust crate (`runtime/bots-tui`) was not read, so no screen claim was confirmed or refuted. `bots ui --download`'s network and attestation path was not exercised. `USER-GUIDE.md` sections 3, 5, 6, 8 and 9 were checked through the sweeps and the bounds list above, not read line by line.

Review status: REQUESTED_CHANGES
