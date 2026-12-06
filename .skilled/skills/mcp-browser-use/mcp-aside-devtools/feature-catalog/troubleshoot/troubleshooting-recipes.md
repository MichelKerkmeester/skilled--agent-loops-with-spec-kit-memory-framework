---
title: "Troubleshoot"
description: "Failure classification and recovery for the aside surface: PROFILE_UNBOUND vs auth, signed-out fail-closed behavior, dead stdio child vs daemon outage, missing binary, timed-out sessions, inventory drift, and the capability gaps that still fail closed."
trigger_phrases:
  - "aside error"
  - "aside not working"
  - "aside troubleshoot"
  - "aside unbound profile"
version: 1.0.2.0
---

# Troubleshoot (failure classification and recovery)

## 1. OVERVIEW

Carries diagnosis discipline: every failure gets classified by its real cause before any recovery is attempted, and an absent capability fails closed instead of being promised. The taxonomy separates states that look alike. A browser-unbound REPL or MCP call (PROFILE_UNBOUND) is never a missing credential. A dead stdio child is never a daemon outage, and stderr tells them apart. Built-in models failing after sign-out is account state, not breakage. A process that reports `timed_out` is still running, not lost.

All troubleshooting capabilities are READ-ONLY. Diagnose, classify and report. A recovery action that mutates state (re-sign-in, respawn, reinstall) stays operator-owned or probe-scoped.

---

## 2. HOW IT WORKS

`command not found: aside` is CLI_MISSING. Either the CLI is absent or `~/.local/bin` is off PATH. Report the official installer as operator-invoked guidance and never run it. The installer supports macOS and Linux on arm64 or x64. Windows installs from the Aside app under Settings > Developers. A Linux host has no local Aside app, so it drives one through a remote host. CLI_OUTDATED shows as `aside guide` being an unknown command, or as `aside --version` printing 1.x. `aside update` installs the newest release, and `aside --update` is its shortcut. Both stay operator-invoked. Built-in models failing after sign-out is SIGNED_OUT. It fails closed by design, so recover with `aside account use <id>` or a fresh sign-in. API-key providers keep working. `This task is not bound to a browser profile.` is PROFILE_UNBOUND. It is a binding failure and never an auth failure. Confirm the Aside app is running and signed in, list profiles with `aside host profiles`, and pass one with `--profile <id>`. Over MCP, call the `browser_profiles` tool and pass a returned id as `profile_id`. A killed `aside mcp` child shows EOF or broken-pipe symptoms. Stderr separates it from DAEMON_UNAVAILABLE, which a respawn cannot fix. Respawn once and confirm no leaked processes. A `tools/list` that differs from the recorded inventory is MCP_TOOLS_DRIFT and is a finding, not a failure. The recorded default inventory on 2.26.1206.512 is `exec`, `repl`, `browser_profiles` and `memory_search`, and `repl` requires only `code`. Re-run discovery and save a fresh dated fixture.

`--timeout` ending with exit 1, or `outcome: timed_out`, is SESSION_TIMED_OUT. The session is still running. Run `aside session inspect <id>`, then wait, `aside session stop <id>` or `aside session resume <id> "<prompt>"`. Never start the same task again first. A task that waits on an approval, a handoff card, a CAPTCHA, MFA or a passkey is SESSION_WAITING. Report what it waits on and let the user finish it. `aside repl` exits 1 when the code throws, so a failed probe reads as a failure without inspecting the payload.

Guarded probes cover the remaining gaps. `page.on('console')` throws with `page event "console" is not supported. Read page.console.logs() instead.` Read console lines with `page.console.logs()`, which returned one entry with `level`, `message` and `timestamp` when recorded on 2.26.1206.512 on 2026-12-06. `page.on('request')` and `page.on('response')` deliver events. Register both before the navigation. One `page.goto` recorded on 2.26.1206.512 on 2026-12-06 produced two requests and two responses with status 200. Native HAR export, Lighthouse and raw CDP are still absent. A script can write its own JSON from the network events, and that file is script-assembled, never a HAR export. `page.context` is undefined, so context cookies and `addCookies()` stay a gap. On the 1.26 line all three listeners threw, so a script that must run on both builds wraps each listener in its own `try` and `catch`. A call that is absent from the discovered surface is CAPABILITY_UNAVAILABLE and fails closed. A clean unsupported result is a valid PASS. No parity with `bdg console --list` is claimed. Three Code Mode callables other than `aside.aside_repl` were not confirmed with `tool_info()`, so confirm each before its first use. Human-only boundaries (MFA, CAPTCHA, identity checks, vault unlock, approvals) pause tasks. Plan for resumable waiting, never bypasses. `ASIDE_DEBUG=1` adds raw error causes to CLI output, and the CLI must run as the same OS user as Aside Browser.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/troubleshooting.md` | Shared | Full error taxonomy and recovery sequences |
| `references/session-management.md` | Shared | Binding, daemon, and concurrency model behind the failures |
| `scripts/doctor.sh` | Script | One-command read-only triage across all surfaces |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/recovery-and-failure/missing-binary.md` | Manual playbook | ASD-014 CLI_MISSING diagnosis without installing |
| `manual-testing-playbook/recovery-and-failure/dead-mcp-process.md` | Manual playbook | ASD-015 dead-child classification and clean respawn |
| `manual-testing-playbook/mcp-transport/unbound-profile-error.md` | Manual playbook | ASD-010 PROFILE_UNBOUND classification |
| `manual-testing-playbook/probes-and-gaps/console-probe.md` | Manual playbook | ASD-012 console capture probe on 2.x with the older-build fallback |
| `manual-testing-playbook/probes-and-gaps/network-probe.md` | Manual playbook | ASD-013 network event capture probe with script-assembled JSON |

---

## 4. SOURCE METADATA

- Group: Troubleshoot
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `troubleshoot/troubleshooting-recipes.md`

Related references:
- [install-and-doctor.md](../install/install-and-doctor.md) covers the doctor that runs this triage end-to-end
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the transport whose failures this domain classifies
