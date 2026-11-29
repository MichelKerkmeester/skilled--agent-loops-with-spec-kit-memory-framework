# Claim review

One Fable medium pass per guide read every claim in the guide against the code. The pass is read-only and runs with model `fable` at effort `medium`. Each round's results are kept as their own table, so a later round never rewrites an earlier one.

## Round 1

| Guide | Claims checked | Wrong | Model | Effort |
|-------|----------------|-------|-------|--------|
| INSTALL-GUIDE.md | 96 | 6 | fable | medium |
| USER-GUIDE.md | 190 | 13 | fable | medium |

### Round 1 wrong claims: INSTALL-GUIDE.md

- L61: on a non-macOS host the install "stops at the first `launchctl` call and prints `bots: install-step-failed: print-disabled exited null: nothing changed`": contradicted by .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1022-1023 (and :350-351, :1029): the install runs `/usr/bin/plutil -lint` before the first `launchctl` call (`print-disabled`, line 1029), so a host with neither program fails at `lint`. Read from the code, not run on a non-macOS host. Exit 1 is right (bots.cjs:1758): fix: `Schedules use launchd only. On another host the install stops at its lint step, before any \`launchctl\` call, and prints \`bots: install-step-failed: lint exited null: nothing changed\`, then exits 1`
- L189-191 (minor): the expected output of `bots run digest` is one line: contradicted by .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1643 and evidence/transcripts/install-run.txt: a line `[executor-audit] child stdout 10 bytes, not echoed` prints on stderr above the completed line: fix: make the block two lines, `[executor-audit] child stdout <n> bytes, not echoed` then `bots: digest run <run-id> completed`, and add after it `The first line is the executor's own notice that the child's output was logged and not echoed.`
- L195: an unknown identity "is refused `identity-unknown` with a line that names the file and the field to set", and a missing isolation "is refused `isolation-undeclared`": contradicted by .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1064 and :1323 with .skilled/bin/bots.cjs:2032: a run prints `bots: digest refused before dispatch (identity-unknown): identity-unknown` (reproduced, exit 4), which names no file or field; the naming line comes only from bots.cjs:576 (schedule, enqueue) and the checker. A run's cause for missing isolation is `posture-refused`: fix: `You need \`bots/config.json\` in two cases. The first is an identity the origin remote cannot give. The run prints \`bots: digest refused before dispatch (identity-unknown): identity-unknown\` and exits 4, and the checker's \`FAIL: identity-missing\` line names the field to set. The second is a \`BOT.md\` with no \`isolation\` and no \`defaultIsolation\` in the config, which a run refuses as \`posture-refused\` with \`isolation-undeclared\` in its line. Section 5 covers the file.`
- L341: the list of what `needs-reinstall` means is incomplete: contradicted by .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:147 and :1540-1561: `identity-changed` and `state-root-changed` are also reasons: fix: replace the second sentence with `The recorded runner path is gone, an executor the job pinned is gone, the tree the runner resolves to moved or changed kind, the vendored tree's pin commit changed, the install record is missing, the job's label names another identity or the job's files sit under another state root.`
- L398: `bots: child-write-refused` means "a bot run called a channel verb that writes": contradicted by .skilled/bin/bots.cjs:211 and :2075-2076: the bare line is printed for `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` (reproduced with `enable`, exit 2). Channel prints the suffixed `bots: child-write-refused: channel runs no write inside a bot run` (bots.cjs:1543), and `remember`, `chat`, `status --unregister/--rebuild` and `secret` have their own suffixed lines (bots.cjs:2057, :2064, :2070, :2082). Your suspicion holds: fix: `| \`bots: child-write-refused\` | A bot run called a verb that writes. \`answer\`, \`enable\`, \`skill\`, \`run\`, \`disable\`, \`pause\`, \`resume\`, \`enqueue\`, \`drain\` and \`schedule\` print the bare line. The write forms of \`channel\`, \`remember\`, \`chat\`, \`status\` and \`secret\` add which verb refused. A bot that could approve, queue or answer its own work would have no check left | Run the write from your own shell. Inside a run the reads stay open: \`bots status\`, \`bots channel list\`, \`bots channel roster list\`, \`bots remember --list\`, \`bots chat --transcript\` and \`bots secret list\` |`
- L399: `bots: secret-keychain-unavailable` means "the default store cannot hold a value": contradicted by .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:822-829 and .skilled/bin/bots.cjs:1616-1618: with no keychain program the default store falls back to the file store; only an explicit `--store keychain` refuses, and the CLI prints `bots: --store keychain: no keychain program on this host` and exits 2 before the runtime reason is reached: fix: `| \`bots: --store keychain: no keychain program on this host\` | You asked for the keychain store on a host that has no keychain program. Without \`--store\` the vault uses the file store on such a host | Run \`bots secret set <name>\` with no \`--store\`, or with \`--store file\` |`

### Round 1 unverifiable: INSTALL-GUIDE.md

- L36: "Expected setup time: 10 to 20 minutes" and "the screen build is the longest": no timed fresh install exists; the transcripts show sub-second `npm ci` and a 5.31s final build line on a warm machine.
- L49, L62: WhatsApp "needs your own HTTPS tunnel": the code settles only the loopback bind at 127.0.0.1:8787 (channel-whatsapp.ts:54-57); the tunnel is a provider requirement no code or transcript shows.
- L325: both installs must be repeated "because the runtime's own modules and the deep-loop modules it imports both change": depends on what a given pull changes.
- L397: exit 3 means "the run started from inside the same executor CLI": the guard has five layers (executor-audit.ts:59: lineage, stack, ancestry, env, lockfile); no transcript shows which the guide's wording covers or what the fix does for the others.

### Round 1 wrong claims: USER-GUIDE.md

- L103-105 (same omission at L459-461, L500-502, L1228-1230, L1269-1274, L1290-1294, L1336-1339, L1378-1383, L1449-1454): the expected output of `bots run`, `bots drain` and `bots chat` is shown as only the `bots:` or reply line: contradicted by .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1643: every dispatched run first writes `[executor-audit] child stdout <n> bytes, not echoed` to stderr, and all run transcripts (user-u03, user-u07, user-u10, recipe-2 to recipe-5) show it as the first line: fix: add `[executor-audit] child stdout <n> bytes, not echoed` as the first line of the L103 block and add after L107: "The first line is the executor's audit note: it says how many bytes the child printed and that they were not echoed. Every run, drain and chat message prints it before its own line."
- L389: "the bot's scheduled and queued runs keep waiting until the queued resume has run": contradicted by runtime/lib/request-drain.ts:171 and :118: a request drained while the item is open is quarantined `held-needs-you` and never replayed. Only a request behind an answered item (`awaiting-resume-hold`) goes back to wait, and a scheduled fire is refused, not kept: fix: "A run that ends there holds the bot. While the item is open, a scheduled fire is refused and a queued request is quarantined and never replayed. Once you answer, a queued request waits until the queued resume has run."
- L934: "handing the host over never promotes or drops anyone": contradicted by runtime/lib/channel-link.ts:127-135 (`rosterAdd`): the new owner replaces the old one and the old owner is not added to the members, so the old owner leaves the roster: fix: "An owner add replaces the owner and keeps the members exactly as they were. The previous owner leaves the roster, so add them again as a member if they should still answer."
- L1059 and L1343: "An answer given on another surface reaches the chat as a later reply that reads `Item <id> was already answered ...`": contradicted by runtime/lib/channel-approval.ts:506-511: that reply is sent only when someone in the chat then answers the same item with a different answer. Nothing is pushed to other surfaces: fix (both lines): "An item answered on another surface stays as it was answered. A different answer sent later from a chat gets the reply `Item <id> was already answered at <instant> from another surface. Your answer was not recorded.`"
- L1110: "A second send of the same text to the same chat inside one minute is the same key": contradicted by runtime/lib/channel-queue.ts:134-137: the key hashes the UTC clock minute, so two sends seconds apart across a minute boundary are two sends (minor): fix: "A second send of the same text to the same chat within the same UTC clock minute is the same key, so it enqueues nothing and sends nothing again."
- L1118 and L1649: "A bot cannot start, queue, schedule or answer another bot": overstated against .skilled/bin/bots.cjs:247-255: the bar is the `SKILLED_BOT_RUN_ID` / `AI_SESSION_CHILD=1` marker, and the code states "a child that clears the marker is not stopped by it": fix: add after the L1118 sentence that names the refusal: "The bar reads the run marker in the child's environment. It stops the ordinary case and is not an authentication, so do not treat it as a security boundary."
- L1239 and L1604: "Answer the item and the bot is enabled again" / "answer the item that asks ..., or `bots enable <id>`": contradicted by runtime/lib/routine-state.ts:381 and .skilled/bin/bots.cjs:2232-2278: fatigue sets the `disabled` switch and only the `enable` verb clears it (and answers the item itself). `bots answer` on that item (runtime/lib/answer.ts:318-440) records the text and queues a resume, which is refused `routine-fatigued`: fix L1239: "Run `bots enable digest` and the bot is enabled again. The enable also answers the item." Fix L1604 third cell: "`bots enable <id>`, which also answers the item".
- L1362 and L1405 (also L1131): a line that "starts with [REMEMBER]" is a proposal: contradicted by runtime/lib/dispatch.ts:646-656 and runtime/lib/runner.ts:1703-1705: the first word after the marker must be a memory type, otherwise the run records `remember-type-invalid` and raises no item. The transcript's stand-in printed `[REMEMBER] reference The release notes ...`: fix L1362: "Draft the text you are asked for. When you learn a lasting fact about the team, print it on one line as `[REMEMBER] <type> <fact>`, where the type is user, general, feedback or reference." Fix L1405 first sentence: "A `[REMEMBER] <type> <fact>` line is a proposal and nothing more, and a line with no type word raises no item."
- L1443 with L1450: `bots run writer` shown printing `bots: writer run <run-id> completed`: contradicted by runtime/lib/runner.ts:1316-1317: on a checkout with no `notes/collected.md` the bot's own precheck refuses the run, exit 4. The transcript note says "notes file made by hand". The approval is still written first (runner.ts:1164-1166): fix L1450: `bots: writer refused before dispatch (precheck-failed): exit 1`, and add before L1456: "The first command exits 4 because the file is not there yet. It still approves the definition, which is all the queued run needs."
- L1456: `bots: writer refused before dispatch (precheck-failed: exit 1)`: contradicted by .skilled/bin/bots.cjs:2030-2032: the detail follows the bracket (L321 has it right): fix: `bots: writer refused before dispatch (precheck-failed): exit 1`
- L1480: the shared memory file is one "every bot of your identity reads": contradicted by runtime/lib/memory.ts:66 ("The memory file every bot of every identity reads") and the transcript path `<state>/memory/shared.md`, beside the identity folders: fix: "`bots remember <fact>` appends one line to the shared memory file, which every bot under your state root reads, whichever repository it belongs to."
- L1522-1529: `printf '%s\n' "$VALUE" | bots secret set demo` shown printing `stored (file)` and `demo file ...`: contradicted by runtime/lib/secrets.ts:821-829: with no `--store` a host with a keychain stores in the keychain and prints `(keychain)`. The transcript (user-u37) ran with `--store file` added: fix L1522: `printf '%s\n' "$VALUE" | bots secret set demo --store file`
- L1581: `bots: skills-name-invalid: <name>` for a bad `--name`: contradicted by .skilled/bin/bots.cjs:478: the parser refuses first with `bots: --name takes a skill name`, then the usage text, exit 2: fix: "`bots: --name takes a skill name`, then the usage text and exit 2, when `--name` is not lowercase letters, digits and hyphens."

### Round 1 unverifiable: USER-GUIDE.md

- L980-1053: the Telegram, Slack, Signal and WhatsApp blocks: the probe calls, ready lines, secret names, port 8787 and the 403 match the channel modules, but no transcript exists (U-22 to U-25 were not run). Provider-side behaviour (BotFather, Socket Mode, Meta's 24-hour window and "No reason is named") is settled by no code.
- L407: "The second line of the body is what makes the bot ask": depends on the model following the prompt. The transcript used a stub executor.
- L363: the detail `Too big: expected number to be <=3600`: the 3600 bound is in executor-config.ts:96, but the wording is the installed zod's and no transcript shows it.
- L1594: `failed: recursion-guard (class hub)`: runtime/lib/dispatch.ts:850 takes the reason from the audit row (the names in executor-audit.ts:61-65 are `recursion-guard-env`, `-ancestry` and the like) and falls back to `recursion-guard`. No transcript shows the printed word.
- L300 and L316: "a refusal that is not a failure tells nobody": I did not trace the delivery path for refusals.
- L733, L885, L887-889: the 17/15 body rows, thirteen colours and the 67/53-column footer widths: I did not trace these in the crate. The 80x24 frame itself is covered by the cargo test in screen-cargo-test.txt.
- L1278: "Nothing in `bots status` counts quarantined requests": a grep of status.ts, status-index.ts and activity.ts finds no quarantine read, which is absence, not proof.

### Round 1 fix status

Every round 1 wrong claim was fixed, and the round 2 pass confirmed each fix against the code.

## Round 2

| Guide | Claims checked | Wrong | Model | Effort |
|-------|----------------|-------|-------|--------|
| INSTALL-GUIDE.md | 27 | 0 | fable | medium |
| USER-GUIDE.md | 44 | 0 | fable | medium |

### Round 2 round 1 follow-up: INSTALL-GUIDE.md

- L61 lint step: fixed
- L189 executor-audit line: fixed
- L195 identity-unknown and posture-refused wording: fixed
- L341 needs-reinstall reasons: fixed
- L398 child-write-refused: fixed
- L399 keychain row: fixed
- VOICE L3/L42 missing schedule and channel steps: fixed by new 3.7
- VOICE L397 recursion row: fixed
- VOICE L197 pointer to section 8: fixed
- optional L47 definition: fixed
- optional L290 split: fixed
- optional L109 "end with" wording: not checked this round
- optional L15 "get": not changed (scanner still counts it)

### Round 2 round 1 follow-up: USER-GUIDE.md

- WRONG 1, audit line missing from run, drain and chat output: fixed (L109 and L113, plus L420, L467, L509, L1238, L1280-1284, L1303-1306, L1342, L1353, L1396-1399 and L1474-1477, with placement matching the transcripts and executor-audit.ts:1643)
- WRONG 2, queued and scheduled runs "keep waiting": fixed (L395, matches request-drain.ts:118 and :171)
- WRONG 3, owner hand-over "never drops anyone": fixed (L943, matches channel-link.ts `rosterAdd`)
- WRONG 4, already-answered reply described as pushed to other surfaces: fixed (L1068 and L1359, match channel-approval.ts:506-511)
- WRONG 5, "inside one minute": fixed (L1119, matches channel-queue.ts:134-137)
- WRONG 6, "cannot" overstated: fixed (L1127 and L1674 now say the bar reads the run marker and is not an authentication, matching bots.cjs:247-255)
- WRONG 7, answering the fatigue item enables the bot: fixed (L1249 and L1629 now name `bots enable`, matching bots.cjs:2232-2278)
- WRONG 8, `[REMEMBER]` with no type word: fixed (L1140, L1378 and L1423, match dispatch.ts:646-656 and runner.ts:1703-1705)
- WRONG 9, Recipe 5 first command shown as completed: fixed (L1468-1471, and the rerun recipe-5.txt shows the refusal at exit 4 and the later drain running, so the approval did land)
- WRONG 10, `(precheck-failed: exit 1)`: fixed (L1481, matches bots.cjs:2030-2032)
- WRONG 11, shared memory "of your identity": fixed (L1505, matches memory.ts:66)
- WRONG 12, secret set output on a keychain host: fixed (L1547 carries `--store file`, and the rerun user-u37.txt matches L1552-1553)
- WRONG 13, `skills-name-invalid` for a bad `--name`: fixed (L1606, matches bots.cjs:478)
- VOICE, overview numbering swapped: fixed (L36-42, recipes now listed too)
- VOICE, `env SKILLED_BOT_RUN_ID=demo bots ...` under the alias: fixed (L1488, and the rerun recipe-5-refused.txt shows the refusal at exit 2)
- VOICE, alias inside a script: fixed (L1483)
- VOICE, "section 3.2 gives in full": fixed (L1655 points at README.md, and `--numbered` left out as agreed)
- VOICE, `post kind` shown as fixed output: fixed (L1423)
- Optional VOICE items taken: the `<item-id>` substitution note (L448) and the `/bots:*` commands (L1713, all four exist under .skilled/commands/bots/)
- Left by agreement and not counted: the `### Recipe N:` headings and "Documented, not run here." four times

### Round 2 unverifiable: INSTALL-GUIDE.md

- L36: "Expected setup time: 10 to 20 minutes" and "the screen build is the longest": unchanged from round 1, and no timed fresh install exists.
- L49, L62: WhatsApp "needs your own HTTPS tunnel": unchanged, and the code settles only the loopback bind at 127.0.0.1:8787 (channel-whatsapp.ts:54-57).
- L61: the non-macOS line `bots: install-step-failed: lint exited null: nothing changed`: follows from installer.ts:1022-1023 and :890-892, but was not run on a non-macOS host.
- Section 6, step 2: both installs repeat "because the runtime's own modules and the deep-loop modules it imports both change": unchanged, and depends on what a pull changes.
- Section 8, recursion row: the line shape `failed: recursion-guard-<layer> (class hub)` and the fallback follow from bots.cjs:2027, dispatch.ts:850 and executor-audit.ts:59-65, but no transcript captures it. The fix "run from a shell that is not inside the executor CLI" matches the ancestry and lockfile layers, and nothing shows it clears `lineage`, `stack` or `env`.

### Round 2 unverifiable: USER-GUIDE.md

- L989-1062: the Telegram, Slack, Signal and WhatsApp blocks are unchanged and still have no transcript (U-22 to U-25 not run). The code matches on probe calls and strings, and provider-side behaviour is settled by no code.
- L413: "The second line of the body is what makes the bot ask" depends on the model, and the transcript used a stub executor.
- L369: the detail wording `Too big: expected number to be <=3600` is the installed zod's and no transcript shows it.
- L1619: the printed reason word for a recursion-guard failure comes from the audit row (dispatch.ts:850) and no transcript shows it.
- L1488: I did not run the alias form in a shell. The transcript ran a shell function, so the paste under the L19 alias rests on shell semantics, not on a run.
- The rest of the round 1 list is unchanged: the terminal app's row counts, colour count and footer widths, the claim that a refusal notifies nobody and the claim that `bots status` counts no quarantined requests.

No wrong claims in round 2.
