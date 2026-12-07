# Voice

The voice check is `hvr_scan.py`, which reports hard blockers and mechanical deductions, plus one Fable medium judgment pass per guide. The verdict is the judgment pass's.

## Round 1

| Guide | Lines | Hard blockers | Deductions | Verdict |
|-------|-------|---------------|------------|---------|
| INSTALL-GUIDE.md | 413 | 0 | 4 | revise |
| USER-GUIDE.md | 1686 | 0 | 23 | revise |

### Round 1 voice findings: INSTALL-GUIDE.md

- L3, L42, L48-49: the description promises "then add the terminal screen, schedules and messaging clients, with a check after every step", but section 3 has no schedule step and no channel step; section 7 then uninstalls a schedule, a channel link and a secret the guide never set up: fix: add `### 3.7 Add a schedule or a messaging client (optional)` with one line each pointing at the USER-GUIDE.md sections that hold `bots schedule install`, `bots channel link` and `bots secret set`; or change the description to `Install the skilled bots runtime, prove it with a first bot and build the terminal screen, with a check after every step.` and open section 7 with `Skip any step for a part you never set up.`
- L397: the "What you see" cell quotes a cut-off line from `--help`, which nobody sees as an error: fix: `\`bots: <id> run <run-id> failed: recursion-guard-<layer> (class hub)\`, exit 3` (line shape from bots.cjs:2027 and executor-audit.ts:60-65; not captured in a transcript).
- L197: the `failed` and `refused before dispatch` outcomes are named with no fix beside them: fix: append `Section 8 lists each refusal with its fix.`
- L109 (optional): "both commands end with `found 0 vulnerabilities`" while the shown block ends with the `npm warn install-scripts` lines: fix: `**Check:** both commands print \`found 0 vulnerabilities\` and exit 0.`
- L47 (optional): "needs-you item" is used four times before anything says what it is: fix: `a live screen over the same reads that can also answer a needs-you item, a question a run parked for you`
- L290 (optional): one paragraph carries the tree lookup, two refusal lines, their fix and `runner-unresolved`: fix: break before `A tree whose runtime has no installed packages` so each error sits with its own fix.
- L15, L265 (optional): the scanner's four soft deductions ("get" once, "do" three times), ceiling 96/100, exit 0: fix: none needed; L15 could read `Copy and paste this prompt to your AI assistant for setup help:`
- Reader judgment: the guide is task-led and reaches a working first run in five short steps. Every bash block has its output, and all match the transcripts except L189. It carries no spec ids, `specs/` paths or phase talk.

### Round 1 voice findings: USER-GUIDE.md

- hvr_scan: exit 0, 0 hard blockers, mechanical ceiling 77/100 (-23). The soft hits are `do` x9, `get` x6, `put` x3, `good` x2, `take` x2, `make` x1 and 181 `, and` review candidates: optional.
- L36-37: the overview table sends "memory, skills and secrets" to section 8 and "loops" to section 9, but the headings are 8. LOOPS AND WORKFLOWS (L1114) and 9. MEMORY, SKILLS AND SECRETS (L1474): fix: `| chain bots into a loop or a workflow | 8. LOOPS AND WORKFLOWS |` then `| give a bot memory, skills and secrets | 9. MEMORY, SKILLS AND SECRETS |`
- L1463: `env SKILLED_BOT_RUN_ID=demo bots enqueue ...` does not paste under the guide's own alias (L19), because a shell expands an alias only in command position and `env` then looks for a `bots` program. The transcript ran a shell function instead: fix: `SKILLED_BOT_RUN_ID=demo bots enqueue writer --source pipeline --key x`
- L1458 and L1470: the recipe tells the reader to put the chain in "your script", where the alias does not exist: fix: add "In a script, write `node .skilled/bin/bots.cjs` in place of `bots`, because a shell alias does not reach a script."
- L1630: "the worktree reaper, which section 3.2 gives in full": section 3.2 (L238) only points at README.md: fix: "reclaim the kept tree with `.skilled/bin/worktree-reaper.sh --numbered`, which README.md describes"
- L1395: the row shows `post	kind` as if fixed, but both columns come from the words of the proposed fact (runner.ts:1715-1716). The transcript's fact held "release": fix: add "The kind and rung columns are read from the fact's own words, so yours may read `other` and `bot`."
- L444, L468, L1321, L1373, L1562-1563: `<item-id>` and `<run-id>` sit inside bash blocks, where `<` is a redirect, so a literal paste fails: fix (optional): add once at L441 "Replace `<item-id>` with the id the inbox printed."
- L1276: "the id of the request already waiting": the seen marker outlives the run, so a duplicate is also reported after the first request ran: fix (optional): "the id of the request already sent"
- L1141: `enabled`, `spec_folder` and `version` are listed among the sixteen keys but section 3 never explains them: fix (optional): add one line each to section 3.7.
- L247-260 and L289-296: section 3 shows each refusal line but often not the change that clears it: fix (optional): end each with the fix, for example "Change `sandbox` to one of the three."
- L278 with L1548-1557, L286 with L1517, L430-439 with L1341, L553-566 with L1191-1205: skills caps, the secret environment name, the inbox columns and the install step table are each explained or printed twice: fix (optional): keep the first and point to it from the second.
- L481-488: the usage text is quoted and then restated sentence for sentence: fix (optional): drop the paragraph at L488 down to its last sentence.
- L994, L1013, L1032, L1053: "Documented, not run here." is authoring talk: fix (optional): "These commands need a provider account and were not run for this guide."
- Navigation: the five recipes carry no section number and are missing from the overview table, and the 48-row troubleshooting table has no grouping: fix (optional): number them 8.2 to 8.6, add a line under L37, and split section 10 into runs, channels and secrets.
- Missing surface: the guide never names the `/bots:author`, `/bots:run`, `/bots:schedule` and `/bots:status` commands: fix (optional): one line in section 12.
- Reader judgment: task-led, yes. A working bot within the first screen, yes: section 2 starts at L42 and reaches `bots run` at L100. Product voice held: no spec ids, `specs/` paths or phase talk found.

## Round 2

| Guide | Lines | Hard blockers | Deductions | Verdict |
|-------|-------|---------------|------------|---------|
| INSTALL-GUIDE.md | 426 | 0 | 4 | publish |
| USER-GUIDE.md | 1713 | 0 | 25 | publish |

### Round 2 voice findings: INSTALL-GUIDE.md

- 3.7, first line (optional): "Two more parts are optional and each one has its own guide" is followed by three bullets that all point at one guide: fix: `Two more parts are optional, and USER-GUIDE.md holds the steps for each.`
- 3.7 (optional): the three links all open the top of USER-GUIDE.md, so the reader has to find sections 5, 7 and 9 by hand: fix: link each to its heading anchor if the renderer supports them.
- Section 8, recursion row (optional): the fix covers the common case only: fix: append "If the layer is `lineage`, `stack` or `env`, the run was started by another bot run or dispatched session, so start it from your own shell." Check that against the guard before using it. I did not verify what clears those three layers.
- Scanner: 0 hard blockers, 4 soft deductions ("get" once, "do" three times), ceiling 96/100, exit 0. No spec ids, `specs/` paths or phase talk.

### Round 2 voice findings: USER-GUIDE.md

- hvr_scan: exit 0, 0 hard blockers, mechanical ceiling 75/100 (-25, was 77). `do` rose from x9 to x11, and the other soft hits are unchanged: optional.
- L509-513: the 4.4 output block now shows the audit line but not `· digest · working…`, which prints before it (user-u12.txt, and the Recipe 4 block at L1395-1400 shows both): fix (optional): add `· digest · working…` as the first line of the block.
- L1483 and L1495: the sentence "In a script, write `node .skilled/bin/bots.cjs` in place of `bots`, because a shell alias does not reach a script." appears twice within twelve lines: fix (optional): delete it from L1495.
- L1288: "the id of the request already waiting": the duplicate is also reported after the first request ran: fix (optional): "the id of the request already sent"
- Still open from round 1, all optional: the three keys never explained (`enabled`, `spec_folder`, `version`), refusal lines in section 3 with no fix beside them, the repeated explanations (skills caps, secret environment name, inbox columns, install step table), the restated usage text in 4.3 and the ungrouped troubleshooting table.

The optional items are deferred to the next guide refresh. Neither guide was changed after round 2.
