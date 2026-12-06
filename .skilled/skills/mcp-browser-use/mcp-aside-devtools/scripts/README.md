---
title: "mcp-aside-devtools scripts"
description: "Operator helper scripts for the Aside CLI and MCP surfaces: an explicit install wrapper and read-only diagnostics. Never invoked implicitly by a workflow."
trigger_phrases:
  - "aside install script"
  - "aside doctor"
  - "aside scripts"
  - "aside diagnostics"
version: 2.0.0.0
---

# mcp-aside-devtools scripts

## 1. OVERVIEW

`scripts/` contains two operator-facing shell helpers for installing or diagnosing the Aside CLI and MCP surfaces.

Current state:

- Both scripts are safe to inspect and are never invoked implicitly by a workflow.
- Only `install.sh` mutates the machine, and only when an operator runs it deliberately.
- `doctor.sh` is read-only and closes the temporary MCP process after its stdio probe.

---

## 2. ARCHITECTURE

The scripts are independent operator entrypoints with different side-effect boundaries.

```text
operator
  |-- explicit install decision --> install.sh --> official Aside installer --> CLI verification
  `-- health inspection ---------> doctor.sh  --> CLI/account checks + MCP stdio probe
```

`install.sh` may install or reinstall the Aside CLI. `doctor.sh` changes nothing, installs nothing, and reports platform, runtime, account, MCP handshake, tool-list and registered-manual state.

---

## 3. DIRECTORY TREE

```text
scripts/
+-- install.sh    # Explicit install wrapper and post-install verification
+-- doctor.sh     # Read-only CLI and MCP diagnostics
`-- README.md     # Operator entrypoints and validation contract
```

---

## 4. KEY FILES

| File | Responsibility | Mutation posture |
|---|---|---|
| `install.sh` | Wraps the official Aside curl installer, gates on macOS and Linux on arm64 or x64, no-ops when an `aside` binary already exists and verifies the result. Run only as an explicit operator decision. | Mutates the machine when installation runs. |
| `doctor.sh` | Reports the platform, the binary and version, account state, a minimal JSON-RPC `initialize` plus `tools/list` handshake over stdio and registered-manual presence. It warns on a 1.x CLI and on a tool inventory that differs from the four recorded default tools. | Read-only. |

---

## 5. ENTRYPOINTS

Run from the packet root.

### Install

```bash
bash scripts/install.sh          # install if absent, verify
FORCE_INSTALL=true bash scripts/install.sh   # reinstall over an existing binary
```

`install.sh` accepts macOS and Linux on arm64 or x64. Every other platform is rejected before the installer runs. Windows installs from the Aside app under Settings > Developers.

Non-interactive. It never runs `aside update` or `aside --update`, and it never prints secrets. Exit 0 means an existing binary was accepted or the install was verified. A non-zero exit covers an invalid option. The same exit applies to an unsupported platform or architecture. A failed installer or a failed verification step also exits non-zero.

### Diagnose

```bash
bash scripts/doctor.sh
```

Changes nothing and installs nothing. Reports the platform, the binary path and version, signed-in account state and the live MCP handshake result.

The probe checks the default server for its four recorded tools: `exec`, `repl`, `browser_profiles` and `memory_search`. A name that is missing is a warning that the installed build differs from the recorded inventory. The recorded inventory is `../references/discovery-fixture-2026-12-06.json`. The inventory is still discovered at runtime, so the doctor confirms reachability and never freezes the list.

The doctor warns when the installed CLI is a 1.x build, because this skill documents the 2.x surface. That warning names `aside update`, which stays operator-invoked.

A Linux host is reported as driving a remote Aside host through `aside login` and `aside host use <device>`.

Manual absence in `.utcp_config.json` is reported as an ERROR because the `aside` manual is registered. The stdio handshake is the only supported MCP lifecycle control. The probe opens the process and closes it immediately.

---

## 6. VALIDATION

Healthy install output confirms a supported platform, an `aside` binary on PATH and a successful `aside --version` check. A supported platform is macOS or Linux on arm64 or x64. `install.sh` exits 0 when an existing binary is accepted or installation completes. It exits 1 for invalid options, an unsupported platform or architecture, an installer digest mismatch, a set `ASIDE_CLI_BASE_URL`, a missing `curl`, a missing digest tool (`shasum` or `sha256sum`), an installer failure and a missing binary after installation.

Healthy doctor output reports the platform, the available CLI and account state, receives MCP `initialize` and `tools/list` responses when the local service is available, finds the four default tools and the registered `aside` manual. The four default tools are `exec`, `repl`, `browser_profiles` and `memory_search`.

A 1.x CLI, a missing tool name and a platform outside the installer set are warnings. They do not change the exit code. The doctor intentionally exits 0 when the CLI is absent or when transport checks only warn. It exits 1 only when `.utcp_config.json` is present but the expected registered manual is missing.

---

## 7. RELATED

- Install narrative and platform detail: `../INSTALL-GUIDE.md`
- MCP wiring and the registered manual: `../mcp-servers/aside-mcp/README.md`
- CLI reference: `../references/aside-cli-reference.md`
