# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `744bb64dcea268a4f6c9dfc77b7517477274f8c5` to `744bb64dcea268a4f6c9dfc77b7517477274f8c5`, 0 first-parent commits
- Files: 350, of which 35 uncommitted or untracked
- Owners: 4
- Findings: 24 (P0 0, P1 9, P2 15), 14 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 24 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 350 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 2, fail 1, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| fail | P1 | no | `D2-skill-package` | 1 | 670 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 1529 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 535 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/activity-groups-seven-ids.md:113`: The scenario makes 'seven keys on every row' a PASS condition: line 113 expects `Object.keys(g.rows[0]).join(",")` to print `botId,identity,state,at,actor,runId,schedule`, and lines 3, 15, 31, 111, 121 and 129 say 'seven fields'. The runtime row carries ten keys in that insertion order — `botId,identity,state,at,actor,runId,schedule,reason,detail,progress` — because `ActivityRow` gained `reason`, ...
  - Evidence: `rg -n "const ROW_KEYS|const WHY_KEYS|reason: string \| null|detail: string \| null|progress: RunProgress \| null" .skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts .skilled/skills/s...` exit 0: ... 'detail', 'progress'] as const; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:58: reason: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:60: detail: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:62: progress: RunProgress | null;
- **L2-1** P1 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/hub-only-defer.md:59`: The scenario tells the operator to run `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "help with my headless bots"` and to expect `action: "defer"` with an empty `targets` list. That command prints only the legacy sentinel `{"servingAuthority":"legacy","hubId":"system-skilled-bots"}` — no `action` key and no `targets` key — because the resolver refuses to serve the compil...
  - Evidence: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "help with my headless bots"; echo "exit=$?"` exit 0: {"servingAuthority":"legacy","hubId":"system-skilled-bots"} exit=0
- **L2-2** P1 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/run-named-bot.md:62`: The same documented command is expected to print `action: "route"` with one target whose `workflowMode` is `skilled-bot-execution` under `skillId: "system-skilled-bots"`. The front door prints the legacy sentinel instead (`{"servingAuthority":"legacy","hubId":"system-skilled-bots"}`), so the route DOC's pass criterion cannot be observed. The compiled engine itself does return the expected decision...
  - Evidence: `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "what do the bots need from me in the bot inbox"; echo "exit=$?"` exit 0: {"servingAuthority":"legacy","hubId":"system-skilled-bots"} exit=0
- **L3-1** P1 judgment `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md:52`: The schedule reference states install behavior as launchd-only: "Installing writes a launchd agent into the user's `~/Library/LaunchAgents` and loads it." The installer has a second backend: `defaultSeams()` returns systemd user units on Linux (`systemdSeams(...)` with `systemctl`, no `~/Library/LaunchAgents`), and only the macOS branch builds `agentsDir` under `Library/LaunchAgents` with `launchc...
  - Evidence: `grep -n "platform === 'linux'" -A 2 runtime/lib/installer.ts` exit 0: 492: if (platform === 'linux') { 493- return { ...systemdSeams({ accountHome: home, configHome: join(home, '.config'), systemctl: runSystemctl }), checker: runChecker }; 494- }

### D2 Topic checks pass

- **BAT-01** P1 judgment: D2-skill-package failed (exit 1).
  - Evidence: `python3 .skilled/skills/sk-doc/sk-create-skill/scripts/validate_skill_package.py .skilled/skills/system-skilled-bots` exit 1: ...:"2b53492ee1ccad4a38ba05b3f721f5b879dba9d1550f70ed238d39e6bdd885d9","generation":1},"currentPolicyHash":"9ad37bb4fe9fb8db2ab788c384c0d2cd26408f99b1a2507ba47ce35e05487d2d","manifestFingerprint":"260f06d92326fe0a7b907e52efb1c20df778fc4d1a7ae957dce359eb27798da8"} - parent-skill-check.cjs: PASS (exit 0)
- **L1-2** P1 judgment `.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md:48`: Line 48 states 'Every row carries the same seven fields whatever its group: `botId`, `identity`, `state`, `at`, `actor`, `runId` and `schedule`.' The row has ten fields: `reason` (why the row is where it is), `detail` and `progress` (a live run's output bytes, last output instant and last event) follow `schedule`. Line 60 compounds it: 'The text form prints one heading line per group, then one tab...
  - Evidence: `rg -n "const ROW_KEYS|reason: string \| null|detail: string \| null|progress: RunProgress \| null" .skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts .skilled/skills/system-skilled-b...` exit 0: ..., 'runId', 'schedule', 'state']; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:58: reason: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:60: detail: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:62: progress: RunProgress | null;
- **L1-3** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:538`: The catalog entry for the activity report says every row carries seven fields, listing `botId`, `identity`, `state`, `at`, `actor`, `runId` and `schedule`. The runtime row carries ten, adding `reason`, `detail` and `progress`, so the inventory understates the payload the JSON form prints.
  - Evidence: `rg -n "const ROW_KEYS|reason: string \| null|detail: string \| null|progress: RunProgress \| null" .skilled/skills/system-skilled-bots/runtime/tests/activity.vitest.ts .skilled/skills/system-skilled-b...` exit 0: ..., 'runId', 'schedule', 'state']; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:58: reason: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:60: detail: string | null; .skilled/skills/system-skilled-bots/runtime/lib/activity.ts:62: progress: RunProgress | null;
- **L1-8** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md:74`: The per-feature reference for `bots activity` never mentions `--explain <bot>`, and its implementation row describes the CLI file as 'The `activity` verb, its `--json` flag and the empty read'. The verb accepts `--explain`, which prints one bot's rows with why each is where it is, prints `bots: no activity for <bot>` when the bot has no row, and is listed in the CLI's own usage as `activity [--jso...
  - Evidence: `rg -n "activity \[--json\] \[--explain|options.explain" .skilled/bin/bots.cjs` exit 0: 169: ' activity [--json] [--explain <bot>]', 3157: if (typeof options.explain === 'string') { 3158: const explained = activityModule.formatExplain(report.value, options.explain); 3160: io.stdout.write(`bots: no activity for ${options.explain}\n`);
- **L3-2** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:340`: The KEY FILES row counts 30 visual parts. The folder holds 34 part files plus `mod.rs` (35 .rs files), and the crate's own gallery table is declared as `[(&str, usize); 34]` with one row per component file.
  - Evidence: `ls src/components/*.rs | grep -v mod.rs | wc -l; grep -n 'const STATES' tests/gallery.rs` exit 0: 34 62:const STATES: [(&str, usize); 34] = [
- **L3-3** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:339`: The KEY FILES row says `src/layout/` holds "The five bands". `layout::frame::bands` returns exactly three rectangles (`top`, `body`, `footer`), the same doc's section 15 says "The shell splits the frame into three bands", and `src/screens/README.md` says "The three bands are fixed".
  - Evidence: `sed -n '60,72p' src/layout/frame.rs` exit 0: pub fn bands(area: Rect) -> Bands { let h = area.height; Bands { top: Rect::new(area.x, area.y, area.width, h.min(1)), body: Rect::new( area.x, area.y.saturating_add(1), area.width, h.saturating_sub(CHROME_ROWS), ), footer: Rect::new(
- **L3-4** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:67`: The STRUCTURE tree describes `tests/golden/` as "the three whole-cell golden files: lists.txt, chat.txt and panels.txt". The folder holds five: chat.txt, keys.txt, lists.txt, panels.txt and tiers.txt, and `tests/golden.rs` writes/compares all five (`golden_files()` names four, `golden_key_table` covers keys.txt).
  - Evidence: `ls tests/golden; sed -n '2995,3001p' tests/golden.rs; grep -n 'compare_or_write("keys.txt"' tests/golden.rs` exit 0: chat.txt keys.txt lists.txt panels.txt tiers.txt 2997: ("lists.txt", lists_entries()), 2998: ("chat.txt", chat_entries()), 2999: ("panels.txt", panels_entries()), 3000: ("tiers.txt", tiers_entries()), 3345: compare_or_write("keys.txt", &key_table_text());

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

No critic output in this run, so coverage was not checked.

