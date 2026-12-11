---
title: "Combined synthesis: bots refinement research"
description: "One ranked and deduplicated build list for system-skilled-bots, merged from three deep-research runs of 40 iterations, with every top-band citation re-opened against the code at df6c66b8245."
trigger_phrases:
  - "bots refinement combined synthesis"
  - "skilled bots combined research"
  - "bots refinement build list"
  - "bots refinement change sets"
importance_tier: "normal"
contextType: "research"
---

# Bots Refinement Research: Combined Synthesis

One build list from three deep-research runs on `system-skilled-bots`: 40 iterations, 26 source recommendations and 22 source observations, merged, re-ranked and checked against the code all three runs read at `df6c66b8245`.

---

## 1. Executive Summary

**Yes, the skill needs refining, at its seams and nowhere else.** No finding across the three runs calls for a redesign. The queue of files and renames, the one retry policy the four transports share, launchd and systemd parity, the at-most-once seen marker and the four-mode hub all held. Every lock, new mode, new layer and per-transport policy proposed in 40 iterations was ruled out on evidence, and this synthesis found no reason to reopen one.

The defects sit where two parts read one outcome differently. Twenty combined recommendations pass the five-part bar: 8 in band 1, 4 in band 2 and 8 in band 3. The work falls in four places:

- **The chat send path between the CLI and the screen.** `bots chat` exits 1 for a line that is still queued, so the screen offers a resend that queues it again (C1). A send that fails while another conversation is shown arms the wrong key or loses the line (C6). The answer panel drops typed text on Esc (C4).
- **Unattended notices.** A bot that trips the fatigue stop goes quiet on its failure channel (C2). A failed commit trigger leaves no trace (C5). A failing intake job never shows in `bots status` (C7).
- **The `/bots:run` and `/bots:schedule` assets,** which copy the CLI grammar by hand. They turn "forget X" into a new fact (C3), hide the CLI output on success (C8), report a healthy drain as a failure (C9) and cannot record a standing grant (C10).
- **Small screen cues and doc drift,** all in band 3.

C1 ranks first, and it is more likely than run 1 framed it. Run 1 described a rare race with a background drain. The code also holds an ordinary path: with the drain job installed, a user who keeps chatting with a busy bot gets exit 1 on every further line while the drain job runs the first one, and each resend the screen offers queues another copy.

Four source conclusions change here:

- **R17's fix (C7) would not fire on R17's own failure.** An install check reads only install drift, so a job that is loaded and refusing every restart reads `ok`. The corrected fix reads launchd's last exit code, which `bots status` already reads for bot rows.
- **R6's history citation (C5) names a different held item,** and the hook's silence is documented in two lines that the fix must now change.
- **The `VERB_SPECS` comparator catches three items, not seven.** Checked in both directions it catches C3, C10 and C18. Checked forward only, as run 1 described it, it catches none of the open items.
- **R13 and R24 fail part 1 of the bar** and drop to observations: the information each says is missing is already on screen.

This synthesis re-opened all 48 source citations behind the top 8 items. 47 still say what the sources claim, none drifted out of its range and 1 fails (R6's history line). Separately, one smallest change, R17's, fails against its own failure. Section 10 holds the table.

---

## 2. Sources and Method

### Sources

| Run | File | Iterations | Executors | Verification inside the run |
|---|---|---|---|---|
| Run 1 | `research/research.md` | 30 | Luna `gpt-6-luna` max fast (12), OpenCode DeepSeek V4.1 Flash max (9), Vibe DeepSeek Flash (9) | The orchestrator re-opened every top-tier item (its section 18) |
| Run 2 | `001-opus-followup/research/research.md` | 5 | `cli-claude-code` with `claude-opus-5-5`, medium | The orchestrator re-opened every verdict that changed the list (its section 18) |
| Run 3 | `002-tui-ux-followup/research/research.md` | 5 | `cli-claude-code` with `claude-opus-5-5`, medium | The orchestrator re-opened every recommendation and corrected R25 (its section 18) |

All three runs read origin/main `df6c66b8245`. So did this synthesis: the worktree's HEAD is `df6c66b8245`, and `git diff --stat HEAD -- .skilled` prints nothing, so every line number here is measured against the code the runs read.

### Method

1. Read the three syntheses, the packet spec and the five-part bar in `../scratch/research-plan.md` section 6.
2. Re-opened every citation behind every source recommendation, in all three bands. Traced four paths past where the sources stopped: the chat line held behind another drain (C1), the intake install check (C7), the hook's documented silence (C5) and the refusal window on another bot (C6).
3. Applied the five-part bar again. R13 and R24 failed part 1 and became observations. R17's smallest change failed against its own failure and was corrected.
4. Merged two items when they were the same defect, when one fix extended or superseded the other on the same failure or when they needed the same change on sibling files. Defects that sit side by side but fix independently share a change set, not an item.
5. Ranked by severity to a user or an unattended run, then likelihood on an ordinary or unattended path, then change size. The severity order: a repeated or wrong action, a silent stop or loss on an unattended path, lost input the user sees go, a hidden result, a false or stuck status, a misleading cue, a doc or route gap.

Lineage and iteration files were not re-read item by item. Each claim was checked against the code itself, which is the stronger test.

### Short names and labels

| Short name | Path |
|---|---|
| `CLI` | `.skilled/bin/bots.cjs` |
| `LIB` | `.skilled/skills/system-skilled-bots/runtime/lib` |
| `TESTS` | `.skilled/skills/system-skilled-bots/runtime/tests` |
| `TUI` | `.skilled/skills/system-skilled-bots/runtime/bots-tui` |
| `CMD` | `.skilled/commands/bots/assets` |
| `SKILL` | `.skilled/skills/system-skilled-bots` |
| `SPECS` | `specs/system-skilled-bots` |

Provenance labels:

- **Verified now:** this synthesis re-opened the cited lines at `df6c66b8245`.
- **Orchestrator:** a source run's orchestrator re-opened them, and this synthesis did not.
- **Leaf only:** only the iteration that raised the claim opened the code.

Trace ids keep each source's own id with its run, such as `R15 (run 2)`. Combined ids run C1 to C20 in rank order.

---

## 3. Combined Recommendations

Twenty items in three bands. Band 1 holds repeated, wrong or lost input and silent failures. Band 2 holds false or stuck results. Band 3 holds misleading cues and doc or route gaps. Every item carries the five parts: a concrete failure, `path:line` evidence, why the existing guard or test misses it, the smallest change and a history check. Band 1 items carry them in full below their table. Bands 2 and 3 carry the guard and the history in the notes under each table.

### Band 1: repeated, wrong or lost input and silent failure

| Rank | Title | Trace | Failure | Evidence | Smallest change | Provenance |
|---|---|---|---|---|---|---|
| 1 (C1) | Report a queued chat line as waiting, not failed | R1 (run 1) | `bots chat` exits 1 for a line another drain owns or will run. The screen offers a resend, which queues the same message again. | `CLI:1567-1574`, `TUI/src/update/chat.rs:980`, `LIB/request-drain.ts:671-683` | Return `EXIT_CODES.waiting` from both branches of `sendMessage` | Verified now. Orchestrator in run 1 |
| 2 (C2) | Tell the failure targets on the run that trips fatigue | R15 (run 2) | An `onFailure` channel hears failure 1 only, and the stop that switches the bot off tells nobody. | `LIB/delivery.ts:179-186`, `LIB/runner.ts:2127-2163`, `LIB/routine-state.ts:492-549` | At `LIB/runner.ts:2130`, treat a count that reaches the threshold as untold, plus one sender assertion in IO-21 | Verified now. Orchestrator in run 2 |
| 3 (C3) | Refuse the chat and remember forms `/bots:run` does not model | R16 (run 2), O6 (run 1) | "Forget X" through `/bots:run` appends X as a new fact, and a chat search starts a bot run. | `CLI:234` and `:286`, `CMD/bots-run-auto.yaml:37-39` and `:54-56` | One refusal step in both run YAMLs that names the CLI form | Verified now. Orchestrator in run 2 |
| 4 (C4) | Keep a typed answer when the answer panel closes | R7 (run 1), R21 (run 3) | Esc on a typed answer, or a refusal that lands after Esc, loses the text. | `TUI/src/update/overlay.rs:82-87` and `:436-443`, `TUI/src/update/answers.rs:59-64` | Save the buffer on Close under the walk's rule, and push a typed answer back on a refusal with no panel open | Verified now. Orchestrator in runs 1 and 3 |
| 5 (C5) | Leave a trace when the commit trigger fails to queue | R6 (run 1) | A refused or failed enqueue from the post-commit hook leaves nothing behind, and the commit's event never reaches a bot. | `.skilled/scripts/git-hooks/post-commit:153-155`, `LIB/request-queue.ts:222-228` | Print one stderr warning on a non-zero enqueue exit and still exit 0. Change the two lines that promise silence | Verified now. Orchestrator in run 1. History corrected here |
| 6 (C6) | Tie a failed send's notice to the bot and conversation it was for | R20 and R25 (run 3) | After a switch, the notice row draws "Enter sends it again" over another draft, and a line refused on another bot is lost. | `TUI/src/layout/chat.rs:176-185`, `TUI/src/update/chat.rs:1043` and `:1147-1151` | Gate the resend key on the failed send's target, and name the bot and the line on a refusal elsewhere | Verified now. Orchestrator in run 3 |
| 7 (C7) | Report a failing intake job in `bots status` | R17 (run 2), O1 (run 1) | A foreign process holds the intake port, webhooks are lost and `bots status` says nothing. | `LIB/status.ts:616`, `LIB/installer.ts:164`, `LIB/event-intake.ts:392-396` | One `note:` line per intake job that is loaded with a non-zero last exit code | Verified now. Fix corrected here |
| 8 (C8) | Show the CLI output on a successful `/bots:run` and `/bots:schedule` | R3 (run 1), R14 (run 2) | A successful `/bots:run chat` never shows the reply, and a schedule preview never shows its fire times. | `CMD/bots-run-presentation.txt:74-82`, `CMD/bots-schedule-presentation.txt:63-72` | Add an output field to both success templates | Verified now. Orchestrator in runs 1 and 2 |

#### C1. Report a queued chat line as waiting, not failed

Trace: R1 (run 1), confirmed unchanged by runs 2 and 3.

- **Failure.** `bots chat` exits 1 when its line is still queued: another drain claimed it (`lost-claim`), or its conversation is held behind an earlier line that another drain is running (`not drained`). The screen announces a failed run, puts the line back in the draft and labels Enter "sends it again". Pressing Enter queues the same message again, and the bot answers each copy. The ordinary path: the drain job is installed and the bot is busy. The first line waits with exit 6. Once the drain job starts running that line, every further line of the conversation exits 1 for as long as the run lasts.
- **Evidence.** `CLI:1567-1574` returns `runFailure` from both branches, while `CLI:1576-1578` returns `waiting` for `deferred`. `TUI/src/update/chat.rs:980` restores the draft for every code but 0, 5 and 6. `LIB/request-drain.ts:671-674` holds a conversation whose earlier line sits in `claimed/` under a live owner (`LIB/request-queue.ts:553`), and `:683` then returns no line for the new message. The drain job is a `QueueDirectories` job on the inbox (`LIB/plist-render.ts:433`, systemd `DirectoryNotEmpty=` at `LIB/systemd-render.ts:275`), so each enqueue wakes it.
- **Why the guard misses it.** The CLI models "saved, runs later" as exit 6 only for `deferred`. The mode reference already promises exit 6 "when the line was saved and waits" (`SKILL/skilled-bot-execution/references/run-queue-and-answer.md:54`), and the guide restores a line on exit 1 only "with a failed run" (`SKILL/USER-GUIDE.md:1463`). No test drives either branch to a resend.
- **Smallest change.** Return `EXIT_CODES.waiting` from both branches of `sendMessage`. One file and no screen change: exit 6 already draws as a waiting notice with no key and no restored draft (`TUI/src/cli/write.rs:456`, `TUI/src/state/status.rs:125`).
- **History.** No decision record covers it. The 004 chat redesign changed drawing, not exit codes. The `retry` half of the original Vibe claim stays refuted, because a chat retry is quarantined (`LIB/request-drain.ts:747`).

Provenance: verified now, and by run 1's orchestrator. The held-conversation path and the drain-job trigger are this synthesis's additions. Their frequency on a real host is unmeasured.

#### C2. Tell the failure targets on the run that trips fatigue

Trace: R15 (run 2).

- **Failure.** A bot with `onFailure: [slack:#oncall]` fails ten runs in a row, the default threshold (`LIB/routine-state.ts:39`). The channel hears failure 1 only. The tenth failure switches the bot off, and the channel hears nothing. Every later fire is a classless `routine-fatigued` refusal that tells nobody.
- **Evidence.** `LIB/delivery.ts:179` marks a failure quiet when the streak is above 1, and `:182-186` then drop the declared targets. `LIB/runner.ts:2129-2130` passes the real count once the first failure was told. `LIB/runner.ts:2137` writes the record before `:2150-2163` evaluate fatigue, and `LIB/routine-state.ts:492-549` writes the item, the routine state and the switch and sends nothing.
- **Why the guard misses it.** The quiet-streak rule spares the channel on repeats and treats the stopping failure as one more repeat. Test IO-21 declares an `onFailure` target and never asserts what the stub sender received (`TESTS/delivery.vitest.ts:231-245`). The comment at `LIB/delivery.ts:156-158` says the streak stays quiet "until the fatigue stop raises its own item", which reads as if that item is told. It is not.
- **Smallest change.** At `LIB/runner.ts:2130`, treat a count that reaches `context.config.fatigueThreshold` as untold, so the stopping failure sends its normal failure notice. Add one sender assertion to IO-21 and fix the comment. The notice will read as a failure, not as a stop. Saying "switched off" needs a change to the notice text, which is optional.
- **History.** Partial. 003 REQ-006 asks only that the item be listed in the inbox, and 003 Q010 concerns which records the streak counts. No 001 or 004 entry on fatigue delivery was found (lexical search).

Provenance: verified now, and by run 2's orchestrator.

#### C3. Refuse the chat and remember forms `/bots:run` does not model

Trace: R16 (run 2), which promotes O6 (run 1).

- **Failure.** "/bots:run remember: forget that the deploy day is Friday" appends that sentence to the bot's memory as a new fact, and the old fact stays. A chat search or transcript request goes to the bot as a message and starts a run.
- **Evidence.** The CLI takes list, search, transcript, reset, delete, prune and rename on `chat` and list and forget on `remember` (`CLI:234`, `CLI:286`). The route declares one input per verb and runs only `--message` and a plain fact (`CMD/bots-run-auto.yaml:37-39`, `:54-56`). The mode promises to "add, list or forget a fact" (`SKILL/skilled-bot-execution/SKILL.md:25`).
- **Why the guard misses it.** Neither run YAML has a refusal step, and the steps tell the executor to run exactly one of the listed commands. No test reads the command assets.
- **Smallest change.** One step in both run YAMLs, before the chat and remember lines, that stops with STATUS=FAIL on a list, search, transcript, reset, delete, prune, rename or forget request and names the CLI form to run, such as `bots remember --forget <entry-id>`.
- **History.** Partial. 004 ADR-005 touched these workflows for quoting only. No decision choosing one form per verb was found, and that search was lexical (open question 2).

Provenance: verified now, and by run 2's orchestrator. The wrong write needs an LLM executor that follows the asset literally (section 11).

#### C4. Keep a typed answer when the answer panel closes

Trace: R7 (run 1) and R21 (run 3), one lost-answer class.

- **Failure.** Two paths lose the text. In the first, the user types an answer, presses Esc and reopens the item: the panel is empty. In the second, the user sends a typed answer and presses Esc while it is in flight. The answer is refused: the status bar shows the refusal, and reopening the item shows an empty panel.
- **Evidence.** Esc maps to `Action::Close` in every phase but a confirm (`TUI/src/keys/overlay.rs:149-157`), and Close drops the panel with no draft save (`TUI/src/update/overlay.rs:82-87`). `overlay_on_answered` returns at once when no panel is open (`TUI/src/update/overlay.rs:441-443`), and the `Err` arm of `on_answered` writes only the status line (`TUI/src/update/answers.rs:59-64`). The next-waiting walk already saves a non-empty buffer unless the phase is Sending (`TUI/src/update/lists.rs:335-341`), and opening an item restores the saved text (`TUI/src/update/overlay.rs:57-63`).
- **Why the guard misses it.** The save exists only on the walk, and it skips Sending. Chat teaches the opposite habit: Esc there keeps the draft (`TUI/src/keys/chat.rs:164-172`). No reducer test closes a panel that holds text.
- **Smallest change.** In `Action::Close`, save a non-empty buffer into `answer_drafts` under the walk's own rule, which skips only Sending. In the `Err` arm of `on_answered`, when no open panel holds the item and the answer was typed (scope `Once`, text neither `approve` nor one of the item's options), push `(id, text)` into `answer_drafts`. One reducer test per path.
- **History.** No 001, 003 or 004 ruling on answer drafts was found (lexical search). The Close comment "The answer in flight still lands" stays true.

Provenance: verified now, and by the orchestrators of runs 1 and 3. Reusing the walk's rule, which also keeps a refused buffer, is this synthesis's refinement of run 1's "typing buffer".

#### C5. Leave a trace when the commit trigger fails to queue

Trace: R6 (run 1).

- **Failure.** In a repository that opts in, `bots enqueue --git-commit` is refused or fails, and the commit's event never reaches a bot. Nothing says so. If the inbox rename failed after the seen marker was written, the marker also refuses every retry, so the event is gone for good.
- **Evidence.** The hook sends both output streams to /dev/null and ends the block with an or-true (`.skilled/scripts/git-hooks/post-commit:153-155`). The marker stays after a failed rename (`LIB/request-queue.ts:222-228`).
- **Why the guard misses it.** The hook test checks exit 0 in every case and checks stderr only for a repository with no bots config (`TESTS/post-commit-leg.test.sh:132`). Its opted-in case with no identity checks the exit and the state root, never stderr (`:145-150`).
- **Smallest change.** Capture the enqueue's exit status, and when it is not 0 print one stderr line that names the refusal and the leg's off switch (`SYSTEM_BOTS_ENQUEUE_DISABLED=1`, `.skilled/hooks/hook-flags.env.example:27`). Still exit 0. Change the two lines that promise silence: `SKILL/USER-GUIDE.md:2179` ("The hook prints nothing") and `SKILL/ARCHITECTURE.md:777` ("Every failure is swallowed"). Leave the marker rule alone. The trade-off: an opted-in clone that cannot enqueue prints the line on every commit until someone fixes it or switches the leg off.
- **History.** No decision record covers it. Run 1 cited `SPECS/004-continuous-improvement/cycles.md:23` for cycle 04 holding this check. That line is cycle 04's row. The held item it means, "the commit-trigger check ignoring the hook", sits in line 24 and concerns setup's check of whether the hook is installed (`SPECS/004-continuous-improvement/review/cycle-04/review-report.md:49`). The hook's silence itself is documented design in the two lines above, so the fix changes them. The 004 marker rule, "lost rather than ever run twice", stands.

Provenance: verified now, and by run 1's orchestrator. The history correction and the documented silence are this synthesis's additions.

#### C6. Tie a failed send's notice to the bot and conversation it was for

Trace: R20 and R25 (run 3), one gap: a failed send forgets which bot and conversation it belonged to once the view changes.

- **Failure.** The user sends a line to conversation A, moves to conversation B or another bot and starts typing. The send to A fails. B's notice row reads "Enter sends it again", and Enter sends B's half-written draft into B. When the failure was a refusal on a bot that is no longer shown, the line is also lost: it went into no draft, no failed turn holds it, the CLI appended nothing and the status line names neither the bot nor the text.
- **Evidence.** `chat_notice` returns `NoticeKey::Resend` for any `ChatSend` line once the draft is not blank, with no bot or conversation check (`TUI/src/layout/chat.rs:176-185`), labelled "Enter sends it again" while typing (`TUI/src/state/chat.rs:493`). Enter sends the shown draft (`TUI/src/update/chat.rs:712-723`). The failed turn and the draft restore both need `here` (`TUI/src/update/chat.rs:1043`, `:1147-1151`), and another bot's read replaces the history (`TUI/src/update/reads.rs:291-308`).
- **Why the guard misses it.** Test tx_06 asserts that B's draft stays clean and that the status row speaks, never which key the row draws (`TUI/tests/chat.rs:3962-3968`). No test switches bots and comes back for a refused line.
- **Smallest change.** Keep the failed send's bot and conversation with its status line, and draw `NoticeKey::Resend` only when they match the shown view. Otherwise draw no key, as the empty-draft branch already does. When a refusal ends with `here` false, write the status line as `<bot>: not sent: <first words of the line>: <reason>`. Run 3's orchestrator replaced the leaf's version of this second half: setting the failed turn regardless of `here` fails, because `drop_stale_failed_turn` clears it on the next view change (`TUI/src/update/mod.rs:88-97`).
- **History.** The tx_06 rule that a refused line goes into no other draft stays. No 003 or 004 row covers the notice key across conversations (lexical search).

The two faces differ in likelihood. The wrong key follows any exit-1 failure that ends while another view is shown, and a run can last minutes, so that face is ordinary. The lost line needs a refusal (exit 2 or 4, `TUI/src/cli/write.rs:447-453`). Refusals come before the drain starts, so the user must switch bots within a short window.

Provenance: verified now, and by run 3's orchestrator.

#### C7. Report a failing intake job in `bots status`

Trace: R17 (run 2), which promotes O1 (run 1). The smallest change is corrected here.

- **Failure.** A foreign process holds the intake port (47800 by default). The kept-alive intake job refuses on every restart and webhooks are lost, while `bots status` prints nothing about it.
- **Evidence.** Status draws rows only for ids that pass `isBotId` (`LIB/status.ts:616`), which rejects intake ids (`LIB/installer.ts:164`). A held port is one `intake-listen-failed` refusal (`LIB/event-intake.ts:392-396`), and the verb turns it into exit 4 (`CLI:2729`). The installer guards only against ports the hub's own jobs hold (`LIB/installer.ts:129-132`). Channel listeners get a health line (`LIB/status.ts:621-629`, printed at `:988-990`), and the intake gets none.
- **Why the guard misses it.** The row filter drops intake ids, and the intake writes no lease or health file.
- **Smallest change.** For each installed intake id, read its label with `printLabel` and push one note when the job is loaded with a non-zero last exit code, the predicate bot rows already use (`LIB/status.ts:368`, `:382-384`). Notes print as `note:` lines (`LIB/status.ts:994`), and the systemd seam answers the same read from `ExecMainStatus` (`LIB/systemd-seams.ts:173-182`). No lease. Run 2 proposed a note for each intake install check whose status is not `ok`. That note would stay silent here, because a check's status comes only from install drift (`LIB/installer.ts:1870-1871`), and a job that is loaded and refusing reads `ok`.
- **History.** No 001, 003 or 004 decision covers intake status.

Provenance: the failure is verified now and by run 2's orchestrator. The corrected fix comes from this synthesis's code reading and was not run on a host.

#### C8. Show the CLI output on a successful `/bots:run` and `/bots:schedule`

Trace: R3 (run 1) and R14 (run 2), the same change on two sibling templates.

- **Failure.** A successful `/bots:run chat` reports the verb, target, input and exit but never the bot's reply. An enqueue id and an answer's resume line are hidden the same way. A successful `/bots:schedule preview` shows no fire times, and a drain, daemon, tunnel or intake install hides its next fire and a `needs-reinstall` check that still exits 0.
- **Evidence.** The run success template has no output field (`CMD/bots-run-presentation.txt:74-82`), and the failure template quotes it (`:89`). The schedule success template has none either (`CMD/bots-schedule-presentation.txt:63-72`). Its line 69 tells the renderer to write "none: this job draws no status line" for non-bot jobs, while the YAML says to report the verb's own output (`CMD/bots-schedule-auto.yaml:46`). The CLI prints the reply on stdout (`CLI:1580`), the preview's zone and slots (`CLI:3056-3060`) and the install's next fire and check (`CLI:3013-3014`).
- **Why the guard misses it.** The failure template quotes the output and the success template does not. The status row cannot stand in for a preview, because it covers installed, unheld bot schedules only (`LIB/status.ts:814-817`).
- **Smallest change.** Add `- Output: [the CLI stdout, quoted]` to both success templates and point the schedule template's line 69 at it.
- **History.** No 001, 003 or 004 decision covers either result template. Run 2 searched for the schedule template, and a lexical search of the decision records here found nothing for the run template.

Provenance: verified now, and by the orchestrators of runs 1 and 2. The hidden reply assumes the renderer follows the template (section 11).

### Band 2: false or stuck results

| Rank | Title | Trace | Failure | Evidence | Smallest change | Provenance |
|---|---|---|---|---|---|---|
| 9 (C9) | Read drain's exit 1 as "requests remain" in `/bots:run` | R2 (run 1) | A healthy drain that leaves requests for a later pass reports STATUS=FAIL. Every chain does this, because its first drain queues the next step (`SKILL/USER-GUIDE.md:2567`). | `CLI:974-976`, `CMD/bots-run-auto.yaml:58-59` | Special-case drain in the exit step of both run YAMLs: exit 1 with the remain line ends STATUS=OK and quotes it | Verified now. Orchestrator in run 1 |
| 10 (C10) | Let `/bots:run answer` pass `--scope` and `--expires` | R4 (run 1) | An operator asks to always allow an action. The route records `once`, and the bot asks again. | `CMD/bots-run-auto.yaml:33-34` and `:53`, `CLI:74-81` | Two optional inputs, appended only when given, in both run YAMLs and the presentation | Verified now. Orchestrator in run 1 |
| 11 (C11) | Show the notice delivery state on the needs-you row | R19 (run 2), O2 (run 1) | A parked question's notice failed to send. Once the next held fire becomes the bot's last run, neither `bots inbox` nor `bots status` shows it. | `LIB/status.ts:411-423`, `:971` and `:977`, `LIB/runner.ts:1326-1339` | Add `delivery` to `ItemStatusRow` from `snapshot.deliveries` joined on `item.runId`, and print it on the `:971` line | Verified now. Orchestrator in run 2 |
| 12 (C12) | Drop `listen` from `/bots:run channel` | R8 (run 1), its listen half | `/bots:run channel listen` runs a transport "until stopped", so a route built to report one exit code blocks the session until the tool times out. | `CMD/bots-run-auto.yaml:38` and `:55`, `CLI:139-140` | Remove `listen` from the channel actions in both run YAMLs and in `.skilled/commands/bots/run.md:15` | Verified now. Orchestrator in run 1 |

- **C9.** Guard: the YAML reads every verb's exit from one global map taken from the mode reference, whose drain row never says what exit 1 means (`SKILL/skilled-bot-execution/references/run-queue-and-answer.md:44`). The guide does say it (`SKILL/USER-GUIDE.md:2177`). History: no decision covers the route's exit map. The CLI's exit stays, because scripts may key on it.
- **C10.** Guard: the route has no input for either flag, though the mode reference documents both (`run-queue-and-answer.md:47-48`). History: 003's grants decision defines both flags on the CLI (`SPECS/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md:45`), and a lexical search found no decision that limits the route to fewer. The failure is fail-safe, since the bot asks again, which keeps it out of band 1.
- **C11.** Guard: only the bot row reads delivery, and only for its last run (`LIB/status.ts:977`). The state exists, written back to the originating run by `LIB/channel-queue.ts:517-539`. History: the 001 contracts record fixes the delivery vocabulary and sets no display rule. Limit: the row helps an operator who reads status locally. It does not reach one who watches only the channel.
- **C12.** Guard: the route passes channel actions through as free text (`CMD/bots-run-auto.yaml:38`), and `VERB_SPECS` lists no sub-verbs. History: a lexical search found no decision on routing `listen` through `/bots:run`. The listener belongs to the `listen:<channel>` job of `/bots:schedule` (`CMD/bots-schedule-auto.yaml:44`).

### Band 3: misleading cues and doc or route gaps

| Rank | Title | Trace | Failure | Evidence | Smallest change | Provenance |
|---|---|---|---|---|---|---|
| 13 (C13) | Put the quarantine resend procedure in the guide | R18 (run 2) | A `resume` request is quarantined `retry-bound`. The operator answers again and `bots answer` prints `duplicate`. The guide offers no way forward. | `LIB/request-queue.ts:681-695`, `SKILL/USER-GUIDE.md:2782` | One paragraph under the drain-line table naming the seen-marker path and the `grep -l <request id>` lookup the ADR gives | Verified now. Orchestrator in run 2 |
| 14 (C14) | Draw every needs-you count from one predicate | R22 (run 3), R12 (run 1) | With one answer in flight, the tab bar shows Inbox 1 while the chat status line shows no waiting count and Alt+N says nothing waits. | `TUI/src/components/inbox_row.rs:51-54`, `TUI/src/state/status.rs:145-153`, `TUI/src/state/attention.rs:43-47` | Make `attention::waiting` crate-visible and have `is_open` and `open_count` call it | Verified now. Orchestrator in runs 1 and 3 |
| 15 (C15) | Let PgUp and PgDn scroll while the composer is focused | R23 (run 3) | A user typing a reply sees `↑ 12 lines above · PgUp`, presses PgUp and nothing moves. | `TUI/src/components/scroll_marker.rs:73-75`, `TUI/src/state/context.rs:105`, `TUI/src/keys/chat.rs:38-55` | Two `Chat` rows, PageUp and PageDown under Typing, that scroll the way the search remap does and leave the draft alone | Verified now. Orchestrator in run 3 |
| 16 (C16) | Bind Alt+T on the Inbox tab | R26 (run 3) | Alt+T opens the theme list on Activity, Routines and Chat and does nothing on Inbox, where the command menu has no theme entry either. | `TUI/src/keys/shell.rs:137-145`, `TUI/src/state/context.rs:101`, `TUI/src/state/palette.rs:221-226` | One `Inbox` row for `Alt('t')` mirroring `TUI/src/keys/shell.rs:137` | Verified now. Orchestrator in run 3 |
| 17 (C17) | Check the bot id before both `/bots:create` paths | R5 (run 1), narrowed by run 2 | The template path has no stop rule for the id, so an id holding `../` reaches the write of `{repo}/bots/{bot_id}/BOT.md`. | `CMD/bots-create-auto.yaml:42` and `:44` | Move the bot-id half of the line-42 check ahead of the branch in both create YAMLs | Verified now. Orchestrator in runs 1 and 2 |
| 18 (C18) | Give `grants`, `workflow approve` and `stop` a command route | R9 (run 1) | Revoking a standing grant, or re-approving a workflow after an edit stops its chain, is a documented remedy that `/bots:run` refuses. | `.skilled/commands/bots/run.md:13`, `SKILL/USER-GUIDE.md:842` and `:1941` | Add the three verbs to `/bots:run`, and record `secret`, `runs`, `setup` and `ui` as CLI or screen only in the architecture table | Verified now. Orchestrator in run 1 |
| 19 (C19) | Bound `requests/done/` in the retention pass | R10 (run 1) | Every finished request leaves a file in `requests/done/` for good. | `LIB/repo-config.ts:32-39`, `LIB/request-queue.ts:583-588` | A `doneRequestsPerIdentity` bound shaped like `closedNeedsYouPerIdentity`, pruned in the existing retention pass | Verified now. Orchestrator in run 1 |
| 20 (C20) | Make the router phrases and architecture anchors agree with the code | R11 (run 1) | Three status phrases exist only in `ROUTER.md`, and `ARCHITECTURE.md:82` sends a reader to lines that moved. | `SKILL/ROUTER.md:54`, `SKILL/ARCHITECTURE.md:82`, `CLI:3909-3915` | Add the three phrases to `hub-router.json` or delete them from `ROUTER.md`, and fix the anchors | Verified now. Orchestrator in run 1 |

- **C13.** Guard: the procedure lives only in `SPECS/001-headless-bots-first-build/005-request-pipeline/decision-record.md:191`, and the guide's fix column says only "read the reason, then fix the request or the bot". Nothing moves a request out of `quarantine/`: `quarantineRequest` is the folder's only writer (`LIB/request-queue.ts:695`). History: that ADR accepts the cost "until a requeue verb exists", and a requeue verb stays eliminated. The failure is a lost answer, but its fix is a paragraph, so it leads band 3.
- **C14.** Guard: no test pins the counts against each other (leaf claim). History: Q186 of the 004 chat UX redesign added the chat status count and names no predicate. The wrong count lasts one `bots answer` call. R12's one-line fix to `is_open` would leave the tab bar wrong (`TUI/src/components/tab_bar.rs:193`).
- **C15.** Guard: every PgUp chat test leaves typing first (`TUI/tests/chat.rs:2903`), and the golden key table pins PgUp only for Main, Help and List (leaf claim). An unresolved key does nothing (`TUI/src/update/mod.rs:448-450`), and the transcript search already remaps these keys from a focused composer (`TUI/src/update/chat.rs:186-203`). History: 003 Q091 and Q125 do not cover typing-mode scrolling (lexical search).
- **C16.** Guard: Inbox's help lists the rows of its own stack, so it agrees with the dead key. `keys/tests.rs` has no theme assertion (leaf claim). History: 003 Q119 covers theme colour and Esc-restore only.
- **C17.** Guard: the template path states the id shape in prose three times (`CMD/bots-create-auto.yaml:31`, `CMD/bots-create-confirm.yaml:33`, `SKILL/skilled-bot-creation/SKILL.md:49`), but only the recipe path stops. History: a lexical search found no decision on the create-time id check. Run 2 narrowed it: the failure is less likely, not gone.
- **C18.** Guard: nothing compares the verbs a command owns with the CLI's verbs. History: decision 11 (`SKILL/ARCHITECTURE.md:890`) fixes four modes with one command each, which this keeps.
- **C19.** Guard: `RetentionConfig` bounds every comparable store but this one, and the queue module removes only seen markers, temp files and owner files. History: D5 (`SPECS/001-headless-bots-first-build/decision-record.md:759`) set the bounds for index rows, run folders and skipped slots, and `done/` arrived without one. Deleting a chat already clears its prompts from `done/` (`LIB/conversation.ts:967-991`), so the privacy half of run 1's concern is handled. Disk growth is unmeasured.
- **C20.** Guard: nothing compares `ROUTER.md` with `hub-router.json`, and every anchor still resolves to an in-range line, so a mechanical resolver would pass. History: cycle 02 moved 134 anchors by script (`SPECS/004-continuous-improvement/decision-record.md:348`, ADR-004), and the drift returned. "list bot runs" still reaches status through the status phrase "bot runs" in `hub-router.json`. Whether "bots runs" falls into the run mode's "bots run" phrase was not tested.

---

## 4. Change Sets and Build Order

Seven sets, ordered by each set's highest-ranked item. The sets touch different files and can proceed in parallel, with one exception: the comparator in set C lands after that set's asset edits, so it starts green.

| Order | Set | Items | Files | Observable check |
|---|---|---|---|---|
| 1 | A. `bots chat` exit | C1 | `CLI` (`sendMessage`), `TESTS/cli-chat.vitest.ts` | A new `cli-chat` case plants a live claim on an earlier line of the same conversation. `bots chat <bot> --message` then exits 6 and prints `was not drained`. |
| 2 | B. Runtime notices, status and retention | C2, C7, C11, C19 | `LIB/runner.ts`, `LIB/delivery.ts` (comment), `LIB/status.ts`, `LIB/repo-config.ts` with the retention pass and their tests | One vitest run over the touched test files. Its headline assertion: IO-21 with `fatigueThreshold: 2` shows the `onFailure` stub sender received the second failure. |
| 3 | C. Command assets and the comparator | C3, C8, C9, C10, C12, C17, C18 | `CMD/bots-run-auto.yaml`, `CMD/bots-run-confirm.yaml`, `CMD/bots-run-presentation.txt`, `CMD/bots-schedule-presentation.txt`, `CMD/bots-create-auto.yaml`, `CMD/bots-create-confirm.yaml`, `.skilled/commands/bots/run.md`, the run mode reference, the `CLI` exports and one new test | The new comparator test passes with its waiver list and fails when `--scope` is deleted from the answer step. |
| 4 | D. Screen answer and send safety | C4, C6 | `TUI/src/update/overlay.rs`, `TUI/src/update/answers.rs`, `TUI/src/update/chat.rs`, `TUI/src/layout/chat.rs` and their tests | One `cargo test` run with four new reducer cases. Esc then reopen keeps a typed answer. A refusal after close then reopen keeps it. tx_06 finds no resend key on conversation B. A refusal on another bot leaves a status line naming that bot and the line's first words. |
| 5 | E. Commit hook trace | C5 | `.skilled/scripts/git-hooks/post-commit`, `SKILL/USER-GUIDE.md:2179`, `SKILL/ARCHITECTURE.md:777`, `TESTS/post-commit-leg.test.sh` | A new hook-test case: an opted-in clone whose enqueue is refused exits 0 and prints exactly one `bots:` line on stderr, while the no-config case at line 132 still prints nothing. |
| 6 | F. Docs and router | C13, C20 | `SKILL/USER-GUIDE.md` (quarantine row), `SKILL/ROUTER.md` or `SKILL/hub-router.json`, `SKILL/ARCHITECTURE.md:82` | One `rg` pass finds the three run-history phrases in both router files or in neither, and the anchors in `ARCHITECTURE.md:82` land on the early-exit lines, today `CLI:3909-3915`. |
| 7 | G. Screen cues | C14, C15, C16 | `TUI/src/state/attention.rs`, `TUI/src/components/inbox_row.rs`, `TUI/src/state/status.rs`, `TUI/src/keys/chat.rs`, the Inbox key rows and their tests | One `cargo test` run. With one answer pending, `open_count` and `waiting_items().len()` are both 0. PgUp from a focused composer scrolls and leaves the draft. Alt+T on Inbox opens the theme list. |

Notes on the sets:

- **Set A** needs no screen change. Exit 6 already draws as a waiting notice with no restored draft (`TUI/src/cli/write.rs:456`, `TUI/src/update/chat.rs:980`). The demoted R13 cause line can ride in the same function if the builder wants it.
- **Set B:** C19 is the lowest item in the set and can trail without touching the rest.
- **Set C:** the prose-only items (C8, C9, C12 and C17) have no automated check. One `/bots:run drain` against a checkout whose chain leaves one request should end STATUS=OK and quote the remain line, which exercises C8 and C9 together. If the output field lands, the same field on `CMD/bots-status-presentation.txt` closes O12 at no extra cost.

### The structural test: a `VERB_SPECS` comparator

One vitest file reads the steps of each `/bots:*` YAML, pulls out every `node .skilled/bin/bots.cjs <verb> ...` command and checks it against the CLI in two directions:

- **Forward.** Each verb and `--flag` a step names must parse under the CLI. The exported `parseArgs` (`CLI:4147`) does this with no CLI change.
- **Reverse.** Every option of every verb a route owns is either declared by the route or listed in a waiver list with a reason, and every `VERB_SPECS` verb (`CLI:275-301`) is owned by a command or listed as CLI or screen only. This needs `VERB_SPECS` added to the CLI's `module.exports`, one name.

What it catches: C10 (the answer route never declares `--scope` or `--expires`), C3 (the chat and remember forms, until the refusal step waives them by name) and C18 (`grants`, `workflow` and `stop` have no owner). Forward, it also catches a future rename or removal of a flag a route uses.

What it does not catch: C9, because an exit code's meaning for one verb is not a verb or a flag. C8, because a template field is neither. C12, because `listen` is a valid channel action and `VERB_SPECS` lists no sub-verbs and no run length. C17, because it is the order of a check. C20, because router phrases live in a different file pair. None of the screen or runtime items either.

Checked forward only, as run 1 described it, the test passes on every route today and catches none of the open items. It earns its place in the two-directional form: three current instances of one cause, and it fails for a reason no current test catches, since no bots test or script reads the command assets (a grep of `TESTS` and `SKILL/scripts` finds none).

---

## 5. Observations

Twenty-two items: 19 kept from the sources (O1, O2 and O6 were promoted) plus R13, R24 and the setup half of R8, which this synthesis demoted. Each failed a part of the bar, named in the fourth column.

| Id | Observation | Evidence | Why not a recommendation | Provenance |
|---|---|---|---|---|
| O3 (run 1) | The parked notice points at the shell sentence `bots answer` while Alt+N answers on screen. | `TUI/src/update/lists.rs:331-333` (the Inbox landing) | Part 1: no wrong outcome, since the shell verb works. | Leaf only |
| O4 (run 1) | The payload version gate refuses only a newer payload. | `TUI/src/cli/parse.rs:133-142` | Part 1: whether an older payload then fails inside the parser is unverified. | Verified now (code) |
| O5 (run 1) | Signal alone classifies rate limits by matching prose. | `LIB/channel-signal.ts:803` | Part 1: no failure shown. The claim that no transport has a 429 test was not re-checked. | Verified now (code) |
| O7 (runs 1 and 2) | The scheduling mode is declared `mutatesWorkspace: false` while it installs launchd agents. The `:auto` schedule YAML says `approvals: none` while the mode says to confirm before an install. | `SKILL/mode-registry.json:69`, `CMD/bots-schedule-auto.yaml:13` and `:18`, `SKILL/skilled-bot-scheduling/SKILL.md:62` | Part 1: the checkout is untouched, the operator chose `:auto` and a first install is held disabled. If acted on, a one-sentence doc fix fits 004 ADR-005. | Verified now |
| O8 (run 1) | Clock-sensitive tests: the lost-claim count, the answer lock-wait floor and the 1,900 ms ceiling. | `TESTS/race.vitest.ts:120`, `TUI/src/data.rs:954` | Part 1: no failing run shown. | Verified now (two of three) |
| O9 (runs 1 and 3) | Screen failure states are unpinned. Reducer tests drive codes 0 and 1 only, the failed golden frame pastes the CLI sentence and the progress steps have no shared fixture. The one failure mockup draws R24's pairing. | `TUI/design/mockups.md:543-546` | Part 1. O11's seam is the cheap path to pin one. | Leaf only. Mockup verified now |
| O10 (run 1) | Smaller doc and metadata items: the `--all` hint on views that refuse it, "make a workflow" among the create signals, recipe create resume and the missing `pty_smoke.rs` row in the playbook stand-in table. | `SKILL/command-metadata.json:156`, `CMD/bots-status-auto.yaml:39` | Part 1. | Verified now (the `--all` hint). The rest leaf only |
| O11 (run 2) | Every pty shim bakes `--fixture-scenario ok`. A shim that reads a scenario file beside its log would let one pty case pin a drawn failure, such as C6's notice key. | `TUI/tests/pty_smoke.rs:219-222`, `:786-798` | Part 5: no decision record was searched for the pty test setup. | Verified now. Orchestrator in run 2 |
| O12 (run 2, updated) | `bots routines` exits 0 after writing `bots: read failed:` lines, and a BOT.md read failure drops that bot's row. The `/bots:status` success template keeps "Rows: [as printed]" with no field for stderr. | `CLI:3480-3482`, `:3490`, `:3534`, `CMD/bots-status-presentation.txt:58` | Part 1 rests on how the renderer reads "as printed". Set C's output field, copied to the status template, closes it. | Verified now |
| O13 (run 3) | On a narrow screen a failure line keeps its `bots-ui: ... did not start:` head and loses its cause. | `TUI/src/components/status_line.rs:35-41`, `TUI/src/data.rs:387` | Part 2: the call that clips the bar row was not read. | Leaf only |
| O14 (run 3, partly answered) | On a short body the chat failure moves to the status row, which carries no key. The composer still binds `Enter send` on its first footer line, which sends the restored line. | `TUI/src/layout/chat.rs:165-171`, the `SendText` row in `TUI/src/keys/chat.rs` | Part 1 not shown. Whether a short body draws that footer line is open. | Verified now (the row) |
| O15 (run 3) | `--ascii` replaces every non-ASCII symbol outside its table with `?`, the user's own text included. The guide states the rule but not its reach. | `TUI/src/style/ascii.rs:36-42`, `SKILL/USER-GUIDE.md:1478`, `TUI/src/lib.rs:591` | Part 5: a deliberate contract, and no 004 check ran. A guide sentence pointing such users at `--mono` fits. | Orchestrator in run 3 |
| O16 (run 3) | Below the 24 by 8 floor the screen draws one fixed line that names no size. | `TUI/src/components/too_small.rs:22-29` | Low severity: few users see it. | Verified now |
| O17 (run 3) | The focused composer has no Alt+S, Alt+T or Ctrl+P row. `Esc leave` and `? every key` show the way out. | `TUI/src/keys/shell.rs:137-145` (the one Alt+T row is `Main` only) | Part 1. | Verified now (Alt+T). The rest leaf only |
| O18 (run 3) | Ctrl+C closes Help, Health, the palette, the panel and the picker but not the theme list or the detail. | `SPECS/003-openbot-parity-build/decision-record.md:1953` | Part 5: whether 003 K2 meant Help and Health is UNKNOWN. | Leaf only |
| O19 (run 3) | The next-waiting jump clears the Inbox filter and keeps no return tab. | `TUI/src/update/lists.rs:348-350` | Part 1: deliberate, and nothing is lost. | Verified now |
| O20 (run 3) | The error page keeps the first stderr line only. | `TUI/src/cli/parse.rs:145-152` | Part 1: whether a read verb prints its fix on a second line is UNKNOWN. | Verified now (code) |
| O21 (run 3) | The no-rows error page names no recovery key, and `r refresh` sits on the help line only. | None cited | Part 1: the poll re-reads on its own. | Leaf only |
| O22 (run 3) | A timeout reads `bots-ui: {verb} timed out after 10s` while an exit reads `bots: {call} exited {code}: ...`, two speakers for one pane failure. | None cited | Part 1: it matters only through O13's width cost. | Leaf only |
| R13 (run 1, demoted) | A quarantined chat send exits 1 with no `bots:` line, so the status row reads `bots: chat --message exited 1`. | `CLI:1580-1588`, `TUI/src/cli/parse.rs:145-153`, `LIB/request-drain.ts:271-293` and `:798` | Part 1 fails on the ordinary path: every chat quarantine appends its cause as the bot's failed reply, which the screen reads after the send. A one-line stderr cause can ride with set A. | Verified now |
| R24 (run 3, demoted) | The tab strip's read label shows the newest of the Activity and status reads, so it can say `read 0s ago` above a failed Activity read. | `TUI/src/components/header.rs:187-198`, `TUI/src/components/empty_state.rs:50`, `TUI/design/mockups.md:543-546` and `:847-850` | Part 1: the page and the status row state the failure, and a stale Inbox dates itself (`TUI/src/screens/inbox.rs:250-256`). Part 5: the code comment defines the label as the newest read, and both failure mockups draw this pairing. Reopen if the intended meaning is the shown tab's own read (open question 13). | Verified now |
| R8 setup half (run 1) | The run route's invariant says it never calls launchctl "by hand", while `channel setup` installs a job after a typed yes. | `CMD/bots-run-auto.yaml:22` and `:38` | Part 1: "by hand" may already cover it, and line 38 already sends an executor with no terminal to `--check`. | Verified now |

---

## 6. Superseded and Merged Items

| Source id | Run | Combined id | What happened |
|---|---|---|---|
| R1 | 1 | C1 | Carried. Runs 2 and 3 confirmed it, and run 3 added that it needs no screen change. This synthesis adds the held-conversation path. |
| R2 | 1 | C9 | Carried. |
| R3 | 1 | C8 | Merged with R14: the same change, an output field, on the sibling schedule template. |
| R4 | 1 | C10 | Carried. |
| R5 | 1 | C17 | Narrowed by run 2, which found a prose guard on the template path. This synthesis found two more. Moved to band 3. |
| R6 | 1 | C5 | Carried with its history corrected and two doc lines added to the change. |
| R7 | 1 | C4 | Merged with R21, one lost-answer class. Its fix adopts the walk's save rule. |
| R8 | 1 | C12 | The listen half is carried. The setup half, already PARTIAL in run 1, is an observation. |
| R9 | 1 | C18 | Carried. |
| R10 | 1 | C19 | Carried. Its privacy half is dropped, because deleting a chat already clears its prompts from `done/`. |
| R11 | 1 | C20 | Carried. |
| R12 | 1 | C14 | Its one-line fix is superseded by R22's, which also fixes the tab bar count. |
| R13 | 1 | Observation | Demoted for part 1: the cause reaches the transcript as the bot's failed reply. |
| R14 | 2 | C8 | Merged with R3. |
| R15 | 2 | C2 | Carried. |
| R16 | 2 | C3 | Carried. It is run 1's O6, promoted. |
| R17 | 2 | C7 | Carried with its smallest change corrected. It is run 1's O1, promoted. |
| R18 | 2 | C13 | Carried. |
| R19 | 2 | C11 | Carried. It is run 1's O2, promoted for the needs-you row and partly refuted for the bot row. |
| R20 | 3 | C6 | Merged with R25: one gap, a failed send that forgets which bot and conversation it was for. |
| R21 | 3 | C4 | Merged with R7. |
| R22 | 3 | C14 | Carried, superseding R12's fix. |
| R23 | 3 | C15 | Carried. |
| R24 | 3 | Observation | Demoted for part 1, with design evidence against part 5. |
| R25 | 3 | C6 | Merged with R20, carrying run 3's orchestrator-corrected fix. |
| R26 | 3 | C16 | Carried. |
| O1 | 1 | C7 | Promoted by run 2 as R17. |
| O2 | 1 | C11 | Promoted by run 2 as R19. |
| O6 | 1 | C3 | Promoted by run 2 as R16. |
| Structural comparator | 1 | Set C test | Narrowed to the two-directional form, which catches three items. |
| Vibe R2, retry half | 1 | Eliminated | Refuted in run 1: chat retries are quarantined. |
| Luna "`/bots:run` result path sound" | 1 | Superseded | Luna checked exits 5 and 6 only. R2 and R3 replace that verdict. |

---

## 7. Contradictions Resolved

| # | Contradiction | Where | Resolution | Evidence |
|---|---|---|---|---|
| 1 | Is the fatigue stop silent? | Run 1 section 6 says "Neither stop is silent". Run 2's R15 says the channel never hears it. | Both are partly right: the stop is visible locally and silent on the channel. Run 2's reading governs for unattended bots, so C2 stands. | `LIB/routine-state.ts:492-549`, `LIB/delivery.ts:179` |
| 2 | What does the comparator catch? | Run 1 names five instances in one place, six in another and seven in its summary. Run 2 says it misses O6. | Checked forward only, it catches none of the open items. Checked both ways, it catches C3, C10 and C18. No verb-and-flag check catches C8, C9, C12 or C17. | `CLI:275-301`, `CMD/bots-run-auto.yaml:50-57` |
| 3 | R12's fix or R22's? | Run 1 changes `is_open` only. Run 3 shows `open_count` disagrees too. | R22's fix, carried as C14. | `TUI/src/state/status.rs:145-153`, `TUI/src/components/tab_bar.rs:193` |
| 4 | Does R7's fix cover a refusal after close? | Run 1 saves a typing buffer on close. Run 3 shows the Sending phase escapes it. | Merged as C4, with both halves. | `TUI/src/update/lists.rs:336`, `TUI/src/update/answers.rs:59-64` |
| 5 | How should a line refused on another bot survive? | Run 3's leaf set the failed turn regardless of `here`. Run 3's orchestrator refuted it. | The orchestrator's status-line fix, carried in C6. | `TUI/src/update/mod.rs:88-97` |
| 6 | How far does R5 reach? | Run 1: the id is unchecked on the template path. Run 2: a prose guard exists there. | Narrowed and moved to band 3 as C17. This synthesis found two more prose statements of the shape, in the input lines. | `CMD/bots-create-auto.yaml:31`, `CMD/bots-create-confirm.yaml:33` |
| 7 | Are O1, O2 and O6 observations or recommendations? | Run 1 kept them as lineage-only observations. Run 2 confirmed them in code. | Promoted to C7, C11 and C3. O2 stays refuted for the bot row, which prints its last run's delivery. | `LIB/status.ts:977` |
| 8 | Does R17's fix fix R17? | Run 2's own failure against its own smallest change | No. The fix is corrected in C7. | `LIB/installer.ts:1870-1871`, `LIB/status.ts:382-384` |
| 9 | Was R6's hook check held in cycle 04? | Run 1 against the 004 records | The cited held item is a different defect, in line 24. The hook's silence is documented, so C5 now changes two doc lines. | `SPECS/004-continuous-improvement/cycles.md:24`, `SKILL/ARCHITECTURE.md:777`, `SKILL/USER-GUIDE.md:2179` |
| 10 | Is R13 a recommendation? | Run 1 marked it PARTIAL, and run 3 left it unchanged. | Demoted: the cause reaches the transcript on the ordinary path. | `LIB/request-drain.ts:275` and `:798` |
| 11 | Is R24 a recommendation? | Run 3 confirmed it. The code comment and the design mockups describe the label as the newest read. | Demoted, with a named condition to reopen (open question 13). | `TUI/src/components/header.rs:187-188`, `TUI/design/mockups.md:543-546`, `TUI/src/screens/inbox.rs:250-256` |
| 12 | How likely is R1? | Run 1 framed it as "a chat send racing a background drain", unmeasured. | The race exists, and so does an ordinary path: a conversation held while the drain job runs its earlier line. C1 ranks first on that basis, still unmeasured. | `LIB/request-drain.ts:671-683`, `LIB/plist-render.ts:433` |
| 13 | Are the eight confirmed items one file each? | Run 1's summary says so. | Not quite. R2, R4, R5 and R8 each touch an auto and a confirm YAML, and R4 also touches the presentation. | `CMD/bots-run-confirm.yaml`, `CMD/bots-create-confirm.yaml` |
| 14 | Is the `/bots:run` result path sound? | Luna said yes, inside run 1. | Run 1 already resolved it: Luna checked exits 5 and 6 only, and R2 and R3 replace that verdict. | `CMD/bots-run-auto.yaml:58-59` |

Two disagreements stay open:

- **O7's two texts.** The `:auto` schedule YAML declares `approvals: none` (`CMD/bots-schedule-auto.yaml:13`), and the scheduling mode says "Confirm before an install" (`SKILL/skilled-bot-scheduling/SKILL.md:62`). No failure follows, because the operator chose `:auto` and a first install is held disabled, so it stays an observation. The two texts still disagree, and which one governs is the operator's call.
- **C3's history.** Whether `/bots:run` was meant to model one form per verb rests on a lexical search (open question 2). If a ruling exists, C3's part 5 changes, not its failure.

---

## 8. Eliminated Alternatives

| Approach | Why eliminated | Evidence | Source |
|---|---|---|---|
| A lock on routine state, run records or slot snapshots (or before the scheduled lease) | Atomic replace keeps the files whole, and only one process per bot carries the scheduled kind without an operator: one job per cron bot, index 0 only, a timer job the host does not start twice. The 004 hold stands. | `LIB/runner.ts:1278-1299`, `LIB/installer.ts:819-829`, `LIB/slot-accounting.ts:218` | Run 1 Luna 1 and 7, run 2 iteration 1 |
| Changing resume keys or cross-checkout drain ownership | Both are held 004 questions, and no harmful outcome without an operator was shown. | `LIB/request-record.ts:146-164`, `LIB/request-drain.ts:708-727` | Run 1 Luna 3 |
| Pruning quarantine, or seen markers with no timestamp | Quarantine holds the only copy of recoverable work, and the hand resend is the only recovery. Markers are the replay defense under the 004 at-most-once rule. | `LIB/request-queue.ts:334-378` and `:681-730` | Run 1 Luna 5, run 2 iteration 1 |
| A requeue verb | 001 D11 and the at-most-once marker rule stand. A guide paragraph (C13) covers the shown failure. | `SPECS/001-headless-bots-first-build/005-request-pipeline/decision-record.md:190-191` | Run 2 iteration 1 |
| Making systemd mirror every launchd behavior | The differences are documented and pinned by tests. | `LIB/systemd-render.ts:5-16`, `TESTS/systemd-backend.vitest.ts` | Run 1 Luna 10 |
| Alerting on every slot a needs-you item holds | The hold already shows in status and activity. | `LIB/runner.ts:1326-1339`, `LIB/activity.ts:159-165` | Run 1 Luna 4 |
| A background sweeper that tells open needs-you items | Larger than C2, and no reader of items sends today. | `listNeedsYouItems` callers | Run 2 iteration 3 |
| A per-transport retry policy | One shared policy exists. | `LIB/channel-queue.ts:884-893` | Run 1 Vibe 4 |
| A fifth `/bots:*` command or mode | Decision 11 fixes four modes with one command each, and the command defects are mapping omissions. | `SKILL/ARCHITECTURE.md:890` | Run 1 OpenCode 1 |
| A `bots secret` slash command | A secret typed through a command lands in the transcript. | The CLI's echo-off prompt | Run 1 OpenCode 1 |
| Narrowing the frontmatter `Bash` grant | 004 ADR-005 holds it for the operator. | 004 `decision-record.md` ADR-005 | Run 1 OpenCode 4 |
| A suite-wide test retry | It hides a flake instead of removing it. | `.skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49` | Run 1 OpenCode 3 |
| A mechanical `ARCHITECTURE.md` anchor resolver | Every anchor still resolves to an in-range line, so it would pass and prove nothing. C20's drift is semantic. | `SKILL/ARCHITECTURE.md:82` | Run 1 OpenCode 2 |
| Treating a chat retry as a duplicate-send risk | Chat retries are quarantined, never put back. | `LIB/request-drain.ts:746-747` | Run 1 Vibe 1 and its orchestrator |
| One retry on a timed-out screen read | No measured tail latency backs it, and it doubles the wait on a dead CLI. | `TUI/src/cli/argv.rs:50` | Run 1 Vibe 3 |
| Treating the status row as the preview result | It covers installed, unheld bot schedules only. | `LIB/status.ts:814-817` | Run 2 iteration 2 |
| An environment or post-verb override of the fixture scenario | The fixture reads neither. | `fixtures/bots:73-90`, `fixtures/README.md:40` | Run 2 iteration 3 |
| An intake liveness lease | Launchd's last exit code already shows a refusing intake job, so C7 needs no lease. Run 2 eliminated the lease because its install-state note covered the failure, which it does not. | `LIB/status.ts:382-384`, `CLI:2729` | Run 2 iteration 4, reason corrected here |
| The inbox as a counterexample to O2 | Its `deliver` hits in the screen are message passing, not delivery state. | `TUI/src/update/reads.rs` | Run 2 iteration 4 |
| Flipping the scheduling mode's `mutatesWorkspace` | It moves the routing effect class and calibration bucket, and 004 ADR-005 chose docs for the same shape. | `calibration-corpus.cjs:146`, 004 `decision-record.md:442` | Run 2 iteration 5 |
| A forward-only `VERB_SPECS` comparator as the class guard | Every declared verb and flag exists today, so it passes and catches none of the open items. Only the two-directional form catches C3, C10 and C18. | `CLI:275-301`, `CMD/bots-run-auto.yaml:50-57` | Run 2 iteration 5, widened here |
| R17's install-state note as the fix | An install check's status comes only from install drift, so a loaded job that refuses every restart reads `ok`. | `LIB/installer.ts:1870-1871` | This synthesis |
| Modeling every chat and remember form in `/bots:run` | Each form needs its own input and quoting rule. One refusal step closes the wrong-write failure. | `CMD/bots-run-auto.yaml:49` | This synthesis |
| A state-root log line plus a status row for the commit trigger | It is larger than one warning line and needs a status reader. The person who committed never sees it. | `.skilled/scripts/git-hooks/post-commit:153` | Offered by run 1, rejected here |
| Re-gating approve after a resize | `ask_shown` is recomputed at press time. | `TUI/src/layout/overlay.rs:485-500`, `TUI/src/update/overlay.rs:101-106` | Run 3 iteration 4 |
| A width fix for wide or combining characters | `clip`, `wrap_draft` and the caret already measure display width. | `TUI/src/text/mod.rs:64-89`, `TUI/src/text/draft.rs:90-111` | Run 3 iteration 4 |
| Changing the ASCII last pass | It is the documented no-high-byte contract. The fix, if any, is a guide sentence (O15). | `TUI/src/style/ascii.rs:11-15` | Run 3 iteration 4 |
| Reworking empty states | Each list, failed read and filter miss already has its own line. | `TUI/src/components/empty_state.rs:31-50`, `TUI/src/screens/inbox.rs:260-275` | Run 3 iteration 3 |
| Ctrl+C on the theme list and detail | Held by 003 K2. | `SPECS/003-openbot-parity-build/decision-record.md:1953` | Run 3 iteration 1 |
| Setting the failed turn regardless of `here` | `drop_stale_failed_turn` clears it on the next view change. | `TUI/src/update/mod.rs:88-97` | Run 3 iteration 2 and its orchestrator |
| A guard against a second send racing the first | `SendText` refuses while a send is out, and only one line can queue. | `TUI/src/update/chat.rs:717-719` and `:756-761` | Run 3 iteration 2 |
| Joining the refused line to a draft typed during the wait differently | Deliberate and tested ("hi later"). | `TUI/tests/chat.rs:3895` | Run 3 iteration 2 |
| Treating the `t` and `d` keys as conflicts | Different contexts with different drawn labels. | `TUI/src/keys/chat.rs`, `TUI/src/keys/lists.rs` | Run 3 iteration 1 |
| First-run wording changes | The checklist matches the user guide. | `TUI/src/components/first_run.rs:93-98`, `SKILL/USER-GUIDE.md:1246` | Run 3 iteration 5 |
| Changing the stale flag | It reports the status read honestly. | `TUI/src/components/header.rs:104-117` | Run 3 iteration 5 |

---

## 9. Open Questions

1. **How often does C1 fire on a real host?** The held-conversation path and the claim race are shown in code, and `TESTS/race.vitest.ts:120` requires a lost claim in more than half of its forced rounds. No host frequency was measured. A `cli-chat` case with a live claim on an earlier line settles the mechanism, not the rate.
2. **Was one form per verb chosen for `/bots:run` in a 001, 003 or 004 decision under wording the searches did not use?** It would change C3's history check, not its failure.
3. **Do launchd and systemd ever start a timer job that is still running?** A host test with a run that outlasts its interval settles the inference behind the lock elimination.
4. **Does `/bots:status` keep a `bots: read failed:` line from `bots routines`, which exits 0?** The exit is confirmed (`CLI:3534`). Whether the renderer quotes stderr under "Rows: [as printed]" cannot be read from the assets (O12).
5. **Does any read verb print its fix on a second stderr line?** A grep of the read verbs' stderr writes in `CLI` settles O20.
6. **On a short body, does the screen still draw the composer footer line that carries `Enter send`?** The row is on the first footer line. Whether that line draws on a short body is unchecked (O14).
7. **Which call clips the status bar row, and does it keep the head?** (O13)
8. **Did 003 K2 mean Help and Health as "new modes"?** (O18)
9. **Was any of R20 to R26 ruled on in a 004 decision under other wording?** Every history check in the three runs and here was lexical.
10. **Does "bots runs" route to the run mode through the "bots run" phrase in `hub-router.json`?** One advisor call settles C20's routing consequence.
11. **Should C2's stopping notice say the bot was switched off?** A wording choice for the builder. The smallest change sends the ordinary failure notice.
12. **Is a warning on every commit acceptable in an opted-in clone that cannot enqueue (C5)?** An operator choice. The alternative is the leg's off switch.
13. **Is the read label meant to show the newest read of any surface (R24, demoted)?** The code comment and both failure mockups say yes. If the intent is the shown tab's own read, R24 returns as a band 3 item.

---

## 10. Verification Table

Top 8: 48 source citations re-opened. 47 hold, none drifted out of its cited range and 1 fails. Two hold with their content starting a line or two from the cited start, noted in the row. One further claim, R17's smallest change, fails against its own failure. Items 9 to 20: 42 citations re-opened, 41 hold and 1 drifted by one line. Every row was checked at `df6c66b8245`.

### 10.1 Top 8, every source citation

| Item | Citation | Cited by | The source claims | The line now | Verdict |
|---|---|---|---|---|---|
| C1 | `CLI:1567-1574` | Runs 1 and 2 | Both branches return `runFailure` | 1567-1570 (`was not drained`) and 1571-1574 (`lost-claim`) return `EXIT_CODES.runFailure` | Holds |
| C1 | `CLI:1576-1578` | Run 1 | `deferred` returns `waiting` | Returns `EXIT_CODES.waiting` | Holds |
| C1 | `TUI/src/update/chat.rs:978-984` | Run 1. Runs 2 and 3 cite the same restore as `:979-980` and `:980-985` | Every code but 0, 5 and 6 restores the draft and arms the resend key | The match is at 980, the restore at 983-984 and the resend comment at 978-979 | Holds |
| C1 | `LIB/request-drain.ts:690-694` | Run 1 | `lost-claim` means another drain owns the line | 691-694 push `lost-claim` on `claim-lost` | Holds |
| C1 | `LIB/request-drain.ts:746-747` | Run 1 | Chat retries are quarantined | 747 turns a chat retry into a quarantine | Holds |
| C2 | `LIB/delivery.ts:179-189` | Run 2 | Quiet for a streak above 1 | 179 sets `quiet`, 182-186 drop the declared targets and 189 returns the quiet entry | Holds |
| C2 | `LIB/runner.ts:2127-2130` | Run 2 | The real count passes once failure 1 was told | 2130 sets the streak to the count when told, else 1 | Holds |
| C2 | `LIB/runner.ts:2137-2163` | Run 2 | Fatigue runs after the record's sends are fixed | `writeTerminal` at 2137, `evaluateFatigue` at 2150-2163 | Holds |
| C2 | `LIB/routine-state.ts:492-549` | Run 2 | The fatigue stop sends nothing | Writes the item (536), the state (541) and the switch (545) only | Holds |
| C2 | `TESTS/delivery.vitest.ts:231-245` | Run 2 | IO-21 never asserts the senders | Asserts the switch and the item only | Holds |
| C2 | `LIB/delivery.ts:156-158` | Run 2 | The comment implies the item is told | "a streak above one sends nothing until the fatigue stop raises its own item" | Holds |
| C3 | `CLI:234` | Run 2 | `remember` takes list and forget | `REMEMBER_OPTIONS` holds `list`, `json` and `forget` | Holds |
| C3 | `CLI:286` | Run 2 | `chat` takes the other forms | Options include `transcript`, `list`, `reset`, `delete`, `prune`, `search` and `rename` | Holds |
| C3 | `CMD/bots-run-auto.yaml:37-39` | Run 2 | One input per verb | `message` at 37 and `fact` at 39 | Holds |
| C3 | `CMD/bots-run-auto.yaml:54-56` | Run 2 | Only `--message` and a plain fact run | 54 runs `chat ... --message`, 56 runs `remember '{fact}'` | Holds |
| C3 | `SKILL/skilled-bot-execution/SKILL.md:25` | Run 2 | The mode promises add, list or forget | "A request to add, list or forget a fact in a bot's memory." | Holds |
| C4 | `TUI/src/update/overlay.rs:82-87` | Runs 1 and 3 | Close drops the panel with no save | Sets `overlay` to `None` under "The answer in flight still lands" | Holds |
| C4 | `TUI/src/update/lists.rs:333-341` | Run 1 | The walk saves drafts | `open_waiting` at 333 saves at 335-341 | Holds |
| C4 | `TUI/src/update/overlay.rs:57-63` | Run 1 | Opening restores a saved draft | Takes the draft for an Idle item | Holds |
| C4 | `TUI/src/update/overlay.rs:436-443` | Run 3 | No panel, early return | Returns at 441-443 when no overlay is open | Holds |
| C4 | `TUI/src/update/answers.rs:24-64` | Run 3 | The `Err` arm writes only the status line | 59-64 set `last_error` and nothing else | Holds |
| C4 | `TUI/src/update/lists.rs:334-342` | Run 3 | The walk skips Sending | 336 tests that the phase is not Sending | Holds |
| C4 | `TUI/src/keys/overlay.rs:149-157` | Run 3 | Esc closes in any phase but a confirm | `When::NotConfirming` maps to `Action::Close` | Holds |
| C4 | `TUI/src/keys/chat.rs:164` | Run 3 | Chat's Esc keeps the draft | 164-172, "Stop typing and keep the draft" | Holds |
| C5 | `.skilled/scripts/git-hooks/post-commit:153-155` | Run 1 | Both streams discarded, failure swallowed | 153 sends stdout and stderr to /dev/null, and 155 ends the block with an or-true | Holds |
| C5 | `LIB/request-queue.ts:222-228` | Run 1 | The marker stays after a failed rename | 225: "The marker stays, so this event is lost rather than ever run twice." | Holds |
| C5 | `SPECS/004-continuous-improvement/cycles.md:23` | Run 1 | Cycle 04 held this hook check | Line 23 is cycle 04's row. The held P2 "the commit-trigger check ignoring the hook" is in line 24 and concerns setup's check of the hook's install (`review/cycle-04/review-report.md:49`) | Fails |
| C6 | `TUI/src/layout/chat.rs:176-185` | Run 3 | Resend for any `ChatSend` line with a draft, no target check | 179-185 test the mode and the draft only | Holds |
| C6 | `TUI/src/state/chat.rs:490-494` | Run 3 | "Enter sends it again" while typing | At 493 | Holds |
| C6 | `TUI/src/update/chat.rs:1136-1152` | Run 3 | The refused text goes into no other draft | Doc comment 1137-1140, early return 1149-1151 | Holds |
| C6 | `TUI/tests/chat.rs:3962-3968` | Run 3 | tx_06 checks the draft and the status row only | As cited | Holds |
| C6 | `TUI/src/update/chat.rs:1040-1050` | Run 3 | The failed turn needs `here` | 1043 `if here` | Holds |
| C6 | `TUI/src/update/chat.rs:1147-1151` | Run 3 | The draft restore needs `here` | As cited | Holds |
| C6 | `TUI/src/update/reads.rs:291-308` | Run 3 | Another bot's read replaces the history | `seed_history` replaces it when the bot changes | Holds |
| C6 | `TUI/src/update/chat.rs:1287-1290` | Run 3 | The queued line's note names the bot | 1287 calls `bot_name`, and the sentence starts at 1285 | Holds |
| C6 | `TUI/src/update/mod.rs:88-97` | Run 3 | `drop_stale_failed_turn` clears another view's turn | 89-97 | Holds |
| C7 | `LIB/status.ts:615-616` | Run 2 | Intake ids get no row | 615 comment, 616 `isBotId` filter | Holds |
| C7 | `LIB/installer.ts:119-137` | Run 2 | The port guard covers hub jobs only | 129-132 reserve the Signal daemon and WhatsApp listener ports | Holds |
| C7 | `LIB/installer.ts:163-165` | Run 2 | `isBotId` rejects intake ids | 164 | Holds |
| C7 | `LIB/event-intake.ts:392-396` | Run 2 | A held port is one refusal | 393-395 resolve `intake-listen-failed` | Holds |
| C7 (claim) | Run 2's smallest change | Run 2 | A note for each install check not `ok` reports the failure | `LIB/installer.ts:1870-1871` set the status from install drift only, so a loaded job that refuses reads `ok` | Fails. Fix corrected |
| C8 | `CMD/bots-run-presentation.txt:74-82` | Run 1 | No output field on success | 75-81 hold the verb, target, input and exit only | Holds |
| C8 | `CMD/bots-run-presentation.txt:85-91` | Run 1 | The failure template quotes the output | The output field is at 89 | Holds |
| C8 | `CMD/bots-schedule-presentation.txt:63-72` | Run 2 | No output field on success | As cited | Holds |
| C8 | `CMD/bots-schedule-presentation.txt:69` | Run 2 | "none" for non-bot jobs | As cited | Holds |
| C8 | `CMD/bots-schedule-auto.yaml:46` | Run 2 | Report the verb's own output for non-bot jobs | As cited | Holds |
| C8 | `CLI:3007-3014` | Run 2 | Install prints its next fire and check | At 3013 and 3014 | Holds |
| C8 | `CLI:3056-3060` | Run 2 | Preview prints the zone and slots | As cited | Holds |
| C8 | `LIB/status.ts:815` | Run 2 | Status covers installed, unheld bot schedules | Doc comment at 814-817 | Holds |

### 10.2 Evidence this synthesis added

| Item | Evidence | What it shows |
|---|---|---|
| C1 | `LIB/request-drain.ts:671-674` and `:683` | A conversation with a live claim elsewhere is held, and its new line gets no drain line |
| C1 | `LIB/request-queue.ts:553` | A claim whose owner is alive is not orphaned |
| C1 | `LIB/plist-render.ts:433`, `LIB/systemd-render.ts:275` | The drain job wakes whenever the inbox holds a request |
| C1 | `SKILL/skilled-bot-execution/references/run-queue-and-answer.md:54` | Chat exits 6 "when the line was saved and waits" |
| C1 | `SKILL/USER-GUIDE.md:712` and `:1463` | A waiting chat line exits 6, and the screen restores a line on exit 1 only "with a failed run" |
| C1 | `TUI/src/cli/write.rs:456`, `TUI/src/state/status.rs:125` | Exit 6 becomes a waiting notice with no key |
| C1 | `TESTS/race.vitest.ts:120` | Two drains forced to race report a lost claim in more than half the rounds |
| C2 | `LIB/routine-state.ts:39` | The default threshold is 10 |
| C5 | `SKILL/ARCHITECTURE.md:777`, `SKILL/USER-GUIDE.md:2179` | The hook's silence is documented |
| C5 | `TESTS/post-commit-leg.test.sh:132` and `:145-150` | Stderr is checked only with no config. The no-identity case checks the exit and the state root |
| C5 | `.skilled/hooks/hook-flags.env.example:27` | `SYSTEM_BOTS_ENQUEUE_DISABLED=1` switches the leg off |
| C6 | `TUI/src/update/chat.rs:712-723` | Enter sends the shown draft |
| C6 | `TUI/src/cli/write.rs:447-453` | Only exits 2 and 4 are refusals, and both come before the drain |
| C7 | `CLI:2729` | A bind refusal exits 4 |
| C7 | `LIB/status.ts:368` and `:382-384` | Bot rows flag a loaded job with a non-zero last exit |
| C7 | `LIB/systemd-seams.ts:173-182` | The systemd seam answers `print` from `ExecMainStatus` |
| C7 | `LIB/status.ts:994` | Notes print as `note:` lines |
| C8 | `CLI:1580` | The chat reply prints on stdout |
| C9 | `run-queue-and-answer.md:44`, `SKILL/USER-GUIDE.md:2177` and `:2567` | The mode reference's drain row omits exit 1's meaning. The guide states it, and a chain's first drain always leaves a request |
| C10 | `run-queue-and-answer.md:47-48` | The mode reference documents `--scope always --expires` |
| C13 | `LIB/request-queue.ts:674`, `:695` and `:707-719` | `quarantineRequest` is the only writer of `quarantine/`, and nothing moves a request out |
| C19 | `LIB/conversation.ts:967-991` | Deleting a chat clears its prompts in `done/` and `quarantine/` |
| C20 | `SKILL/hub-router.json` | Status holds "bot runs", and the run mode holds "bots run" |
| R13 (demoted) | `LIB/request-drain.ts:271-293` and `:798` | Every chat quarantine appends its cause as the bot's failed reply |
| R24 (demoted) | `TUI/src/components/header.rs:187-188`, `TUI/src/screens/inbox.rs:250-256` | The label means the newest read, and a stale Inbox dates itself |
| O7 | `CMD/bots-schedule-auto.yaml:13`, `SKILL/skilled-bot-scheduling/SKILL.md:62` | `approvals: none` beside "Confirm before an install" |
| O12 | `CLI:3480-3482`, `:3490` and `:3534` | `bots routines` exits 0 after its read failures |

### 10.3 Items 9 to 20

| Item | Citations re-opened | Verdict |
|---|---|---|
| C9 | `CLI:974-976`, `CMD/bots-run-auto.yaml:58-59` | Both hold |
| C10 | `CMD/bots-run-auto.yaml:33-34` and `:53`, `CLI:74-81` | All hold |
| C11 | `LIB/status.ts:411-423`, `:971` and `:977`, `LIB/runner.ts:1326-1339`, `LIB/channel-queue.ts:517-539` | All hold |
| C12 | `CMD/bots-run-auto.yaml:22`, `:38` and `:55`, `CLI:139-140` | All hold |
| C13 | `LIB/request-queue.ts:681-720`, `SKILL/USER-GUIDE.md:2782`, `SPECS/001-headless-bots-first-build/005-request-pipeline/decision-record.md:190-191` | All hold |
| C14 | `TUI/src/components/inbox_row.rs:51-54`, `TUI/src/state/attention.rs:43-47`, `TUI/src/state/status.rs:145-153`, `TUI/src/components/tab_bar.rs:193`, `TUI/src/components/chat_status.rs:75` | All hold |
| C15 | `TUI/src/components/scroll_marker.rs:73-75`, `TUI/src/layout/chat.rs:553-557`, `TUI/src/state/context.rs:103-106`, `TUI/src/keys/chat.rs:38-56`, `TUI/src/update/mod.rs:446-449`, `TUI/src/update/chat.rs:186-203`, `TUI/tests/chat.rs:2903-2911` | Six hold. `TUI/src/update/mod.rs:446-449` drifted one line: the arm that does nothing for an unresolved key is now at 450 |
| C16 | `TUI/src/keys/shell.rs:137-141`, `TUI/src/state/context.rs:101`, `TUI/src/state/palette.rs:221-226` | All hold |
| C17 | `CMD/bots-create-auto.yaml:42` and `:44`, `SKILL/skilled-bot-creation/SKILL.md:49` | All hold |
| C18 | `.skilled/commands/bots/run.md:13` | Holds. Among the three verbs, a grep of `.skilled/commands` finds only `bots workflow check`, in the doctor presentation |
| C19 | `LIB/repo-config.ts:28-40`, `LIB/request-queue.ts:583-585` | Both hold |
| C20 | `SKILL/ROUTER.md:54`, `SKILL/hub-router.json`, `SKILL/ARCHITECTURE.md:82`, `CLI:3909-3915` | All hold. The drift in `ARCHITECTURE.md:82` is the finding itself |

---

## 11. Evidence Limits

- **Nothing was run.** No test, build, live bot, host scheduler, channel or screen ran in any source run or in this synthesis. All evidence is source code, records and test source at `df6c66b8245`.
- **Command-route items are LLM-executed workflows.** For C3, C8, C9, C10, C12, C17 and C18 the evidence shows that the asset directs the wrong action or omits the right one. It does not show that every executor takes that path.
- **No frequency was measured.** That covers C1's held-conversation path and claim race, how many bots set `onFailure` (C2), how often an enqueue is refused (C5), intake port conflicts (C7) and disk growth from `done/` (C19).
- **C1's ordinary path needs the drain job installed and a busy bot.** Both conditions come from the code and from the guide's own advice to install the drain job (`SKILL/USER-GUIDE.md:2177`), not from field data.
- **C7's corrected fix was read, not run.** It relies on launchd's `last exit code` and the systemd seam's `ExecMainStatus` both reflecting exit 4 from a refusing intake job.
- **Every history check was lexical,** in all three runs and in this synthesis. A ruling worded differently could exist (open questions 2 and 9).
- **Host single-instance behavior for timer jobs is inference.** It backs the lock elimination (open question 3).
- **Line numbers are measured at `df6c66b8245`** and will drift as the code changes. The verification table records them as they stand at that commit.
