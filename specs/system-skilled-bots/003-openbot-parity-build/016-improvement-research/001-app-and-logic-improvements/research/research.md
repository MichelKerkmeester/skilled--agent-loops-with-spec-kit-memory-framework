# Research: app UI, UX and skilled-bots logic improvements after the OpenBot parity build

Fifteen expansive fan-out iterations, five on the `fable` lineage (Fable 5.2 medium through `cli-claude-code`) and ten on the `vibe` lineage (Vibe `deepseek-flash` at max). This file is the run's canonical synthesis. Each lineage's own synthesis sits under `research/lineages/<label>/research.md`.

---

## 1. Summary

The parity build left the surface sound. Rate limits, duplicate protection, chat linking, schedule overlap, missed-slot handling and the fatigue stop match OpenBot's rules or the platform's. The room to improve sits in five places.

1. **Friction already on record.** The 015 review deferred 123 P2 advisories as the starter for a later packet [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/review-report.md:104]. The ones an operator meets first are a clipped approval question, four chat tab defects and a roster gap that lets a removed actor keep starting chat runs.
2. **The screen teaches and the CLI does not.** Every pane in `bots-tui` carries an empty state that explains its feature [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49], while the CLI prints one bare line or nothing. Yet the screen is the harder surface to reach, because `bots ui` refuses when no binary is built [SOURCE: .skilled/bin/bots.cjs:1997].
3. **Routines hide what the runtime already knows.** Next fire, last run and missed slots are computed but never shown [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700], and a failing routine with a delivery target repeats its failure message where OpenBot sends one [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120].
4. **Channels work only while someone keeps a listener running.** Nothing restarts a listener and no surface shows that one is down [SOURCE: .skilled/bin/bots.cjs:106]. Answered prompts are never edited and a typed message gets no receipt.
5. **Records name people but never the surface.** A chat answer and a terminal answer are the same bytes once written [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44].

Thirty-eight opportunities are ranked in section 11. Fifteen are High value, and ten of those cost one small phase each.

---

## 2. Research Question and Scope

Which further app UI, UX and general skilled-bots logic improvements would an operator want after the OpenBot parity build, across the `bots-tui` terminal screen, the `bots` CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels?

Out of scope: building any opportunity, any product edit and the frozen decisions D1 to D6. No recommendation may let a bot start, queue, schedule or answer another bot.

---

## 3. Method and Evidence Base

- **Run shape.** One `/deep:research:auto` fan-out with `--depth-mode=expansive` and `--stop-policy=max-iterations`. Six depth-1 frontier nodes were seeded and dealt round-robin. The `fable` lineage took the terminal screen, routines and conversations nodes (F-1-001, F-1-003, F-1-005). The `vibe` lineage took the CLI friction, approvals and memory and skills nodes (F-1-002, F-1-004, F-1-006). The partition is recorded in `research/orchestration-summary.json`.
- **Sources.** The OpenBot source at `specs/system-skilled-bots/context/OpenBot-main`, web reads on comparable terminal UI tools, agent schedulers and chat platforms, and the 013 run results with the 015 review findings.
- **Citations.** Product claims carry a source tag with a repository path and a line, and web claims carry their URL. No product file was changed.
- **Merge rule.** Each row in section 11 names the lineage rows it came from in its Evidence cell ("Lineage rows: fable 5, vibe 7 and 14"). Two rows that proposed the same change were merged into one. Four rows come from Vibe iteration findings its own table did not carry, and each says so. Three Vibe plan seeds had their file references made exact.
- **Ranking rule.** Value first (High, Medium, Low), then cost inside a value band (S, M, L). Inside one band, safety and recorded operator friction rank ahead of convenience.

---

## 4. Terminal Screen

- **The palette is a key cheat sheet.** Its entries are the key rows of the shell, list and overlay tables [SOURCE: .skilled/crates/bots-tui/src/keys.rs:791], where Textual's palette runs commands (https://textual.textualize.io/guide/command_palette/) and k9s has a command field (https://k9scli.io/topics/commands/).
- **Only inbox rows open and no list filters.** `Enter` is bound to the inbox tab only [SOURCE: .skilled/crates/bots-tui/src/keys.rs:288], and list rows are select, page and open [SOURCE: .skilled/crates/bots-tui/README.md:137].
- **One write.** The screen answers a needs-you item and writes nothing else [SOURCE: .skilled/crates/bots-tui/README.md:17], so pausing or running a bot means leaving it.
- **The approval overlay clips long text** (F111) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:116], and the chat tab carries four deferred defects [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:111].
- **The empty states are the strength to copy.** The routines pane draws three lines that define a routine [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49], and the screen tells a failed read from an empty list [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:103].

---

## 5. The bots CLI

- **The routines row drops what the JSON carries.** The text row shows only the first start and no instruction [SOURCE: .skilled/bin/bots.cjs:1963].
- **Refusals hide their cause.** A routine floor violation read as `checker-failed` in the 013 run [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37], and six exit codes cover every refusal cause [SOURCE: .skilled/bin/bots.cjs:130]. A failing `--json` call still writes only prose [SOURCE: .skilled/bin/bots.cjs:175].
- **The skilled tree is passed on every call.** The repository config has a slot for every default but that one [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:45], and three 013 scenarios had to be rewritten to pass it [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:25].
- **`bots ui` refuses with no next step** when the crate or the binary is missing [SOURCE: .skilled/bin/bots.cjs:1985].

---

## 6. Routines

- **The routines payload carries no time** [SOURCE: .skilled/crates/bots-tui/src/model.rs:157], though the runtime computes a next fire [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700] and names each fire's slot and lateness [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:5]. The state file records no last run and no missed fire [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44].
- **Failure messages repeat** on every failed run until the stop at ten [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38].
- **One start per routine and no preview.** Several cron starts are refused [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95], and the schedule verb is install and uninstall only [SOURCE: .skilled/bin/bots.cjs:55]. Kubernetes names a zone per CronJob (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/).

---

## 7. Approvals and Records

- **Approval is once or deny.** The overlay offers two keys [SOURCE: .skilled/crates/bots-tui/src/keys.rs:330] that mirror the runtime's two scopes [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30], and the CLI refuses stored scopes on purpose [SOURCE: .skilled/bin/bots.cjs:68].
- **No surface on the record.** A needs-you answer stores who and when but not where [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44], and the run record repeats the pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1].
- **No way to list run records** short of reading the state root [SOURCE: .skilled/bin/bots.cjs:116].

---

## 8. Conversations and Messaging Channels

- **No listener supervision.** `channel listen` runs until stopped [SOURCE: .skilled/bin/bots.cjs:106], though a per-channel listen lease already sits on disk [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630].
- **No edit and no receipt.** No transport declares an edit [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149], and the Telegram transport answers a button press but not a typed line [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:16]. Slack edits a posted message with `chat.update` (https://docs.slack.dev/reference/methods/chat.update/).
- **No WhatsApp window state** [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:950], after which only templates are accepted (https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window).
- **A removed roster actor keeps starting runs** (F069) [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:74].
- **Conversations cannot be listed** [SOURCE: .skilled/bin/bots.cjs:74].

---

## 9. Memory and Skills

- **Memory entries carry no run.** An entry's `source` is a free string, not a run id [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:41], while OpenBot shows where a learned item came from [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:29].
- **A skill proposal ends in a manual move.** The draft is a stub line [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:124], built from one run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:43], and approving it leaves the operator to move the file by hand [SOURCE: .skilled/bin/bots.cjs:73].
- **The memory cap refuses on purpose.** The refusal is deliberate, so a larger cap is not the opportunity [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:25].

---

## 10. At Parity, No Change Recommended

| Area | What holds | Evidence |
|------|------------|----------|
| Missed slots | Summarized and never replayed, OpenBot's "stamp, not a queue" | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:10] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:134] |
| Retries | None for routine runs, the drain re-tries transient causes | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:120] |
| Overlap | A fire that finds the lease held is skipped (https://docs.temporal.io/evaluate/features/schedules) | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:229] |
| Rate limits | 429 and `retry_after` honoured on all three transports | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts:807] |
| Cost records | An unknown cost is null, never zero | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1] |
| Screen contract | `ui-contract-mismatch` refuses a stale screen | [SOURCE: .skilled/bin/bots.cjs:2003] |

---

## 11. Recommendations

Ranked by value against cost. Value is High, Medium or Low. Cost is S for one small phase, M for one full phase and L for a phase parent. In every row the actor is the operator or the runtime acting on the operator's settings.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
|----|-------------|------|-------|------|----------|-----------|
| IO-01 | Wrap and scroll the approval overlay's question and options, so nothing is approved unread | Terminal screen, approvals | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:116] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:5] Lineage rows: fable 1. | Phase "overlay shows the whole question". Scope: wrap the question and each option to the panel width and scroll past the panel height. Files: `.skilled/crates/bots-tui/src/view/overlay.rs`, `.skilled/crates/bots-tui/src/keys.rs`, `.skilled/crates/bots-tui/tests/answer_flow.rs`. First acceptance check: a render test with a 400 character question draws every word across wrapped rows at 80 by 24. |
| IO-02 | Gate chat-started runs on the roster, drop pending link codes on unlink and lock roster writes | Channels | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:7] Lineage rows: fable 2. | Phase "only a roster actor acts from a chat". Scope: check the roster before a linked chat enqueues a run, clear pending codes in unlink, hold the channel lock around roster writes. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `runtime/tests/channel-link.vitest.ts`. First acceptance check: a test removes an actor from the roster, sends a chat line from their linked chat and asserts no request is queued and reply M14 is sent. |
| IO-03 | Send one failure message on the first failure after a success, then stay quiet until the fatigue stop | Routines | High | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:120] Lineage rows: fable 3. | Phase "one failure notice per streak". Scope: pass the failure streak into delivery resolution and send the failure message only when the streak is one; a local-only bot gets one inbox notice instead. Files: `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts`, `runner.ts`, `routine-state.ts`, `runtime/tests/delivery.vitest.ts`. First acceptance check: a test drives three failed runs of one bot with an `onFailure` target and asserts exactly one queued failure entry. |
| IO-04 | Name the refusal inside a checker failure so a routine floor violation reads as `routine-floor-15-minutes` rather than `checker-failed` | CLI | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37] Lineage rows: vibe 5. | Phase bots CLI refusals: touch .skilled/bin/bots.cjs and the refusal line tests; first check: a BOT.md with a five-minute cron prints the named refusal |
| IO-05 | Persist the skilled tree as a repository default in bots/config.json and make the skilled-tree and runner refusals name the path tried and the fix | CLI | High | S | The 013 run rewrote three scenarios because the tree had to be passed on every call [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:25] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:28]. The repository config has a slot for every default but the skilled tree [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:45], and the installer already resolves the tree [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:419]. gh persists settings through a config verb (https://cli.github.com/manual/gh_config). From lineage vibe iteration 5, which its table did not carry. | Phase "the tree is remembered". Scope: an optional `skilledTree` key in `bots/config.json` read below the flag, and refusal details for `skilled-tree-refused` and `runner-unresolved` that name the path tried and the fix. Files: `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts`, `installer.ts`, `.skilled/bin/bots.cjs`, `runtime/tests/repo-config.vitest.ts`. First acceptance check: with `skilledTree` set in a scratch checkout config, `bots schedule install <id>` run from a worktree without `--skilled-tree` resolves the primary tree and exits 0. |
| IO-06 | Fix the chat tab's four deferred defects: caret, picker window, picker keyed by bot id, send pinned to its conversation | Terminal screen | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:112] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:111] Lineage rows: fable 4. | Phase "chat tab holds its place". Scope: place the cursor in the composer, window the bot picker, select by bot id and keep an in-flight send bound to the bot it was sent to. Files: `.skilled/crates/bots-tui/src/state.rs`, `src/view/panes.rs`, `tests/chat.rs`. First acceptance check: a test reorders the status rows while the picker is open and asserts `Enter` still chooses the bot that was highlighted. |
| IO-07 | Print the cargo build command and a fallback when `bots ui` finds no binary, instead of a bare refusal | TUI | High | S | [SOURCE: .skilled/bin/bots.cjs:1997] Lineage rows: vibe 4. | Phase bots-tui launch: touch .skilled/bin/bots.cjs and the ui verb test; first check: `bots ui` with no binary prints the build command and exits 4 |
| IO-08 | Print the routine's own instruction and every start in the `bots routines` text row, not only the first start | CLI | High | S | [SOURCE: .skilled/bin/bots.cjs:1963] Lineage rows: vibe 1. | Phase bots CLI routines verb: touch .skilled/bin/bots.cjs and the routines verb test; first check: `bots routines` on a two-start routine prints the what field and both starts |
| IO-09 | Give every CLI empty state a second teaching line, copying the screen's routines and inbox copy | CLI | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49] Lineage rows: vibe 3. | Phase bots CLI output: touch .skilled/bin/bots.cjs and the verb output tests; first check: `bots routines` on a repository with no routine prints a line that says what a routine is |
| IO-10 | Print the count of prompts a chat is holding in `bots channel list`, from the index the verb already reads | Channels | High | S | [SOURCE: .skilled/bin/bots.cjs:1163] Lineage rows: vibe 2. | Phase messaging channels list verb: touch .skilled/bin/bots.cjs and the channel list test; first check: `bots channel list` prints a held line for a chat with one open prompt |
| IO-11 | Show each routine's clock: record the last run and its outcome in the routine state, report a skipped slot as missed without replaying it, and put next fire, last run and the missed-slot summary on the routines payload and the Routines tab | Routines, terminal screen | High | M | [SOURCE: .skilled/crates/bots-tui/src/model.rs:157] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:700] (https://docs.temporal.io/cli/schedule/) [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44] Lineage rows: fable 5, vibe 7 and 14. | Phase "routines show their clock". Scope: record the last run id, instant and outcome in the routine state file, report a skipped slot as a missed line without firing it, and add `nextFireAt`, `lastRun` and `lastFire` (slot, lateness, slots stood in for) to each routine row as additive fields drawn in the row and detail. Files: `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts`, `routine.ts`, `status.ts`, `slot-accounting.ts`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/src/model.rs`, `src/view/panes.rs`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`. First acceptance check: `bots routines --json` for an installed cron bot prints a parseable `nextFireAt` later than now and the last run id after one fire. |
| IO-12 | Turn the palette into a command surface with operator verbs: run now, pause, resume, enable, disable, open item, go to bot | Terminal screen | High | M | [SOURCE: .skilled/crates/bots-tui/src/keys.rs:808] [SOURCE: .skilled/crates/bots-tui/README.md:17] (https://textual.textualize.io/guide/command_palette/) Lineage rows: fable 7. | Phase "the palette runs operator verbs". Scope: add palette entries that call the existing `run`, `pause`, `resume`, `enable` and `disable` verbs for the selected bot through the write worker, each behind a confirm line; the operator stays the actor. Files: `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/cli.rs`, `src/data.rs`, `tests/render_keys.rs`. First acceptance check: a test selects a routine, runs "pause" from the palette and asserts the fake CLI received `pause -- <bot id>`. |
| IO-13 | Keep channel listeners alive with a launchd job per listener and show listener health from the listen lease | Channels | High | M | [SOURCE: .skilled/bin/bots.cjs:106] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630] Lineage rows: fable 6. | Phase "listeners survive a reboot". Scope: `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer; `channel list`, `status` and the screen header read the lease and print up-since or down. Files: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `channel.ts`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/src/view/header.rs`. First acceptance check: with no listener running, `bots channel list --json` reports the linked channel with `listener: down`. |
| IO-14 | Record the surface an answer came from on the needs-you item and the run record, so a chat answer and a terminal answer differ | Approvals | High | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44] Lineage rows: vibe 6. | Phase approval records: touch needs-you.ts, answer.ts, run-record.ts and their tests; first check: an answer from a chat writes a surface field the item read returns |
| IO-15 | Add a verb that lists run records newest first, with bot, exit, duration and cost | Records | High | M | [SOURCE: .skilled/bin/bots.cjs:116] Lineage rows: vibe 8. | Phase run records: touch .skilled/bin/bots.cjs and a new records read module under `.skilled/skills/system-skilled-bots/runtime/lib/`; first check: the verb prints one line per record in the state root |
| IO-16 | Give every screen failure a next step and never draw wrong data: re-run line after a timed-out answer, cancelled read not shown as timeout, no foreign rows on the first poll, a broken payload shown as an error | Terminal screen | Medium | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:110] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:113] Lineage rows: fable 8. | Phase "the screen tells the truth on failure". Scope: close F105, F030, F109 and F108. Files: `.skilled/crates/bots-tui/src/cli.rs`, `src/state.rs`, `src/model.rs`, `src/view/overlay.rs`, `tests/answer_flow.rs`. First acceptance check: a test times out an answer and asserts the overlay draws the exact `bots answer` command to re-run. |
| IO-17 | Tell a failed read from an empty list in the CLI, as the screen already does | CLI | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:103] Lineage rows: vibe 9. | Phase bots CLI output: touch .skilled/bin/bots.cjs and the verb output tests; first check: a damaged state file prints a failed-read line rather than an empty line |
| IO-18 | Add a read-only schedule preview that prints the phrase, the time zone and the next five fire times before install | Routines, CLI | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:167] [SOURCE: .skilled/bin/bots.cjs:55] (https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/) Lineage rows: fable 9. | Phase "see the schedule before it is live". Scope: `bots schedule preview <id>` over the existing translator and slot lister; no write. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/slot-lister.ts`, `cron-translator.ts`, `runtime/tests/cron-translator.vitest.ts`. First acceptance check: preview of `0 9 * * 1-5` prints five weekday slots at 09:00 with the zone named and exits 0 without touching launchd. |
| IO-19 | Answer a typed chat message at once with "received, run started", and a typing action where the platform has one | Channels | Medium | S | [SOURCE: .skilled/bin/bots.cjs:75] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts:16] Lineage rows: fable 10. | Phase "a chat message gets a receipt". Scope: one reply-table line sent when a linked chat's message is queued as a run. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `runtime/tests/channel-conformance.vitest.ts`. First acceptance check: the conformance test asserts every transport queues the receipt line before the run's reply. |
| IO-20 | Warn at link time that a group chat can receive a prompt it cannot answer | Channels | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:546] Lineage rows: vibe 11. | Phase messaging channels link: touch channel-link.ts and the channel link verb; first check: linking a group chat prints the warning |
| IO-21 | Make the fatigue threshold a repository setting and name the dominant failure in the question | Routines | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38] Lineage rows: vibe 10. | Phase routines fatigue: touch routine-state.ts, repo-config.ts and the routines verb; first check: a config with a threshold of three fatigues on the third failure |
| IO-22 | Record the run that wrote each memory entry, so a stored fact traces back to its run | Memory | Medium | S | A memory entry carries `type`, `date`, `actor`, `source` and `text`, and `source` is a free string rather than a run id [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:41]. OpenBot shows the conversations and recordings a learned item came from [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:29]. From lineage vibe iteration 3, which its table did not carry. | Phase "memory names its run". Scope: an optional `runId` on a memory entry, written when a confirmed proposal stores the entry and printed by the memory read. Files: `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts`, `answer.ts`, `runtime/tests/memory.vitest.ts`. First acceptance check: a test confirms a memory proposal raised by run R and asserts the stored entry carries R. |
| IO-23 | Print a duration on the status row, from the dispatch instant and the measured elapsed minutes | Records | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1] Lineage rows: vibe 12. | Phase status index: touch status.ts and the status formatter; first check: a finished run row prints its duration |
| IO-24 | Compute the routine failure streak once per call instead of once per bot | Routines | Medium | S | [SOURCE: .skilled/bin/bots.cjs:1950] Lineage rows: vibe 13. | Phase bots CLI routines verb: touch .skilled/bin/bots.cjs and the routines verb test; first check: a twenty-bot repository reads the records folder once |
| IO-25 | List ergonomics on every tab: `/` filter, `Enter` drill-in from Activity and Routines, `r` refresh, `j` and `k`, and `?` as a help view | Terminal screen | Medium | M | [SOURCE: .skilled/crates/bots-tui/src/keys.rs:288] [SOURCE: .skilled/crates/bots-tui/README.md:137] (https://k9scli.io/topics/commands/) Lineage rows: fable 11. | Phase "lists you can drive". Scope: a filter line per list, `Enter` on a needs-you activity row opens its inbox item and on a routine opens its last run, a refresh key, vim motion keys, a dedicated help view. Files: `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/view/panes.rs`, `src/view/footer.rs`, `tests/panes.rs`. First acceptance check: a test types `/pb-` on the Activity tab and asserts only rows whose bot id contains `pb-` are drawn. |
| IO-26 | Give a failing `--json` call one structured error object with its reason and its failure class, read from the refusal taxonomy the runtime already holds | CLI | Medium | M | Six exit codes cover the refusal causes, so a caller reads prose to tell them apart [SOURCE: .skilled/bin/bots.cjs:130] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:144]. Eight verbs take `--json` and a failing call still writes only prose to stderr [SOURCE: .skilled/bin/bots.cjs:175]. oclif routes thrown errors to a JSON error with suggestions (https://oclif.io/docs/commands/). From lineage vibe iteration 4, which its table did not carry. | Phase "errors a script can read". Scope: under `--json`, one JSON object on stderr per refusal with `reason`, `class` and `detail`, the prose line kept without `--json`, exit codes unchanged. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`, and a new CLI error test under `runtime/tests/`. First acceptance check: a test runs a refusing verb under `--json` and asserts stderr holds one parseable JSON object whose `reason` matches the prose refusal. |
| IO-27 | Edit an answered prompt in place on Slack and Telegram to show who answered and how | Channels | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:149] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:752] (https://docs.slack.dev/reference/methods/chat.update/) Lineage rows: fable 12. | Phase "an answered prompt says so". Scope: declare `edit` for Slack and Telegram, keep the platform message id the sent record already maps, and rewrite the prompt on any answer, including one given from the terminal. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts`, `channel-queue.ts`. First acceptance check: a test answers an item from the terminal and asserts the Slack adapter received one `chat.update` for the prompt's message id. |
| IO-28 | Track the WhatsApp customer service window per linked chat and name the refusal when it is closed | Channels | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:950] (https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window) Lineage rows: fable 13. | Phase "WhatsApp knows its window". Scope: record the last inbound instant per chat, mark a send outside 24 hours as `whatsapp-window-closed` before any network call, show it in `channel list`; a template fallback is a later step. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts`, `channel-queue.ts`, `channel.ts`, `runtime/tests/channel-transports.vitest.ts`. First acceptance check: a test sets the last inbound to 25 hours ago and asserts the entry ends `failed` with reason `whatsapp-window-closed` and no fetch call. |
| IO-29 | Make an approved skill proposal land as a skill: install the confirmed draft under the skills folder, check that it loads inside the byte budget, and seed the draft with the run's steps instead of a stub line | Skills | Medium | M | The draft is a stub the operator must rewrite [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:124], a proposal is built from one run [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts:43], and approving it ends in a manual file move [SOURCE: .skilled/bin/bots.cjs:73]. The 013 run found the skill budget diagnostics weak [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-rest.csv:13]. OpenBot reviews and approves learned skills in one surface [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md:78]. From lineage vibe iteration 3, which its table did not carry. | Phase "an approved skill loads". Scope: on the operator's approval of a skill proposal, write the draft to its skill folder, run the skill loader over it and refuse with a named reason when it is over budget, and put the run's recorded steps in the draft body. Files: `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts`, `skills.ts`, `answer.ts`, `.skilled/bin/bots.cjs`, `runtime/tests/skill-proposal.vitest.ts`. First acceptance check: a test approves a proposal and asserts the skill file exists and the loader reads it within the 16 KiB budget. |
| IO-30 | Add a first-run check page to the screen that names what is installed and what is missing | TUI | Medium | M | [SOURCE: https://github.com/asheshgoplani/agent-deck/pull/3056] Lineage rows: vibe 15. | Phase bots-tui first run: touch `.skilled/crates/bots-tui/src/view/panes.rs`, `src/view/mod.rs` and the snapshot tests in `.skilled/crates/bots-tui/tests/panes.rs`; first check: a repository with no bot draws the check page |
| IO-31 | A bounded standing grant: one action kind, one bot, an expiry, given and revoked by the operator | Approvals | Medium | L | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:30] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:32] (https://developers.openai.com/codex/agent-approvals-security.md) Lineage rows: fable 18. | Phase parent "standing grants", after IO-01. Scope: a grant store under the state root, a ladder rung that reads it, an expiry, a list and revoke verb, and an overlay key that names kind, bot and expiry before it grants. Files: `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts`, `needs-you.ts`, `answer.ts`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/src/keys.rs`, `src/view/overlay.rs`. First acceptance check: a decision record states whether a stored grant is wanted at all; if yes, a test grants `send` for one bot for one hour and asserts the next `send` item of that bot does not ask and the one after expiry does. |
| IO-32 | Serve small and plain terminals and fix the doc drift: frame between the size floor and the mockup size, a true `--ascii`, all five flags in the README, the stale WhatsApp comment | Terminal screen, docs | Low | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:118] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:119] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:124] Lineage rows: fable 14. | Phase "plain terminals and true docs". Scope: close F113, F114 and F041 and correct the comment. Files: `.skilled/crates/bots-tui/src/view/mod.rs`, `src/theme.rs`, `README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts`. First acceptance check: a render test under `--ascii` asserts every drawn byte is below 0x80. |
| IO-33 | List a bot's conversations and pick one on the chat tab | Conversations | Low | S | [SOURCE: .skilled/bin/bots.cjs:74] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:5] Lineage rows: fable 15. | Phase "find a conversation". Scope: `bots chat <id> --list [--json]` and a conversation picker beside the bot picker. Files: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, `.skilled/crates/bots-tui/src/state.rs`, `src/view/panes.rs`. First acceptance check: after two named conversations exist, `bots chat <id> --list --json` prints both names with their last message time. |
| IO-34 | Print how many rows `status --unregister` hid | Records | Low | S | [SOURCE: .skilled/bin/bots.cjs:1826] Lineage rows: vibe 17. | Phase status index: touch status.ts and the status verb; first check: unregistering an identity with two rows prints two |
| IO-35 | Add a who-keeps-trying view over the non-approver counts the index already keeps | Channels | Low | S | [SOURCE: .skilled/bin/bots.cjs:1186] Lineage rows: vibe 18. | Phase messaging channels list verb: touch .skilled/bin/bots.cjs and the channel list test; first check: two refused answers print one line with the count |
| IO-36 | Reconcile the 013 scenario inventory's Verdict column with the executed results file | Docs | Low | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md:14] Lineage rows: vibe 16. | Phase manual testing records: touch `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md`; first check: every inventory verdict matches its results row |
| IO-37 | Allow several cron starts on one routine | Routines | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine.ts:95] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts:18] Lineage rows: fable 16. | Phase "one bot, several schedules". Scope: merge the calendar entries of every cron start into one job, keep the 15 minute floor measured over the merged slots, extend slot accounting. Files: `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts`, `cron-translator.ts`, `slot-lister.ts`, `installer.ts`, `scripts/bot-check.cjs`. First acceptance check: the checker accepts a BOT.md with two cron starts and the rendered plist holds the calendar entries of both. |
| IO-38 | Thread a run's prompt, answer receipt and outcome in Slack | Channels | Low | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:163] (https://docs.slack.dev/reference/methods/chat.postMessage/) Lineage rows: fable 17. | Phase "one Slack thread per run". Scope: store the first message's `ts` per run and send later messages of that run with `thread_ts`. Files: `.skilled/skills/system-skilled-bots/runtime/lib/channel-slack.ts`, `channel-queue.ts`, `channel.ts`. First acceptance check: a test sends a prompt and its answer receipt for one run and asserts the second post carries the first post's `ts` as `thread_ts`. |

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| A retry policy for routine runs | OpenBot rejects it by design and the drain already re-tries transient causes | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:125] | fable 2 |
| Replaying a skipped routine fire | A replay is an unattended run the operator did not schedule, so reporting the miss is the opportunity | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts:10] | fable 2, vibe 7 |
| Bot-authored routines and event-woken goals | A bot would schedule or wake work, which the charter forbids | [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/routines.md:63] | fable 2 |
| OpenBot's 20-enabled cap | Left out by a recorded decision | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/spec.md:115] | fable 2 |
| Answering an approval from a group chat | Refused by design, so the opportunity is a warning at link time | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:750] | fable 3, vibe 8 |
| A new store for listener health | The listen lease file already exists | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel.ts:630] | fable 5 |
| The Rust style advisories F125 to F136 as improvement items | They change no operator outcome | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/fix-ledger.md:130] | fable 4 |
| Treating the memory cap as a defect | The refusal is deliberate, so the opportunity is provenance and review, not a larger cap | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:25] | vibe 3 |
| Reading `ui-not-built` as a defect | Shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command | [SOURCE: .skilled/bin/bots.cjs:1997] | vibe 6 |
| Reading the fatigue threshold as a bug | The 013 run confirms it fires as designed | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:30] | vibe 7 |
| "Failures are silent until the fatigue stop" | The delivery function sends every failed run, which iteration 2's inference missed | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:163] | fable 2, fable 5 |

---

## Divergence Map

- **Saturated directions**: none recorded in the merged registry. Convergence mode was `default` and no divergent pivot ran.
- **Pivots taken**: none. Failed pivots: none. Audited overrides: none.
- **Breadth covered**: all six depth-1 nodes were answered, three per lineage. Fable spent iterations 4 and 5 deepening its own share. Vibe broadened its angle from iteration 4 onward to the error envelope, the skilled-tree default, the screen payload, the routine surface, chat answers, the run record and the day-one journey.
- **Remaining frontier**: none open. No child node was proposed in either lineage.
- This map documents breadth. It does not claim the topic converged: both lineages stopped at their iteration caps.

---

## 12. Open Questions

1. Does the operator want a stored grant at all (the standing-grant row)? The CLI refuses stored scopes "because stored approval rules are not supported" [SOURCE: .skilled/bin/bots.cjs:68], which reads as a deliberate stance.
2. Telegram's update retention while a listener is down rests on secondary pages, so the official method page should be read before the listener row states a recovery guarantee.
3. Whether the new routines payload fields need a contract bump or pass as additive fields under the crate's `serde(default)` reading [SOURCE: .skilled/crates/bots-tui/src/model.rs:156].
4. Absences found by grep (no `thread_ts`, no typing action, no window tracking) should be re-confirmed by the phase that plans each item.

---

## 13. Constraint Check

- **Frozen decisions**: no row proposes any of the three items the parent goal's D6 keeps out.
- **The child-write bar**: the palette row calls `run`, `pause`, `resume`, `enable` and `disable` on the operator's key press, and those verbs are refused inside a bot child [SOURCE: .skilled/bin/bots.cjs:211]. The listener row supervises a listener process, not a bot. The standing-grant row lets the operator pre-approve one action kind for one bot and gives no bot a way to approve, start or answer another.
- **Read-only**: no product file changed. The state root, launchd and the keychain were unchanged across the run.

---

## 14. Risks and Limits

- The `bots-ui` binary is not built in this checkout, so the screen was read from its view modules rather than watched running.
- Vibe web search is unconfirmed, so most URLs come from the Fable lineage. Vibe cites web pages in the error-envelope, skilled-tree and first-run rows.
- One earlier Vibe finding was withdrawn: iteration 8 claimed the non-approver count is never surfaced and iteration 9 found `channel list` prints it [SOURCE: .skilled/bin/bots.cjs:1186].
- Value and Cost are judgement. The lineages used slightly different cost scales, and this table keeps each lineage's cost unless a merged row names why it changed.

---

## 15. Sources

- Lineage syntheses: `research/lineages/fable/research.md` and `research/lineages/vibe/research.md`
- Merged registry and attribution: `research/findings-registry.json` and `research/fanout-attribution.md`
- Resource map: `research/resource-map.md`
- OpenBot: `specs/system-skilled-bots/context/OpenBot-main/docs/routines.md` and `docs/automatic-learning.md`
- Run results and review: `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/` and `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/`
- Web: https://k9scli.io/topics/commands/, https://textual.textualize.io/guide/command_palette/, https://docs.temporal.io/cli/schedule/, https://kubernetes.io/docs/concepts/workloads/controllers/cron-jobs/, https://docs.slack.dev/reference/methods/chat.update/, https://docs.slack.dev/reference/methods/chat.postMessage/, https://docs.bird.com/applications/channels/whatsapp/whatsapps-customer-care-window, https://developers.openai.com/codex/agent-approvals-security.md, https://oclif.io/docs/commands/, https://cli.github.com/manual/gh_config

---

## 16. Iteration Index

| Lineage | Iteration | Focus |
|---------|-----------|-------|
| fable | 1 | Terminal screen, node F-1-001 |
| fable | 2 | Routines, node F-1-003 |
| fable | 3 | Conversations and channels, node F-1-005 |
| fable | 4 | Recorded friction in the 015 deferrals and the 013 results |
| fable | 5 | Closing the open inferences in its share |
| vibe | 1 | The `bots` CLI surface, node F-1-002 |
| vibe | 2 | Approvals, needs-you items and activity, node F-1-004 |
| vibe | 3 | Memory, skills and skill proposals, node F-1-006 |
| vibe | 4 | The error envelope and the exit-code vocabulary |
| vibe | 5 | `--skilled-tree` and `--repo` persistence |
| vibe | 6 | `bots ui` and the screen's payload contract |
| vibe | 7 | The routine surface as the operator sees it |
| vibe | 8 | Answering an approval from a chat |
| vibe | 9 | The run record as the operator's audit surface |
| vibe | 10 | The operator's day-one journey across all three surfaces |

---

## Convergence Report
- Stop reason: maxIterationsReached
- Total iterations: 15
- Questions answered: 8 / 8
- Remaining questions: 0
- Last 3 iteration summaries: vibe run 9: the run record as the operator audit surface (0.92), vibe run 10: the operator day-one journey across the CLI, the terminal screen and the channels (0.95), fable run 5: settling the open inferences inside the answered frontier share (0.6)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
