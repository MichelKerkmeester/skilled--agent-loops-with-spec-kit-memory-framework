# Claim review

One Fable medium pass per guide read every claim in the guide against the code. The pass is read-only and runs with model `fable` at effort `medium`. The round 1 passes read the guides at `15d615a1439`. The reviewers gave their claim counts as approximate. Each round's results are kept as their own table, so a later round never rewrites an earlier one.

## Round 1

| Round | Guide | Claims checked | Wrong | Model | Effort |
|-------|-------|----------------|-------|-------|--------|
| 1 | INSTALL-GUIDE.md | 230 | 9 | fable | medium |
| 1 | USER-GUIDE.md | 235 | 14 | fable | medium |

### Round 1 wrong claims: INSTALL-GUIDE.md

- L659: "For a host that survives a restart, run `bots channel setup whatsapp --tunnel named --hostname <host>`": contradicted by `lib/channel-setup.ts:567-570`: once a quick tunnel job is installed the tunnel step reads `done` whatever the flag says (the comment there: "a flag that differs never reinstalls the job"). The command leaves the quick tunnel in place unless the job is removed first (`bots schedule uninstall tunnel:whatsapp` or `--remove`). Not minor. The remedy does not work: outcome: fixed.
- L120: "The run stops at the first question you answer no, and the next run resumes there": contradicted by `lib/first-run-setup.ts:906` (cargo), `:964` (screen), `:1030-1031` (channels) and `lib/setup-steps.ts:373-399`: a no on those six steps records `skipped` and the run goes on. True only for `config`, `bot`, `job:drain` and `commit-trigger`. The guide's own table and L542 say the opposite. Minor: outcome: fixed.
- L164: "It changes nothing without a typed yes": contradicted by `lib/first-run-setup.ts:516` and `:535-537`: the `state` step has no command and creates the state folders with no question, and `lib/setup-steps.ts:375-399` writes the setup record on every step. The guide's own table row for `state` says "Nothing" is asked. Minor: outcome: fixed.
- L123-129: the config block shows `"identity"` first and a `"stateRoot": "<path>"` key: contradicted by `lib/first-run-setup.ts:396-398`: setup proposes only `defaultIsolation`, `skilledTree` and `identity`, in that order, and never `stateRoot`. The block comes from `transcripts/setup-run.txt`, whose world already held a config with `identity` and `stateRoot`. A fresh repository prints different JSON, and L479 says "writes three keys". Minor: outcome: fixed.
- L143: "one `  <name> (default): <summary>` per recipe": contradicted by `lib/first-run-setup.ts:630`: only the default recipe carries ` (default)`, the rest print `  <name>: <summary>`. Minor: outcome: fixed.
- L609: "prints `bots: <channel> stays set up` for each channel scope": contradicted by `lib/first-run-setup.ts:1209` with `:1244-1247`: the line prints only for a channel whose first-run entry is `by: setup`, meaning the setup run itself took the yes and finished it. A channel set up directly with `bots channel setup` gets no line. Minor: outcome: fixed.
- L619-624: output block of the three uninstall commands: contradicted by `transcripts/install-uninstall.txt`: the recorded run printed a fifth line, `bots: com.skilled.bots.example_2fbots-guide.digest.0 stays in the scheduler's disabled list (harmless with no job file)` (`.skilled/bin/bots.cjs:2581`). L629 presents that line as an extra case, but the block's own install-then-uninstall flow prints it. Minor: outcome: fixed.
- L296: "A line ending `failed` names the reason and its class": contradicted by `describeOutcome` in `.skilled/bin/bots.cjs` (just above `main`): the line reads `bots: <id> run <run-id> failed: <reason> (class <class>)`, so it does not end in `failed`. Exit 1 also has an exception, exit 3 for the recursion guard (`lib/runner.ts:402-412`), which L651 does state. Minor: outcome: fixed.
- L369: "Two more parts are optional": contradicted by the guide itself, which lists three bullets under it (L371-373). Minor: outcome: fixed.

### Round 1 misleading: INSTALL-GUIDE.md

- L98-110 and L388-400: `tool:cargo skipped: no crate to build` and `screen unavailable` are shown as what a never-set-up repository prints. They print only for a tree with no `.skilled/crates/bots-tui` (`lib/first-run-setup.ts:890`, `:943`). The transcript world passed such a tree. In the source checkout that section 3.7 builds from, the rows read `tool:cargo done` or `missing`, and `screen missing`: outcome: fixed.
- L149-152: "`later` records `skipped: later`" is true of the record only. `--check` reads the channel live and honours only a recorded no (`lib/first-run-setup.ts:1015-1018`), so it prints `channel:<x> missing`, exits 1, and the next `bots setup` asks again. Read with L176, a reader would expect exit 0: outcome: fixed.
- L48: "`bots schedule install <id>` installs any of them". A first `tunnel:whatsapp` install with no recorded tunnel is refused `tunnel-kind-invalid … run bots channel setup whatsapp first` (`lib/installer.ts:1175-1179`), and both service jobs need their tool on `PATH` (`:1162-1172`). The claim holds for the reinstall table at L567: outcome: fixed.
- L652: "The write forms of `setup` … `grants`". Every form is refused inside a bot run, including `setup --check`, `channel setup --check` and `grants list` (`.skilled/bin/bots.cjs:1826-1830`, `:1896-1899`): outcome: fixed.
- L607: "also prints one provider line". It prints only when the record held the channel's scope (`lib/channel-setup.ts:1208-1211`). The guide's own example four lines above shows none: outcome: fixed.
- L58 and L469: identity "from the origin remote". The shared resolver also reads the environment (`lib/identity.ts:53-76`, source `env` or `origin`), and a job-pinned identity wins over the config: outcome: fixed.
- L95: "starts nothing". Once a bot exists the check spawns the definition checker, which is read-only (`lib/installer.ts:464-465`): outcome: fixed.

### Round 1 unverifiable: INSTALL-GUIDE.md

- L192-205, npm output and "both commands end with `found 0 vulnerabilities`": this is npm's own output. `transcripts/install-npm.txt` ran with audit and funding off, so it holds neither the audit line nor the funding line. In the guide's own block the `npm warn install-scripts` lines also come after it.
- L62, non-macOS line `bots: install-step-failed: lint exited null: nothing changed`, exit 1: consistent with `lib/installer.ts:455-461`, `:1353-1354` and `.skilled/bin/bots.cjs:2564-2567`, with the first `launchctl` call at `:1360`. Inferred from code only. A run on a non-macOS host would confirm it.
- L654, `bots: EAGAIN: resource temporarily unavailable, read`: the prompt path has no EAGAIN retry (`.skilled/bin/bots.cjs:2469-2501`), so the line is plausible, but no transcript shows it.
- L59, "Only `cli-codex`, `cli-cursor` and `cli-deepseek-harness` can write": matches the template comment and the eight kinds in `executor-config.ts:11-21`. I did not trace the sandbox table itself.
- L651, exit 3: the reason names and the fallback are confirmed (`executor-audit.ts:59-65`, `lib/dispatch.ts:894`). I did not trace where the `recursionGuard` flag is set.
- L36 build-time statement, and anything brew, cargo, cloudflared or a provider does after setup hands over.

### Round 1 wrong claims: USER-GUIDE.md

- L2097-2115 (Recipe 4): "`bots chat writer --message "Draft the Friday update."`" shown as the first command on a new `writer` bot, printing a reply: contradicted by `runner.ts:1181-1184` and `bin/bots.cjs:1175-1200`: a chat message is a queued request, and every non-manual run is refused without a recorded approval. `transcripts/recipe-4.txt` only works because it ran `bots enable writer` first. The recipe needs `bots run writer` or `bots enable writer` before the first chat, as Recipes 2, 5 and 7 already say. Not minor. Read from code and the transcript. I did not run an unapproved chat, so the exact refusal line is unconfirmed: outcome: fixed.
- L189 and L2543: "`enabled: false` makes `bots enable` refuse `bots: definition-disabled: …`": contradicted by `installer.ts:1537-1555`: the refusal is reached only when the bot has an installed schedule. With no install record, enable approves the definition and returns, and `bin/bots.cjs:3358-3365` clears the switch. The guide's own `digest` example has a manual trigger, so it would not be refused. Omitted condition, misleading. Read from code, not run: outcome: fixed.
- L2429: "A `--type` outside the four prints `bots: memory-entry-invalid: type` and exits 4": contradicted by `bin/bots.cjs:371` and `:3136-3137`: it prints `bots: --type takes user, general, feedback or reference`, then the usage text, exit 2. Reproduced. Minor: outcome: fixed.
- L2430: "anything else prints `bots: memory-entry-unknown: <entry-id>` and exits 2": contradicted by `bin/bots.cjs:372`: an id that is not eight lowercase hex characters prints `bots: --forget takes an entry id` and the usage text, exit 2. `memory-entry-unknown` is for a well-formed id the file does not hold. Reproduced both. Minor: outcome: fixed.
- L2431: "prints `bots: actor-invalid: --as takes a name` and exits 2": contradicted by `bin/bots.cjs:337` and `:3173-3175`: it prints `bots: --as takes a name` and the usage text, exit 2, as L598 already says for `run`. Reproduced. Minor: outcome: fixed.
- L728 and L2627: a memory or skill proposal accepts "`confirm` or `reject`" and "any other text is refused". L2627 says a skill proposal takes "`confirm` or `reject`" but a memory proposal "`confirm` or a no": contradicted by `answer.ts:122` and `:191-196`, `:227-232`: both kinds take `confirm`, `reject`, `deny`, `no` or `n`. Minor: outcome: fixed.
- L1506: a malformed `--hostname` "exits 4": contradicted by `channel-setup.ts:1050-1055` with `bin/bots.cjs:2093-2102`: exit 4 holds only for `--check` and a run with no tty. At a terminal the run prints the `hostname-invalid` line, then `bots: setup-step-failed: hostname: hostname-invalid`, and exits 1. Minor: outcome: fixed.
- L1957: "Stops when: `until_check` exits 0, or prints `[SILENT]`": contradicted by `runner.ts:657-660` and `:1862-1864`: `[SILENT]` counts only when the exit is already 0, so printing it with a non-zero exit stops nothing. Only the exit code decides. Minor: outcome: fixed.
- L1959: the fatigue question adds "most often `<reason>`" "when one reason repeats": contradicted by `routine-state.ts:406-419` and `:427-428`: the most frequent reason is named whenever any failed run is listed, with a tie going to the newest. L1049 has it right. Minor: outcome: fixed.
- L2586: `intake-event-invalid` means "the event it names is not one the bot declares": contradicted by `event-intake.ts:239-252`: that reason is for an event name or id the post does not carry in a readable form. An event no bot declares answers 200 with `"bots":[]`, as L1793 and L1829 say. Minor: outcome: fixed.
- L2662: `bots setup --remove` prints "`bots: setup removed`, or `bots: nothing to remove for this repository`": contradicted by `first-run-setup.ts:1277-1280` with `bin/bots.cjs:2286-2287` and `transcripts/setup-remove.txt`: with no first-run scope it prints both lines, in that order, exit 0. L1512 has the channel form right. Minor: outcome: fixed.
- L77: "one line per recipe, `  <name> (default): <summary>`": contradicted by `first-run-setup.ts:630`: only the default recipe's line carries ` (default)`. The others read `  <name>: <summary>`. Minor: outcome: fixed.
- L1063: "At a terminal, `bots ui` offers the build when the binary is missing": contradicted by `bin/bots.cjs:3003-3005`: with no `cargo` on PATH nothing is offered and the verb goes straight to `ui-not-built`. Omitted condition, minor: outcome: fixed.
- L964: the removed line joins every label "so a bot with several cron starts prints one line": contradicted by `installer.ts:1462` (`labels: [pre.label]`): several cron starts are one job with one label, as L208 and L288 say. The reasoning is wrong. The one line is right. Minor: outcome: fixed.

### Round 1 misleading: USER-GUIDE.md

- One further omission, not counted. L720 lists four details for `grant-item-unsupported`. `answer.ts:468` has a fifth, `kind`, for an item with no grant whose question the classifier refuses: outcome: fixed.

### Round 1 unverifiable: USER-GUIDE.md

- Terminal app geometry (section 6): the 80x24 frame, the 17/15/14 row counts, the 67, 55 and 70-column footers, the thirteen colours, label-drop priority and paging behaviour. I sampled strings, key labels, the 24x8 and 120/47 bounds, the 100x17 panel cap, the 5-second poll, the 10 and 30-second deadlines and the one-hour grant row, and did not trace layout.
- Provider-side behaviour (7.4-7.7): BotFather, Socket Mode, the Slack 75 code-point cap, Meta's 24-hour window and the WhatsApp handshake have no transcript and are settled by no code I read.
- L1433: "a code sent from a group is dropped before it pairs". Not traced in the transports.
- L450 and L1045: the first-failure-only delivery rule and the failure notice. I saw the streak code but did not trace delivery.
- L1020-1027: when `nextFireAt` is null and the skipped-slot narrative. Only the grace bounds and lateness classes were checked.
- L613: the `<request-id> retry` line after an answer. Carried from the 017 review, not re-traced.
- 9.3 refusal list (L2506-2522) and the detail column of the section 10 table. The cause names were matched against `REFUSAL_CAUSES`, the details were not.
- L534: the cursor value rules (1 to 1024 characters, last tagged line).
- L513: the zod wording `Too big: expected number to be <=3600`.
- L2445: the `EAGAIN` line at a prompt.
- L631: "the second line of the body is what makes the bot ask" depends on the model.
- 8.4: the cloudflared steps for an intake tunnel are operator instructions with no code behind them.

### V-006 ruling

The reviewer ruled that `--param` and `--recipe` are Skilled's own flags, not outside-tool flags. The coordinator ruled on 2026-12-02 that the lookup's code list gains `scripts/recipe-instantiate.cjs` and `.skilled/commands/bots/create.md` and the two exclusions go.

### Round 1 fix status

Every round 1 wrong claim and misleading line was read against the merged code before its fix. Each one held. These were run in a throwaway world as well:

| Finding | Transcript | What it printed |
|---------|------------|-----------------|
| Install guide, named tunnel remedy | transcripts/tunnel-named.txt | `job:tunnel:whatsapp done: quick tunnel` before the uninstall, `job:tunnel:whatsapp missing` after it, then `bots: setup-waiting: job:tunnel:whatsapp: setup-waiting` and exit 5 at the tunnel question |
| Install guide, fresh check and config block | transcripts/install-setup-check.txt and transcripts/install-setup-run.txt | `tool:cargo missing`, `screen missing` and a config with `defaultIsolation` alone |
| User guide, Recipe 4 | transcripts/recipe-4.txt and transcripts/recipe-4-unapproved.txt | the recipe with `bots enable writer` first, and `writer › failed: definition-unapproved` with exit 1 without it |
| User guide, memory refusals, `enabled: false` and `--hostname` | transcripts/user-refusals.txt | the three usage lines with exit 2, `memory-entry-unknown` with exit 2, the enable with and without a schedule, and exit 4 with `--check` and exit 1 at a terminal |

## Round 2

The second passes read the guides at `31dbaa5befc` with model `fable` at effort `medium`. Both counts are the reviewers' own tallies. The fixes went through the re-check below before any final row was written.

- INSTALL-GUIDE.md: about 110 claims checked, 1 wrong and 1 misleading. All round 1 findings are fixed in substance.
- USER-GUIDE.md: about 95 claims checked, 0 wrong and 2 misleading. All 14 round 1 findings and the omission are fixed in substance.

| Round | Guide | Claims checked | Wrong | Model | Effort |
|-------|-------|----------------|-------|-------|--------|
| 2 | INSTALL-GUIDE.md | 110 | 1 | fable | medium |
| 2 | USER-GUIDE.md | 95 | 0 | fable | medium |

### Round 2 wrong claims: INSTALL-GUIDE.md

- L482: "`bots setup` writes three keys and leaves the rest": contradicted by `lib/first-run-setup.ts:828` and `:836`, where the `commit-trigger` step writes a fourth key, `gitHookTrigger`, after its own yes. Minor: outcome: fixed. The line now names the config step and the `commit-trigger` step apart. "Setup never overwrites a value you set" was narrowed to the config step on the same read, because the commit-trigger step sets `gitHookTrigger` to `true` over a held `false`.

### Round 2 misleading: INSTALL-GUIDE.md

- L386 with L421 and L424: the check output shows `"by":"found"` for `state`, which holds only when no `bots setup` run created the folders (`lib/setup-steps.ts:304` and `:427`): outcome: fixed. The condition is on L386, the JSON line refers to the same state and the `by` text names the `setup` reading.

### Round 2 misleading: USER-GUIDE.md

- L1063: "It prints the command a yes would run" read as the case with no `cargo`, which prints no command (`bin/bots.cjs:3004-3006`): outcome: fixed. The sentence now starts with "The offer prints".
- L2670: a declined removal plan also prints `bots: setup-waiting: remove: setup-waiting` on stderr (`first-run-setup.ts:1284-1285` and `bin/bots.cjs:2290`): outcome: fixed.

### Round 2 fix status

Each finding was read against the merged code before its fix. Each one held. No `bash` block and no expected output changed, so no block was run again and no row of `example-runs.md` moved. One more line was fixed on the same read: USER-GUIDE.md L2651 said "setup only fills what is missing", now "the config step only fills what is missing", for the `gitHookTrigger` reason above.

### Round 2 not checked

- Both round 1 unverifiable lists stand, not read again.
- No `bots` command was run by the install pass. The user pass ran three parse refusals.
- The user pass read L2666 (how a channel step comes to be recorded `by: 'setup'`), L1506 with `--check --json` and L1512 only in part.

## Re-check

A Fable 5.2 medium re-check read the round 2 fixes of each guide at `3aa691dd714`. The install guide had 21 claims checked and 0 wrong. The user guide had about 50 claims checked and 0 wrong. Both gave `Voice: publish`. Each row below is the last pass of its guide, the one that returned zero wrong. Its count covers that pass alone, and the earlier counts stay in the tables above.

| Guide | Claims checked | Wrong | Model | Effort |
|-------|----------------|-------|-------|--------|
| INSTALL-GUIDE.md | 21 | 0 | fable | medium |
| USER-GUIDE.md | 50 | 0 | fable | medium |

## Architecture map

Each pass read `ARCHITECTURE.md` and `assets/architecture-map.html` together against the merged code. The counts are the reviewer's approximate tallies.

| Round | File | Claims checked | Wrong | Model | Effort |
|-------|------|----------------|-------|-------|--------|
| 1 | ARCHITECTURE.md | 760 | 26 groups | fable | medium |
| 2 | ARCHITECTURE.md | 520 | 4 | fable | medium |

Round 1 counted wrong claims in groups. All 26 groups were fixed in `0a65d361b25`, which the round 2 pass confirmed in substance. Round 2 found 0 visual defects in the eight figures.

Round 2's four wrong claims were minor. Two are in `ARCHITECTURE.md` and two are in the HTML page. The coordinator fixed all four in `77b1332d982` and checked the lines against the code:

| Line at round 2 | Wrong claim | Code | Outcome |
|-----------------|-------------|------|---------|
| ARCHITECTURE.md L788 | `bots workflow approve` is in the refused set | `.skilled/bin/bots.cjs:283` does not hold `workflow`, its own bar is at `:1912` | fixed |
| architecture-map.html L862 | the same claim, with `bots grants` joining the set | `.skilled/bin/bots.cjs:283`, the grants bar is at `:1896` | fixed |
| ARCHITECTURE.md L348 | `answer.ts:399` cited for the answer lock | the lock is taken at `answer.ts:372` | fixed |
| architecture-map.html L485 | each launchd job drawn with the process it starts | four of the six jobs are drawn with it | fixed |

A narrow Fable 5.2 medium re-check then read the map at `77b1332d982`. It checked 9 claims and found 0 wrong: the four round 2 findings are fixed and a rescan of both files was clean. Figure 4's drawing is unchanged, so it was not rendered again. The re-check named one wording nit it did not count ("in the set"). The coordinator fixed it in `1f1a2061c45`, a one-line change no further pass read.

The row below is the re-check, the pass that returned zero wrong. Its count covers that pass alone, and the earlier counts stay in the table above.

| File | Claims checked | Wrong | Model | Effort |
|------|----------------|-------|-------|--------|
| ARCHITECTURE.md | 9 | 0 | fable | medium |
