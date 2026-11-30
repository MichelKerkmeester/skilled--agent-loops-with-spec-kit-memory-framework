---
title: "Skilled Bots Install Guide"
description: "Install the skilled bots runtime, prove it with a first bot, then add the terminal screen, schedules and messaging clients, with a check after every step."
version: 1.0.2.0
---

# Skilled Bots Install Guide

Skilled bots are file-defined headless bots. Each bot is one `BOT.md` under a repository's `bots/` folder, and the runtime runs it by hand, from a launchd schedule or from a queued request while keeping every piece of control state outside your checkout. This guide takes you from a fresh checkout to a first bot run, with a check after every step. [USER-GUIDE.md](./USER-GUIDE.md) covers daily use once the install is done.

---

## 0. AI-FIRST SETUP GUIDE

Copy and paste this prompt to your AI assistant to get setup help:

```text
I want to set up skilled bots from .skilled/skills/system-skilled-bots

Please help me:
1. Check Node, git and one executor CLI are installed
2. Install the runtime dependencies
3. Create bots/digest/BOT.md from the template and check it
4. Run it once by hand
5. Confirm with bots status

Guide me through each step with the exact commands I need to run.
```

Your AI assistant will:
- Check Node, git and one executor CLI on your `PATH`
- Install the runtime dependencies
- Create `bots/digest/BOT.md` from the template and check it
- Run the bot once by hand and confirm the result with `bots status`

**Expected setup time:** 10 to 20 minutes. The dependency install and the screen build are the slow steps. The screen build is the longest, because it compiles the whole Rust crate tree from scratch, and it is optional.

---

## 1. OVERVIEW

By the end you have a `bots` command that runs a bot, one bot that has run and a status read that shows it. The optional parts add the terminal screen, a launchd schedule and a chat client, and each one is a separate step, so you can stop after any of them.

| Part | Needed | What it gives you | What it costs |
|---|---|---|---|
| The runtime | Required | The `bots` CLI, which runs a bot by hand, queues and drains runs and reads status, activity and routines | Two `npm ci` installs, one in `.skilled/skills/system-skilled-bots/runtime` and one in `.skilled/skills/system-deep-loop/runtime`, plus one executor CLI on your `PATH` |
| The terminal screen | Optional | `bots ui`, a live screen over the same reads that can also answer a needs-you item, a question a run parked for you | Rust 1.92 or newer and one `cargo build --release` of `.skilled/crates/bots-tui` |
| Schedules | Optional | A launchd job that fires a cron bot without you, held disabled until you run `bots enable` | macOS, because the installer writes to `~/Library/LaunchAgents` and calls `/bin/launchctl` |
| Messaging clients | Optional | `bots channel`, which links a chat on Telegram, Slack, Signal or WhatsApp so a needs-you item is answered from the chat where it was asked | A bot account or app on the provider plus the vault secrets the channel reads. Signal also needs a local `signal-cli` daemon and WhatsApp needs your own HTTPS tunnel |

---

## 2. PREREQUISITES

| Requirement | Version or detail | Needed for |
|---|---|---|
| Node | `^22.23.4 \|\| ^24.22.1 \|\| >=26.12.1`, the range the runtime's `package.json` declares | The runtime and the `bots` CLI |
| git | Any version that can report a remote. With no `identity` in `bots/config.json`, the runtime reads your identity from the origin remote | Every run |
| One executor CLI on `PATH` | `runtime.kind` is one of `cli-codex`, `cli-claude-code`, `cli-opencode`, `cli-cursor`, `cli-devin`, `cli-pi`, `cli-deepseek-harness` or `cli-mistral-vibe`. Only `cli-codex`, `cli-cursor` and `cli-deepseek-harness` can write, and the others need `sandbox: read-only`. `native` is refused | Every run |
| Rust | 1.92 or newer, the crate's `rust-version` | The terminal screen only |
| macOS | Schedules use launchd only. On another host the install stops at its lint step, before any `launchctl` call, and prints `bots: install-step-failed: lint exited null: nothing changed`, then exits 1 | Schedules only |
| `signal-cli` and an HTTPS tunnel | Only for Signal and WhatsApp. Signal reads a local `signal-cli` daemon on loopback. WhatsApp binds `127.0.0.1:8787` and your own HTTPS tunnel is the public side | The Signal and WhatsApp channels only |

Check the two tools every install needs:

```bash
node --version
git --version
```

Expected output, with your own versions in place of the placeholders:

```text
v<version>
git version <version>
```

---

## 3. INSTALLATION

Every step below ends with a check, so you know the step worked before you start the next one.

### 3.1 Install the runtime dependencies

The runtime loads its own modules and the deep-loop modules it imports, so two roots need their packages. Nothing else in the tree is installed, because nothing a run loads imports the spec-kit workspace.

```bash
npm --prefix .skilled/skills/system-deep-loop/runtime ci
npm --prefix .skilled/skills/system-skilled-bots/runtime ci
```

Both installs print the same shape. The first one's output, shortened, with its own counts in place of the placeholders:

```text
npm warn deprecated prebuild-install@7.1.3: No longer maintained. Please contact the author of the relevant native addon; alternatives are available.

added <n> packages, and audited <n> packages in <time>

<n> packages are looking for funding
  run `npm fund` for details

found 0 vulnerabilities
npm warn install-scripts <n> packages have install scripts not yet covered by allowScripts:
npm warn install-scripts
npm warn install-scripts Run `npm install-scripts ls` to review, or `npm install-scripts approve <pkg>` to allow.
```

**Check:** both commands end with `found 0 vulnerabilities` and exit 0. The `npm warn install-scripts` lines are npm's own notice about three packages with install scripts. The install still succeeds. If a command exits non-zero, read the error line above it, fix what it names and run the same command again.

### 3.2 Confirm the CLI answers

`bots` in this guide means `node .skilled/bin/bots.cjs`, run from the root of your checkout. Add the alias once per shell so the rest of the guide reads as written.

```bash
alias bots='node .skilled/bin/bots.cjs'
bots --help | head -n 1
```

```text
usage: bots <verb> [id] [--repo <path>] [--skilled-tree <path>]
```

`bots --help` prints the full verb list under that line, then the exit codes and the order a bot asks for approval in.

**Check:** the usage line prints and the command exits 0. If your shell reports that `bots` is not found, the alias is not set, so run the alias line again in the same shell.

### 3.3 Create your first bot

A bot is one `BOT.md` under `bots/<id>/`. Copy the shipped template into place.

```bash
mkdir -p bots/digest
cp .skilled/skills/system-skilled-bots/assets/bot-template.txt bots/digest/BOT.md
```

Neither command prints anything. Change three lines of the copy:

- `id: <your-bot-id>` becomes `id: digest`. An id is lowercase letters, digits and hyphens. The template's own comment says the parser rejects the placeholder as written.
- `isolation: worktree` becomes `isolation: shared`. A shared run works in your checkout itself, so it needs no second tree.
- The body line becomes `Summarize the commits merged since the last run.` The body is the standing instruction for every run. An empty body fails the check.

Those three lines then read:

```markdown
id: digest
isolation: shared
Summarize the commits merged since the last run.
```

**Check:** `bots/digest/BOT.md` holds `id: digest` and `isolation: shared`. Its body is not empty. If the id still reads `<your-bot-id>`, the next step fails with `id-invalid`.

### 3.4 Check the definition

The checker reads the repository and every `BOT.md` under `bots/`, prints one line per finding and writes nothing.

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
```

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: example/bots-guide (from origin)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
```

Each line proves one thing:

| Line | What it proves |
|---|---|
| `config` | `bots/config.json` is absent or reads cleanly. A missing file is a valid state that yields the defaults |
| `identity` | The `owner/name` every label, queue and state folder is keyed by. It also names where that identity came from. Here it came from the origin remote, so yours names your own repository |
| `definition` | The file parses and its `id` is `digest` |
| `executor-bounds` | `cli-codex` is a known executor kind and the budget's timeout is inside the executor's bounds |
| `isolation` | The resolved isolation is `shared` |
| `posture` | The executor honors the sandbox class the run will ask for |

**Check:** every line starts with `PASS` and the command exits 0. A `FAIL` line names the invariant to fix, such as `definition.id-invalid`. The command then exits 1.

### 3.5 Run it once by hand

```bash
bots run digest
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: digest run <run-id> completed
```

The first line is the executor's own notice that the child's output was logged and not echoed.

A run by hand skips the approval check and records an approval for the definition as it stands, stamped `manual-run`, so an unattended run may use that definition afterwards. An unattended run with no approval recorded is refused `definition-unapproved`. Its line names the three ways to record one.

You need `bots/config.json` in two cases. The first is an identity the origin remote cannot give. The run prints `bots: digest refused before dispatch (identity-unknown): identity-unknown` and exits 4, and the checker's `FAIL: identity-missing` line names the field to set. The second is a `BOT.md` with no `isolation` and no `defaultIsolation` in the config, which a run refuses as `posture-refused` with `isolation-undeclared` in its line. Section 5 covers the file.

**Check:** the line ends `completed` and the command exits 0. A line ending `failed` names the reason and its class and exits 1. A line reading `refused before dispatch` names the cause and exits 4. Section 8 lists each refusal with its fix.

### 3.6 Build the terminal screen (optional)

The screen is optional. `bots ui` starts a separate binary. The CLI refuses with a named line when that binary is not there.

```bash
cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
.skilled/crates/bots-tui/target/release/bots-ui --version
```

The build prints one `Compiling` line per crate. Its first lines and its last, with the version line after them:

```text
   Compiling proc-macro2 v1.0.107
   Compiling unicode-ident v1.0.27
   Compiling quote v1.0.47
   Compiling libc v0.2.191
    Finished `release` profile [optimized] target(s) in <time>
bots-ui 0.1.0 contract 1
```

Before the build, `bots ui` prints `bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` and exits 4.

**Check:** the version line ends `contract 1`, the payload contract the CLI speaks. A different number prints `bots: ui-contract-mismatch` and exits 4, so run the build again.

### 3.7 Add a schedule or a messaging client (optional)

Two more parts are optional and each one has its own guide.

- A launchd schedule that fires a bot without you is [USER-GUIDE.md section 5](./USER-GUIDE.md), which covers `bots schedule install`.
- A chat client that answers a needs-you item from the chat where it was asked is [USER-GUIDE.md section 7](./USER-GUIDE.md), which covers `bots channel link`.
- The vault secret a channel reads is [USER-GUIDE.md section 9](./USER-GUIDE.md), which covers `bots secret set`.

---

## 4. VERIFICATION

Three reads prove the install: the status index, the activity grouping and the needs-you inbox. Run them in order.

```bash
bots status
bots activity
bots inbox
```

`bots status` builds the index on its first read and prints one row per bot:

```text
index built <time> (<path>)
ok	example/bots-guide	digest	<path>	last <run-id> converged	delivery local-only:not-attempted	branch system-skilled-bots
```

The success line is the row that starts `ok`, which names your bot and its last run as `converged`. The last field names the branch the run recorded, so yours names your own branch.

`bots activity` groups every bot by what it is doing:

```text
done	Done
	digest	example/bots-guide	<time>	actor <you>	run <run-id>
```

The success line is the `done` group with your bot under it. The `actor` field names the person who ran the bot, so yours names you.

`bots inbox` lists open and expired needs-you items:

```text
bots: no open or expired needs-you items
```

The success line is that one line, which means the run finished without asking you anything.

---

## 5. CONFIGURATION

`bots/config.json` is the one policy file the runtime reads for a repository. A missing file is a valid state and yields the defaults. An unreadable or malformed file is refused with a named reason, never a silent fall back, because a typo in a policy file must not quietly widen what an unattended run may do.

| Key | What it does | Default |
|---|---|---|
| `allowedExecutorKinds` | Lists the executor kinds a bot in this repository may use. A kind outside the list is refused `executor-kind-not-allowed` | `null`, no restriction declared |
| `stateRoot` | An absolute path that replaces the user-level state root. It never moves the run root | `null`, the XDG default |
| `defaultIsolation` | The isolation a `BOT.md` uses when it declares none | `null`, so a bot with no `isolation` is refused `isolation-undeclared` |
| `identity` | The `owner/name` every label, queue and state folder is keyed by. It wins over the origin remote | `null`, read from the origin remote |
| `gitHookTrigger` | Opts in to the post-commit hook queueing one request per bot with a git-hook trigger | `false` |
| `needsYou` | The needs-you expiry in days, as `{"expiryDays": <n>}` | `{"expiryDays": 7}` |
| `retention` | Bounds how much state is kept: `indexRowsPerIdentity`, `runFoldersPerBot`, `skippedSlotsPerSummary` and `closedNeedsYouPerIdentity` | `1000`, `200`, `100` and `200` |
| `worktreeSharedPaths` | Checkout-relative paths a bot worktree links from the main checkout, replacing the launcher's default list | absent, so the launcher's own list applies |

A key the file does not name keeps its default. A key the reader does not know is refused `unknown-key` with the key's name, and a value of the wrong shape is refused `<key>-invalid` with what was expected, such as `stateRoot-invalid: expected an absolute path`.

The state root holds every piece of control state: requests, leases, switches, needs-you items, run records, install records, approvals, dispatch receipts, routine state, memory, the vault, skill proposals and conversations. It sits outside every checkout, so a run that may write its checkout cannot clear a stop switch or answer its own question. The default is `~/.local/state/system-skilled-bots`. Three things move it, and the runtime checks them in this order:

1. `SKILLED_BOTS_STATE_ROOT`, the root an installed job pinned. An absolute value wins over everything else, so a run that edits `bots/config.json` cannot point the next fire's switches, holds and leases somewhere empty.
2. `stateRoot` in `bots/config.json`, which must be an absolute path.
3. `XDG_STATE_HOME`, which replaces `~/.local/state` as the parent, so the root becomes `$XDG_STATE_HOME/system-skilled-bots`.

With none of the three set, the root is `~/.local/state/system-skilled-bots`.

Two environment variables change what you see and what a commit does. A non-empty `NO_COLOR` draws the terminal screen without colour, because `bots ui` passes `--mono` to the binary when it is set. `SYSTEM_BOTS_ENQUEUE_DISABLED=1` switches off the post-commit bots enqueue leg, so a commit in a repository that sets `gitHookTrigger` queues no bot request.

One path is not in the file. The verbs that need the Skilled tree, the checkout that holds `.skilled/`, resolve it from the checkout the CLI lives in, and `--skilled-tree` names another one. The `skilled-tree-refused` line names the reason and never the path it tried: `bots: skilled-tree-refused: skilled-tree-missing` when the path holds no tree, and `bots: skilled-tree-refused: skilled-tree-is-worktree (pass --skilled-tree naming the primary checkout)` when the path is a linked worktree. Pass `--skilled-tree` naming the primary checkout in both cases.

A tree whose runtime has no installed packages is refused `bots: runner-unresolved: <path> has no installed dependencies; run npm ci there`, which names both the path and the fix.

Write the file when the origin remote cannot give your identity, or when you want a default isolation. Save this as `bots/config.json`, with `example/bots-guide` standing for your own `owner/name`:

```json
{
  "identity": "example/bots-guide",
  "defaultIsolation": "shared"
}
```

The checker reads the file and names where the identity came from:

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs .
```

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: example/bots-guide (from config)
PASS: definition: bots/digest/BOT.md parses as digest
PASS: executor-bounds: bots/digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/digest/BOT.md: shared
PASS: posture: bots/digest/BOT.md: cli-codex honors sandbox workspace-write
```

The `identity` line ends `(from config)` where section 3.4 ended `(from origin)`. That is the whole difference the file makes to the check.

---

## 6. UPGRADE

An upgrade is a pull, the same dependency install and a rebuild of anything the new code invalidates. The state root sits outside your checkout, so run records, memory and stored secrets survive it.

1. Pull the new code into your checkout with `git pull`.
2. Repeat the dependency install from section 3.1, both `npm ci` commands, because the runtime's own modules and the deep-loop modules it imports both change.
3. Rebuild the screen when `bots ui` refuses it.
4. Reinstall a schedule that `bots status` reports as `needs-reinstall`.

`bots ui` compares the payload contract the binary speaks with the contract the CLI speaks. When they differ it prints `bots: ui-contract-mismatch: <path> speaks contract <n>, this verb speaks contract 1. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` and exits 4. Run the build again:

```bash
cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml
```

```text
    Finished `release` profile [optimized] target(s) in <time>
```

A build with nothing to do prints only that line. A build that recompiles prints one `Compiling` line per crate above it.

`needs-reinstall` means the install record and the job on disk no longer agree. The recorded runner path is gone, an executor the job pinned is gone, the tree the runner resolves to moved or changed kind, the vendored tree's pin commit changed, the install record is missing, the job's label names another identity or the job's files sit under another state root. The status row carries the reasons and the command that fixes it, for example `needs-reinstall (runner-missing): bots schedule install digest`. Run that command.

Reinstall a bot that was installed with `--full-access` with the flag again. A reinstall records the grant from the command line it is given, so without the flag the record drops the grant and the bot's `danger-full-access` sandbox is capped to `workspace-write`.

---

## 7. UNINSTALLATION

Remove the schedules first, then the channel links, then the secrets, then the state root. Each step leaves something behind, and the last one is the only step that deletes history.

1. Remove each schedule with `bots schedule uninstall <id>`. The command boots a loaded job out, removes its job file and sweeps this repository's orphaned labels.
2. Switch each channel off with `bots channel unlink <channel>`. It removes the channel's linked chats and leaves the secret name in the channel config.
3. Remove each stored secret with `bots secret forget <name>`. It removes the name from the vault index and the value from both stores.

The three commands and their output:

```bash
bots schedule uninstall digest
bots channel unlink telegram
bots secret forget telegram
```

```text
  delete	0	com.skilled.bots.example_2fbots-guide.digest.0
bots: removed com.skilled.bots.example_2fbots-guide.digest.0
bots: run folders and run records were left in place
bots: secret telegram was not held
```

Each line says one thing:

- `  delete	0	com.skilled.bots.example_2fbots-guide.digest.0` is one step: the job file for that label was removed. The label carries your identity, the bot id and the schedule index, so yours names your own repository. A job that was loaded prints a `bootout` step line above it.
- `bots: removed ...` names every label the command removed. A sweep of an orphaned label adds `bots: swept orphaned <label>`, and a label the scheduler still lists as disabled adds `bots: <label> stays in the scheduler's disabled list (harmless with no job file)`.
- `bots: run folders and run records were left in place` is the promise that removing a schedule deletes no evidence.
- `bots channel unlink telegram` prints nothing and exits 0.
- `bots: secret telegram was not held` means the vault index held no secret of that name, so there was nothing to remove. A name the vault did hold prints `bots: secret telegram forgotten`.

A secret whose value one store would not drop prints `bots: secret forget: <name> left the index, its <backend> value was not removed (<reason>), run forget again` and exits 1.

4. Remove the state root. The default is `~/.local/state/system-skilled-bots`. If you moved it, `bots status` prints the index path in its first line and the root is the folder above the `index` folder. Deleting the root deletes the run records, the memory files and the secret file store for every repository on this machine, not just this one, because the root spans every identity. There is no undo. The next run makes the folders it needs again, with no history in them.

---

## 8. TROUBLESHOOTING

Each row names the line you see, what produced it and the one thing that clears it.

| What you see | What it means | What to do |
|---|---|---|
| `bots: ui-unavailable` | The Skilled tree you pointed at holds no `.skilled/crates/bots-tui`, so there is no screen to build. The screen ships only in a source checkout | Run `bots ui --skilled-tree <path>` naming a source checkout |
| `bots: ui-not-built` | The crate is there and the binary is not, so nothing has been built yet | Run `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` |
| `bots: ui-contract-mismatch` | The binary speaks a payload contract the CLI does not, so the two cannot talk | Run `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` again |
| `bots: identity-unknown` | The repository has no `identity` in `bots/config.json` and no origin remote to read one from | Add `"identity": "owner/name"` to `bots/config.json` |
| `isolation-undeclared` | A `BOT.md` declares no `isolation` and the config declares no `defaultIsolation`. The checker prints `FAIL: isolation-undeclared` and a run refuses it as `posture-refused` | Add `"defaultIsolation": "shared"` to `bots/config.json` |
| `bots: <id> refused before dispatch (definition-unapproved)` | No approval is recorded for the definition, so an unattended run may not use it | Run `bots enable <id>` |
| `bots: <id> refused before dispatch (definition-drifted)` | The `BOT.md` or `bots/config.json` changed since the recorded approval | Review the change, then run `bots enable <id>` |
| `bots: <id> run <run-id> failed: recursion-guard-<layer> (class hub)`, exit 3 | The recursion guard stopped the run before it could recurse. The layer in the reason names which check fired: `lineage`, `stack`, `ancestry`, `env` or `lockfile`. With no failure row in the state log the reason falls back to `recursion-guard` | Run `bots run <id>` from a shell that is not inside the executor CLI |
| `bots: child-write-refused` | A bot run called a verb that writes. `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` print the bare line. The write forms of `channel`, `remember`, `chat`, `status` and `secret` add which verb refused. A bot that could approve, queue or answer its own work would have no check left | Run the write from your own shell. Inside a run the reads stay open: `bots status`, `bots channel list`, `bots channel roster list`, `bots remember --list`, `bots chat --transcript` and `bots secret list` |
| `bots: --store keychain: no keychain program on this host` | You asked for the keychain store on a host that has no keychain program. Without `--store` the vault uses the file store on such a host | Run `bots secret set <name>` with no `--store`, or with `--store file` |
| `bots: interpreter-unresolved` | The node binary the install would pin is not an executable file, so a scheduled fire could not start. The interpreter defaults to the node running the CLI | Run `bots schedule install <id>` from a shell whose `node` is a real binary |
| `bots: skilled-tree-refused` | The `--skilled-tree` path holds no Skilled tree, or it is a linked worktree | Run `bots schedule install <id> --skilled-tree <path>` naming the primary checkout |

---

## 9. RELATED RESOURCES

- [USER-GUIDE.md](./USER-GUIDE.md) holds the task-led guide to running and answering bots day to day.
- [README.md](./README.md) holds what the skill is, its four modes and where each file lives.
- [assets/bot-template.txt](./assets/bot-template.txt) holds the `BOT.md` template every bot starts from, with a comment on each key.
- [skilled-bot-creation/SKILL.md](./skilled-bot-creation/SKILL.md) holds the create mode, which writes or edits one `BOT.md`.
- [skilled-bot-execution/SKILL.md](./skilled-bot-execution/SKILL.md) holds the run mode, which starts a run, drains the queue and answers a needs-you item.
- [skilled-bot-scheduling/SKILL.md](./skilled-bot-scheduling/SKILL.md) holds the schedule mode, which installs, enables, pauses and removes a launchd schedule.
- [skilled-bot-status/SKILL.md](./skilled-bot-status/SKILL.md) holds the status mode, which reads installed bots, last runs, deliveries, activity and routines.
