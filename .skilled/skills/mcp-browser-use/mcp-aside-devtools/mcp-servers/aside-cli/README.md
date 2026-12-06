---
title: "aside-cli"
description: "Install pointer for the aside CLI on macOS and Linux, the binary mcp-aside-devtools drives for agent tasks and deterministic REPL work."
trigger_phrases:
  - "aside cli install"
  - "install aside"
  - "aside binary"
  - "aside curl installer"
version: 1.0.4.0
---

# aside-cli

> Install and verify the `aside` binary that mcp-aside-devtools drives as its primary surface. Nothing is vendored here: the official distribution is a curl bootstrap installer.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What you get |
|---|---|
| **Use it for** | Installing and verifying the `aside` CLI: agent tasks, deterministic REPL, account management, and the built-in MCP launcher. |
| **Invoke with** | `bash ../../scripts/install.sh`, which verifies the official installer against a pinned sha256, then `aside --version`. |
| **Works on** | macOS and Linux on arm64 or x64. Windows installs from the Aside app. |
| **Produces** | An `aside` shim at `~/.local/bin/aside` (default), signed in against an Aside account. |

### Why This Package Exists

mcp-aside-devtools drives the real Aside command groups rather than reimplementing them. The 2.x groups are `aside exec`, `aside repl`, `aside mcp`, `aside session`, `aside host`, `aside account`, `aside login`, `aside logout`, `aside memory`, `aside history`, `aside skills`, `aside guide`, `aside settings` and `aside update`. This folder is not vendored source: it is the install pointer the parent packet's `INSTALL-GUIDE.md` and `scripts/install.sh` align with. Distribution is a curl-piped installer. `npm install -g aside` and GitHub-package installs were researched and ruled out.

### What It Does

The official installer places the executable/shim at `~/.local/bin/aside` by default and honors the overrides `ASIDE_CLI_VERSION`, `ASIDE_CLI_BASE_URL`, `ASIDE_CLI_INSTALL_DIR` and `ASIDE_CLI_BIN_DIR`. The Developer settings page inside the Aside app can also install, update or reinstall the CLI. `aside update` installs the newest release. `aside --update` is its shortcut. Both stay operator-invoked.

---

## 2. INSTALL AND VERIFY

```bash
# Official installer through the digest-checking wrapper (macOS and Linux, operator-invoked)
bash ../../scripts/install.sh

# Verify
command -v aside          # expect ~/.local/bin/aside
aside --version 2>&1      # capture as a fixture
aside --help 2>&1         # capture as a fixture. The surface is version-pinned.

# Sign-in state (built-in models fail closed when signed out)
aside account list 2>&1
aside account status 2>&1
```

Or use the wrapper with platform gate and idempotency: `bash ../../scripts/install.sh`.

> Layout note: research descriptions of the installed bundle diverge (`Aside CLI.app` vs `~/.aside/cli`). Both trace to the same installer. Capture your installed layout as a fixture if it matters.

---

## 3. RELATED DOCUMENTS

- [`../../INSTALL-GUIDE.md`](../../INSTALL-GUIDE.md): full install, sign-in, and permission-tier walkthrough
- [`../../references/aside-cli-reference.md`](../../references/aside-cli-reference.md), verified command surface
- [`../aside-mcp/README.md`](../aside-mcp/README.md): the MCP server package (the `aside` manual is registered in `.utcp_config.json`)
- Source: https://releases.aside.com/install.sh · https://docs.aside.com/help/developers
