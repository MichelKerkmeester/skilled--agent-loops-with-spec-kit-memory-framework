# Iteration 2: Frontier node F-1-005 — doc facts stated in several places

## Focus

Frontier node F-1-005 at depth 1, scope `.skilled/skills/system-skilled-bots` docs, feature catalog, manual-testing playbook, `runtime/tests`, `bots-tui/tests`. This iteration takes the documentation half of the node (plan Q15): which facts are stated in several places and disagree at HEAD. The test half (Q19, Q20) is left for the next visit to the same node.

The iteration compared `ROUTER.md`'s machine-readable `INTENT_SIGNALS` with `hub-router.json` keyword by keyword, resolved the line anchors in `ARCHITECTURE.md` against the files they cite, and read the mode table and the mutation flags in `mode-registry.json` and the four command workflow pairs.

## Findings

1. **`ROUTER.md` and `hub-router.json` disagree on three status keywords, and a request those keywords cover defers at stage one.** The router's machine block lists 41 status keywords, among them `bots runs`, `bot run history` and `list bot runs` [SOURCE: .skilled/skills/system-skilled-bots/ROUTER.md:54]. The hub vocabulary that actually scores the request holds 38 and none of those three [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:71-75]. The router itself says `hub-router.json` selects the mode and this file never re-decides it [SOURCE: .skilled/skills/system-skilled-bots/ROUTER.md:22], and it says the two lists must be kept in sync [SOURCE: .skilled/skills/system-skilled-bots/ROUTER.md:41]. The concrete failure: a request that matches only "list bot runs" scores no mode in `hub-router.json`, so the hub takes its defer outcome, while `ROUTER.md` claims the status leaves are what loads; the reader who trusts the machine block believes a route exists that cannot fire. Nothing compares the two lists: the parent-skill check's vocabulary parity compares registry aliases with `hub-router.json` classes, not `ROUTER.md`'s python block [SOURCE: .skilled/commands/doctor/scripts/parent-skill-check.cjs:1355-1360]. Why the current design is not enough: a stage-two document that duplicates stage-one vocabulary by hand is a second source of truth with no guard, and `ROUTER.md` is the file developers read for the intent model. Smallest change: delete the three phrases from `ROUTER.md`'s status row so the stage-two projection matches the stage-one vocabulary; the status command cannot run `bots runs` today, so promising it is the worse of the two. Leave `hub-router.json` and the command untouched. History check: not in a decision record and not fixed by the 004 cycles; cycle 03 (ADR-005) touched the command metadata and the hub catalog, not this python block.

2. **`ARCHITECTURE.md`'s line anchors point at the wrong code at HEAD, and no check reads them.** Section 1 says `bots ui`, `bots setup`, `bots workflow check`, `bots channel` and `bots intake` leave `main` before the refusals and cites `.skilled/bin/bots.cjs:3728`, `:3730` and `:3733` [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:82]; at HEAD line 3728 is inside `uiOpenWindow`'s spawn handling [SOURCE: .skilled/bin/bots.cjs:3728-3733]. The same paragraph cites the four argument bars at `:3692`, `:3698`, `:3704` and `:3710`, but those lines are in the UI window code; the bars are at `main`'s opening, lines 3874-3892 [SOURCE: .skilled/bin/bots.cjs:3874-3892]. The child-marker claim cites `.skilled/bin/bots.cjs:359` [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:828], and line 359 is a `catch` block [SOURCE: .skilled/bin/bots.cjs:359]. The `state-root.ts` row cites `runtime/lib/state-root.ts:25-29` for the path-naming claim [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:185], and those lines are imports [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:25-29]. Every one of the 640 `path:line` anchors still resolves to an existing file and an in-range line, so a mechanical resolver cannot catch this; the drift is that the line moved inside the file. No test or script reads `ARCHITECTURE.md` [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/], and the 004 record shows the anchors had to be moved by a git-diff script once already [SOURCE: specs/system-skilled-bots/004-continuous-improvement/cycles.md:21]. The concrete failure: a reader following the anchor for the four bars lands in the screen's window launcher and cannot tell whether the doc is stale or the code changed behaviour. Why the current design is not enough: the document's own evidence contract is a line number into a 4,147-line file, and nothing resolves an anchor to the claim it is supposed to support. Smallest change: for the load-bearing anchors in sections 1, 2 and 6.2, cite the symbol as well as the line (`main` at `bots.cjs:3871`, `setupBarRefusal` at its definition), fix the ten stale anchors, and add one small test that asserts each named anchor's line contains its symbol. Leave the other 630 anchors and the code alone. History check: cycle 02 fixed stale anchors by script and recorded no guard; this is new evidence that the same drift has returned.

3. **The scheduling mode is declared read-only in four places while its own workflow installs a launchd agent, and the execution row's "no file writes" is contradicted by its own YAML.** `mode-registry.json` sets `mutatesWorkspace: false` for `skilled-bot-scheduling` [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:69], and both schedule workflows repeat `mutates_workspace: false` [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:18] [SOURCE: .skilled/commands/bots/assets/bots-schedule-confirm.yaml:20], while the same file's `allowed_targets` name "a launchd agent under ~/Library/LaunchAgents, through the installer only, on install and uninstall" and "control state under the user-level state root" [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:19-21]. `ARCHITECTURE.md`'s mode table says `skilled-bot-scheduling` may run `node .skilled/bin/bots.cjs`, "with no file writes" [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:411], and says the same of `skilled-bot-execution` [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:410] while that mode's own YAML sets `mutates_workspace: true` [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:18]. The compiled route derives `effectClass: 'read-only'` from this flag [SOURCE: .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs:255-260], and the hub is served compiled, not shadow [SOURCE: .skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json]. The concrete failure: a policy or review that trusts the read-only classification will let a scheduling session install an agent with no approval step, and the architecture table tells a reader the install writes nothing. Why the current design is not enough: ADR-005 already fixed the same class of false read-only claim on the status command and explicitly left the registry's declared surface as the contract [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], but it did not check the other three modes against their own workflows. Smallest change: set `mutatesWorkspace: true` for `skilled-bot-scheduling` and `mutates_workspace: true` in the two schedule YAMLs, and correct the execution and scheduling rows in the architecture table; leave the status mode's flag as ADR-005 left it. History check: same claim class as ADR-005, new evidence is the schedule workflow's own `allowed_targets`, so this fixes an omission ADR-005 did not reach.

## Ruled Out

- A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree.
- Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449].
- Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it.

## Dead Ends

- A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape.
- Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there.
- Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation.

## Edge Cases

- Ambiguous input: none. The node names the docs and the tests; this pass took the docs half.
- Contradictory evidence: none. The code is the authority in every case above and the docs disagree with it.
- Missing dependencies: none.
- Partial success: the node is only half answered. The test half (clock dependence and live paths without a stand-in) remains, so the node stays open.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/ROUTER.md` (lines 17, 49, 53)
- `.skilled/skills/system-skilled-bots/hub-router.json` (lines 71-75)
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` (lines 82, 185, 405-412, 828)
- `.skilled/skills/system-skilled-bots/mode-registry.json` (lines 43-70, 82-94)
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:25-29`
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101`
- `.skilled/bin/bots.cjs` (lines 359, 3692-3733, 3871-3892)
- `.skilled/commands/bots/assets/bots-schedule-auto.yaml`, `bots-schedule-confirm.yaml`, `bots-run-auto.yaml`
- `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs:255-260`
- `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json`
- `.skilled/commands/doctor/scripts/parent-skill-check.cjs:1355-1360`
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md` (ADR-005)
- `specs/system-skilled-bots/004-continuous-improvement/cycles.md` (cycle 02 row)
- `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md` (D5)

## Assessment

- New information ratio: 1.0
- Questions addressed: F-1-005 documentation half (plan Q15)
- Questions answered: none; the node stays open for the Q19/Q20 half

## Reflection

- What worked and why: extracting the two keyword lists programmatically and subtracting them turned "the docs feel out of sync" into exactly three phrases; resolving every anchor mechanically first proved the cheap check insufficient, which is what makes the semantic-drift finding honest rather than an assumption.
- What did not work and why: reading the architecture table alone would have missed the YAML contradiction; the `allowed_targets` lines in the same file as `mutates_workspace: false` are the evidence, so the mode table had to be checked against the command assets.
- What I would do differently: compare `ROUTER.md`'s block with `hub-router.json` first in any future doc pass; it is the cheapest high-yield diff in this skill.

## Recommended Next Focus

The same node's test half: search `runtime/tests` and `bots-tui/tests` for sleeps and elapsed-time assertions, and compare the manual-testing playbook's SKIP classes with what `pty_smoke.rs` and `end_to_end.rs` can cover. That closes F-1-005 and lets the next iterations take F-2-006 and F-2-007.
