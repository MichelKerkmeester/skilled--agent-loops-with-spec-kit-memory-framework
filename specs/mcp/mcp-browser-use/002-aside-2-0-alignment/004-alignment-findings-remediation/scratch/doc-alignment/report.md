# Alignment report: topic mcp-browser-use

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic mcp-browser-use`
- Commits: `c7e3dd16d8a839504b36d54ea04b55bcb7cbd888` to `c7e3dd16d8a839504b36d54ea04b55bcb7cbd888`, 0 first-parent commits
- Files: 247, of which 0 uncommitted or untracked
- Owners: 3
- Findings: 44 (P0 3, P1 15, P2 26), 29 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 44 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3, L4
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 247 | lens only |
| D2 | Topic checks pass | yes | 0 | 4 |

## Battery

pass 4, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P2 | no | `D2-hub-check` | 0 | 403 |
| pass | P2 | no | `D2-playbook-chrome-devtools` | 0 | 90 |
| pass | P2 | no | `D2-playbook-aside` | 0 | 125 |
| pass | P2 | no | `D2-playbook-bladebro` | 0 | 78 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P0 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/recovery-and-failure/dead-mcp-process.md:51`: The recovery step runs `examples/mcp-handshake-probe.sh` relative to the working directory, but the playbook states the working directory is the project root (manual-testing-playbook.md:60), where no `examples/` directory exists, so the step dies with exit 127. Every other transport scenario uses the packet path (mcp-handshake.md:45, tools-list-discovery.md:45, four-tool-inventory.md:46, manual-te...
  - Evidence: `cd ~/MEGA/Development/Skilled && bash examples/mcp-handshake-probe.sh "${TMPDIR}/asd015-recovery"; echo EXIT=$?` exit 127: bash: examples/mcp-handshake-probe.sh: No such file or directory EXIT=127
- **L2-1** P0 literal `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/feature-catalog/feature-catalog.md:81`: The documented raw-CDP form `bdg cdp <Method> ['<json>']` passes JSON as a second positional argument, which bdg 0.6.10 rejects as a usage error (exit 1). `bdg cdp` takes exactly one positional (the method); JSON parameters must go through `--params '<json>'`, the form every other doc in the packet uses.
  - Evidence: `cd ~/MEGA/Development/Skilled && bdg cdp Emulation.setDeviceMetricsOverride '{"width":375,"height":667}'; echo exit=$?` exit 1: error: too many arguments for 'cdp'. Expected 1 argument but got 2. exit=1
- **L1-2** P1 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:478`: Scenario ASD-014 expects the doctor to print "the official curl install command", but scripts/doctor.sh never mentions curl (grep count 0); its missing-binary branch prints `Install (operator-invoked): bash scripts/install.sh, which verifies the pinned installer digest` (scripts/doctor.sh:43) and exits 0. A correct doctor run therefore fails this scenario's own pass criteria.
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && grep -c curl scripts/doctor.sh; sed -n '43p' scripts/doctor.sh` exit 1: 0 info "Install (operator-invoked): bash scripts/install.sh, which verifies the pinned installer digest"
- **L1-5** P1 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/screenshots-and-pdf.md:19`: The page calls element capture "a gap", which per SKILL.md's status vocabulary means no Aside equivalent. Element capture exists on 2.26.1206.512: `page.locator(...).screenshot()` is a function in the CLI REPL sandbox and the `repl` tool documents `locator.screenshot(options?)` (references/discovery-fixture-2026-07-16.json). It is unprobed, not absent, so the label should be documented-but-not-rec...
  - Evidence: `cd ~/MEGA/Development/Skilled && aside repl --agent other --title "locator screenshot probe" --file "${TMPDIR}/l1-locator-probe.js"` exit 0: {"locatorScreenshot":"function","error":"Selector \"h1\" not found"} — the method resolves and runs; only the test selector was missing.
- **L1-6** P1 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/task/session-control.md:35`: `aside session delete <id>` without `--yes` is rejected in non-interactive mode; the CLI exits 2 and prints "Can't delete session ... without --yes". `aside session --help` shows `aside session delete ses_01HQ7B --yes`, and references/session-management.md:61 records the `--yes` form. The page presents the bare form as the way to delete.
  - Evidence: `cd ~/MEGA/Development/Skilled && bash -c 'aside session delete ses_doesnotexist1234; echo EXIT=$?'` exit 0: Error: Can't delete session ses_doesnotexist1234 without --yes in non-interactive mode. aside session delete ses_doesnotexist1234 --yes EXIT=2
- **L1-7** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/dom-inspection.md:30`: The published run `aside repl --agent other --title "Inspect the DOM" --file dom.js` is followed by a script whose first call is `snapshot(page, { interactive: true })` with no `openTab` or attach. A fresh `aside repl --file` process starts with `page` null (aside repl --help: "page starts unset"; repl-api.md:45), so the script throws immediately. The sibling parity pages open a tab first (console...
  - Evidence: `cd ~/MEGA/Development/Skilled && printf 'const s1 = await snapshot(page, { interactive: true });\nconsole.log(s1.tree);\n' > "${TMPDIR}/l1-dom-probe.js" && aside repl --agent ot...` exit 0: TypeError: Cannot read properties of null (reading 'url') at <eval> (repl.js:1:26) [error | 13ms]
- **C1** P2 literal `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/references/troubleshooting.md:204`: The canonical "Browser not found" section quotes `Error: Could not find Chrome/Chromium executable` as the symptom a `bdg <url>` run prints, but bdg 0.6.10 contains no such string (0 files in the installed package). With nothing resolvable it prints `Error: No Chrome installations detected`, and a bad `CHROME_PATH` prints `Chrome binary override (CHROME_PATH) points to "<path>", but that file does...
  - Evidence: `cd /opt/homebrew/lib/node_modules/browser-debugger-cli && grep -rl "Could not find Chrome/Chromium executable" dist | wc -l; grep -n "No Chrome installations detected" dist/ui/messages/chrome.js` exit 0: 0 23: lines.push('Error: No Chrome installations detected\n');
- **C2** P2 literal `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/README.md:217`: The packet README's troubleshooting table quotes the same nonexistent `Error: Could not find Chrome/Chromium executable`. bdg 0.6.10 prints `Error: No Chrome installations detected` when no browser resolves, so the row documents a symptom no run produces and points the reader at it from `references/troubleshooting.md`.
  - Evidence: `cd /opt/homebrew/lib/node_modules/browser-debugger-cli && grep -rl "Could not find Chrome/Chromium executable" dist | wc -l` exit 0: 0
- **C3** P2 literal `.skilled/skills/mcp-code-mode/README.md:173`: The shared transport README introduces the hub as dispatching its modes in the order "Chrome DevTools, Aside and Bladebro", which contradicts the Aside-first contract every hub file now carries: mcp-browser-use/SKILL.md section 1 lists Aside first, README.md:46 gives the tie-break as Aside, then Bladebro, then Chrome DevTools, and hub-router.json tieBreak matches. A reader of the Code Mode doc tak...
  - Evidence: `cd ~/MEGA/Development/Skilled && rg -n -A5 '"tieBreak"' .skilled/skills/mcp-browser-use/hub-router.json | head -7` exit 0: "tieBreak": [ "mcp-aside-devtools", "mcp-bladebro", "mcp-chrome-devtools" ],
- **L1-15** P2 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/INSTALL-GUIDE.md:164`: The step says the cited fixture "lists four registry names in the dotted `{manual}.{server}.{tool}` form", but references/discovery-fixture-2026-12-06.json stores only bare MCP names (`browser_profiles`, `repl`, `memory_search`, `exec`) and contains no `aside.aside.*` string, so the verification a reader runs on that file finds no dotted names. The dotted names come from the separate Code Mode `li...
  - Evidence: `cd ~/MEGA/Development/Skilled && jq -r '.modes.default[].name' .skilled/skills/mcp-browser-use/mcp-aside-devtools/references/discovery-fixture-2026-12-06.json; rg -c 'aside\.asi...` exit 1: browser_profiles repl memory_search exec no dotted names
- **L1-16** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-online-research-2026-07-17.md:51`: The bullet still presents the removed global `--session` flag as the way to continue a session and labels it CONFIRMED against "the version-pinned surface already captured in aside-cli-reference.md". Build 2.26.1206.512 has no `--session` flag (aside --help contains none), and the referenced file now says the flag is gone in 2.x (aside-cli-reference.md:32); continuation is `aside session resume <i...
  - Evidence: `cd ~/MEGA/Development/Skilled && aside --help 2>&1 | grep -c -- '--session'; rg -n 'That flag is gone in 2.x' .skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside...` exit 1: 0 32:The 1.26 line and earlier had four subcommands (`account`, `exec`, `repl`, `mcp`) and a global `--session` flag. That flag is gone in 2.x.
- **L1-17** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/mcp-servers/aside-cli/README.md:31`: The enumeration claims to be "The 2.x groups" but omits `aside login` and `aside logout`, which the installed build lists as top-level commands (aside --help lines 53 and 55) and which the packet counts among the ten newer groups (manual-testing-playbook/cli-lifecycle/help-fixture.md:21).
  - Evidence: `cd ~/MEGA/Development/Skilled && aside --help 2>&1 | grep -nE '^ (login|logout)'` exit 0: 53: login [options] Sign the CLI in by confirming a code in Settings > 55: logout Sign the CLI out and revoke its credentials
- **L1-18** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/repl-evidence/repl-screenshot-artifact.md:73`: The supplemental check names `examples/repl-evidence-capture.sh` relative to the project root, where no `examples/` directory exists, so the command cannot run; the same page's source table (line 91) and every other example reference use the packet path.
  - Evidence: `cd ~/MEGA/Development/Skilled && ls examples/repl-evidence-capture.sh; test -e .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh && echo OK fu...` exit 0: ls: examples/repl-evidence-capture.sh: No such file or directory OK full path exists
- **L1-3** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:81`: The capture-hygiene sentence cites the wrong rule. SKILL.md ALWAYS rule 6 is the single-writer/stderr rule (SKILL.md:161); the rule that keeps captures out of the repository and redacts values is ALWAYS rule 8 (SKILL.md:163).
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n '^[68]\. ' SKILL.md` exit 0: 161:6. Keep a single-writer rule per account and profile, and capture stderr with `2>&1`. 163:8. Keep captures out of the repository and out of replies. ...
- **L1-4** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/cookies-and-storage.md:21`: Same wrong cross-reference: the "record names and keys only" instruction is SKILL.md ALWAYS rule 8 (SKILL.md:163), not rule 6 (SKILL.md:161, the single-writer rule).
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n '^[68]\. ' SKILL.md` exit 0: 161:6. Keep a single-writer rule per account and profile, and capture stderr with `2>&1`. 163:8. Keep captures out of the repository and out of replies. Cookie and storage reads, network captures, ...

### D2 Topic checks pass

- **L3-2** P0 judgment `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/mcp-parallel-instances/page-context-isolation.md:27`: The Objective and the Expected signals read the cookie from `getCookies` output on `chrome_devtools_1` and `chrome_devtools_2`. chrome-devtools-mcp 0.26.0 registers 36 tools and none is named getCookies; the same doc's Commands block (lines 50-56) and its Source Files row (line 97) already say the cookie is read with `evaluate_script` on `document.cookie`, so the Objective sends the operator to a ...
  - Evidence: `cd ~/.npm/_npx/4b37ef06ad5cc29b/node_modules/chrome-devtools-mcp && rg -o "name: '[a-z_]+'" -N build/src/tools/*.js | sed "s/.*name: '//;s/'//" | sort -u | tr '\n' ' '` exit 0: ..._page new_page performance_analyze_insight performance_start_trace performance_stop_trace press_key reload_extension resize_page screencast_start screencast_stop select_page take_memory_snapshot take_screenshot take_snapshot trigger_extension_action type_text uninstall_extension upload_file wait_for
- **L1-8** P1 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/repl.md:84`: The expected step-3 output lists two REPL resources, but ROUTER.md:96 maps REPL to three: `references/repl-api.md`, `references/aside-cli-reference.md` and `references/session-management.md`. The frontmatter (lines 8-10) and the prose "names exactly ... and ..." repeat the same two-resource claim, so an operator running the documented command sees three entries and, by this page's Fail rule, repor...
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n '^ "REPL": \[' ROUTER.md` exit 0: 96: "REPL": ["references/repl-api.md", "references/aside-cli-reference.md", "references/session-management.md"],
- **L1-9** P1 judgment `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/holdout-repl.md:60`: "`RESOURCE_MAP["REPL"]` names exactly `references/aside-cli-reference.md` and `references/session-management.md`" is false: ROUTER.md:96 declares three REPL resources, including `references/repl-api.md`. The frontmatter (lines 8-10) and the pass rule (line 46, "both mapped resources exist") check only two of the three files the router loads.
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n '^ "REPL": \[' ROUTER.md` exit 0: 96: "REPL": ["references/repl-api.md", "references/aside-cli-reference.md", "references/session-management.md"],
- **L2-2** P1 judgment `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/INSTALL-GUIDE.md:459`: The Linux sandbox remedy tells the reader to export `CHROME_FLAGS`, but bdg 0.6.10 never reads that variable and has no option for extra Chrome arguments; the only browser env var it honours is `CHROME_PATH`. The same no-op appears at lines 464, 469 (CI/CD flags), 868 and 929-932, so the prescribed fix leaves the namespace error in place.
  - Evidence: `cd /opt/homebrew/lib/node_modules/browser-debugger-cli && grep -rho "process\.env\['[A-Z_]*'\]" dist --include="*.js" | sort -u | grep -i chrome` exit 0: process.env['CHROME_PATH']
- **L1-10** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/holdout-repl.md:56`: "`snapshot` is the sole literal `INTENT_SIGNALS["REPL"]` keyword present" is false under the router's own matching rule: ROUTER.md:137 matches with `if keyword in text`, and the prompt says "replayed", which contains the REPL keyword `repl`. Two REPL keywords hit, so the scenario scores 8, not 4. The page's step 3 hides this by grepping with `-ow`.
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n 'if keyword in text:' ROUTER.md; python3 -c "p='Step through the page in exact scripted...` exit 0: 137: if keyword in text: ['repl', 'snapshot']
- **L1-11** P2 literal `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/mcp.md:32`: "`MCP` is the one intent whose declared set has three entries instead of two" is false: ROUTER.md:96 gives REPL three entries and ROUTER.md:99 gives MCP three, so two intents have three-resource sets, not one.
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use/mcp-aside-devtools && rg -n '^ "(REPL|MCP)": \[' ROUTER.md` exit 0: 96: "REPL": ["references/repl-api.md", "references/aside-cli-reference.md", "references/session-management.md"], 99: "MCP": ["references/mcp-wiring.md", "references/session-management.md", "assets/utcp-aside-manual.md"],
- **L1-12** P2 judgment `.skilled/skills/mcp-browser-use/benchmark/README.md:11`: The page presents itself as the index of the hub's benchmark runs but lists only 3 of the 7 run folders that exist. The four 2026-11-24 two-stage runs (compiled, --follow-up, --p2-triage, --second-follow-up) are missing, including the p2-triage run that reports/README.md:26 records as superseding the listed 2026-11-21 run, so a reader takes a superseded run for the current one.
  - Evidence: `cd ~/MEGA/Development/Skilled/.skilled/skills/mcp-browser-use && ls benchmark/reports/compiled-routing/; rg -n '^\| 2026-11-24' benchmark/reports/README.md | head -2` exit 0: 2026-11-21--two-stage-replay--compiled 2026-11-24--two-stage-replay--compiled 2026-11-24--two-stage-replay--compiled--follow-up 2026-11-24--two-stage-replay--compiled--p2-triage 2026-11-24--two-stage-replay--compiled--second-follow-up 26:| 2026-11-24 | ...--p2-triage/ ... 55 PASS, 1 FAIL
- **L1-13** P2 literal `.skilled/skills/mcp-browser-use/benchmark/README.md:34`: The verdict states the admission check "reports 7 pass and 0 drift", but the playbook now holds eight hub-routing scenarios (MT-014 was added in hub v1.2.0.0) and the check prints "8 pass, 0 drift, 0 stale, 0 n/a".
  - Evidence: `cd ~/MEGA/Development/Skilled && node .skilled/bin/compiled-route-admission.cjs --hub mcp-browser-use | tail -2` exit 0: mcp-browser-use pass 8 pass, 0 drift, 0 stale, 0 n/a Every hub passes the admission check.
- **L1-14** P2 literal `.skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/holdout-agentic-browser.md:22`: "Bare agentic phrasing is discovery-only in `hub-router.json`" is false. The only discovery class is `hub-identity` (hub-router.json:23-25); agentic wording is scoring vocabulary, with "agentic browser" in `generic-browser-work` (which scores Aside) and "agentic signed-in"/"agentic branching" in `bladebro-workflow`. This prompt defers because it matches no keyword at all.
  - Evidence: `cd ~/MEGA/Development/Skilled && node .skilled/bin/compiled-route.cjs --hub mcp-browser-use --prompt "agentic browser"` exit 0: {"hubId":"mcp-browser-use","action":"route","selectionKind":"single","targets":[{"workflowMode":"mcp-aside-devtools",...}]}
- **L2-8** P2 literal `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/INSTALL-GUIDE.md:866`: The troubleshooting table quotes `Error: Could not find Chrome`, which bdg 0.6.10 never prints. The real diagnostics are `Error: No Chrome installations detected` when nothing is installed, and the `Chrome binary override (CHROME_PATH) points to ...` errors when `CHROME_PATH` is wrong.
  - Evidence: `grep -rl "Could not find Chrome" /opt/homebrew/lib/node_modules/browser-debugger-cli/dist | wc -l; grep -n "No Chrome installations detected" /opt/homebrew/lib/node_modules/browser-debugger-cli/dist/u...` exit 0: 0 23: lines.push('Error: No Chrome installations detected\n');

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/mcp-parallel-instances/multi-tab-same-instance.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/mcp-parallel-instances/page-context-isolation.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/protocol-discovery/describe-page-domain.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/protocol-discovery/list-cdp-domains.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/protocol-discovery/search-cdp-method.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/cleanup-leak.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/dead-session.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/invalid-url.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/missing-browser.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/mcp-servers/bdg-cli/README.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/mcp-servers/chrome-devtools-mcp/README.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/README.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/references/cdp-patterns.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/references/session-management.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/references/troubleshooting.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/ROUTER.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/scripts/README.md`
- `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/SKILL.md`
- `.skilled/skills/mcp-browser-use/README.md`
- `.skilled/skills/mcp-browser-use/ROUTER.md`
- `.skilled/skills/mcp-browser-use/shared/README.md`
- `.skilled/skills/mcp-browser-use/SKILL.md`
- `.skilled/skills/mcp-code-mode/manual-testing-playbook/clickup-and-chrome-via-cm/chrome-navigate-screenshot.md`
- `.skilled/skills/mcp-code-mode/manual-testing-playbook/clickup-and-chrome-via-cm/sibling-pair-handover.md`
- `.skilled/skills/mcp-code-mode/README.md`
- `.skilled/skills/mcp-code-mode/scripts/README.md`
- `.skilled/skills/mcp-code-mode/SKILL.md`
- `.skilled/skills/mcp-tooling/manual-testing-playbook/manual-testing-playbook.md`
- `.skilled/skills/mcp-tooling/mcp-click-up/README.md`
- `.skilled/skills/mcp-tooling/mcp-click-up/references/mcp-tools.md`
- `.skilled/skills/mcp-tooling/mcp-click-up/SKILL.md`
- `.skilled/skills/mcp-tooling/mcp-figma/manual-testing-playbook/figma-to-code/check-built-screen.md`
- `.skilled/skills/mcp-tooling/mcp-figma/manual-testing-playbook/manual-testing-playbook.md`
- `.skilled/skills/mcp-tooling/mcp-figma/README.md`
- `.skilled/skills/mcp-tooling/mcp-figma/references/troubleshooting.md`
- `.skilled/skills/mcp-tooling/mcp-figma/SKILL.md`
- `.skilled/skills/mcp-tooling/mcp-mobbin/README.md`
- `.skilled/skills/mcp-tooling/mcp-mobbin/ROUTER.md`
- `.skilled/skills/mcp-tooling/mcp-mobbin/SKILL.md`

