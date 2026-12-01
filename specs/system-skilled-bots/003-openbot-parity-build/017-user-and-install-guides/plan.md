---
title: "Implementation Plan: Phase 17: user-and-install-guides"
description: "Writes an INSTALL-GUIDE.md and a task-led USER-GUIDE.md for skilled bots after phases 015 and 016 merge: the merged surface is captured, every example outside the messaging clients is run in a scratch world, two Vibe workers write the guides from the code and the transcripts and a Fable medium pass checks every claim and the voice."
trigger_phrases:
  - "user and install guides plan"
  - "skilled bots guides plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 17: user-and-install-guides

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown guides at the skill root, with bash examples run against the bots CLI |
| **Framework** | sk-doc's `install_guide` and `readme` validator classes and the Human Voice Rules scanner |
| **Storage** | `evidence/` and `scratch/` in this folder, and a `mktemp -d` world for every run |
| **Testing** | `validate_document.py`, `install-guide-contract.test.cjs`, the V-005, V-007 and V-008 checks, `hvr_scan.py` and `validate.sh --strict` |

### Overview
This phase writes the two guides the skill ships at its root, `INSTALL-GUIDE.md` and `USER-GUIDE.md`, from the outlines in section 3. It starts only after phases 015 and 016 have merged, so every command and every refusal line comes from the merged code rather than from a plan. Each example outside the messaging clients is run first in a throwaway world and its transcript is kept, and the two guides are then written from the code and those transcripts. A Fable medium pass reads every claim back against the code and scores the voice before the phase closes.

Paths in this plan are relative to the repository root. `P` is `specs/system-skilled-bots/003-openbot-parity-build`, `F` is `$P/017-user-and-install-guides`, `E` is `$F/evidence` and `SK` is `.skilled/skills/system-skilled-bots`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Phase 015 has merged: `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`
- [ ] Phase 016 has run: `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exits 0
- [ ] The spec docs of this folder pass `validate.sh --strict`

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met` or `Waived`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides --strict` prints `RESULT: PASSED`
- [ ] `evidence/claim-review.md` reads `0` wrong claims for both guides
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Capture, run, write, review

### Key Components
- **The surface capture (T002)**: one scratch note holding the merged `bots --help` text, every refusal name, the crate key table and the diff stat, so no guide sentence is written from memory
- **The scratch world harness (T005)**: `$F/scratch/world.sh`, which builds a `mktemp -d` world with its own `HOME`, state root and stub executor, so every example runs without touching the operator's machine
- **The two guide writers (W3)**: one Vibe worker per guide, each writing its file in sequential section briefs from the code, the transcripts and the surface note
- **The evidence table (T021)**: `$E/example-runs.md`, one row per `bash` block with its state, exit code, transcript and first printed line
- **The Fable medium review (T022)**: one read-only pass per guide that checks every claim against the code and scores the voice, writing `$E/claim-review.md` and `$E/voice.md`

### Data Flow
W1 confirms the two upstream phases merged and captures the merged surface, the settled inferences and the research friction into three scratch notes. W2 builds one scratch world harness and runs every example through it, one transcript per block, so the guides quote real output. W3 hands one worker the install guide and one the user guide, each writing its file in sequential section briefs from the code, the transcripts and the surface note. W4 adds the two link lines to `README.md` and `SKILL.md`. W5 records every block in one evidence table and runs one Fable medium pass per guide over the claims and the voice. W6 fixes what that pass found, one worker per guide, and reruns any changed block. W7 runs the gates, marks the acceptance rows and closes the packet.

### Guide outlines

**Fence rule, which the example check depends on.** A block the reader types is fenced `bash` and holds no `$` prompt. Expected output follows in a `text` fence. A `BOT.md` is fenced `markdown`, and JSON is fenced `json`.

**Names in examples.** Bot ids are single words: `digest`, `triage`, `reviewer`, `collect`, `writer`. `bots` means `node .skilled/bin/bots.cjs`, said once per guide.

#### 3.1 `INSTALL-GUIDE.md`

Frontmatter: `title`, `description`, `version: 1.0.0.0`. Model: `.skilled/skills/system-skilled-advisor/INSTALL-GUIDE.md`. H2 sections are numbered, uppercase and separated by `---`.

| # | H2 | Purpose and content | Read first | Examples (`bash` blocks) |
|---|----|--------------------|------------|--------------------------|
| 0 | AI-FIRST SETUP GUIDE | A prompt to paste into an assistant, with five numbered asks that mirror sections 2 to 4 | Both model guides, section 0 | None |
| 1 | OVERVIEW | What the reader has at the end. A table of four parts: the runtime (required), the terminal screen, schedules, messaging clients (each optional) with its cost | `$SK/README.md`, `$SK/runtime/README.md` | None |
| 2 | PREREQUISITES | Node `^22.23.4 \|\| ^24.22.1 \|\| >=26.12.1`, git, one executor CLI on `PATH`, Rust 1.92 for the screen, macOS for schedules, `signal-cli` and an HTTPS tunnel only for Signal and WhatsApp | `$SK/runtime/package.json`, `.skilled/crates/bots-tui/Cargo.toml`, `$SK/assets/bot-template.txt`, `runtime/lib/posture.ts`, `runtime/lib/installer.ts` | I-01 `node --version`, `git --version` |
| 3 | INSTALLATION | Numbered steps, each with a check: install dependencies, confirm the CLI answers, create `bots/<id>/BOT.md` from the template, add `bots/config.json` when needed, check the definition, run once by hand (which approves the definition), then build the screen | `.github/workflows/bots-runtime.yml` lines 122 to 126, `bots.cjs` `loadRuntimeOnce` and `uiVerb`, `bots-author/references/bot-definition.md`, `runtime/lib/repo-config.ts` | I-02 the `npm ci` roots. I-03 `bots --help`. I-04 create the bot folder and copy the template. I-05 `node $SK/scripts/bot-check.cjs <checkout>`. I-06 `bots run digest`. I-07 `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`, then `bots-ui --version` |
| 4 | VERIFICATION | Three reads that prove the install, each with its success line | `bots.cjs` `statusVerb`, `activityVerb`, `describeOutcome` | I-08 `bots status`, `bots activity`, `bots inbox` |
| 5 | CONFIGURATION | The eight `bots/config.json` keys. Where the state root lives and the three things that move it. `NO_COLOR` and `SYSTEM_BOTS_ENQUEUE_DISABLED` | `runtime/lib/repo-config.ts`, `runtime/lib/state-root.ts` lines 109 to 125, `feature-catalog/foundations/*.md` | I-09 a `bots/config.json` with `identity` and `defaultIsolation`, then the checker |
| 6 | UPGRADE | Pull, repeat the install roots, rebuild the screen when `bots ui` prints `ui-contract-mismatch`, reinstall a schedule that `bots status` shows as `needs-reinstall` | `uiVerb`, `bots-schedule/references/schedule-lifecycle.md` | I-10 the rebuild line |
| 7 | UNINSTALLATION | Remove each schedule, unlink each channel, forget each secret, then remove the state root. Say that run records are left in place | `scheduleVerb` printed lines, `channel-link.ts` `unlinkChannel`, `secrets.ts` | I-11 `bots schedule uninstall <id>`, `bots channel unlink <channel>`, `bots secret forget <name>` |
| 8 | TROUBLESHOOTING | A table with the exact message in column one: `ui-unavailable`, `ui-not-built`, `ui-contract-mismatch`, `identity-unknown`, `isolation-undeclared`, `definition-unapproved`, `definition-drifted`, exit 3, `child-write-refused`, `secret-keychain-unavailable`, `interpreter-unresolved`, `skilled-tree-refused` | `bots.cjs`, the installer's reason list, `contracts/refusals.md` as an index only | None |
| 9 | RELATED RESOURCES | Links to `USER-GUIDE.md`, `README.md`, the template and the four mode references | None | None |

Two things in this outline are inferred and are confirmed in T003 (W1) before the guide says them:

- Which of the four `npm ci` roots a run needs. CI installs all four, and T005 proves the smallest set in a scratch clone.
- That schedules are macOS only. Only launchd code was found in the installer.

#### 3.2 `USER-GUIDE.md`

Frontmatter: `title`, `description`, `trigger_phrases`, `version: 1.0.0.0`. The first H2 is OVERVIEW and the last matches "related". It has no table of contents and no anchor navigation, because the `readme` class forbids both.

**1. OVERVIEW.** What a bot is, in two sentences. A table "I want to..." with one row per section 2 to 10. Sources: `$SK/README.md`, `$SK/SKILL.md`. No examples.

**2. QUICK START.** First bot in four steps: write, check, run, read. Sources: template, `describeOutcome`. Examples:
- U-01 write `bots/digest/BOT.md`
- U-02 the checker
- U-03 `bots run digest`, with `bots: digest run <run-id> completed`
- U-04 `bots status`

**3. WRITE A BOT.** One task-led subsection per choice:
- when it starts (`trigger` or a `routine` block, never both)
- where it works (`isolation`)
- what it may touch (`sandbox`, `apps`)
- what it carries (`memory`, `skills`, `secrets`)
- who hears about it (`delivery`)
- when to skip (`precheck`)
- limits (`budget`)

Each names its refusal. Sources: `assets/bot-template.txt`, `runtime/lib/definition.ts`, `routine.ts`, `apps.ts`, `skills.ts`, `bots-author/references/bot-definition.md`. Examples:
- U-05 a routine block that the checker passes
- U-06 a cron under 15 minutes, refused with the `routine-floor-15-minutes` line

**4. RUN AND ANSWER.** Running by hand and `--as`. The six exit codes, copied from the USAGE line. A parked run: exit 5, `bots inbox`, `bots answer <item-id> <text> [--scope once|deny]`, the resume. The approval order, with the sentence that rungs 2 to 4 are not implemented. Chat: `bots chat`, `--message -`, `--transcript`, `@<bot-id>`, `/exit`. Sources: `bots.cjs` USAGE, `answerVerb`, `chatVerb`, `runtime/lib/dispatch.ts` lines 46 to 52, `answer.ts`, `action-kind.ts`, `approval-ladder.ts`, `conversation.ts`, `bots-run/references/*.md`. Examples:
- U-07 a run that parks, exit 5
- U-08 `bots inbox`
- U-09 `bots answer`, with `bots: item <id> answered; resume request <id> enqueued`
- U-10 `bots drain`
- U-11 `bots answer <id> yes --scope always`, refused `grant-scope-unsupported`. If the merged code's detail text still says `this phase`, the guide names the refusal `grant-scope-unsupported` and prints no detail text. Otherwise it copies the line.
- U-12 `bots chat digest --message "..."`
- U-13 `bots chat digest --transcript`

**5. SCHEDULE AND STOP.** Install is held until `bots enable`. Covers enable, disable, pause, resume and uninstall, the drain job (`bots schedule install drain`), missed slots and `--full-access`. Sources: `scheduleVerb`, `runtime/lib/installer.ts`, `switches.ts`, `slot-accounting.ts`, `bots-schedule/references/schedule-lifecycle.md`. Examples:
- U-14 `bots schedule install digest`, with its four printed lines
- U-15 `bots enable digest`
- U-16 `bots pause digest`, `bots resume digest`
- U-17 `bots schedule uninstall digest`

**6. THE TERMINAL APP.** Build and open. The four tabs `1 Activity`, `2 Inbox`, `3 Routines`, `4 Chat`. One frame. Key tables by context. Answering an item from the Inbox tab. The Chat tab and its bot picker. `--ascii` and `NO_COLOR`. The 24 by 8 size floor. The three refusals. Sources: `.skilled/crates/bots-tui/README.md` section 7, `.skilled/crates/bots-tui/src/keys.rs`, `$SK/bots-status/references/terminal-screen.md` sections 2 to 4 and 7, `uiVerb`. Examples:
- U-18 `bots ui` before the build, with the `ui-not-built` line and exit 4
- U-19 `bots ui --ascii`

The frame is the 80-column "Shell, Activity tab, rows" frame copied byte for byte from `.skilled/crates/bots-tui/design/mockups.md`. Its evidence row is `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exiting 0, because the frame tests assert that fixture. U-19 runs under `script -q /dev/null` with `Ctrl+D` piped in. If the worker has no pty it is the one non-channel block that may be recorded through the crate's `pty_smoke` test instead, and the row says so.

**7. MESSAGING CLIENTS.** Detailed below.

**8. LOOPS AND WORKFLOWS.** Detailed below.

**9. MEMORY, SKILLS AND SECRETS.** `bots remember`, `--list`, `--forget` and the bounds (60 entries, 3,600 bytes, 400 characters). `bots skill propose` and its review. `bots secret set`, `list`, `forget`, and how the child reads `SKILLED_BOT_SECRET_<NAME>`. Sources: `runtime/lib/memory.ts`, `skills.ts`, `skill-proposal.ts`, `secrets.ts`, `rememberVerb`, `skillVerb`, `secretVerb`. Examples:
- U-36 `bots remember "..."`, then `--list`
- U-37 `printf '%s\n' "$VALUE" | bots secret set demo`, then `bots secret list`
- U-38 `bots skill propose <run-id>`, then `bots answer <run-id> confirm`

**10. TROUBLESHOOTING.** A table by symptom with the exact line, what it means and the one command to run. It covers every run refusal an operator can meet, the `bots: <id> refused before dispatch (<cause>)` shape, and the exit 3 note. Sources: `runner.ts` `REFUSAL_CAUSES`, `bots.cjs`.

**11. FAQ.** Five to eight questions, including "Can one bot start another?" and "Why did my scheduled bot not run after I edited it?" (`definition-drifted`).

**12. RELATED DOCUMENTS.** `INSTALL-GUIDE.md`, the four mode references, the template, the feature catalog.

#### 3.3 MESSAGING CLIENTS in full (section 7)

Sources for every subsection: `runtime/lib/channel.ts` (`CAPABILITY_MATRIX`, `REPLIES`), `channel-link.ts`, `channel-approval.ts`, `channel-queue.ts`, the five transport files, `bots.cjs` `channelVerb` and `listenVerb`, and `$SK/bots-run/references/messaging-channels.md`. That reference still says "this phase" in places, so its wording is not copied.

**7.1 Who may answer.** `bots channel roster add <name> --role owner`, `roster add <name>`, `roster list` (prints `owner <name>` and `member <name>`), `roster remove`. Without a roster, `link` refuses `channel-roster-missing`. Run: U-20.

**7.2 Link and unlink.**
- `bots channel link <channel> [--secret <name>] [--as <name>]` prints `bots: <channel> link code <code>, valid for 5 minutes`.
- The person sends the code from the chat and reads `Linked. This chat now answers as <actor>.`
- A wrong code reads `That code did not match. <n> more wrong codes lock this chat for 300 seconds.`
- `bots channel unlink <channel>` switches the channel off and removes its chats.
- `bots channel list` prints `<name> enabled secret <secret> linked <n> queued <n>`.

Run: U-21 (link, list, unlink on `signal`, host side only).

**7.3 to 7.6, one H3 per channel.** Each has the same four parts: what you create, the secrets to set, start and check, how an approval looks.

| Channel | What the operator creates | Secret names (default `--secret`) | Start and ready line | Approval | Public URL |
|---|---|---|---|---|---|
| Telegram | A bot token in BotFather | `telegram` | `bots channel listen telegram` clears any webhook, calls `getMe`, prints `bots: telegram ready as <name>` | Buttons | None, long poll |
| Slack | An app with Socket Mode and interactivity on: an app-level token and a bot token | `slack` and `slack-bot` | Calls `auth.test`, then `apps.connections.open`, prints `bots: slack ready as <name>` | Buttons | None, outbound socket |
| Signal | A local `signal-cli` daemon on `http://127.0.0.1:8080` that holds the account | `signal`, holding the account number | Calls `/api/v1/check`. A dead daemon prints `bots: channel-daemon-unreachable: <detail>`, exit 4 | Numbered or YES/NO reply | None |
| WhatsApp | A Meta business account, a Cloud API token, the app secret, a verify token you invent, the phone number id, an HTTPS tunnel to `127.0.0.1:8787` | `whatsapp`, `whatsapp-app-secret`, `whatsapp-verify-token`, `whatsapp-phone-number-id` | The listener logs `bots: whatsapp webhook verified` after Meta's handshake | Numbered or YES/NO reply | Required |

Facts every channel section states:
- An approval in a group is refused with `Approvals are not taken in a group chat. Answer in a direct chat with the bot.`
- A recorded answer reads `Answer <choice> recorded for item <id> by <actor>. The run resumes.`
- A message `@<bot-id> <text>` from a linked direct chat queues one run. A message that names no bot gets the `This message names no bot this host runs...` reply.
- A WhatsApp `--secret` name is at most 48 characters.
- A second `listen` on one channel is refused `channel-listening`.

Each provider section's commands are `bash` blocks recorded `not-run` with the reason `needs a provider account`, and the section carries the sentence `Documented, not run here.` These are U-22 to U-25.

Two things here are inferred and checked in T003:
- The Slack `-bot` suffix. It was read in the reference, not in `channel-slack.ts`.
- That a queued chat run waits for `bots drain` or the drain job. `channel-telegram.ts` contains no drain call, and the other three transports were not checked.

**7.7 The terminal transport.** `bots channel listen terminal` needs no account and no link. It prints open items, takes `1`, `YES` or `NO` for the newest one, and sends any other line to a bot as a chat message. With one bot the line goes to that bot. With several it must start with `@<bot-id>`. Run for real: U-26, a parked item answered by `printf '1\n' | bots channel listen terminal`, with the `Answer 1 recorded...` line.

**7.8 When a send fails.**
- `bots channel send <channel> <conversation> <text>` prints `bots: channel <name>: <key> <state>` and exits 1 unless the state is `delivered`.
- An uncertain send prints `bots: channel <channel>: <key> is unknown: the send may have landed, so it is not retried`.
- `bots channel drain` retries due entries and exits 1 when one ended `failed` or `unknown`.
- `bots channel list` shows the `queued` count.
- Retries wait 0 s, 5 s, 25 s, 2 min and 10 min.

Run: U-27 is the Signal stand-in daemon from playbook scenario `channels/queue-unknown-not-retried.md`, with no account. If the builder prefers, the same result comes from `runChannelVerb` with a fake `fetch`. Either counts as the fake transport, and the row names which was used.

#### 3.4 LOOPS AND WORKFLOWS in full (section 8)

**8.1 What you can build with.** One table with the header `| Mechanism | Exists | How you use it |`.

| Mechanism | Exists | How you use it |
|---|---|---|
| A cron start through launchd | Yes | `routine.starts` or `trigger: {kind: cron}`, then `bots schedule install` |
| An end condition and a failure stop | Yes | `until_check` exit 0 sets the bot completed. Ten failed runs in a row disable it and raise one item |
| A queue of run requests | Yes | `bots enqueue`, `bots drain`, `bots schedule install drain` |
| A commit as an event | Yes | `trigger: {kind: git-hook}` plus `gitHookTrigger: true` |
| A chat-started run | Yes | `bots chat`, `@<bot-id>`, a linked chat, the terminal transport |
| A question inside a run | Yes | The bot prints `[NEEDS-DECISION] `, the run parks at exit 5, `bots answer` resumes it |
| A gate before a run | Yes | `precheck`: a non-zero exit or `[SILENT]` skips the run |
| Facts shared between bots | Yes | `bots remember`. A bot's `[REMEMBER]` line is only a proposal you confirm |
| Skills in the prompt, and a skill drafted from a run | Yes | `skills:` and `bots skill propose` |
| A bot that starts, queues, schedules or answers another bot | No | Refused `bots: child-write-refused`, exit 2 |
| The runtime passing one bot's output to another | No | Hand over a file, a commit or `--prompt` text from your own script |
| One file that defines a multi-bot workflow with branches or joins | No | Inferred: no such key in the template. T003 confirms |
| Stored approval rules, auto-review, extra vigilant | No | `--scope always` is refused `grant-scope-unsupported` |
| An HTTP trigger of its own | No | Inferred. T003 confirms |

**8.2 to 8.6, five recipes.** Each H3 is titled `### Recipe N: <name>` and has five labelled parts in this order: `Uses`, the `BOT.md`, `Commands`, `What you see`, `Stops when`.

| # | Recipe | Mechanism | `BOT.md` outline | Commands | Result the operator sees | Run? |
|---|--------|-----------|------------------|----------|--------------------------|------|
| 1 | A nightly job that ends itself | Routine, cron, `until_check`, the failure stop | `id: digest`, a `routine` block with `what`, one cron `starts`, `does: act`, `until`, `until_check: test -f reports/nightly.md` | U-28: checker, `bots schedule install digest`, `bots enable digest`, `bots routines`. U-29: a completed run after the file exists, then a second run | `bots: installed <label> at <path>`, `bots: held disabled (...)`, `bots: next fire: ...`, then `bots: digest refused before dispatch (routine-completed)` | Yes. Real launchd with a slot two minutes ahead, as the playbook's cron scenario does, then uninstalled |
| 2 | A queue worker fed by a script or CI | Enqueue, drain, the drain job, the commit trigger as a variant | `id: triage`, `trigger: {kind: queue, name: events}` | U-30: `bots run triage` once to approve, `bots enqueue triage --source ci --event-id build-4812 --prompt "..."`, the same line again, `bots drain`. U-31: `bots enqueue --git-commit <sha>` for a `git-hook` bot | `bots: enqueued <id>`, `bots: duplicate <id>`, `<request-id> done` | Yes |
| 3 | An approval loop | Needs-you, the approval kinds, answer from the CLI, the screen or a chat | `id: reviewer`, a body that tells the bot to print `[NEEDS-DECISION] <question>` and `[OPTION] <choice>` lines before a send | U-32: `bots run reviewer`, `bots inbox`, `bots answer <item-id> 1 --scope once`, `bots drain` | `bots: reviewer run <run-id> is waiting on a decision: item <id>. See bots inbox.`, exit 5, then the answered line, then `done` | Yes, with `STUB:decide=` and `STUB:option=` lines |
| 4 | A conversation that learns | Chat, `@<bot-id>`, memory, the proposal review | `id: writer`, `memory: true` | U-33: `bots chat writer --message "..."` twice, `bots remember "..." --bot writer`, `bots remember --list --bot writer`, `bots inbox`, `bots answer <id> confirm` | The reply placeholder, `bots: entry <n> in <path> (...)`, `bots: item <id> answered; memory-proposal review recorded` | Yes. The proposal step needs the three-line stand-in executor from `conversations/memory-proposal-confirm.md`, because the shipped stub has no `[REMEMBER]` directive |
| 5 | Two bots in a row, chained by your script | A shell script, a file hand-off, `precheck` | `id: collect` writes `notes/collected.md`. `id: writer` has `precheck: test -f notes/collected.md`. Both `isolation: shared` | U-34: `bots run collect && bots enqueue writer --source pipeline --key "$(date +%F)" && bots drain`. U-35: `env SKILLED_BOT_RUN_ID=demo bots enqueue writer --source pipeline --key x` | The drain line, then `bots: child-write-refused`, exit 2 | Yes. The harness creates `notes/collected.md` by hand, and the row says so |

The five recipe H3 titles the user guide uses, in order:

- `### Recipe 1: A nightly job that ends itself`
- `### Recipe 2: A queue worker fed by a script or CI`
- `### Recipe 3: An approval loop`
- `### Recipe 4: A conversation that learns`
- `### Recipe 5: Two bots in a row, chained by your script`
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding. Its product surface is the four files plan decision D2 names.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. The build starts only when T001 passes.

| Wave | Tasks | Executor | Workers | What sets the count |
|------|-------|----------|---------|---------------------|
| W1 | T001 to T004 | T001 the orchestrator, the rest `cli-mistral-vibe` | 3 | Three scratch notes, three files |
| W2 | T005 to T010 | `cli-mistral-vibe` | 1 | Runs share launchd and one stub receipt folder, so they are serial |
| W3 | T011 to T013, T014 to T018 | `cli-mistral-vibe` | 2 | Two files: one worker per guide, each with sequential section briefs |
| W4 | T019, T020 | `cli-mistral-vibe` | 2 | `README.md` and `SKILL.md` |
| W5 | T021, T022 | T021 `cli-mistral-vibe`, T022 Fable medium, native single pass | 1 | One evidence table, then the read-only review |
| W6 | T023 | `cli-mistral-vibe` | 2 | One fix worker per guide |
| W7 | T024 | The orchestrator | 1 | Gates and the close |

- **W1, gate and reads**: T001 confirms 015 and 016 merged and writes `Base: <sha>`, T002 captures the surface, T003 settles the inferred items and T004 lists the research friction. Exit check: the 015 registry prints `0 0`, `$P/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exists, `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1`, `rg -c '^\| [^|]+ \| (confirmed|changed) \| [^|]+:[0-9]+' $F/scratch/confirmed.md` prints `7` and `rg -c '^\| (IO|WF)-[0-9]{2} \|' $F/scratch/research-notes.md` prints at least `1`, or the file holds the line `No opportunity touches the guides.`
- **W2, the example runs**: T005 writes the harness, T006 runs the install examples in a scratch clone, T007 runs the sections 2 to 5 and 9 examples, T008 runs the five recipes with the real install and uninstall, T009 runs the screen examples and the crate tests, T010 runs the channel host-side verbs, the terminal transport and the failed send. Exit check: `bash -n $F/scratch/world.sh` exits 0, `ls $E/transcripts/install-*.txt` lists at least nine files, `rg -l 'exit=' $E/transcripts/user-*.txt` lists at least seventeen files, `rg -c 'bots: removed ' $E/transcripts/recipe-1.txt` prints at least `1`, `rg -c 'ui-not-built' $E/transcripts/screen-refusal.txt` prints `1`, the cargo transcript ends `test result: ok`, `rg -c 'recorded for item' $E/transcripts/channel-terminal.txt` prints `1` and `rg -c 'is unknown: the send may have landed' $E/transcripts/channel-failed-send.txt` prints `1`.
- **W3, the two guides**: T011 to T013 write `INSTALL-GUIDE.md` in three section briefs, T014 to T018 write `USER-GUIDE.md` in five. Exit check: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0, `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0 and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`.
- **W4, the link lines**: T019 adds two rows to the `README.md` navigation table and T020 adds two bullets to the `SKILL.md` references. Exit check: `rg -c -e 'INSTALL-GUIDE\.md' -e 'USER-GUIDE\.md' $SK/README.md $SK/SKILL.md` prints `2` for each file.
- **W5, the record and the review**: T021 writes `$E/example-runs.md` with one row per block, T022 runs one Fable medium pass per guide. Exit check: `$E/example-runs.md` holds a row for every block, and `$E/claim-review.md` and `$E/voice.md` exist with their headers.
- **W6, the fixes**: T023 fixes every finding, one worker per guide, and reruns any changed block. Exit check: `Wrong` reads `0` and the verdict reads `publish`.
- **W7, the close**: T024 runs the gates, marks each acceptance row, writes `implementation-summary.md` and sets the parent map's 017 status. Exit check: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.

**Generated routing or manifest refresh: the commit gate re-mints the two compiled-routing activation manifests.** Any staged `SKILL.md` change makes `gate:route-remint` re-mint `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and its archive copy under `specs/sk-doc/z_archive/`, so AC-013 allows both by operator decision 2026-11-29. No other refresh is needed. `.skilled/repo-rules/skill-hub-routing.md` fires on a mode change, a `ROUTER.md`, `hub-router.json` or `graph-metadata.json` edit, or an edit to the hub `SKILL.md` mode table. 017 adds no mode, edits no router and touches only section 5 of `SKILL.md`. The guides sit at the hub root, outside every mode's `references/`, so `leaf-manifest.json` does not list them. T024 proves it stayed true:

```bash
node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check .skilled/skills/system-skilled-bots
node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots
```

Both pass today: the first prints `leaf-manifest.json OK`, the second `OK: parent-skill-check`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | Both guides against their validator class, the install-guide contract test and the routing checks | `validate_document.py`, `install-guide-contract.test.cjs`, `generate-leaf-manifest.cjs --check`, `parent-skill-check.cjs` |
| Example runs | Every `bash` block outside MESSAGING CLIENTS, run in a `mktemp -d` world | The `world.sh` harness, V-007 and V-008 in `acceptance-criteria.md`, `cargo test --locked` for the screen frame |
| Claims and voice | Every claim and the voice of both guides | V-005, `hvr_scan.py` and one Fable medium pass per guide |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 015 merged into `system-skilled-bots` with its registry at `0 0` | Internal | Red until 015 closes | The build does not start |
| Phase 016's `research/research.md` on `system-skilled-bots` | Internal | Red until 016 runs | The build does not start |
| The stub executor and the playbook's cron scenario harness | Internal | Green, both ship in the skill | The example runs cannot be recorded |
| A pty for `bots ui --ascii` | Internal | Yellow until T009 | U-19 is recorded through the crate's `pty_smoke` test instead |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: an example run leaves a launchd job, a job file or a keychain item, or a change lands outside the four product files and this folder.
- **Procedure**: Run `bots schedule uninstall <id>` for each installed label and remove its plist, restore any other path with `git restore` and record it as a finding. The guides themselves are new files, so removing them and the two link lines undoes the phase.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
W1 ──► W2 ──► W3 ──► W4 ──► W5 ──► W6 ──► W7
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| W1 | 015 and 016 merged | W2 |
| W2 | W1 | W3 |
| W3 | W2 | W4 and W5 |
| W4 | W3 | W5 |
| W5 | W3 and W4 | W6 |
| W6 | W5 | W7 |
| W7 | W6 | Nothing |
<!-- /ANCHOR:phase-deps -->

---
