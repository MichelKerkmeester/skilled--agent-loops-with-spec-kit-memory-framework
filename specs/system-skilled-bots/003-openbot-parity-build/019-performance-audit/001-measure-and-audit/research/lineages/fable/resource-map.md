---
title: "Resource Map — Audit RAM and CPU use across four surfaces of skilled bots and rank improvement opportunities. Surface runtime: the bots CLI startup in .skilled/bin/bots.cjs and the drain, the runner, status and the request queue in .skilled/skills/system-skilled-bots/runtime/lib, for cold-start time, peak RSS and CPU per command and per bot run. Surface jobs: the launchd jobs that stay up, the drain job, the event intake listener, the channel listeners and the Signal daemon and tunnel jobs the installer renders, for idle CPU, wake-ups, memory growth and leaks. Surface screen: the bots-ui crate in .skilled/crates/bots-tui, for idle CPU, the 100 ms poll interval, redraw cost, memory with large inboxes and hang-up and orphan behaviour. Surface suites: the runtime npm suite and the crate cargo suite, for per-file cost, parallelism and the timeouts load causes. Give each of the four surfaces at least two iterations. The two-drain chain case in chain.vitest.ts is a known test defect under its own fix, so treat its baseline row as a re-measure and do not research its cause. In the baseline a single RSS step inside the fit window dominates rss-slope, so read each rss-slope row with the first and last RSS and the warm-up printed beside its median. Read the measured baseline in specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md and the code, and use web search for the known costs of crossterm, ratatui, tsx, vitest and better-sqlite3. Run no full test suite, no soak and no measurement. Call no launchctl, brew or keychain, start no listener and call no provider API. Web search is allowed and expected. Change no product file. Cite every product claim as [SOURCE: path:line], every web claim with its URL and every number with its baseline case id. No recommendation may let a bot start, queue, schedule or answer another bot, and none may add a desktop app, a research skip list or a browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids PF-01 upward in rank order of value against cost, Area as exactly one of the tokens runtime, jobs, screen or suites, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the scope, the files it touches, the baseline case that proves it and its first acceptance check."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 23
- **By category**: READMEs=0, Documents=5, Commands=0, Agents=0, Skills=13, Specs=1, Scripts=1, Tests=2, Config=1, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 001-measure-and-audit
- **Generated**: 2026-12-02T03:20:19.594Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/src/app.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/cli.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/event.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/state.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/src/terminal.rs | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/installer.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/status.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/package.json | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-support.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/vitest.config.ts | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=1; Iterations=1 |

---

## 8. Tests

> Test files, fixtures, and snapshots. Tests take precedence over `Scripts`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/tests/cli_client.rs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/crates/bots-tui/tests/pty_smoke.rs | Cited | OK | Citations=1; Iterations=1 |

---

## 9. Config

> Machine-readable configuration: `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, `.env.example`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/crates/bots-tui/Cargo.toml | Cited | OK | Citations=1; Iterations=1 |

---
