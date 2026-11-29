# Review Iteration 005

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 5 of 24
- Frontier node: none active — F-1-004 answered all four dimensions at iteration 4, so this iteration rotates to the seeded-row backlog outside that node
- Dimension: traceability (cross-cutting)
- Operator review focus: confirm or refute each remaining seeded row from phases 013 and 014 with file:line evidence and its F id.
- Sources read this iteration: `runtime/tests/*.vitest.ts` headers (57 files), `scripts/bot-check.cjs` apps block, the manual-testing playbook index (terminal-screen section) and the playbook directory searches for `full-access` and `--conversation`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts:1-3`
- `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts:1-3`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:1-3`
- `.skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts` (all 57 headers)
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:258-266`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:703-750`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/` (directory-wide searches)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **No scenario covers `bots schedule install --full-access`** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:400` -- the schedule lifecycle section holds BOT-020 and BOT-021, which cover pause/disable and an install held disabled plus uninstall, and the string `full-access` appears nowhere in the playbook folder. A definition's `danger-full-access` sandbox is only reachable through that flag, so the one path that widens a scheduled run's sandbox has no release-gating scenario. Confirms seeded F021 (B-07).
   Finding class: instance-only
   Scope proof: `grep -rn "full-access" manual-testing-playbook/` returns no hit; the flag is parsed in `bots.cjs` and gates the install's sandbox posture.
   Affected surface hints: ["playbook schedule section", "bots schedule install --full-access", "installer preflight"]
   Case: the flag stops widening the sandbox, or widens it for a bot that did not ask, and the playbook passes because no scenario installs with it.

2. **No scenario covers `bots chat --conversation <name>`** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:464` -- the conversations section holds nine `bots chat` scenarios and the string `--conversation` appears nowhere in the playbook folder, so the named-conversation capability the feature catalog and the chat path expose has no scenario. Confirms seeded F023 (F-02).
   Finding class: instance-only
   Scope proof: `grep -rn "\-\-conversation" manual-testing-playbook/` returns no hit while the chat section names nine scenarios on other chat behaviours.
   Affected surface hints: ["playbook conversations section", "bots chat --conversation"]
   Case: `--conversation` stops targeting the named conversation and appends to the default one, and no scenario notices because none passes the flag.

### P2 Findings

1. **An `apps` bot whose checkout config does not parse passes the checker as an info row** -- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265` -- when `resolveApps` fails for any reason other than `apps-unknown-server` or `utcp-config-missing`, the block calls `info(appsId, ...)` rather than `fail`, so the checker exits clean while the runner's own resolver would refuse the same bot at dispatch. Confirms seeded F013 (A-02), downgraded from P1: the block comment above states the carve-out deliberately ("A checkout with no readable config is a checkout defect rather than a definition defect, so it is reported and never failed"), so this is a documented design choice whose cost is that the failure surfaces at run time instead of at install.
   Finding class: instance-only
   Scope proof: one `apps` block; `fail` is used only for `apps-unknown-server`, and both other reasons route to `info`.
   Affected surface hints: ["bot-check.cjs apps block", "apps.resolveApps", "installer preflight"]
   Case: a checkout's `.utcp_config.json` is malformed, the bot declares `apps`, `bots bot check` prints an info line and exits 0, and the first scheduled run fails with the resolver's refusal.

## Traceability Checks

- `checklist_evidence` — partial, materially advanced. Sixteen of the 24 seeded rows are now settled: F001, F002, F012, F024 refuted with evidence; F003, F004, F007, F008, F009, F021, F022, F023 confirmed at P1; F005, F010, F013 confirmed at P2 with the downgrade stated; F011 confirmed on the README side only. Eight rows remain: F006 (bots-tui mockups state index), F014 (crate Rust rules), F015 and F019 (hub vocabulary and aliases), F016-F018 (routing probe results), F020 (trigger index staleness).
- `spec_code` — pass for the rows read: the `--full-access` and `--conversation` capabilities exist in the CLI, so both gaps are coverage rather than implementation.

## Integration Evidence

- No frontier block this iteration: `registry.frontier.activeNodeId` is null after F-1-004 was answered at iteration 4, and `frontier-admit.cjs block` therefore prints nothing.
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` is the release gate; it is read-only for this lineage.

## Edge Cases

- F012 was filed against seven test files "this branch modified". All 57 test files now carry a `// MODULE:` header, so the row is refuted on the current tree; whether the seven were fixed after the phase 013 run cannot be told from the tree alone, and the refutation says only that the defect is absent now.
- F024 was filed as "the terminal screen's display surface has no scenario". Three terminal-screen scenarios exist (BOT-043 refusal, BOT-044 inbox keys, BOT-045 every bound key drawn in its frame), so the row is refuted; the row may have meant a different surface than the three cover, which is why the refutation names all three.

## Confirmed-Clean Surfaces

- All 57 `runtime/tests/*.vitest.ts` files open with the MODULE banner, including the three the seeded row named.
- The playbook's terminal-screen section is complete against its own contract: a refusal scenario, a key-answer scenario and a drawn-key-set scenario, each with a feature file.

## Ruled Out

- Seeded F012 (seven test files without a `// MODULE:` header) — refuted: `grep -l "^// MODULE:" runtime/tests/*.vitest.ts` matches 57 of 57, and `runner.vitest.ts:1-3` opens with the banner.
- Seeded F024 (terminal screen display surface has no scenario) — refuted: `manual-testing-playbook.md:703-750` holds BOT-043, BOT-044 and BOT-045, the last of which proves every bound key is drawn in the frame that binds it.
- The two P1 coverage gaps being implementation defects — ruled out: both verbs and flags exist in `bots.cjs`; the gap is that no scenario runs them.

## Next Focus

- Dimension: traceability (cross-cutting)
- Focus area: the last eight seeded rows — F006 (bots-tui mockups state index), F014 (crate Rust rules), F015/F019 (hub vocabulary and aliases), F016-F018 (probe top-1 results), F020 (trigger index staleness)
- Reason: `checklist_evidence` is the one hard-gated core protocol still partial, and its remaining rows are the last obstacle to a legal stop
- Rotation status: all four dimensions covered on F-1-004; this is the second cross-cutting traceability pass
- Blocked/productive carry-forward: productive — a folder-wide grep for an absent flag plus a read of the section that should hold its scenario settles a coverage row in two calls
- Required evidence: file:line for each row; the Rust rules file and the hub metadata must be read before any crate or vocabulary claim

Review verdict: CONDITIONAL
