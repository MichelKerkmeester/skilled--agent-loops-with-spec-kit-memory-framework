---
title: "Skilled Bots Install Guide"
description: "Install the skilled bots runtime, prove it with a first bot, then add the terminal screen, schedules and messaging clients, with a check after every step."
version: 1.1.18.0
---

# Skilled Bots Install Guide

Skilled bots are file-defined headless bots. Each bot is one `BOT.md` under a repository's `bots/` folder, and the runtime runs it by hand, from a launchd schedule or from a queued request while keeping every piece of control state outside your checkout. This guide takes you from a fresh checkout to a first bot run, with a check after every step. Two paths reach that run: `bots setup` does the whole install in one guided run, and section 3 does the same steps one at a time so you can see each one. [USER-GUIDE.md](./USER-GUIDE.md) covers daily use once the install is done.

---

## 0. AI-FIRST SETUP GUIDE

Copy and paste this prompt to your AI assistant to get setup help:

```text
I want to set up skilled bots from .skilled/skills/system-skilled-bots

Please help me:
1. Check Node, git and one executor CLI are installed
2. Run node .skilled/bin/bots.cjs setup --check and read every row it prints
3. Run node .skilled/bin/bots.cjs setup and answer each question
4. Run the bot once by hand
5. Confirm with bots status

Guide me through each step with the exact commands I need to run.
```

Your AI assistant will:
- Check Node, git and one executor CLI on your `PATH`
- Run `node .skilled/bin/bots.cjs setup --check`, which reports each step and changes nothing
- Run `node .skilled/bin/bots.cjs setup`, which installs the runtime dependencies, creates the state root, writes `bots/config.json`, writes a first bot from a recipe and installs the drain job, then offers the screen and the channels, each host change after a typed yes
- Run the bot once by hand and confirm the result with `bots status`

**Expected setup time:** the slow steps are the dependency install and the screen build. The screen build is the longest, because it compiles the whole Rust crate tree from scratch, and it is optional.

---

## 1. OVERVIEW

By the end you have a `bots` command that runs a bot, one bot that has run and a status read that shows it. The optional parts add the terminal screen, a launchd schedule and a chat client, and each one is a separate step, so you can stop after any of them.

| Part | Needed | What it gives you | What it costs |
|---|---|---|---|
| The runtime | Required | The `bots` CLI, which runs a bot by hand, queues and drains runs and reads status, activity and routines. `bots setup` installs the two dependency roots, creates the state root, writes `bots/config.json`, writes a first bot from a recipe and installs the drain job, each host change after a typed yes | Two `npm ci` installs, one in `.skilled/skills/system-deep-loop/runtime` and one in `.skilled/skills/system-skilled-bots/runtime`, in that order, plus one executor CLI on your `PATH`. `bots setup` runs both after one typed yes |
| The terminal screen | Optional | `bots ui`, a live screen over the same reads that can also answer a needs-you item, a question a run parked for you | Rust 1.92 or newer and one `cargo build --release` of `.skilled/skills/system-skilled-bots/runtime/bots-tui` |
| Schedules | Optional | A launchd job that fires a cron bot without you, held disabled until you run `bots enable`. The installer writes five more kinds of job: `drain`, `listen:<channel>`, `intake:<provider>`, `daemon:signal` and `tunnel:whatsapp`. `bots schedule install <id>` installs each of them. `daemon:signal` and `tunnel:whatsapp` need `signal-cli` and `cloudflared` on `PATH`, and a first `tunnel:whatsapp` install is refused `tunnel-kind-invalid` until `bots channel setup whatsapp` has recorded a tunnel | macOS or Linux: the installer writes a launchd agent on macOS and systemd user units on Linux |
| Messaging clients | Optional | `bots channel`, which links a chat on Telegram, Slack, Signal or WhatsApp so a needs-you item is answered from the chat where it was asked. `bots channel setup <channel>` takes a channel from nothing to a linked chat | A bot account or app on the provider plus the vault secrets the channel reads. Signal also needs a local `signal-cli` daemon, and WhatsApp needs an HTTPS tunnel, which the `tunnel:whatsapp` job runs: the named `skilled-bots` tunnel by default, or a quick tunnel on request |

---

## 2. PREREQUISITES

| Requirement | Version or detail | Needed for |
|---|---|---|
| Node | `^22.23.4 \|\| ^24.22.1 \|\| >=26.12.1`, the range the runtime's `package.json` declares | The runtime and the `bots` CLI |
| git | Any version that can report a remote. With no `identity` in `bots/config.json`, the runtime reads your identity from `GITHUB_REPOSITORY` in the environment, then from the origin remote. An installed job keeps the identity its install pinned, whatever the config says | Every run |
| One executor CLI on `PATH` | `runtime.kind` is one of `cli-codex`, `cli-claude-code`, `cli-opencode`, `cli-cursor`, `cli-devin`, `cli-pi`, `cli-deepseek-harness` or `cli-mistral-vibe`. Only `cli-codex`, `cli-cursor` and `cli-deepseek-harness` can write, and the others need `sandbox: read-only`. `native` is refused | Every run |
| Rust | 1.92 or newer, the crate's `rust-version` | The terminal screen only |
| Homebrew | Optional. `bots setup` and `bots channel setup` install a host tool only through `brew install <formula>`, and only after a typed yes. The three formulas are `signal-cli`, `cloudflared` and `rust`. With no brew the step prints `install <tool> from <page>, then run this again` | The Signal and WhatsApp channels and the screen build |
| macOS, or Linux with a systemd user manager | On macOS a schedule is a launchd job. On Linux the same install writes systemd user units: a service and a timer for a cron bot (with `Persistent=true`, so a fire missed while the machine was off runs once at the next boot), a path unit on the inbox for the drain job and a restarting service for a kept-alive job, all under `~/.config/systemd/user`, through `systemctl --user` and never root. The job document stays a property list under `~/.config/skilled-bots/jobs`. Desktop delivery still needs macOS | Schedules only |
| `signal-cli`, `cloudflared` and an HTTPS tunnel | Only for Signal and WhatsApp. Signal reads a local `signal-cli` daemon on loopback. WhatsApp binds `127.0.0.1:8787` and the `tunnel:whatsapp` job runs `cloudflared` as the public side: the named `skilled-bots` tunnel by default, or a quick tunnel on request. The intake binds `127.0.0.1:47800` by default, and `bots schedule install intake:<provider>` keeps it running | The Signal and WhatsApp channels and the intake |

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

### 3.1 Run the guided setup

One command takes a repository from nothing to a first bot. `bots setup` installs the runtime dependencies, creates the state root, writes `bots/config.json`, writes a first bot from a recipe, installs and enables the drain job, then offers the screen build, the Nerd Font install the screen draws its icons in and one offer per channel. Every host change waits for a typed yes.

Run it from the root of your checkout. The `bots` alias arrives in section 3.3, so this section spells the command out.

```bash
node .skilled/bin/bots.cjs setup --check
```

The check reads local state only. It asks nothing, changes nothing and needs no terminal. Once the repository holds a bot it runs the definition checker, which only reads. On a source checkout that has never been set up, with no `cargo` on `PATH`, it prints one row per step:

```text
state missing
config missing
bot missing
checker missing: no bot to check
job:drain missing
commit-trigger skipped: no bot has a git-hook trigger
tool:cargo missing
screen missing
font missing: brew install --cask font-jetbrains-mono-nerd-font
channel:telegram missing
channel:slack missing
channel:signal missing
channel:whatsapp missing
```

On a host with `cargo` on `PATH` the row reads `tool:cargo done`. In a tree with no `.skilled/skills/system-skilled-bots/runtime/bots-tui` the two rows read `tool:cargo skipped: no crate to build in <path>` and `screen unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in <path>`. A row reads `<id> <state>` or `<id> <state>: <detail>`. The states are `done`, `missing`, `manual`, `skipped`, `failed` and `unavailable`. `--json` prints the same rows as one document.

Then run the setup itself:

```bash
node .skilled/bin/bots.cjs setup
```

A no on `config`, `bot`, `job:drain` or `commit-trigger` stops the run, and the next run resumes there. A no on `tool:cargo`, `screen` or a channel records `skipped` and the run goes on. With every answer no the run stops at the config step:

```text
bots: bots/config.json will read:
{
  "defaultIsolation": "worktree"
}
  write bots/config.json
Type yes to run them: no
bots: setup-waiting: config: setup-waiting
```

Each command a yes would run prints first, with two leading spaces, then `Type yes to run them: ` on stderr. Only the answer `yes` proceeds, and no flag answers it in advance. Setup proposes `skilledTree` only when a linked tree resolves to one, and `identity` only when neither `GITHUB_REPOSITORY` nor the origin remote supplies one. A key the file already holds is kept and printed as `bots: kept <key> as <json>`.

The thirteen steps, in the order the run walks them:

| Step | What it asks | A yes does | A no does |
|---|---|---|---|
| `state` | Nothing | Creates the identity folders under the state root, at 0700 | Not asked |
| `config` | `bots: bots/config.json will read:`, then the JSON, then `Type yes to run them: ` | Writes `bots/config.json` | `waiting`, detail `setup-waiting` |
| `bot` | `bots: recipes:`, one `  <name>: <summary>` per recipe with ` (default)` after the default name, `Recipe [nightly-report]: `, then one `<prompt> [<fallback>]: ` per parameter, then `bots: setup will write bots/<id>/BOT.md` and `Type yes to run them: ` | Writes `bots/<id>/BOT.md` | `waiting`, detail `setup-waiting` |
| `checker` | Nothing. It prints each `FAIL` line the checker returned | Records `done` when the checker passes | Records `failed` with the `FAIL` lines joined by `; ` |
| `job:drain` | `  bots schedule install drain`, `  bots enable drain`, then `Type yes to run them: ` | Installs the drain job, records the entry, then enables it | `waiting`, detail `setup-waiting` |
| `commit-trigger` | `  set gitHookTrigger to true in bots/config.json`, then `Type yes to run them: ` | Sets the key, then prints `bots: run bash .skilled/scripts/install-git-hooks.sh from the repository root to install the post-commit hook that queues these bots` | `waiting`. With no git-hook bot the step reads `skipped: no bot has a git-hook trigger` |
| `tool:cargo` | `  brew install rust`, then `Type yes to run them: ` | Runs brew and records the undo | `skipped`, detail `operator said no to brew install rust` |
| `screen` | `  cargo build --release --locked --manifest-path <manifest>`, then `Type yes to run them: ` | Builds the screen and records `done` with the binary path | `skipped`, detail `operator said no to the build; build it later with <build>` |
| `font` | `  brew install --cask font-jetbrains-mono-nerd-font`, then `Type yes to run them: ` | Runs brew and records `done`, with no undo | `skipped`, detail `operator said no to the font install` or `no font and no brew` on a host without brew |
| `channel:telegram` | `Set up telegram now? yes, no or later [later]: ` | Hands the yes to `bots channel setup telegram` | `no` records `skipped: operator said no`. `later` records `skipped: later` |
| `channel:slack` | `Set up slack now? yes, no or later [later]: ` | Hands the yes to `bots channel setup slack` | `no` records `skipped: operator said no`. `later` records `skipped: later` |
| `channel:signal` | `Set up signal now? yes, no or later [later]: ` | Hands the yes to `bots channel setup signal` | `no` records `skipped: operator said no`. `later` records `skipped: later` |
| `channel:whatsapp` | `Set up whatsapp now? yes, no or later [later]: ` | Hands the yes to `bots channel setup whatsapp` | `no` records `skipped: operator said no`. `later` records `skipped: later` |

The `font` step offers JetBrainsMono Nerd Font, the font the screen's own window opens in. It reads the two macOS font folders, so off macOS it reads `unavailable: the font is read from the macOS font folders only`.

A `later` is not a no. The check reads each channel live and settles it without a setup only on a recorded no, so after `later` it prints `channel:<channel> missing` and exits 1, and the next `bots setup` asks again.

A completed run ends with these lines:

```text
bots: setup done; next:
  bots run <id>
  bots status
```

One `  bots run <id>` line per bot id in the checkout, sorted, then `  bots status`.

Setup never runs a bot and never enables a bot's own schedule. Nothing in your checkout, your scheduler or your installed tools changes without a typed yes. Two things are written with no question: the state folders, and the setup record under the state root. It needs a terminal: without one it prints the commands a yes would run, one per line with two leading spaces, then prints `bots: setup-needs-tty: nothing changed` and exits 4.

When the runtime dependencies are missing, stage one runs before the thirteen steps. It checks `node`, `npm` and `deps` and prints one row each. A `bots setup --check` on that machine prints only those three rows and exits 1. The run itself prints three lines before the yes:

```text
bots: setup installs the runtime dependencies in <tree>
bots: <tree> is outside this repository, because .skilled links to it
bots: npm runs each package's install scripts while it installs
```

The first and third always print. The second prints only when the tree sits outside the checkout. The yes names both `npm ci --prefix <deep-loop root>` and `npm ci --prefix <bots root>`.

**Check:** `bots setup --check` exits 0 once every row reads `done`, `skipped` or `unavailable`. A `missing` row is the step the next `bots setup` asks about. A `failed` row names what to fix first.

### 3.2 Install the runtime dependencies

The steps from here on are the by-hand path for what the guided setup does.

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

**Check:** both commands end with `found 0 vulnerabilities` and exit 0. The `npm warn install-scripts` lines are npm's own notice about packages with install scripts. The install still succeeds. If a command exits non-zero, read the error line above it, fix what it names and run the same command again.

### 3.3 Confirm the CLI answers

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

### 3.4 Create your first bot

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

### 3.5 Check the definition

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

### 3.6 Run it once by hand

```bash
bots run digest
```

```text
[executor-audit] child stdout <n> bytes, not echoed
bots: digest run <run-id> completed
```

The first line is the executor's own notice that the child's output was logged and not echoed.

A run by hand skips the approval check and records an approval for the definition as it stands, stamped `manual-run`, so an unattended run may use that definition afterwards. An unattended run with no approval recorded is refused `definition-unapproved`. Its line names the three ways to record one.

You need `bots/config.json` in two cases. The first is an identity that neither `GITHUB_REPOSITORY` nor the origin remote can give. The run prints `bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote` and exits 4, and the checker's `FAIL: identity-missing` line names the field to set. The second is a `BOT.md` with no `isolation` and no `defaultIsolation` in the config, which a run refuses as `posture-refused` with `isolation-undeclared` in its line. Section 5 covers the file.

**Check:** the line ends `completed` and the command exits 0. A line reading `failed: <reason> (class <class>)` exits 1, or 3 when the recursion guard stopped the run. A line reading `refused before dispatch` names the cause and exits 4. Section 8 lists each refusal with its fix.

### 3.7 Build the terminal screen (optional)

The screen is optional. `bots ui` starts a separate binary. The CLI refuses with a named line when that binary is not there. Both refusals exit 4.

```bash
cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui --version
```

The build prints one `Compiling` line per crate it compiles. Its last lines, with the version line after them:

```text
   Compiling bots-tui v0.1.0 (<path>)
    Finished `release` profile [optimized] target(s) in <time>
bots-ui 0.1.0 contract 1
```

Before the build, a tree with no crate folder prints `bots: ui-unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in <path>. The screen ships only in a source checkout, so build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data`. A tree with the crate and no binary prints `bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, or on macOS download the checked release with bots ui --download. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data`.

At a terminal, with `cargo` on `PATH` and outside a bot run, `bots ui` offers the build first. It prints `  cargo build --release --locked --manifest-path <manifest>` and `Type yes to run them: `, and a typed yes runs the build and opens the screen.

On macOS you can skip the build: `bots ui --download` installs the prebuilt screen from the release tagged `bots-ui-contract-1`, one release per payload contract, which the repository's `Bots UI Release` workflow publishes. Until that release exists the verb prints `bots: ui-download-failed` and the build stays the path. It prints what it will do and asks one typed yes:

```text
  download <release>/bots-ui-manifest.json and <release>/bots-ui-aarch64-apple-darwin
  check its SHA-256 against the manifest and its contract against 1
  check its build attestation with gh attestation verify --repo <repo> --signer-workflow <repo>/.github/workflows/bots-ui-release.yml --source-ref refs/heads/main
  install it at <path>/bots-tui/target/release/bots-ui
Type yes to run them: yes
bots: bots-ui 0.1.0 (contract 1, aarch64-apple-darwin) verified sha256 <hex>, installed at <path>
```

The download needs the GitHub CLI, `gh`, on `PATH` and signed in (`gh auth login`). The binary lands only when three checks pass, and each guards against one thing:

| Check | Guards against | Does not guard against |
|---|---|---|
| The release's payload contract equals the CLI's | A release built for another contract | Anything about who built it |
| The binary's SHA-256 equals the release manifest's | A corrupted download, or one asset swapped on its own | A compromised release: the manifest comes from the same release, so whoever can replace the binary can replace the manifest |
| `gh attestation verify` ties the binary to this repository's `Bots UI Release` workflow run from the `main` branch | A binary that workflow did not build on `main`, including a whole release replaced by someone with write access, or a copy of the workflow dispatched from another branch | A compromise of the workflow's source on `main` itself |

A release must therefore be published by dispatching `Bots UI Release` from `main`; a release built from any other branch is refused on every download. gh gets 60 seconds to answer, since it fetches the attestation over the network. The attestation is checked on a private copy that is neither executable nor at the install path, so a binary that fails it is never installed or made runnable. Otherwise it prints `bots: ui-checksum-mismatch`, `bots: ui-release-target-missing`, `bots: ui-contract-mismatch`, `bots: ui-attestation-unavailable` (no `gh`), `bots: ui-attestation-timeout` (no answer within 60 seconds), `bots: ui-attestation-failed`, `bots: ui-download-insecure` (a redirect away from https), `bots: ui-install-failed` (a disk error, with no staged file left) or `bots: ui-download-failed`, installs nothing and exits 4. There is no flag that skips a check. A no prints `bots: ui-download-declined: nothing downloaded`. Without a terminal or inside a bot run it prints `bots: ui-download-needs-terminal` and downloads nothing. On Linux there is no prebuilt binary, so build it with cargo. `BOTS_UI_RELEASE_URL` names a mirror or a folder that holds the same files.

**Check:** the version line ends `contract 1`, the payload contract the CLI speaks. A different number prints `bots: ui-contract-mismatch: <path> speaks contract <n>, this verb speaks contract 1. Rebuild it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` and exits 4, so run the build again.

### 3.8 Set up a messaging channel in one command (optional)

`bots channel setup <channel>` takes one channel from nothing to a linked chat. It stores the secrets, writes the channel's config entry, starts its jobs and links this terminal's operator. Every host change waits for a typed yes.

```bash
bots channel setup telegram --check
```

```text
secret:telegram missing
config missing
probe missing
roster missing
job:listen:telegram missing
link missing
```

The check reads local state only, so it asks nothing and needs no terminal. It exits 0 once every row reads `done` or `skipped`, else 1.

The flags:

| Flag | What it does |
|---|---|
| `--check` | Reports each step and changes nothing |
| `--json` | Prints the check as one document. It needs `--check` |
| `--remove` | Undoes what setup did, in reverse step order |
| `--secret <name>` | The base name every secret of the channel derives from. The channel's own config entry wins next, then the channel name |
| `--as <name>` | The operator name the roster adds as owner. Without it the run resolves your own name |
| `--tunnel quick\|named\|own` | WhatsApp only. `named` is the default, `quick` gets a new hostname on every start and `own` installs no tunnel job |
| `--hostname <host>` | WhatsApp only. The public host a named or own tunnel answers on |

The steps each channel walks, in order:

| Channel | Steps |
|---|---|
| telegram | `secret:<base>`, `config`, `probe`, `roster`, `job:listen:telegram`, `link` |
| slack | `secret:<base>`, `secret:<base>-bot`, `config`, `probe`, `roster`, `job:listen:slack`, `link` |
| signal | `tool:signal-cli`, `secret:<base>`, `config`, `job:daemon:signal`, `probe`, `roster`, `job:listen:signal`, `link` |
| whatsapp | `tool:cloudflared`, `secret:<base>`, `secret:<base>-app-secret`, `secret:<base>-verify-token`, `secret:<base>-phone-number-id`, `config`, `probe`, `roster`, `job:listen:whatsapp`, `job:tunnel:whatsapp`, `handshake`, `link` |

`<base>` is `--secret` when you pass it, else the channel's own config entry, else the channel name. With `--tunnel own` the whatsapp walk leaves out `tool:cloudflared`, because an own tunnel runs no cloudflared command.

Documented, not run here. A channel setup needs a bot token, a phone or a hosted app, so this guide does not run it. [USER-GUIDE.md section 7.3](./USER-GUIDE.md) walks each channel's own steps.

**Check:** every row reads `done` or `skipped` and the command exits 0. A `missing` row is the step the next `bots channel setup <channel>` asks about.

### 3.9 Add a schedule or a messaging client (optional)

Three more parts are optional, and USER-GUIDE.md holds the steps for each.

- A schedule that fires a bot without you is [USER-GUIDE.md section 5](./USER-GUIDE.md), which covers `bots schedule install`. It is a launchd job on macOS and a systemd user timer on Linux, installed the same way. On Linux the user manager runs a timer only while you are logged in, and a calendar timer missed while the machine was off fires once at the next boot (an interval timer counts its interval again from boot instead).

  **Operator step on Linux:** for schedules that fire while you are logged out, keep your user manager running once, as yourself:

  ```bash
  loginctl enable-linger "$USER"
  loginctl show-user "$USER" --property=Linger
  ```

  The second line prints `Linger=yes`. Skip it and a schedule fires only while you have a session open. `loginctl disable-linger "$USER"` undoes it.
- A chat client that answers a needs-you item from the chat where it was asked is [USER-GUIDE.md section 7](./USER-GUIDE.md), which covers `bots channel setup <channel>`.
- The vault secret a channel reads is [USER-GUIDE.md section 9](./USER-GUIDE.md), which covers `bots secret set`.

---

## 4. VERIFICATION

Four reads prove the install: the setup check, the status index, the activity grouping and the needs-you inbox. Run them in order.

`bots setup --check` reports each setup step and changes nothing. It reads only local state and runs the read-only definition checker over your bots, so it asks nothing and needs no tty:

```bash
bots setup --check
```

After the by-hand steps 3.2 to 3.6 and no `bots setup` run, on a source checkout with no screen built and no `cargo` on `PATH`, it prints:

```text
state done
config missing
bot done: found digest
checker done
job:drain missing
commit-trigger skipped: no bot has a git-hook trigger
tool:cargo missing
screen missing
font missing: brew install --cask font-jetbrains-mono-nerd-font
channel:telegram missing
channel:slack missing
channel:signal missing
channel:whatsapp missing
```

On a host with `cargo` on `PATH` the row reads `tool:cargo done`. In a tree with no `.skilled/skills/system-skilled-bots/runtime/bots-tui` the two rows read `tool:cargo skipped: no crate to build in <path>` and `screen unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in <path>`. A built screen reads `screen done`.

Each line is `<id> <state>` or `<id> <state>: <detail>`. The thirteen rows come in the order a setup run walks them. The state word is one of six:

| State | What it means |
|---|---|
| `done` | The step is in place |
| `missing` | The step has not been done |
| `manual` | The step needs a command you run yourself |
| `skipped` | The step does not apply here, or you said no |
| `failed` | The step ran and did not finish |
| `unavailable` | This host can never run the step, such as a screen build in a tree with no crate |

The check exits 0 only when every row is `done`, `skipped` or `unavailable`. Any other row exits 1. A machine that is not ready yet, because a dependency root is missing, `node` is outside the range or `npm` is not on `PATH`, prints only the three stage-one rows (`node`, `npm` and `deps`) and exits 1.

In the same state `bots setup --check --json` prints the same report as one object:

```json
{"version":1,"scope":"first-run","steps":[{"id":"state","state":"done","by":"found","detail":null},{"id":"config","state":"missing","by":null,"detail":null},{"id":"bot","state":"done","by":"found","detail":"found digest"},{"id":"checker","state":"done","by":"found","detail":null},{"id":"job:drain","state":"missing","by":null,"detail":null},{"id":"commit-trigger","state":"skipped","by":null,"detail":"no bot has a git-hook trigger"},{"id":"tool:cargo","state":"missing","by":null,"detail":null},{"id":"screen","state":"missing","by":null,"detail":null},{"id":"font","state":"missing","by":null,"detail":"brew install --cask font-jetbrains-mono-nerd-font"},{"id":"channel:telegram","state":"missing","by":null,"detail":null},{"id":"channel:slack","state":"missing","by":null,"detail":null},{"id":"channel:signal","state":"missing","by":null,"detail":null},{"id":"channel:whatsapp","state":"missing","by":null,"detail":null}],"next":"bots setup"}
```

`scope` is `first-run`. Each step carries `id`, `state`, `by` and `detail`. `by` names the source of the row: `setup` when a setup run did the step, `found` when a live check found it in place with no setup run behind it and `null` when nobody did. A `bots setup` run that created the state folders makes the `state` row read `setup`. `next` is `bots setup` while any row is left, then `null`.

Then the three reads:

```bash
bots status
bots activity
bots inbox
```

`bots status` builds the index on its first read and prints one row per bot:

```text
index built <time> (<path>)
ok	example/bots-guide	digest	<path>	last <run-id> converged	delivery local-only:not-attempted	branch system-skilled-bots	duration <n>m
```

The success line is the row that starts `ok`, which names your bot and its last run as `converged`. The branch field names the branch the run recorded, so yours names your own branch, and the last field is how long the run took.

`bots activity` groups every bot by what it is doing:

```text
done	Done
	digest	example/bots-guide	<time>	actor <you>	run <run-id>
```

The success line is the `done` group with your bot under it. The `actor` field names the person who ran the bot, so yours names you.

`bots inbox` lists open and expired needs-you items:

```text
bots: no open or expired needs-you items
A bot that needs an answer appears here.
```

The success line is the first one, which means the run finished without asking you anything. The second line says what would fill the list.

---

## 5. CONFIGURATION

`bots/config.json` is the one policy file the runtime reads for a repository. A missing file is a valid state and yields the defaults. An unreadable or malformed file is refused with a named reason, never a silent fall back, because a typo in a policy file must not quietly widen what an unattended run may do.

| Key | What it does | Default |
|---|---|---|
| `allowedExecutorKinds` | Lists the executor kinds a bot in this repository may use. A kind outside the list is refused `executor-kind-not-allowed` | `null`, no restriction declared |
| `stateRoot` | An absolute path that replaces the user-level state root. It never moves the run root | `null`, the XDG default |
| `defaultIsolation` | The isolation a `BOT.md` uses when it declares none | `null`, so a bot with no `isolation` is refused `isolation-undeclared` |
| `identity` | The `owner/name` every label, queue and state folder is keyed by. It wins over `GITHUB_REPOSITORY` and the origin remote, and an identity an installed job pinned wins over it | `null`, read from `GITHUB_REPOSITORY` in the environment, then from the origin remote |
| `gitHookTrigger` | Opts in to the post-commit hook queueing one request per bot with a git-hook trigger | `false` |
| `needsYou` | The needs-you expiry in days, as `{"expiryDays": <n>}` | `{"expiryDays": 7}` |
| `retention` | Bounds how much state is kept: `indexRowsPerIdentity`, `runFoldersPerBot`, `skippedSlotsPerSummary`, `closedNeedsYouPerIdentity`, `doneRequestsPerIdentity` and `seenMarkerDays` | `1000`, `200`, `100`, `200` and `200` for the first five. `seenMarkerDays` is unset by default, which keeps every marker. A value you set there is a positive whole number of days |
| `fatigueThreshold` | How many failed runs in a row switch a routine bot off | `10` |
| `drainLanes` | How many bots one drain pass runs side by side, a whole number from 1 to 8 | absent, one serial lane |
| `worktreeSharedPaths` | Checkout-relative paths a bot worktree links from the main checkout, replacing the launcher's default list | absent, so `SPECKIT_WORKTREE_SHARED_PATHS` applies when set, else the launcher's own list |
| `skilledTree` | The primary Skilled checkout a verb uses when no `--skilled-tree` flag is passed. A relative value resolves against the checkout | absent, so the tree the CLI lives in |

A key the file does not name keeps its default. A key the reader does not know is refused `unknown-key` with the key's name, and a value of the wrong shape is refused `<key>-invalid` with what was expected, such as `stateRoot-invalid: expected an absolute path`. A key inside `needsYou` or `retention` is named with its block: an unknown one is refused `unknown-key` with `retention.<key>`, and a bad value is refused `retention.seenMarkerDays-invalid: expected a positive integer`.

The config step of `bots setup` writes up to three keys, and the `commit-trigger` step sets `gitHookTrigger` after its own yes. The config step proposes `defaultIsolation: "worktree"` always. It adds `skilledTree` when `.skilled` is a link or the checkout is a linked worktree. It adds `identity` only when neither the file, `GITHUB_REPOSITORY` nor the origin remote supplies one. A key the file already holds is kept and printed as `bots: kept <key> as <json>`, so the config step never overwrites a value you set. Every other key is yours to add.

The state root holds every piece of control state: requests, leases, switches, needs-you items, run records, install records, approvals, dispatch receipts, routine state, memory, the vault, skill proposals and conversations. It sits outside every checkout, so a run that may write its checkout cannot clear a stop switch or answer its own question. The default is `~/.local/state/system-skilled-bots`. Three things move it, and the runtime checks them in this order:

1. `SKILLED_BOTS_STATE_ROOT`, the root an installed job pinned. An absolute value wins over everything else, so a run that edits `bots/config.json` cannot point the next fire's switches, holds and leases somewhere empty.
2. `stateRoot` in `bots/config.json`, which must be an absolute path.
3. `XDG_STATE_HOME`, which replaces `~/.local/state` as the parent, so the root becomes `$XDG_STATE_HOME/system-skilled-bots`.

With none of the three set, the root is `~/.local/state/system-skilled-bots`.

Two environment variables change what you see and what a commit does. A non-empty `NO_COLOR` draws the terminal screen without colour, because `bots ui` passes `--mono` to the binary when it is set. `SYSTEM_BOTS_ENQUEUE_DISABLED=1` switches off the post-commit bots enqueue leg, so a commit in a repository that sets `gitHookTrigger` queues no bot request.

`skilledTree` is in the file. The verbs that need the Skilled tree, the checkout that holds `.skilled/`, resolve it in this order: the `--skilled-tree` flag, then `skilledTree` in `bots/config.json`, then the checkout the CLI lives in. A relative `skilledTree` resolves against the checkout, so a linked worktree names the primary checkout once instead of passing the flag on every call.

A tree that is refused prints one line that names the reason and the path it tried:

```text
bots: skilled-tree-refused: skilled-tree-missing: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json
bots: skilled-tree-refused: skilled-tree-is-worktree: <path>; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json
```

The first names a path that holds no tree. The second names a linked worktree, which the runtime refuses for run folders. Pass `--skilled-tree` naming the primary checkout, or set `skilledTree` in `bots/config.json` and stop passing the flag.

A tree whose runtime has no installed packages is refused `bots: runner-unresolved: <path> has no installed dependencies; run npm ci there`, which names both the path and the fix.

Write the file when neither `GITHUB_REPOSITORY` nor the origin remote can give your identity, or when you want a default isolation. Save this as `bots/config.json`, with `example/bots-guide` standing for your own `owner/name`:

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

The `identity` line ends `(from config)` where section 3.5 ended `(from origin)`. That is the whole difference the file makes to the check.

---

## 6. UPGRADE

An upgrade is a pull, the same dependency install and a rerun of `bots setup`. The state root sits outside your checkout, so run records, memory and stored secrets survive it.

1. Pull the new code into your checkout with `git pull`.
2. Repeat the dependency install from section 3.2, both `npm ci` commands, because the runtime's own modules and the deep-loop modules it imports both change.
3. Rerun `bots setup`. Every step is re-checked live, so the run resumes where the last one stopped instead of trusting its own record.
4. Rebuild the screen when `bots ui` refuses it.
5. Reinstall a schedule that `bots status` reports as `needs-reinstall`.

A rerun leaves alone what it finds already done. A drain job you installed, enabled or not, reads as found and is never taken over. A drain job a stopped setup installed and never enabled is enabled by the rerun. A key `bots/config.json` already holds is kept and reported as `bots: kept <key> as <json>`. A screen build or a `brew install rust` you declined records the step `skipped` with the command that builds it later, and the run goes on to the channels. A tree with no crate reads the screen step `unavailable` and never asks.

`bots ui` compares the payload contract the binary speaks with the contract the CLI speaks. When they differ it prints `bots: ui-contract-mismatch: <path> speaks contract <n>, this verb speaks contract 1. Rebuild it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` and exits 4. Run the build again:

```bash
cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
```

```text
    Finished `release` profile [optimized] target(s) in <time>
```

A build with nothing to do prints only that line. A build that recompiles prints one `Compiling` line per crate above it.

`needs-reinstall` means the install record and the job on disk no longer agree. The check gives eight reasons by name: `runner-missing`, `runner-retargeted`, `kind-changed`, `pin-changed`, `record-missing`, `identity-changed`, `state-root-changed` and `executor-missing`. The status row carries the reasons and the command that fixes it, for example `needs-reinstall (runner-missing): bots schedule install digest`. Run that command.

`bots status` shows the row for a bot's schedule. The other five job kinds are re-checked by the verb that installs them, and each reinstalls with its own id:

| Job | Reinstall with |
|---|---|
| a bot's schedule | `bots schedule install <id>` |
| the queue drain | `bots schedule install drain` |
| a channel listener | `bots schedule install listen:<channel>` |
| a provider intake | `bots schedule install intake:<provider>` |
| the Signal daemon | `bots schedule install daemon:signal` |
| the WhatsApp tunnel | `bots schedule install tunnel:whatsapp` |

Reinstall a bot that was installed with `--full-access` with the flag again. A reinstall records the grant from the command line it is given, so without the flag the record drops the grant and the bot's `danger-full-access` sandbox is capped to `workspace-write`.

---

## 7. UNINSTALLATION

Remove the channel setups first, then the setup record, then the schedules, then the channel links, then the secrets, then the state root. Each step leaves something behind, and the last one is the only step that deletes history. Steps 4 and 5 cover what step 1 leaves: a channel you linked by hand and a secret you set by hand.

1. Remove each channel setup with `bots channel setup <channel> --remove`. It reverses only what setup itself did, one step at a time in reverse step order. That covers the link, the listener job, the tunnel job, the daemon job, the secrets and a tool setup installed. It leaves the channel config entry, the roster and the probe result.
2. Remove the setup record with `bots setup --remove`. It reverses only what setup did, one step at a time in reverse step order. That covers the drain job, the config keys it added and the first bot it wrote.
3. Remove each schedule with `bots schedule uninstall <id>`. The command boots a loaded job out, removes its job file and sweeps this repository's orphaned labels. The id is a bot id, `drain`, `listen:<channel>`, `intake:<provider>`, `daemon:signal` or `tunnel:whatsapp`, and each names one job.
4. Switch each channel off with `bots channel unlink <channel>`. It removes the channel's linked chats and leaves the secret name in the channel config.
5. Remove each stored secret with `bots secret forget <name>`. It removes the name from the vault index and the value from both stores.
6. Remove the state root. The default is `~/.local/state/system-skilled-bots`. If you moved it, `bots status` prints the index path in its first line and the root is the folder above the `index` folder. Deleting the root deletes the run records, the memory files and the secret file store for every repository on this machine, not just this one, because the root spans every identity. There is no undo. The next run makes the folders it needs again, with no history in them.

The two setup removals, on a repository where neither record holds anything:

```bash
bots channel setup telegram --remove
bots setup --remove
```

```text
bots: nothing to remove for telegram
bots: telegram removed
bots: nothing to remove for this repository
bots: setup removed
```

Each line says one thing:

- `bots: nothing to remove for telegram` means the setup record held no telegram scope, so there was nothing to reverse. A channel the record does hold prints one line per step it undoes instead.
- `bots: telegram removed` is the success line, and it prints on both paths.
- `bots: nothing to remove for this repository` means the record held no first-run scope.
- `bots: setup removed` is the success line for the setup record.

A removal that finds work to reverse asks one yes before it changes anything. A declined yes prints `bots: nothing changed`, then prints `bots: setup-waiting: remove: setup-waiting` on stderr and exits 5. Without a tty both verbs print `bots: setup-needs-tty: nothing changed` and exit 4, because nobody can answer the yes.

When the record held the channel, `bots channel setup <channel> --remove` also prints one provider line, because no command here can finish that half: `bots: remove the linked device skilled-bots in Signal under Settings, Linked devices`, `bots: delete the bot with /deletebot in BotFather if you no longer need it`, `bots: delete the app at https://api.slack.com/apps if you no longer need it` or `bots: remove the app in the Meta developer dashboard if you no longer need it`. A tool setup installed asks its own yes, and a declined one prints `bots: kept <tool>`.

`bots setup --remove` keeps a file you edited after setup wrote it and prints `bots: kept <path>: it changed since setup wrote it`. It keeps a path that is a link and prints `bots: kept <path>: it is not a file setup writes inside this checkout`. It prints `bots: <channel> stays set up; bots channel setup <channel> --remove undoes it` for each channel the setup run itself finished, and `bots: kept rust` when you decline the brew uninstall. A channel you set up with `bots channel setup` gets no line and stays too. It never touches the state root, and it ends with `bots: the state root stays at <stateRoot>; remove it by hand if you no longer need it`.

The three commands of steps 3, 4 and 5 and their output:

```bash
bots schedule uninstall digest
bots channel unlink telegram
bots secret forget telegram
```

```text
  delete	0	com.skilled.bots.example_2fbots-guide.digest.0
bots: removed com.skilled.bots.example_2fbots-guide.digest.0
bots: com.skilled.bots.example_2fbots-guide.digest.0 stays in the scheduler's disabled list (harmless with no job file)
bots: run folders and run records were left in place
bots: secret telegram was not held
```

Each line says one thing:

- `  delete	0	com.skilled.bots.example_2fbots-guide.digest.0` is one step: the job file for that label was removed. The label carries your identity, the bot id and the schedule index, so yours names your own repository. A job that was loaded prints a `bootout` step line above it.
- `bots: removed ...` names every label the command removed. A sweep of an orphaned label adds `bots: swept orphaned <label>`.
- `bots: <label> stays in the scheduler's disabled list (harmless with no job file)` prints for a label the scheduler still lists as disabled. A schedule you installed and never enabled is held that way, as this one was.
- `bots: run folders and run records were left in place` is the promise that removing a schedule deletes no evidence.
- `bots channel unlink telegram` prints nothing and exits 0.
- `bots: secret telegram was not held` means the vault index held no secret of that name, so there was nothing to remove. A name the vault did hold prints `bots: secret telegram forgotten`.

A secret whose value one store would not drop prints `bots: secret forget: <name> left the index, its <backend> value was not removed (<reason>), run forget again` and exits 1.

---

## 8. TROUBLESHOOTING

Each row names the line you see, what produced it and the one thing that clears it.

| What you see | What it means | What to do |
|---|---|---|
| `bots: ui-unavailable` | The Skilled tree you pointed at holds no `.skilled/skills/system-skilled-bots/runtime/bots-tui`, so there is no screen to build. The screen ships only in a source checkout. The line ends `Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` | Run `bots ui --skilled-tree <path>` naming a source checkout |
| `bots: ui-not-built` | The crate is there and the binary is not, so nothing has been built yet. The line ends with the same fallback sentence | Run `cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` |
| `bots: ui-contract-mismatch` | The binary speaks a payload contract the CLI does not, so the two cannot talk. From `bots ui --download` it means the release was built for another contract, and nothing was installed | Run `cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` again |
| `bots: ui-checksum-mismatch` | The downloaded binary does not hash to the SHA-256 the release manifest names for your Mac, so it was not installed | Run `bots ui --download` again. If it repeats, build with cargo and report the release |
| `bots: ui-release-target-missing` | No prebuilt screen exists for this machine: the release carries macOS binaries only | Build it with `cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` |
| `bots: ui-download-failed` | The manifest or the binary did not download, for example because no release exists yet for this contract | Build it with cargo, or set `BOTS_UI_RELEASE_URL` to a mirror |
| `bots: ui-attestation-unavailable` | `gh` is not on `PATH`, so the build attestation cannot be checked, and nothing was installed | Install the GitHub CLI and run `gh auth login`, then `bots ui --download` again, or build with cargo |
| `bots: ui-attestation-timeout` | `gh attestation verify` did not answer within 60 seconds, usually a stalled network or a credential prompt, and nothing was installed | Check the network and `gh auth status`, then run `bots ui --download` again |
| `bots: ui-attestation-failed` | `gh attestation verify` did not tie the binary to the `Bots UI Release` workflow of this repository run from `main`, or `gh` is not signed in. The line ends with what gh said | Run `gh auth status`. If you are signed in and it repeats, do not install that release: build with cargo and report it |
| `bots: ui-download-insecure` | A download was redirected to an address that is not https | Check `BOTS_UI_RELEASE_URL`; a release on GitHub never does this |
| `bots: ui-install-failed` | The verified binary could not be written or renamed into place, for example on a read-only tree or a full disk. No staged file is left | Free space or fix the folder's permissions, then run it again |
| `install-step-failed` on Linux with `systemctl` in the detail | The user manager refused a step, often because no systemd user session is running for this account | Log in with a session that starts `systemd --user`, or run `loginctl enable-linger <you>`, then install again |
| `bots: identity-unknown` | The repository has no `identity` in `bots/config.json`, and neither `GITHUB_REPOSITORY` nor an origin remote gives one | Add `"identity": "owner/name"` to `bots/config.json` |
| `bots: identity-mismatch: SKILLED_BOTS_IDENTITY is <env> but this repository is <repo>; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json` | The shell pin names another repository, so the CLI stops before using its state | Unset `SKILLED_BOTS_IDENTITY`, or set the repository's correct `"identity": "owner/name"` in `bots/config.json` |
| `isolation-undeclared` | A `BOT.md` declares no `isolation` and the config declares no `defaultIsolation`. The checker prints `FAIL: isolation-undeclared` and a run refuses it as `posture-refused` | Add `"defaultIsolation": "shared"` to `bots/config.json` |
| `bots: <id> refused before dispatch (definition-unapproved)` | No approval is recorded for the definition, so an unattended run may not use it | Run `bots enable <id>` |
| `bots: <id> refused before dispatch (definition-drifted)` | The `BOT.md` or `bots/config.json` changed since the recorded approval | Review the change, then run `bots enable <id>` |
| `bots: <id> run <run-id> failed: recursion-guard-<layer> (class hub)`, exit 3 | The recursion guard stopped the run before it could recurse. The layer in the reason names which check fired: `lineage`, `stack`, `ancestry`, `env` or `lockfile`. With no failure row in the state log the reason falls back to `recursion-guard` | Run `bots run <id>` from a shell that is not inside the executor CLI |
| `bots: child-write-refused` | A bot run called a verb that writes. `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `stop`, `enqueue`, `drain` and `schedule` print the bare line. `intake` is in that set too, and its own bar catches it first, so it prints the detail form. Every form of `setup`, `channel setup` and `grants`, their checks and lists included, adds which verb refused. So do the write forms of `workflow`, `channel`, `remember`, `chat`, `status` and `secret`. A bot that could approve, queue or answer its own work would have no check left | Run the write from your own shell. Inside a run the reads stay open: `bots status`, `bots channel list`, `bots channel roster list`, `bots remember --list`, `bots chat --transcript`, `bots chat --list`, `bots chat --search`, `bots secret list` and `bots workflow check` |
| `bots: --store keychain: no keychain program on this host, use --store file` | You asked for the keychain store on a host that has no keychain program. Without `--store` the vault uses the file store on such a host | Run `bots secret set <name>` with no `--store`, or with `--store file` |
| `bots: EAGAIN: resource temporarily unavailable, read` | The secret prompt read the terminal and found no input yet, so the read failed instead of waiting | Pipe the value: `printf '%s\n' "$VALUE" \| bots secret set <name>` |
| `bots: setup-needs-tty: nothing changed` | The verb needs a typed yes and stdin is not a terminal, so nobody can answer. It writes nothing and exits 4 | Run it from a terminal. Without one, `bots setup` prints every pending command first, one per line with two leading spaces |
| `install <tool> from <page>, then run this again` | brew is not on `PATH`, so setup cannot install the tool. The three tools are `signal-cli`, `cloudflared` and `cargo`, and the cargo page is the rust formula | Install the tool from the page the line names, then run the same command again. The first-run cargo step records `skipped` with `no cargo and no brew` and the run goes on |
| `bots: setup-step-failed: screen: cargo build exited <status>` | The screen build failed. The crate declares `rust-version = "1.92"`, so an older cargo cannot build it | Update Rust, then run `cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` |
| `bots: the code expired, run this again for a new one` | The link code lasts five minutes and the chat did not send it back in time. The step waits and the run ends `bots: setup-waiting: link: setup-waiting` with exit 5 | Run `bots channel setup <channel>` again for a new code |
| `bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it` | A quick tunnel gets a new hostname on every start, so the Meta callback URL you entered stops working after a restart. A named tunnel keeps one host | Read the new address from the tunnel job's log, where `bots: whatsapp callback URL: the trycloudflare address in the tunnel job's log` points. For a host that survives a restart, create the named tunnel `skilled-bots` first. An installed quick tunnel job is kept whatever `--tunnel` says, so run `bots schedule uninstall tunnel:whatsapp`, then `bots channel setup whatsapp --tunnel named --hostname <host>` |
| `bots: intake-port-taken: port <n> is held by <holder>; pick another with --port; nothing changed` | The port an intake job would bind is held by another job or by one of the hub's own services, so the second job would restart every minute | Run `bots schedule install intake:<provider> --port <n>` with a free port from 1024 to 65535 |
| `{"version":1,"reason":"<reason>","class":"<class>","detail":"<detail>"}` | Under `--json` a refusal is one object on stderr and no prose line. `class` comes from the runner's refusal taxonomy and is `null` for a reason it does not hold | Read `reason` first. It is the same word the prose line carries |
| `FAIL: <id>: <message>` | The definition checker prints one `PASS`, `FAIL`, `WARN` or `INFO` line per finding and exits 0 when every hard invariant passes, 1 on any failure and 2 when the audit cannot finish. The hard ids include `definition.missing-id`, `duplicate-id`, `definition.empty-body`, `runtime-kind-unknown`, `budget.timeoutSeconds-out-of-bounds`, `cron-reboot`, `identity-missing`, `config.identity-invalid`, `isolation-undeclared`, `worktree-shared-paths-unresolved`, `delivery-channel-unknown`, `reserved-id`, `executor-kind-native`, `posture-unhonorable`, `apps-unknown-server`, `routine-floor-15-minutes`, `skills-unknown`, `skills-too-large`, `skills-over-budget` and the `workflow.*` family | Fix what the id names. Exit 2 means the audit could not finish, so read the message for the path it could not read |
| `bots: interpreter-unresolved` | The node binary the install would pin is not an executable file, so a scheduled fire could not start. The interpreter is the node running the CLI, and no flag names another one | Run the CLI with a node binary that is an executable file |
| `bots: skilled-tree-refused` | The `--skilled-tree` path holds no Skilled tree, or it is a linked worktree | Pass `--skilled-tree <path>` naming the primary checkout, or set `"skilledTree"` in `bots/config.json` so every call resolves it |
| `bots: runner-unresolved: <path> is missing; install Skilled in that checkout or link its .skilled folder, then run this again` | The checkout named by `--repo` has no `.skilled/bin/bots.cjs`, so no job can run there | Install Skilled in that checkout or link its `.skilled` folder, then run the command again |

---

## 9. RELATED RESOURCES

- [USER-GUIDE.md](./USER-GUIDE.md) holds the task-led guide to running and answering bots day to day. Section 4.5 covers `bots grants list`, 4.6 `bots runs`, 5.1 `bots schedule preview`, 8.2 `bots workflow check` and 8.3 `bots intake listen`.
- [README.md](./README.md) holds what the skill is, its four modes and where each file lives.
- [assets/bot-template.txt](./assets/bot-template.txt) holds the `BOT.md` template every bot starts from, with a comment on each key.
- [skilled-bot-creation/SKILL.md](./skilled-bot-creation/SKILL.md) holds the create mode, which writes or edits one `BOT.md`.
- [skilled-bot-execution/SKILL.md](./skilled-bot-execution/SKILL.md) holds the run mode, which starts a run, drains the queue and answers a needs-you item.
- [skilled-bot-scheduling/SKILL.md](./skilled-bot-scheduling/SKILL.md) holds the schedule mode, which installs, enables, pauses and removes a launchd schedule, or systemd user units on Linux.
- [skilled-bot-status/SKILL.md](./skilled-bot-status/SKILL.md) holds the status mode, which reads installed bots, last runs, deliveries, activity and routines.
