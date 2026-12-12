---
title: "Tasks: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "native mcp migration advisory tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Advise the AI at session start to ask the user whether native MCP servers should move into the Code Mode UTCP config

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Read the exports the core reuses (`.skilled/hooks/mcp-route-guard/lib/mcp-route-guard.cjs`). Verify: `node -e "const m=require('./.skilled/hooks/mcp-route-guard/lib/mcp-route-guard.cjs');console.log(['normalizeServerToken','isInternalServerToken','loadManifestFamilies'].every(k=>typeof m[k]==='function'))"` prints true. [EVIDENCE: route-guard exports confirmed by the core importing them]
- [x] T002 Read each runtime's session-start output helper (`.skilled/skills/system-spec-kit/runtime/hooks/{codex,devin}/shared.ts`, `.skilled/skills/system-spec-kit/runtime/hooks/cursor/session-start.ts`, `.skilled/hooks/session-lifecycle/pi/session-start-context.ts`, `.opencode/plugins/system-skilled-advisor.js`). Verify: `rg -c 'additionalContext|agent_message|sendMessage|output.system' <those files>` prints a count above 0 for each. [EVIDENCE: output helpers read: codex/devin shared.ts hookSpecificOutput, cursor session-start.ts agent_message, Pi sendMessage display:false]
- [x] T003 Read the registry entry shape and sync script (`.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json`). Verify: `node .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs --check` exits 0 before any change. [EVIDENCE: registry shape read]
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T004 Add the scanner, classifier, declined list and advisory renderer (`.skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.cjs`). Verify: `node -e "require('./.skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.cjs')"` exits 0. [EVIDENCE: `node --check` exits 0]
- [x] T005 Add the unit suite covering every config shape, labels, declined list, both kill switches, malformed input and URL servers (`.skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.test.cjs`). Verify: `node --test .skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.test.cjs` exits 0. [EVIDENCE: `node --test` 13 pass, 0 fail]
- [x] T006 Add the shell runner with `--runtime` and `--decline` and the per-runtime envelopes (`.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs`). Verify: `node .skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs --runtime claude` names figma-remote on this machine. [EVIDENCE: `--runtime claude` names figma-remote on this machine]
- [x] T007 Add the Pi handler and its entry file (`.skilled/hooks/native-mcp-advisory/pi/native-mcp-advisory.ts`, `.pi/extensions/native-mcp-advisory.ts`). Verify: `rg -n "display: false" .skilled/hooks/native-mcp-advisory/pi/native-mcp-advisory.ts` prints one line. [EVIDENCE: Pi handler sends one hidden message on startup and none on resume (fake-pi run); entry rendered onto the template by the sync]
- [x] T008 Add the OpenCode plugin on the system-prompt transform (`.opencode/plugins/native-mcp-advisory.js`). Verify: `node -e "import('./.opencode/plugins/native-mcp-advisory.js').then(m=>console.log(typeof (m.default||Object.values(m)[0])))"` prints function. [EVIDENCE: driven through the v2 bridge with a fake context: first event of a session gets the advisory, a repeat gets none; plugin-inventory suite 54/54]
- [x] T009 Add the hook entry with SessionStart bindings for Claude Code, Codex, Cursor and Devin, then run the sync (`.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json`). Verify: `sync-hook-registrations.cjs --check` exits 0 and `rg -c native-mcp-advisory .claude/settings.json .codex/hooks.json .cursor/hooks.json .devin/hooks.v1.json` prints 1 or more for each. [EVIDENCE: `sync-hook-registrations.cjs --check` PASS, 4 files match the 37-hook registry, 23 Pi extensions resolve; each of the four files carries one binding]
- [x] T010 Add the concern README, document the kill switch and list the concern in every index that lists its siblings (`.skilled/hooks/native-mcp-advisory/README.md`, `.skilled/hooks/hook-flags.env.example`, `.env.example`, `.skilled/hooks/README.md`, `.skilled/hooks/coverage-rationale.md`, `.pi/extensions/README.md`, `.opencode/plugins/README.md`, `.opencode/plugins/ARCHITECTURE.md`, `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md`). Verify: `rg -n SYSTEM_NATIVE_MCP_ADVISORY_DISABLED .skilled/hooks/hook-flags.env.example .env.example .skilled/hooks/native-mcp-advisory/README.md` prints one line per file. [EVIDENCE: README validates (0 issues); switch documented in hook-flags.env.example:42, .env.example:254, ENV-REFERENCE.md:89 (count 215 to 216, recount agrees); concern listed in all five indexes]
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T011 Capture one run per shell runtime on this machine (`.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs`). Verify: `--runtime claude` names figma-remote, `--runtime codex` prints JSON whose `hookSpecificOutput.additionalContext` names computer-use and node_repl, and `--runtime cursor` and `--runtime devin` print their envelopes. [EVIDENCE: claude names figma-remote; codex JSON names node_repl and computer-use; cursor fixture prints agent_message; devin fixture prints hookSpecificOutput with github labeled duplicate]
- [x] T012 Prove the empty, declined and disabled paths (`.skilled/hooks/native-mcp-advisory/cli/native-mcp-advisory.cjs`). Verify: with `HOME` pointed at an empty temp folder stdout is empty, after `--decline figma-remote` the Claude run omits it, and `SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1` prints nothing. [EVIDENCE: empty HOME 0 bytes; SYSTEM_NATIVE_MCP_ADVISORY_DISABLED=1 0 bytes; SYSTEM_HOOKS_DISABLED=1 0 bytes; after --decline figma-remote the claude run is 0 bytes; state file gitignored (.gitignore:136) and removed]
- [x] T013 Confirm the hook wrote no config (`git status --short`). Verify: no native config, `.utcp_config.json` or `~/.claude.json` change appears, and the declined-list test state is removed. [EVIDENCE: `git diff --quiet` over all eight native MCP configs and .utcp_config.json exits 0; no declined-list state left]
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the captured runs from T011 and T012 are in `implementation-summary.md`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance criteria**: See `acceptance-criteria.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist
<!-- FILL: Fill each checklist section below. GOOD: Each CHK line names the command that answers it. WEAK: The checklist is done. -->

<!-- ANCHOR:protocol -->
## Verification Protocol
<!-- FILL: Keep the three rows and add the rule this packet uses for a blocked task. GOOD: P0 blocks close. P1 needs a recorded reason. WEAK: Follow the priorities. -->

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation
<!-- FILL: Write one check per setup fact, each with a command. GOOD: CHK-001 [P0] The start commit is in `goal.md` section 4. WEAK: Setup is ready. -->

- [x] CHK-001 [P0] Requirements documented in spec.md. Verify: `rg -c '^\| REQ-' spec.md` prints 10. [EVIDENCE: 10 REQ rows in spec.md]
- [x] CHK-002 [P0] Technical approach defined in plan.md. Verify: `rg -n 'Shared core with adapters' plan.md` prints one line. [EVIDENCE: plan.md names the shared-core pattern]
- [x] CHK-003 [P1] The registry check passes before any change. Verify: T003. [EVIDENCE: baseline `--check` exit 0 before any change]
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality
<!-- FILL: Write one check per file rule. A command must answer it. GOOD: CHK-010 [P0] `bash -n scripts/rotate-logs.sh` exits 0. WEAK: Code is clean. -->

- [x] CHK-010 [P0] Every new file parses. Verify: `node --check` on each `.cjs` and `.js` file exits 0. [EVIDENCE: `node --check` exit 0 on every new .cjs and .js file]
- [x] CHK-011 [P0] No comment carries a packet, task or spec id. Verify: `rg -n 'REQ-|T0[0-9]{2}|specs/' .skilled/hooks/native-mcp-advisory .opencode/plugins/native-mcp-advisory.js .pi/extensions/native-mcp-advisory.ts` prints nothing. [EVIDENCE: hygiene `rg` over the concern found nothing (exit 1)]
- [x] CHK-012 [P1] Every adapter fails open. Verify: the unit case that makes the core throw passes. [EVIDENCE: every adapter wraps the core in try/catch; malformed-input cases pass]
- [x] CHK-013 [P1] The core reuses `mcp-route-guard`'s normalization rather than copying it. Verify: `rg -n "require\(.*mcp-route-guard" .skilled/hooks/native-mcp-advisory/lib/native-mcp-advisory.cjs` prints one line. [EVIDENCE: the core requires mcp-route-guard for normalization]
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist
<!-- FILL: Write one check per acceptance criterion. GOOD: CHK-020 [P0] `--keep 3` leaves 3 archives. WEAK: Tests pass. -->

- [x] CHK-020 [P0] All acceptance criteria met. Verify: every row in `acceptance-criteria.md` reads Met. [EVIDENCE: all 10 acceptance rows Met]
- [x] CHK-021 [P0] Manual testing complete. Verify: T011. [EVIDENCE: T011 live and fixture runs]
- [x] CHK-022 [P1] Edge cases tested. Verify: T012. [EVIDENCE: T012 empty, declined and disabled paths]
- [x] CHK-023 [P1] Error scenarios validated. Verify: the malformed-config unit case passes. [EVIDENCE: malformed JSON and TOML cases pass]
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this packet adds a feature and fixes no reported finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security
<!-- FILL: Write one check per security surface. Write `N/A` with a reason when none applies. GOOD: CHK-030 [P0] `scripts/rotate-logs.sh` reads no credential. WEAK: Security is fine. -->

- [x] CHK-030 [P0] No secret value leaves a config. Verify: a unit case with a token in an `env` block shows the token absent from the advisory. [EVIDENCE: token-value case passes; advisory carries names and paths only]
- [x] CHK-031 [P0] Oversized and malformed files are skipped. Verify: the unit cases for both pass. [EVIDENCE: oversize and malformed cases pass]
- [x] CHK-032 [P1] The hook writes no config file. Verify: T013. [EVIDENCE: T013 `git diff --quiet` over native configs exits 0]
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation
<!-- FILL: Write one check per document that must agree. GOOD: CHK-040 [P1] `spec.md` and `tasks.md` both name `--keep <n>`. WEAK: Docs are updated. -->

- [x] CHK-040 [P1] Spec, plan and tasks name the same files. Verify: each path in spec.md's Files to Change appears in tasks.md. [EVIDENCE: spec Files to Change and tasks name the same paths, including the index docs added during implementation]
- [x] CHK-041 [P1] Comments state the durable why. Verify: CHK-011. [EVIDENCE: comments state the why; hygiene check clean]
- [x] CHK-042 [P2] The concern README exists. Verify: T010. [EVIDENCE: README validates with 0 issues]
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization
<!-- FILL: Write one check per file location rule. GOOD: CHK-050 [P1] Test copies live under `scratch/test/`. WEAK: Files are organized. -->

- [x] CHK-050 [P1] Temp files in scratch/ only. Verify: `git status --short` shows nothing new outside the files this packet names. [EVIDENCE: no stray files outside the named paths]
- [x] CHK-051 [P1] scratch/ cleaned before completion. Verify: `ls scratch` lists nothing but `.gitkeep`. [EVIDENCE: scratch/ holds only .gitkeep]
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary
<!-- FILL: Count the boxes by priority and write the three totals. GOOD: P0 12, P1 13, P2 1. WEAK: Most items done. -->

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-11
<!-- /ANCHOR:summary -->

---



