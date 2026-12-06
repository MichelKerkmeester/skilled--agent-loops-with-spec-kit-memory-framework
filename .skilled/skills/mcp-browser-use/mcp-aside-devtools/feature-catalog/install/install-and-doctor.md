---
title: "Install"
description: "Operator-invoked install and read-only diagnostics for the aside CLI: the official macOS and Linux curl installer, the packaged idempotent wrapper, the preflight fixture discipline and the doctor health check."
trigger_phrases:
  - "install aside"
  - "aside setup"
  - "aside doctor"
  - "aside not found"
version: 1.0.3.0
---

# Install (setup and diagnostics for the aside binary)

## 1. OVERVIEW

Carries setup and health: getting the `aside` binary onto a macOS or Linux host, verifying it with fixtures and diagnosing the whole surface read-only. Distribution is an official curl bootstrap installer, not npm and not a GitHub package. It supports macOS and Linux on arm64 or x64 and places the shim at `~/.local/bin/aside` by default. Windows installs from the Aside app.

Installation is MUTATING on the host and strictly operator-invoked: the skill never runs the installer or `aside update` implicitly. Diagnostics are READ-ONLY: `scripts/doctor.sh` changes nothing, installs nothing and never prints secrets.

---

## 2. HOW IT WORKS

Install with the packaged wrapper `bash scripts/install.sh`. It gates on macOS and Linux on arm64 or x64, downloads the official installer, checks its pinned sha256 and runs it only on a match. It no-ops when `aside` is already on PATH unless `--force` is passed. It passes `ASIDE_CLI_VERSION`, `ASIDE_CLI_INSTALL_DIR` and `ASIDE_CLI_BIN_DIR` through to the official installer. It refuses `ASIDE_CLI_BASE_URL` because the archive the installer downloads is not verified. The wrapper needs `curl` to fetch the installer and either `shasum` or `sha256sum` to check the digest. `aside update` installs the newest release. `aside --update` is its shortcut. Both stay operator-invoked.

Sign in with `aside login` and confirm its code in the Aside app. Read the state with `aside account list` and `aside account status`. A Linux host has no local Aside app, so it drives one through a remote host: `aside login`, then `aside host use <device>`.

The preflight discipline applies before every use. Run `command -v aside`, then `aside --version 2>&1`, then save `aside --help 2>&1` as a version-pinned fixture. Never freeze flag spellings from memory. When the installed help disagrees with this skill, the installed help wins. `aside guide` is the freshest source.

`bash scripts/doctor.sh` checks platform, binary, version and account state. It warns when `aside --version` prints a 1.x version. It reports a Linux host as driving a remote Aside host. It runs a watchdog-guarded MCP stdio handshake probe and checks the four default MCP tools: `exec`, `repl`, `browser_profiles` and `memory_search`. A missing tool name is reported as drift. It verifies the registered `aside` manual in `.utcp_config.json`. An absent manual is an error because registration regressed, so the doctor exits 1. The doctor reports every finding without writing anything.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `INSTALL-GUIDE.md` | Guide | Full install, sign-in, permission tiers, registered MCP wiring |
| `scripts/install.sh` | Script | Operator-invoked installer wrapper with a macOS and Linux platform gate |
| `scripts/doctor.sh` | Script | Read-only diagnostics with handshake probe, default tool inventory and manual check |
| `mcp-servers/aside-cli/README.md` | Server package | Install pointer for the binary |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/cli-lifecycle/install-version.md` | Manual playbook | ASD-001 install + version check |
| `manual-testing-playbook/cli-lifecycle/help-fixture.md` | Manual playbook | ASD-002 version-pinned help fixture capture |
| `manual-testing-playbook/cli-lifecycle/account-status.md` | Manual playbook | ASD-003 read-only account state |

---

## 4. SOURCE METADATA

- Group: Install
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `install/install-and-doctor.md`

Related references:
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers missing-binary and signed-out recovery
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the registered manual the doctor verifies
