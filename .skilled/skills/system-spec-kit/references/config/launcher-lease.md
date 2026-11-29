---
title: Launcher Lease
description: PID-file single-writer lease for the skill-advisor launcher.
trigger_phrases:
  - "skill advisor launcher lease"
  - "pid-file single-writer lease"
  - "stale reclaim path"
  - "lease env-var override"
importance_tier: normal
contextType: implementation
version: 1.6.4.0
---

# Launcher Lease

`system-skilled-advisor-launcher.cjs` uses a launcher-local PID file to prevent duplicate advisor daemons from racing the same SQLite stores.

---

## 1. OVERVIEW

### Purpose

Define the launcher-local PID-file lease that prevents duplicate advisor daemons from racing the same SQLite stores.

### When to Use

Load this reference when diagnosing `LEASE_HELD_BY:<pid>`, stale launcher state, strict single-writer behavior, or manual lease cleanup.

### Core Principle

The launcher may reclaim stale owners, but it must not open a second writer when the recorded owner process is still alive.

### Lease Summary

The launcher lease is a process-boundary guard. Before bootstrap work begins, the launcher claims the owner lease `.skill-advisor-owner.json` from its database directory, then reads `.system-skilled-advisor-launcher.json` and probes the recorded PID with `process.kill(pid, 0)`.

- **Live owner lease:** If `.skill-advisor-owner.json` names a live owner, the launcher logs `liveOwnerDetected:` and calls `bridgeOrReportLeaseHeld()` before it reads the launcher PID file.
- **Stale owner lease:** If the recorded owner is gone, the launcher logs `ownerLeaseReclaimed: <classification> ownerPid=<pid>` and claims the file.
- **Live recorded PID:** If the recorded process is alive, the launcher calls `bridgeOrReportLeaseHeld()`, which first attempts to bridge stdio through the existing daemon's session proxy so the second client survives a daemon recycle transparently; it only prints `LEASE_HELD_BY:<pid>` to stdout and exits with code `0` when bridge fallback is unavailable (for example, the bridge module is missing or `SPECKIT_LAUNCHER_BRIDGE_DISABLED=1`).
- **Missing recorded PID:** If the recorded process is gone, the launcher logs `staleReclaimed: true`, continues boot, and overwrites the PID file after bootstrap succeeds.

---

## 2. PID-FILE FORMAT

The PID file lives beside the launcher's database state, under `SYSTEM_SKILLED_ADVISOR_DB_DIR`:

```text
<SYSTEM_SKILLED_ADVISOR_DB_DIR>/.system-skilled-advisor-launcher.json
```

The pre-rename forms (SYSTEM_SKILL_ADVISOR_* variables, /tmp/system-skill-advisor and system-skill-advisor.json) are still accepted. The kill switch SYSTEM_SKILL_ADVISOR_DISABLED stays the canonical name, and SYSTEM_SKILLED_ADVISOR_DISABLED, SYSTEM_SKILLED_ADVISOR_HOOK_DISABLED and SYSTEM_SKILLED_ADVISOR_PLUGIN_DISABLED work as aliases.

The active lease payload is intentionally small. `pid`, `startedAt`, and `ownerPid` are always present; `childPid` is optional, written only when the launcher has spawned a daemon child:

```json
{
  "pid": 12345,
  "startedAt": "2026-05-18T07:52:00.000Z",
  "ownerPid": 12345,
  "childPid": 12346
}
```

Writes are atomic: the launcher writes a process-specific temporary file, then renames it over the final path. Cleanup only removes the file when its `pid` still matches the current launcher process, so a disabled parallel launcher cannot cause an older process to delete a newer owner lease.

---

## 3. STRICT SINGLE-WRITER OVERRIDE

The retired spec-memory launcher carried an env-var bypass for the duplicate-start exit. The advisor launcher carries `SYSTEM_SKILLED_ADVISOR_STRICT_SINGLE_WRITER` instead: it defaults to on, and setting it to `0`, `false`, `no`, `off` or an empty value logs `SYSTEM_SKILLED_ADVISOR_STRICT_SINGLE_WRITER is disabled; skipping lease check` and skips the lease check entirely. Diagnose a `LEASE_HELD_BY:<pid>` line by finding the recorded owner, not by disabling the guard.

---

## 4. STALE RECLAIM PATH

Stale reclaim handles interrupted owners, especially `SIGKILL` or host crashes that prevent normal cleanup.

1. Launcher reads the owner lease `.skill-advisor-owner.json` and reclaims a dead owner with an `ownerLeaseReclaimed: <classification> ownerPid=<pid>` log.
2. Launcher reads the PID file `.system-skilled-advisor-launcher.json`.
3. `process.kill(pid, 0)` throws `ESRCH`.
4. Launcher logs `staleReclaimed: true`.
5. Bootstrap proceeds.
6. Launcher writes a fresh PID file for its own process before spawning `advisor-server.js`.

If the OS has reused the recorded PID for another live process, the launcher treats the lease as held. Remove the PID file manually only after verifying no real `system-skilled-advisor-launcher.cjs` owner is running.

---

## 5. RELATED

- `.skilled/bin/system-skilled-advisor-launcher.cjs` owns the inline PID-file primitive.
- `.skilled/skills/system-spec-kit/references/retrieval/retrieval-conventions.md` covers spec-folder retrieval, which needs no launcher and no lease.
- Internal design notes define the propagation contract.
