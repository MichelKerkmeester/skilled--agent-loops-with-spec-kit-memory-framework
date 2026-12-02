# Install guide delta

Audit of `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` (426 lines, version 1.0.2.0) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself.

Sources read in full: `INSTALL-GUIDE.md`, this packet's `spec.md` (Section map, Setup additions to the guides), `feature-catalog/foundations/first-run-setup.md`, `feature-catalog/foundations/repository-config-and-identity.md`, `feature-catalog/scheduling/launchd-installer.md`, `feature-catalog/operator-loop/messaging-channels.md`, `.skilled/bin/bots.cjs`, `runtime/lib/{first-run-setup,channel-setup,setup-steps,host-tools,installer,state-root,event-intake,repo-config,posture,status,runner,label,secrets}.ts`, `scripts/{setup-bootstrap,bot-check}.cjs`, `runtime/package.json`, `.skilled/crates/bots-tui/Cargo.toml`, `.skilled/commands/doctor/install.md`, `.skilled/commands/doctor/assets/doctor-install.yaml`, `.skilled/commands/doctor/bots.md`.

---

## 0. AI-FIRST SETUP GUIDE

### Wrong today

- Line 20-25, the numbered prompt: `1. Check Node, git and one executor CLI are installed` / `2. Install the runtime dependencies` / `3. Create bots/digest/BOT.md from the template and check it` / `4. Run it once by hand` / `5. Confirm with bots status`. The merged CLI has one verb that does steps 1 to 3 and the drain job in a single run, so a prompt that never names it sends the operator down the by-hand path only. `bots setup` is in `USAGE` at `.skilled/bin/bots.cjs:132-137` and dispatched at `.skilled/bin/bots.cjs:3130`.
- Line 30-34, `Your AI assistant will:` repeats the same five steps and never names `bots setup --check` or `bots setup`.
- Line 36, `**Expected setup time:** 10 to 20 minutes.` The screen build is now one step of `bots setup`, offered with a typed yes, so the estimate covers a path the guide no longer describes alone. No code literal contradicts the number; the sentence is stale because the path it times is.

### To add

- The prompt becomes "run `bots setup --check`, then `bots setup`". `bots setup --check` is the read-only form: `'  setup [--check [--json]] [--remove]'` at `.skilled/bin/bots.cjs:132`, and `--check` "reports each step and changes nothing" at `.skilled/bin/bots.cjs:136-137`.
- `bots setup` is one guided run: "the runtime dependencies, the state root, bots/config.json, a first bot from a recipe and the drain job, then the screen and channel offers, each host change after a typed yes" at `.skilled/bin/bots.cjs:133-136`.
- The check form needs no tty: "A check reads only local state, so it asks nothing, starts nothing and needs no tty" at `.skilled/bin/bots.cjs:2255`.
- `/doctor:install` names `bots setup` as its sixth step: "6) /doctor:bots --root <dir>, to check the bot definitions and list what bots setup still has to do" at `.skilled/commands/doctor/assets/doctor-install.yaml` (Checklist step). `/doctor:bots` runs `node .skilled/bin/bots.cjs setup --check --json` once and "names `node .skilled/bin/bots.cjs setup` when a step is left" at `.skilled/commands/doctor/bots.md:70-72`.

---

## 1. OVERVIEW

### Wrong today

- Line 46, `Two npm ci installs, one in .skilled/skills/system-skilled-bots/runtime and one in .skilled/skills/system-deep-loop/runtime`. The order the code installs in is deep-loop first, because the bots runtime imports it: `RUNTIME_PATHS` is `[.skilled/skills/system-deep-loop/runtime, .skilled/skills/system-skilled-bots/runtime]` at `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:28-31`, with the reason at `:26-27`. The guide's own section 3.1 gets the order right, so the table and the step disagree.
- Line 46, `The bots CLI, which runs a bot by hand, queues and drains runs and reads status, activity and routines`. The verb list is longer and the table is the guide's only inventory of it. `USAGE` at `.skilled/bin/bots.cjs:34-176` also carries `runs`, `workflow check`, `workflow approve`, `grants list`, `grants revoke`, `intake listen`, `schedule preview`, `setup`, `channel setup` and `ui`.
- Line 48, `A launchd job that fires a cron bot without you, held disabled until you run bots enable`. The installer now writes six kinds of job, not one: a bot schedule, `drain`, `listen:<channel>`, `intake:<provider>`, `daemon:signal` and `tunnel:whatsapp` (`DRAIN_ID`, `LISTEN_ID_PREFIX`, `DAEMON_ID_PREFIX`, `TUNNEL_ID_PREFIX`, `INTAKE_ID_PREFIX` at `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:104-116`).
- Line 49, `Signal also needs a local signal-cli daemon and WhatsApp needs your own HTTPS tunnel`. The tunnel is now a job the installer writes, not only the operator's own: `tunnel:whatsapp` runs "the named `skilled-bots` tunnel by default and `cloudflared tunnel --url http://127.0.0.1:8787` on request" (`feature-catalog/scheduling/launchd-installer.md:24`), and `--tunnel own` is the kind that installs no job (`channel-setup.ts:575-578`).

### To add

- The runtime row gains `bots setup`, which installs the two dependency roots itself after one typed yes: `bots: setup installs the runtime dependencies in <tree>` at `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs:264`.
- The schedules row gains the five non-bot job ids and the one command that installs each: `bots schedule install drain`, `bots schedule install listen:<channel>`, `bots schedule install intake:<provider>`, `bots schedule install daemon:signal`, `bots schedule install tunnel:whatsapp` (`.skilled/bin/bots.cjs:57-70`).
- The messaging row gains `bots channel setup <channel>`, which takes a channel "from nothing to a linked chat" (`.skilled/bin/bots.cjs:127-131`).

---

## 2. PREREQUISITES

### Wrong today

- Line 61, `On another host the install stops at its lint step, before any launchctl call, and prints bots: install-step-failed: lint exited null: nothing changed, then exits 1`. The literal is right: `stepFailed` builds `${step} exited ${String(result.status)}: ${state}` at `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1121` and the lint call passes `'nothing changed'` at `:1354`. The row is incomplete rather than wrong: the lint runs `/usr/bin/plutil` (`installer.ts:493`), and the exit is `EXIT_CODES.runFailure` = 1 (`bots.cjs:2560-2562`, `runner.ts:141`).
- Line 62, `WhatsApp binds 127.0.0.1:8787`. The listener binds 8787 only through the tunnel target: `WHATSAPP_LOCAL_URL = 'http://127.0.0.1:8787'` at `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:49`. The intake listener binds `127.0.0.1:47800` by default (`INTAKE_HOST = '127.0.0.1'` at `event-intake.ts:43`, `DEFAULT_INTAKE_PORT = 47800` at `:46`), which the row does not name.
- Line 59, `native is refused`. Correct, and the reason is worth the literal: `executor-kind-native` with detail `a native child inherits the full environment` at `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:95-96`.

### To add

- Homebrew as an optional row. Setup installs a host tool only through brew and only after a typed yes: `installPlan` returns `{ kind: 'install', argv: [brew, 'install', tool.formula], command: 'brew install <formula>' }` at `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:97-101`. The three formulas are `signal-cli`, `cloudflared` and `rust` (the row keyed `cargo`) at `host-tools.ts:36-40`.
- With no brew the plan is one line the operator runs: `install <tool> from <page>, then run this again` at `host-tools.ts:99`. The pages are `https://formulae.brew.sh/formula/signal-cli`, `https://formulae.brew.sh/formula/cloudflared` and `https://formulae.brew.sh/formula/rust` at `host-tools.ts:37-39`.
- The Node range is read from the manifest, not restated: `engines.node` is `^22.23.4 || ^24.22.1 || >=26.12.1` at `.skilled/skills/system-skilled-bots/runtime/package.json:8`, and `setup-bootstrap.cjs:196-208` reads it from there.
- `rust-version = "1.92"` at `.skilled/crates/bots-tui/Cargo.toml:6`.

---

## 3. INSTALLATION

### Wrong today

- Line 109, `The npm warn install-scripts lines are npm's own notice about three packages with install scripts.` The count of three is not in the code. `setup-bootstrap.cjs` prints no such line and counts nothing; the notice comes from npm itself. Leave the count out or mark it unverified.
- Line 222, `Before the build, bots ui prints bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml and exits 4.` The merged line has a second sentence: `bots: ui-not-built: no bots-ui binary at ${bin}. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` at `.skilled/bin/bots.cjs:3044`. The exit is 4 at `:3045`.
- Line 222 also omits the build offer. At a tty, with `cargo` on `PATH` and outside a bot run, `bots ui` asks before it refuses: `uiBuildOffer` returns false only when `isBotChild(io.env) || io.tty !== true` or `findOnPath('cargo', io.env) === null` at `.skilled/bin/bots.cjs:3002-3005`, and the command it confirms is `cargo build --release --locked --manifest-path ${io.manifest}` at `:3006`.
- Line 207 and line 345, `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`. The two commands the code runs itself both pass `--locked`: `uiBuildOffer` at `.skilled/bin/bots.cjs:3006` and the screen step's `build` at `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:938`. The refusal lines quote the form without `--locked`, so the guide's literal matches the refusal and not the build.
- Line 224, `A different number prints bots: ui-contract-mismatch and exits 4`. The full line is `bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` at `.skilled/bin/bots.cjs:3055`, and `speaks` is `'unknown'` when `--version` fails or prints no `contract <n>` (`:3051-3053`).
- Line 231, `A chat client that answers a needs-you item from the chat where it was asked is [USER-GUIDE.md section 7](./USER-GUIDE.md), which covers bots channel link.` The one-command path is `bots channel setup <channel>`, which stores the secrets, starts the jobs and links the chat (`.skilled/bin/bots.cjs:127-131`). `bots channel link` is the single step inside it.
- Line 204, `The CLI refuses with a named line when that binary is not there.` There are two named lines, not one: `ui-unavailable` when the crate folder is absent (`.skilled/bin/bots.cjs:3030`) and `ui-not-built` when the crate is there and the binary is not (`:3044`). Both exit 4.

### To add

**A first H3, "Run the guided setup".** The existing 3.1 to 3.7 stay as the by-hand path.

Stage one, before the runtime loads, needs no installed package (`.skilled/bin/bots.cjs:30-32`, `setup-bootstrap.cjs:1-14`). It checks three things and prints one row each, in this order:

| Row id | State when it passes | Detail when it fails |
|---|---|---|
| `node` | `done` | `node <version> is outside <range>`, or `cannot read engines.node from <source>` (`setup-bootstrap.cjs:283-287`) |
| `npm` | `done` | `npm is not on PATH` (`setup-bootstrap.cjs:297`) |
| `deps` | `done` | `missing deps: npm ci --prefix <a> then npm ci --prefix <b>` (`setup-bootstrap.cjs:311`) |

The line format is `<id> <state>` or `<id> <state>: <detail>` (`setup-bootstrap.cjs:332-336`). A ready report returns before anything is written, so a machine already set up sees no line and no prompt (`setup-bootstrap.cjs:414-415`).

When stage one is not ready, `bots setup` prints three lines before the yes:

```text
bots: setup installs the runtime dependencies in <tree>
bots: <tree> is outside this repository, because .skilled links to it
bots: npm runs each package's install scripts while it installs
```

The first and third always print; the second only when the tree is outside the checkout (`setup-bootstrap.cjs:263-268`). The yes names both commands, `npm ci --prefix <deep-loop root>` and `npm ci --prefix <bots root>` (`setup-bootstrap.cjs:243`, `:352`). The prompt is `Type yes to run them: ` on stderr and only the answer `yes` proceeds (`.skilled/bin/bots.cjs:1931-1936`).

Stage two walks twelve steps in this order (`first-run-setup.ts:1048-1059`):

| # | Step id | Question or printed line | A yes does | A no does |
|---|---|---|---|---|
| 1 | `state` | none | creates the identity folders at 0700 (`first-run-setup.ts:536-537`) | not asked |
| 2 | `config` | `bots: bots/config.json will read:` then the JSON, then `bots: kept <key> as <json>` per key already there (`:569-572`) | writes `bots/config.json` (`:579-583`) | `waiting`, detail `setup-waiting` (`:577`) |
| 3 | `bot` | `bots: recipes:` then `  <name> (default): <summary>` per recipe, then `Recipe [nightly-report]: `, then one `<prompt> [<fallback>]: ` per parameter (`:628-640`) | writes `bots/<id>/BOT.md` after `bots: setup will write bots/<id>/BOT.md` (`:675-676`) | `waiting`, detail `setup-waiting` (`:676`) |
| 4 | `checker` | prints each `FAIL` line the checker returned (`:722`) | nothing to confirm; a passing checker records `done` (`:723`) | a failing checker records `failed` with the `FAIL` lines joined by `; ` (`:724-727`) |
| 5 | `job:drain` | the yes names `bots schedule install drain` and `bots enable drain` (`:744-745`) | installs the drain job, records the entry, then enables it (`:769-793`) | `waiting`, detail `setup-waiting` (`:767`) |
| 6 | `commit-trigger` | `set gitHookTrigger to true in bots/config.json` (`:807`) | sets the key, then prints `bots: run /doctor:git setup to install the post-commit hook that queues these bots` (`:837`) | `waiting` (`:823`); with no git-hook bot the step reads `skipped: no bot has a git-hook trigger` (`:813`, `:822`) |
| 7 | `tool:cargo` | `brew install rust` (`host-tools.ts:100`) | runs brew, records the undo (`:914`) | `skipped`, detail `operator said no to brew install rust` (`:911`) |
| 8 | `screen` | `cargo build --release --locked --manifest-path <manifest>` (`:938`) | builds, records `done` with the binary path (`:979`) | `skipped`, detail `operator said no to the build; build it later with <build>` (`:975`, `:859-861`) |
| 9-12 | `channel:telegram`, `channel:slack`, `channel:signal`, `channel:whatsapp` | `Set up <channel> now? yes, no or later [later]: ` (`:1021`) | hands the yes to `bots channel setup <channel>` (`:1022-1028`) | `no` records `skipped: operator said no`; `later` records `skipped: later` (`:1030-1031`) |

The recipe menu is the six folders under `assets/recipes/`: `artifact-hand-off`, `ci-queue-worker`, `clickup-code-review`, `commit-reviewer`, `nightly-report`, `review-then-fix`. `nightly-report` is the default (`first-run-setup.ts:74`, `:625-627`). Its three questions are `Bot id: lowercase letters, digits and hyphens [nightly-report]: `, `Where the report goes, relative to the repository root [reports/nightly.md]: ` and `When it runs, as a five-field cron expression that fires at most every 15 minutes [0 2 * * *]: ` (`assets/recipes/nightly-report/recipe.json`).

The lines printed at the end of a completed run (`first-run-setup.ts:1087-1089`):

```text
bots: setup done; next:
  bots run <id>
  bots status
```

One `  bots run <id>` line per bot id in the checkout, sorted (`:1088`), then `  bots status`.

Setup never runs a bot and never enables a bot's own schedule (`first-run-setup.ts:1085-1086`).

**A second H3 for `bots channel setup <channel>`.** The flags are `--check [--json]`, `--remove`, `--secret <name>`, `--as <name>`, `--tunnel quick|named|own` and `--hostname <host>` (`.skilled/bin/bots.cjs:127-128`, `VERB_SPECS.channel` at `:250`). The refusals are `channel setup needs a channel: telegram, slack, signal, whatsapp`, `channel setup takes telegram, slack, signal, whatsapp`, `channel setup takes no --role`, `channel setup takes --check or --remove, not both`, `channel setup takes --json only with --check`, `channel setup --remove takes no --<secret|tunnel|hostname>`, `--tunnel takes quick, named or own`, and `channel setup <channel> takes no --<tunnel|hostname>` for any channel but whatsapp (`.skilled/bin/bots.cjs:481-496`).

The step ids per channel, in table order (`channel-setup.ts:907-970`):

| Channel | Step ids |
|---|---|
| telegram | `secret:<base>`, `config`, `probe`, `roster`, `job:listen:telegram`, `link` |
| slack | `secret:<base>`, `secret:<base>-bot`, `config`, `probe`, `roster`, `job:listen:slack`, `link` |
| signal | `tool:signal-cli`, `secret:<base>`, `config`, `job:daemon:signal`, `probe`, `roster`, `job:listen:signal`, `link` |
| whatsapp | `tool:cloudflared`, `secret:<base>`, `secret:<base>-app-secret`, `secret:<base>-verify-token`, `secret:<base>-phone-number-id`, `config`, `probe`, `roster`, `job:listen:whatsapp`, `job:tunnel:whatsapp`, `handshake`, `link` |

`<base>` is `--secret`, else the channel config's own entry, else the channel name (`channel-setup.ts:188-198`). The suffixes are `-bot` (`channel-setup.ts:77`), `-app-secret`, `-verify-token` and `-phone-number-id` (`channel-whatsapp.ts:79-85`).

The printed lines worth quoting: `bots: send this code to the bot within five minutes: <code>` (`channel-setup.ts:749`), `bots: the code expired, run this again for a new one` (`:765`), `bots: whatsapp verify token, enter it in the Meta panel now, it is not shown again: <value>` (`:301`), `bots: whatsapp callback URL: https://<host>/` or `bots: whatsapp callback URL: the trycloudflare address in the tunnel job's log` (`:659-660`), `bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it` (`:589`), `bots: warning: an own tunnel is yours to keep running; setup installs no tunnel job and checks only the handshake` (`:945`), `bots: scan the QR code signal-cli prints with Signal on your phone, under Settings, Linked devices` (`:325`), and `bots: create the Slack app from this link: https://api.slack.com/apps?new_app=1&manifest_yaml=<encoded manifest>` (`:1012`).

The manual half is printed once, before the first change, from `## Manual steps` in `assets/channels/<channel>.md` (`channel-setup.ts:977-1003`, `:1065-1071`).

---

## 4. VERIFICATION

### Wrong today

- Line 267, the empty inbox block prints only `bots: no open or expired needs-you items`. The merged verb prints a second line under it: `A bot that needs an answer appears here.` at `.skilled/bin/bots.cjs:3275-3276`, from `EMPTY_TEACHING.inbox` at `:214`. With `--all` the first line is `bots: no needs-you items` instead (`:3275`).
- Line 270, `The success line is that one line, which means the run finished without asking you anything.` It is two lines now, and the second is the teaching line.
- Line 238, `Three reads prove the install: the status index, the activity grouping and the needs-you inbox.` The setup check is the fourth read and the one the section map asks for here.
- Line 246, `bots status builds the index on its first read`. Correct: `openSnapshot` rebuilds only on `index-missing` at `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:489-497`. The row format at line 250 matches `formatStatus` at `status.ts:889-909`.

### To add

`bots setup --check` and its expected lines. The line format is `<id> <state>` or `<id> <state>: <detail>` (`.skilled/bin/bots.cjs:2263-2266`). The twelve row ids, in order, are `state`, `config`, `bot`, `checker`, `job:drain`, `commit-trigger`, `tool:cargo`, `screen`, `channel:telegram`, `channel:slack`, `channel:signal`, `channel:whatsapp` (`first-run-setup.ts:1048-1059`).

The states a row can hold are `done`, `missing`, `manual`, `skipped`, `failed` and `unavailable` (`setup-steps.ts:31`). The details worth quoting:

| Row | Detail |
|---|---|
| `bot` | `found <ids>` when a bot exists (`first-run-setup.ts:613`) |
| `checker` | `no bot to check` (`:709`) |
| `job:drain` | `installed, not enabled` (`:760`, `:762`) |
| `commit-trigger` | `no bot has a git-hook trigger` (`:813`) |
| `tool:cargo` | `no crate to build in <tree>`, `operator said no to brew install rust`, `no cargo and no brew` (`:883`, `:83-86`) |
| `screen` | `no .skilled/crates/bots-tui in <tree>` (`:939`), or `<reason>; build it later with <build>` (`:859-861`) |
| `channel:<name>` | `operator said no` or `later` (`:77-80`) |

`bots setup --check` exits 0 only when every row is `done`, `skipped` or `unavailable`, else 1 (`first-run-setup.ts:1120-1121`, `setup-steps.ts:469-471`, `SETUP_EXIT` at `setup-steps.ts:90`). `unavailable` counts as settled only for the first-run table (`first-run-setup.ts:422-424`).

When stage one is not ready, `bots setup --check` prints only the three stage-one rows and exits 1, and never reaches the twelve (`setup-bootstrap.cjs:414-425`).

The `--json` document keys are `version`, `scope`, `steps` and `next`; each step carries `id`, `state`, `by` and `detail` (`setup-steps.ts:132-138`). `scope` is `first-run` (`setup-steps.ts:28`). `next` is `bots setup` until every row settles, then `null` (`first-run-setup.ts:68`, `setup-steps.ts:449-467`). `by` is `setup` or `found` (`setup-steps.ts:37`).

---

## 5. CONFIGURATION

### Wrong today

- Line 301, `One path is not in the file.` The Skilled tree is in the file now, as `skilledTree`. `TOP_LEVEL_KEYS` holds it at `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:107-118`, the field is `skilledTree?: string` at `:67`, and the reader parses it at `:245-250`.
- Line 301, `The verbs that need the Skilled tree, the checkout that holds .skilled/, resolve it from the checkout the CLI lives in, and --skilled-tree names another one.` The order is flag, then the config key, then the default: `resolveSkilledTree` returns `flag`, else `config`, else `default` at `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:588-593`, and the CLI resolves the key against the checkout at `.skilled/bin/bots.cjs:664-669`.
- Line 301, `The skilled-tree-refused line names the reason and never the path it tried`. It names the path. The two details are `skilled-tree-missing: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` at `installer.ts:723` and `<reason>: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` at `:717`.
- Line 301, `bots: skilled-tree-refused: skilled-tree-is-worktree (pass --skilled-tree naming the primary checkout)`. The merged line is `bots: skilled-tree-refused: skilled-tree-is-worktree: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` (`installer.ts:717`, reason from `state-root.ts:856`).
- Line 301, `Pass --skilled-tree naming the primary checkout in both cases.` The config key is the second fix and the one a linked worktree needs, because it stops the flag being passed on every call.
- Line 286, the `retention` row lists four bounds. The reader takes five: `indexRowsPerIdentity`, `runFoldersPerBot`, `skippedSlotsPerSummary`, `closedNeedsYouPerIdentity` and `seenMarkerDays` (`repo-config.ts:32-39`, `DEFAULT_RETENTION` at `:93-99`).
- Line 286, the default `1000`, `200`, `100` and `200`. The fifth default is `seenMarkerDays: null`, which keeps every marker (`repo-config.ts:98`).
- Line 289, `A key the reader does not know is refused unknown-key with the key's name`. Correct for a top-level key (`repo-config.ts:180`) and also for a key inside `needsYou` or `retention`, where the detail is `<block>.<key>` (`:158`).
- Line 289, `a value of the wrong shape is refused <key>-invalid with what was expected, such as stateRoot-invalid: expected an absolute path`. Correct (`repo-config.ts:146-148`, `:191-194`). A `retention` or `needsYou` sub-key refuses as `retention.<key>-invalid` with `expected a positive integer` (`:159`).

### To add

The three keys the table does not list.

| Key | What it does | Default | Refusal |
|---|---|---|---|
| `skilledTree` | The primary Skilled checkout a verb uses when no `--skilled-tree` flag is passed. Resolved against the checkout, so a linked worktree need not pass the flag on every call | absent, so the tree the CLI lives in | `skilledTree-invalid: expected a non-empty string` (`repo-config.ts:245-250`) |
| `fatigueThreshold` | How many failed runs in a row switch a routine bot off | `10` (`DEFAULT_FATIGUE_THRESHOLD` at `repo-config.ts:105`) | `fatigueThreshold-invalid: expected a positive integer` (`:230-233`) |
| `retention.seenMarkerDays` | Days a seen marker of a source that signs a timestamp is kept before a prune removes it | `null`, which keeps every marker (`repo-config.ts:98`) | `retention.seenMarkerDays-invalid: expected a positive integer` (`:159`) |

The keys setup writes and the ones it leaves (`first-run-setup.ts:386-410`):

- It proposes `defaultIsolation: 'worktree'` always, `skilledTree: <tree>` when `configTreeFor` resolves one, and `identity: <owner/name>` only when no remote supplies one (`:396-398`).
- A key the file already holds is kept and reported as `bots: kept <key> as <json>` (`:572`). Setup never overwrites a value the operator set.
- `configTreeFor` returns the tree a linked `.skilled` resolves to, or the main checkout a linked worktree's `.git` file points into, else `null` (`first-run-setup.ts:354-383`).
- The proposed identity for a repository with no remote is `local/<folder>-<8 hex>` (`first-run-setup.ts:305-315`).

---

## 6. UPGRADE

### Wrong today

- Line 337-340, the four numbered steps never name `bots setup`. After a pull the dependency install, the screen build and the drain job are all steps setup re-checks live, so a rerun is the one command that covers them.
- Line 342, `bots ui compares the payload contract the binary speaks with the contract the CLI speaks.` Correct, and the full line is at `.skilled/bin/bots.cjs:3055`. The contract the CLI speaks is `1` (`:3055`), read from `readPayloadContract` at `:3049`.
- Line 354, `The recorded runner path is gone, an executor the job pinned is gone, the tree the runner resolves to moved or changed kind, the vendored tree's pin commit changed, the install record is missing, the job's label names another identity or the job's files sit under another state root.` The eight reason ids are `runner-missing`, `runner-retargeted`, `kind-changed`, `pin-changed`, `record-missing`, `identity-changed`, `state-root-changed` and `executor-missing` (`REINSTALL_REASONS` at `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:266`). The prose covers seven of the eight and never names one id.
- Line 354, `for example needs-reinstall (runner-missing): bots schedule install digest`. Correct: `formatStatus` builds `needs-reinstall (${row.reinstall.join(', ')}): ${row.fix}` at `status.ts:904` and `fix` is `bots schedule install ${botId}` at `:377`.
- Line 356, `Reinstall a bot that was installed with --full-access with the flag again.` Correct (`feature-catalog/scheduling/launchd-installer.md:26`). The flag needs a tty: `bots: --full-access needs a tty` at `.skilled/bin/bots.cjs:3181`.

### To add

- Rerun `bots setup` after updating Skilled. Every step is re-checked live, so a rerun resumes where the last one stopped instead of trusting its own record (`setup-steps.ts:1-10`, `:296-300`).
- A drain job the operator installed, enabled or not, reads as found and is left alone; one a stopped setup installed and never enabled is enabled by the rerun (`first-run-setup.ts:746-754`, `:758-763`).
- A run killed between installing the drain job and recording it leaves a job the rerun reads as found, so its check row reads `installed, not enabled`, `--remove` leaves the job file and `bots enable drain` finishes it (`feature-catalog/foundations/first-run-setup.md:26`).
- The screen step reads `unavailable` in a tree with no crate and never asks (`first-run-setup.ts:952`).
- A declined build or a declined `brew install rust` records the step `skipped` with the command that builds it later, and the run goes on to the channels (`first-run-setup.ts:975`, `:859-861`).

---

## 7. UNINSTALLATION

### Wrong today

- Line 362, `Remove the schedules first, then the channel links, then the secrets, then the state root.` The merged order has two more commands before the state root: `bots channel setup <channel> --remove` and `bots setup --remove`.
- Line 364, `Remove each schedule with bots schedule uninstall <id>.` The id is no longer only a bot id. `bots schedule uninstall listen:<channel>`, `bots schedule uninstall intake:<provider>`, `bots schedule uninstall daemon:signal` and `bots schedule uninstall tunnel:whatsapp` each remove one job (`feature-catalog/scheduling/launchd-installer.md:28`).
- Line 377-380, the sample output. The four lines are right: `printSteps` writes `  ${step}\t${status === null ? '-' : status}${detail ? `\t${detail}` : ''}` at `.skilled/bin/bots.cjs:2561-2565`, then `bots: removed <labels>` at `:2579`, then `bots: run folders and run records were left in place` at `:2582`. `bots: secret telegram was not held` is at `:2455`.
- Line 386, `A sweep of an orphaned label adds bots: swept orphaned <label>`. Correct (`bots.cjs:2580`). The disabled-list line is `bots: <label> stays in the scheduler's disabled list (harmless with no job file)` at `:2581`.
- Line 391, `A secret whose value one store would not drop prints bots: secret forget: <name> left the index, its <backend> value was not removed (<reason>), run forget again and exits 1.` Correct (`bots.cjs:2452-2453`).
- Line 393, `Deleting the root deletes the run records, the memory files and the secret file store for every repository on this machine`. Correct, and the setup record lives there too: `setup.json` under the identity folder (`setup-steps.ts:1-10`).

### To add

`bots channel setup <channel> --remove` reverses only what setup itself did, in reverse table order (`channel-setup.ts:1203-1213`). It prints:

- `bots: nothing to remove for <channel>` when the channel has no record (`channel-setup.ts:1209`).
- `bots: nothing changed` when the one yes is declined (`:1219`).
- `bots: kept <tool>` when the brew uninstall is declined (`:1246`).
- One provider line per channel: `bots: remove the linked device skilled-bots in Signal under Settings, Linked devices`, `bots: delete the bot with /deletebot in BotFather if you no longer need it`, `bots: delete the app at https://api.slack.com/apps if you no longer need it`, `bots: remove the app in the Meta developer dashboard if you no longer need it` (`channel-setup.ts:1182-1185`).
- `bots: <channel> removed` on success (`.skilled/bin/bots.cjs:2096`).

`bots setup --remove` reverses only what setup did, in reverse step order (`first-run-setup.ts:1202-1251`). It prints:

- `bots: nothing to remove for this repository` when the first-run scope is absent (`first-run-setup.ts:1278`).
- `bots: nothing changed` when the one yes is declined (`:1285`).
- `bots: kept <path>: it changed since setup wrote it` for a file the operator edited (`:1220`, `:1156-1158`).
- `bots: kept <path>: it is not a file setup writes inside this checkout` for a path that is a link (`:1214`, `:1161-1163`).
- `bots: <channel> stays set up; bots channel setup <channel> --remove undoes it` for each channel scope (`:1249`).
- `bots: kept rust` when the brew uninstall is declined (`:1344`).
- `bots: the state root stays at <stateRoot>; remove it by hand if you no longer need it` (`:1356`).
- `bots: setup removed` on success (`.skilled/bin/bots.cjs:2287`).

What `--remove` keeps: the state root and everything in it, the run records, the memory files, the vault, the channel scopes in `setup.json`, and the provider accounts. It deletes a repository file only while the file still reads as setup wrote it, compared by sha256 (`first-run-setup.ts:1217-1222`). It never touches the state root (`first-run-setup.ts:1354-1356`).

---

## 8. TROUBLESHOOTING

### Wrong today

- Line 403, `bots: ui-unavailable | The Skilled tree you pointed at holds no .skilled/crates/bots-tui, so there is no screen to build.` The merged line adds the fallback: `bots: ui-unavailable: no .skilled/crates/bots-tui in ${skilledTree}. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` at `.skilled/bin/bots.cjs:3030`.
- Line 404, `bots: ui-not-built | The crate is there and the binary is not, so nothing has been built yet`. The merged line adds the same fallback sentence (`bots.cjs:3044`), and at a tty with `cargo` on `PATH` the verb offers the build first (`:3001-3012`).
- Line 411, `answer, enable, skill, run, disable, pause, resume, enqueue, drain and schedule print the bare line.` `CHILD_REFUSED_VERBS` also holds `intake` at `.skilled/bin/bots.cjs:283`. The bare line is `bots: child-write-refused` at `:3161`.
- Line 411, `The write forms of channel, remember, chat, status and secret add which verb refused.` Four more verbs add their own line: `setup` (`bots.cjs:1830`), `intake` (`:1883`), `grants` (`:1899`) and `workflow` (`:1916`). The five the guide names are at `:2128`, `:3142`, `:3149`, `:3155` and `:3167`.
- Line 413, `bots: interpreter-unresolved | ... | Run bots schedule install <id> from a shell whose node is a real binary`. The interpreter is `input.interpreter ?? process.execPath` at `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:641`, so it is the node running the CLI and not the `node` on `PATH`. No flag names another one. The fix is to run the CLI with a node binary that is an executable file.
- Line 414, `bots: skilled-tree-refused | The --skilled-tree path holds no Skilled tree, or it is a linked worktree | Run bots schedule install <id> --skilled-tree <path> naming the primary checkout`. The fix column is missing the config key: `pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` (`installer.ts:717`, `:723`).
- Line 407, `The checker prints FAIL: isolation-undeclared`. Correct (`bot-check.cjs:55`, `:311`). The run's refusal is `posture-refused` with `isolation-undeclared` in its line (`runner.ts:167`, `posture.ts:81`).
- Line 410, `bots: <id> run <run-id> failed: recursion-guard-<layer> (class hub), exit 3`. The exit is `recursionGuard: 3` at `runner.ts:143`, and the failure line is `bots: ${id} run ${outcome.runId} failed: ${outcome.reason} (class ${outcome.class ?? 'none'})` at `.skilled/bin/bots.cjs:3083`.

### To add

- `setup-needs-tty`. The line is `bots: setup-needs-tty: nothing changed` on stderr and the exit is 4 (`SETUP_EXIT.needsTty` at `setup-steps.ts:90`). It prints from stage one (`setup-bootstrap.cjs:445`), from `bots setup` (`bots.cjs:2274`, `:2280`) and from `bots channel setup` (`bots.cjs:2079`, `:2088`). Without a tty the run prints every pending command first, one per line with two leading spaces, and writes nothing (`bots.cjs:2277-2281`, `:2082-2089`).
- No brew. The step prints `install <tool> from <page>, then run this again` and records `manual` for a channel step (`channel-setup.ts:322-325`) or `skipped` with `no cargo and no brew` for the first-run cargo step (`first-run-setup.ts:907-909`).
- An old cargo. The crate declares `rust-version = "1.92"` (`Cargo.toml:6`). A build that fails records `bots: setup-step-failed: screen: cargo build exited <status>` (`first-run-setup.ts:978`, `bots.cjs:2289`).
- An expired code. `bots: the code expired, run this again for a new one`, the step waits, and the run ends `bots: setup-waiting: link: setup-waiting` with exit 5 (`channel-setup.ts:765-766`, `bots.cjs:2100`, `setup-steps.ts:90`).
- A changed quick-tunnel URL. `bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it` (`channel-setup.ts:589`), and the callback line reads `bots: whatsapp callback URL: the trycloudflare address in the tunnel job's log` (`:659`). A named tunnel prints `bots: whatsapp callback URL: https://<host>/` (`:660`).
- The `--json` error object. Under `--json` a refusal is one object on stderr and no prose line: `{ version: 1, reason, class, detail }`, where `class` comes from the runner's refusal taxonomy and is `null` for a reason it does not hold (`.skilled/bin/bots.cjs:742-750`).
- The named checker refusals. `bot-check.cjs` prints `PASS|FAIL|WARN|INFO: <id>: <message>` and exits 0, 1 or 2 (`bot-check.cjs:20-24`, `:166-176`). The hard ids include `definition.missing-id`, `duplicate-id`, `definition.empty-body`, `runtime-kind-unknown`, `budget.timeoutSeconds-out-of-bounds`, `cron-reboot`, `identity-missing`, `config.identity-invalid`, `isolation-undeclared`, `worktree-shared-paths-unresolved`, `delivery-channel-unknown`, `reserved-id`, `executor-kind-native`, `posture-unhonorable`, `apps-unknown-server`, `routine-floor-15-minutes`, `skills-unknown`, `skills-too-large`, `skills-over-budget` and the `workflow.*` family (`bot-check.cjs:43-79`). Exit 2 means the audit could not finish (`bot-check.cjs:176`, `:420`, `:428`).
- The `ui` fallback line. Both `ui-unavailable` and `ui-not-built` end `Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` (`bots.cjs:3030`, `:3044`).

---

## 9. RELATED RESOURCES

### Wrong today

- Line 421, `[README.md](./README.md) holds what the skill is, its four modes and where each file lives.` The skill ships four mode folders, `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status` (`.skilled/skills/system-skilled-bots/`), so the count is right. No change.
- Line 424, `[skilled-bot-execution/SKILL.md](./skilled-bot-execution/SKILL.md) holds the run mode, which starts a run, drains the queue and answers a needs-you item.` Correct.
- No line in this section names `bots setup`, `bots channel setup`, `bots runs`, `bots workflow check`, `bots intake listen`, `bots schedule preview` or `bots grants list`. The section map asks for no change here, but the phase's completion criterion requires every one of those strings to appear somewhere in the guide, so at least one of them has to land in a section this list can point at.

### To add

- Nothing from the section map or the setup additions lands in section 9. The two new H3s go under `## 3. INSTALLATION` (D2: new material lands as H3 under an existing H2).
- If the guide points at the setup record, the path is `setup.json` under the identity folder in the state root, in the `first-run` scope beside each channel's own scope (`setup-steps.ts:1-10`, `:28`). A record that does not have the record's shape is refused `setup-record-malformed` and never read as empty (`setup-steps.ts:149-151`, `:191-220`).

---

## Cross-section facts the refresh needs

### The five job ids

| Id | Label | Install record | What it runs | Port or team | How it is enabled |
|---|---|---|---|---|---|
| `drain` | `com.skilled.bots.<identity key>.drain` (`label.ts:142-146`) | `installs/drain.json` (`installer.ts:171-178`, `state-root.ts:529-531`) | `bots drain --scheduled` (`bots.cjs:57-59`) | none | `bots enable drain` |
| `listen:<channel>` | `com.skilled.bots.<identity key>.listen-<channel>` (`label.ts:153-160`) | `installs/listen.<channel>.json` | `bots channel listen <channel>` for telegram, slack, signal or whatsapp | none | `bots enable listen:<channel>` |
| `intake:<provider>` | `com.skilled.bots.<identity key>.intake-<provider>` (`label.ts:195-202`) | `installs/intake.<provider>.json` | `bots intake listen <provider>` for clickup, github or linear | `--port`, from 1024 to 65535, else the recorded port, else `47800` (`installer.ts:1183-1193`, `bots.cjs:62-66`); `--team` for `intake:clickup` only (`installer.ts:1195-1207`) | `bots enable intake:<provider>` |
| `daemon:signal` | `com.skilled.bots.<identity key>.daemon-signal` (`label.ts:167-174`) | `installs/daemon.signal.json` | `signal-cli daemon --http 127.0.0.1:8080` with no account flag | none | `bots enable daemon:signal` |
| `tunnel:whatsapp` | `com.skilled.bots.<identity key>.tunnel-whatsapp` (`label.ts:181-188`) | `installs/tunnel.whatsapp.json`, carrying the tunnel kind | the named `skilled-bots` tunnel by default, `cloudflared tunnel --url http://127.0.0.1:8787` on request | none | `bots enable tunnel:whatsapp` |

### What each job prints

Install (`bots.cjs:2585-2606`): one `  <step>\t<status>\t<detail>` line per transaction step, then `bots: installed <labels> at <plistPaths>` (`:2598`), then either `bots: held disabled (<hold>); nothing fires until: bots enable <id>` (`:2600`) or `bots: enabled and <loaded|not loaded>` (`:2602`), then `bots: next fire: <nextFire>` (`:2604`), then `bots: check: <status>` with `(<reasons>)` when there are any (`:2605`).

A first install is held disabled through launchd's own disable override, set before the job file lands (`feature-catalog/scheduling/launchd-installer.md:20`). A reinstall of an enabled job prints `bots: enabled and loaded` instead of the hold line.

Uninstall (`bots.cjs:2572-2583`): the step lines, then `bots: removed <labels>` (`:2579`), then `bots: swept orphaned <labels>` when the sweep took any (`:2580`), then one `bots: <label> stays in the scheduler's disabled list (harmless with no job file)` per label still disabled (`:2581`), then `bots: run folders and run records were left in place` (`:2582`).

Enable (`bots.cjs:3306-3307`): the step lines, then `bots: <id> enabled`. A job that is not installed prints `bots: no <id> job is installed; run bots schedule install <id>` and exits 4 (`bots.cjs:3302-3304`).

### Exit codes

`0` completed, `1` run failure, `2` usage, `3` recursion guard, `4` refused before dispatch, `5` awaiting decision (`.skilled/bin/bots.cjs:176`, `runner.ts:139-146`). Setup reuses `4` for needs-tty and `5` for waiting: `SETUP_EXIT = { done: 0, failed: 1, needsTty: 4, waiting: 5 }` (`setup-steps.ts:90`).

### Refusals the guide does not name

`setup-record-malformed` (`setup-steps.ts:149-151`), `setup-busy` (`:259`), `hostname-invalid` with detail `--hostname takes a host name such as bots.example.com, nothing changed` (`channel-setup.ts:1026-1034`), `intake-port-taken` with detail `port <n> is held by <holder>; pick another with --port; nothing changed` (`installer.ts:1190`, `:1193`), `intake-port-invalid` (`:1181`, `:1188`), `intake-poll-team-invalid` (`:1196`, `:1204`, `:1207`), `listen-channel-invalid` (`label.ts:157`), `intake-provider-invalid` (`label.ts:199`), `daemon-channel-invalid` (`label.ts:171`), `tunnel-channel-invalid` (`label.ts:185`), `tunnel-kind-invalid`, `tool-path-invalid`, `registered-roots-unreadable` (`installer.ts:743`), `identity-changed` (`:655`), `state-home-changed` (`:674`, `:684`, `:695`), `job-env-diverges` (`:710`), `schedule-not-cron` (`bots.cjs:2626`, `:2636`), `trigger-not-cron`, `definition-disabled`.

### Open questions

- The guide's line 109 says three packages carry install scripts. No file in this checkout states that count, so it cannot be confirmed from the code. Either drop the number or record where it was measured.
- The guide's line 36 gives 10 to 20 minutes for setup. No code literal backs the range, and the path it times has changed. It needs a measured figure or no figure.
