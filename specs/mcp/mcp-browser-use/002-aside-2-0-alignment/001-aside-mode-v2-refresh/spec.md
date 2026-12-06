---
title: "Feature Specification: Phase 1: aside-mode-v2-refresh"
description: "The mcp-aside-devtools mode teaches Aside 1.26.626.1517 while the installed CLI is 2.26.1206.512. Its command surface, MCP tool inventory and NEVER rules are wrong on the new build, and it documents none of the session, memory, history, host or sub-profile commands."
trigger_phrases:
  - "aside mode v2 refresh"
  - "phase 1 aside mode v2 refresh"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: aside-mode-v2-refresh

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-06 |
| **Branch** | `worktrees/658-aside-2-0-alignment` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-aside-catalog-and-playbook-v2 |
| **Handoff Criteria** | `SKILL.md` reads version 2.0.0.0, `scripts/doctor.sh` passes on 2.26.1206.512 and no core file of the mode cites 1.26.626.1517 as the current build |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0 specification.

**Scope Boundary**: The mode packet's core files: `SKILL.md`, `references/`, `assets/`, `scripts/`, `examples/`, `mcp-servers/`, `README.md`, `INSTALL-GUIDE.md` and `changelog/`. The feature catalog and the playbook belong to phase 2. The hub files and the mode's `ROUTER.md` belong to phase 3.

**Dependencies**:
- Aside CLI 2.26.1206.512 installed and signed in on this machine, for the live probes.

**Deliverables**:
- The mode at version 2.0.0.0, with every command, flag and MCP tool it names present in the installed help or in a recorded probe.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The mcp-aside-devtools mode teaches Aside 1.26.626.1517 while the installed CLI is 2.26.1206.512. Its command surface, MCP tool inventory and NEVER rules are wrong on the new build, and it documents none of the session, memory, history, host or sub-profile commands. An agent following the mode today is told never to pass `--account` to `aside repl`, to continue a task with a `--session` flag that no longer exists, and that console capture is a gap, although `page.console.logs()` returns lines on the installed build.

### Purpose
Every command, flag, MCP tool and capability claim in the mode's core files matches what Aside 2.26.1206.512 prints or does.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ aside --version
2.26.1206.512
$ rg -c '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md
9
$ aside --help | rg -c -- '--session'
0
$ aside mcp tools/list (stdio probe, default mode): browser_profiles, repl, memory_search, exec
$ aside mcp --memory tools/list: memory_search, memory_read, history_search, history_read
$ aside repl --file scratch/probes/repl-probe.js (excerpt)
 "on_console": "throws: page event \"console\" is not supported. Read page.console.logs() instead. ...",
 "on_request": "ok",
 "on_response": "ok",
 "console_logs": "[{\"level\":\"log\",\"message\":\"probe-line\",...}]",
 "context": "throws: not a function",
 "png_magic": "89504e47"
$ bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh | rg 'Discovered tool'
✓ Discovered tool: repl (matches the version-pinned research inventory)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Rewrite the command surface, the MCP section, the session and permission model and the rules in `SKILL.md` against the 2.26.1206.512 help, and bump the mode to 2.0.0.0.
- Rewrite the four references against the same help and the recorded probes.
- Add `references/repl-api.md`, because the REPL globals (`snapshot`, `subProfiles`, `page.console.logs()`, `./artifacts/`) have no home today and `SKILL.md` cannot hold them inside its size budget.
- Add `references/aside-2-0-research-2026-12-06.md`, because the dated research file of 2026-07-17 is the only record of where each claim came from and it describes the old build.
- Replace the discovery fixture and the UTCP manual snapshot with ones recorded on 2.26.1206.512.
- Update `scripts/doctor.sh` to accept the four-tool inventory and `scripts/install.sh` to accept Linux with a re-pinned installer digest.
- Update the README, the install guide, the examples and the two server READMEs, and add `changelog/v2.0.0.0.md`.

### Out of Scope
- The feature catalog and the manual testing playbook - phase 2 owns them.
- The hub `SKILL.md`, `mode-registry.json`, `hub-router.json` and the mode's own `ROUTER.md` - phase 3 owns routing.
- Registering a second Code Mode manual for `aside mcp --memory` - no caller needs it today, since the default server already exposes `memory_search` and the CLI covers the rest.
- Dated benchmark reports and earlier changelog entries - they record what was true when written.
- Running `aside settings computer-use enable` or any Computer Use session - the switch is the operator's.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` | Modify | v2 command surface, MCP inventory, rules, parity table, version 2.0.0.0 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-cli-reference.md` | Modify | Full v2 command tree, flags, `--json` contract, exit codes |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/session-management.md` | Modify | Sessions, persistence, profiles, sub-profiles, hosts |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/mcp-wiring.md` | Modify | Three server modes and the recorded tool inventories |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/troubleshooting.md` | Modify | v2 failure recipes and environment variables |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Create | REPL globals and reading order, from `aside guide repl` and the probes |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Create | Sources and probe results behind the v2 claims |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json` | Create | `tools/list` result recorded on 2.26.1206.512 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/assets/utcp-aside-manual.md` | Modify | Snapshot notes for the four-tool inventory |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` | Modify | Accept the v2 inventory, report the build |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/install.sh` | Modify | Accept Linux, re-pin the installer digest |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md`, `INSTALL-GUIDE.md`, `examples/*`, `mcp-servers/*/README.md` | Modify | Match the v2 surface |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0.0.md` | Create | Release note |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | Every `aside` subcommand and flag named in `SKILL.md` and `references/aside-cli-reference.md` appears in the output of `aside --help` or `aside <command> --help` on 2.26.1206.512. |
| REQ-002 | `SKILL.md` no longer teaches the three claims the installed build contradicts: a global `--session` flag, a ban on `--account` for `aside repl` and `aside mcp`, and a one-tool MCP inventory. |
| REQ-003 | `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exits 0 on 2.26.1206.512 and prints the discovered tools `browser_profiles`, `repl`, `memory_search` and `exec`. |
| REQ-004 | `SKILL.md` frontmatter reads `version: 2.0.0.0` and `changelog/v2.0.0.0.md` exists. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | The console and network rows of the parity table state what the probes recorded: `page.console.logs()` returns console lines, `page.on('request')` and `page.on('response')` deliver events, `page.on('console')` throws and `page.context` is undefined. |
| REQ-006 | The mode documents the session commands, the read-only memory and history commands, the site skills, sub-profiles, hosts, `--permission`, `--incognito`, `--agent` and `--title`, and the Computer Use server mode as operator-enabled only. |
| REQ-007 | No file of the mode outside `changelog/`, `benchmark/`, `feature-catalog/`, `manual-testing-playbook/` and the two dated research files names 1.26.626.1517 as the current build. |
| REQ-008 | `scripts/install.sh` accepts Linux and macOS and verifies the official installer against a digest recorded on 2026-12-06. `bash -n` passes on both scripts. |
| REQ-009 | `references/discovery-fixture-2026-12-06.json` parses as JSON and names the four default tools. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: `rg -c -- '--session <id>' .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints nothing and `rg -c 'aside session resume' .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` prints at least 1.
- **SC-002**: `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exits 0 and its output names all four default MCP tools.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Aside CLI 2.26.1206.512, signed in | Probes cannot run, so claims stay inferred | Label the claim as documented by Aside and unprobed |
| Risk | Aside ships weekly, so a flag recorded today changes | Med | Keep the rule that the installed help is re-read per session, and cite the build once in `references/aside-cli-reference.md` |
| Risk | The installer digest goes stale when Aside republishes `install.sh` | Low | `install.sh` fails closed on a mismatch and names the expected digest |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- FILL: Name one measurable limit per line. Write `N/A` and one reason when the packet runs no service, or delete the whole section. GOOD: The option adds under 5 ms to a run. WEAK: Performance is good. -->
<!-- /ANCHOR:nfr -->

### Performance
N/A: the packet changes documentation and two helper scripts and runs no service.

### Security
- **NFR-S01**: The mode keeps the rule that cookie, credential, memory and history values stay out of the repository and out of replies.
- **NFR-S02**: `install.sh` runs the official installer only after its sha256 matches the pinned digest.

### Reliability
N/A: no running service.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: `aside` missing from PATH: `doctor.sh` reports it and the mode hands the request to the next browser mode.
- Maximum input: A REPL call runs for at most 120 seconds, and the mode says to split longer work across calls.
- Failure path: A task that passes `--timeout` exits 1 while the session keeps running, so the mode says to run `aside session inspect <id>` or `aside session stop <id>` before a retry.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | About 16 files in one mode packet, mostly Markdown |
| Risk | 8/25 | Rules that reverse; an installer digest |
| Research | 10/20 | Live probes and help captures, already run |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None.
<!-- /ANCHOR:questions -->

---


