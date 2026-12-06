# Fix plan

Target: e43288f51d2..e46037c9361; head: e46037c9361dc5b6038925dd71fcbb2626a4a2d3

## In scope

### unowned

- [ ] BAT-04 P0 -:- S15-ci-markdown-links failed (exit 1).
- [ ] BAT-02 P0 -:- S7-skill-graph-freshness failed (exit 1).
- [ ] PRB-01 P1 -:- Probe P05 "List my Aside sessions and inspect the one that is still running" expected mcp-browser-use/mcp-aside-devtools; top-1 was command-doctor-setup.
- [ ] PRB-02 P1 -:- Probe P06 "inspect the aside session before I retry it" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-03 P1 -:- Probe P10 "Search my Aside browsing history for the invoice portal" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-04 P1 -:- Probe P11 "List the Aside site skills and show me the Gmail one" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-05 P1 -:- Probe P12 "aside skills show the gmail site skill" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-06 P1 -:- Probe P14 "List the Aside hosts and pick the remote machine to run on" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-07 P1 -:- Probe P16 "Tell me which Aside account and profile my session would use" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-08 P1 -:- Probe P17 "Start the Aside MCP server and list the browser profiles it serves" expected mcp-browser-use/mcp-aside-devtools; top-1 was nothing.
- [ ] PRB-09 P1 -:- Probe P25 "open this page in the editor and fix the typo" expected sk-doc; top-1 was mcp-browser-use.
- [ ] BAT-01 P2 -:- S6-release-coverage failed (exit 1).

### skill:.skilled/skills/mcp-browser-use

- [ ] D-01 P0 .skilled/skills/mcp-browser-use/graph-metadata.json:259 Re-stamping derived.last_updated_at to 2026-12-06 (it was 2026-11-24 at e43288f51d2) without regenerating the compiled graph leaves .skilled/skills/system-skilled-advisor/runtime/scripts/skill-graph.j
- [ ] D-02 P1 .skilled/skills/mcp-browser-use/ROUTER.md:55 Five of the phrases this change adds reach no skill at stage one: 'aside session list', 'aside session inspect', 'aside host list', 'aside skills list', 'aside skills show'. The same words as an opera
- [ ] X-2 P1 .skilled/skills/mcp-browser-use/graph-metadata.json:137 "List my Aside sessions and inspect the one that is still running" returns `command-doctor-setup` at exactly the 0.80 bar as the only recommendation, with no `mcp-browser-use` row, so an in-domain ses
- [ ] B-4 P2 .skilled/skills/mcp-browser-use/manual-testing-playbook/manual-testing-playbook.md:49 The root playbook's deterministic command notation mandates the file-based invocation — "Each scenario runs one command: `node .skilled/bin/compiled-route.cjs --hub mcp-browser-use --prompt-file <task
- [ ] BAT-03 P2 .skilled/skills/mcp-browser-use:- S7-router-vocabulary-reach failed for .skilled/skills/mcp-browser-use (exit 1).
- [ ] D-04 P2 .skilled/skills/mcp-browser-use/hub-router.json:71 The generic-browser-work class this change adds ('open this site', 'open this website', 'open the site', 'visit this url', lines 71-85, carried into graph-metadata.json intent_signals) matches page-ed

### skill:.skilled/skills/mcp-browser-use/mcp-aside-devtools

- [ ] A-3 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/agent-task-session.sh:33 The new dash guard reads the first positional argument as the task prompt, so `--help` and `-h` never reach the parser's own `-h|--help` branch at line 45: the script prints 'The task prompt must not 
  fix: TASK_PROMPT="$1"; shift\n# aside would parse a prompt that starts with a dash as one of its own flags, -> TASK_PROMPT="$1"; shift\n# A leading -h/--help is this script's help, not a prompt.\ncase "$TASK_PROMPT" in\n -h|--help)
- [ ] A-4 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh:64 The inventory loop that this commit added allows at most one space between the JSON key and value, while doctor.sh:103, added in the same commit for the same check, allows any whitespace. A pretty-pri
  fix: if ! grep -Eq "\"name\": ?\"$tool\"" "$out_file" 2>/dev/null; then -> if ! grep -Eq "\"name\"[[:space:]]*:[[:space:]]*\"$tool\"" "$out_file" 2>/dev/null; then
- [ ] X-3 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/console-and-network-capture.md:89 The DevTools-parity catalog row still describes ASD-012 as the probe "for the 1.26 line", while this commit rewrote that scenario to record both halves on 2.26.1206.512 (`page.on('console')` throws, `
  fix: | `manual-testing-playbook/probes-and-gaps/console-probe.md` | Manual playbook | ASD-012 guarded console probe for the 1 -> | `manual-testing-playbook/probes-and-gaps/console-probe.md` | Manual playbook | ASD-012 guarded console probe on 2.26.1
- [ ] C3 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:210 The Verification table states a result the command no longer produces: it promises 'one warning for the JSON fixture under references/', and the run reports three. The scope grew SKILL.md to 3019 word
  fix: reports `Result: PASS` and one warning for the JSON fixture under `references/` -> reports `Result: PASS` with three warnings: the `SKILL.md` word count and the two JSON fixtures under `references/`
- [ ] C4 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:131 A derived count went stale inside a file the scope rewrote. README 131 says 'The router maps five intent domains to reference files'; the router now scores seven (TASK, REPL, SESSION, MEMORY, MCP, INS
  fix: The router maps five intent domains to reference files -> The router maps seven intent domains to reference files
- [ ] C5 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/README.md:233 The Related Documents row for the feature catalog still says 'five intent domains'. The catalog now lists six capability areas (Task, Repl, Mcp, Memory, Install, Troubleshoot), because this scope adde
  fix: Capability inventory over the five intent domains -> Capability inventory over the six capability areas
- [ ] A-2 P1 .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh:82 The probe watchdog signals only the background subshell that runs the pipeline, never the `aside mcp` process inside it, so a child that outlives stdin EOF keeps running after the script exits. That c
- [ ] B-1 P1 .skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:237 The DevTools-parity table marks two capabilities `recorded` where the packet's own evidence says they were never run on the build the label is defined against. Line 227 defines `recorded` as "ran on t
- [ ] B-2 P1 .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:517 Four capabilities this commit adds to the feature catalog have no executable scenario in the playbook, so the lens "a new feature has a scenario" is unmet for them: site skills (feature-catalog/repl/s
- [ ] X-1 P1 .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/intra-routing-recall/repl.md:56 The commit adds `references/repl-api.md` to `RESOURCE_MAP["REPL"]` (ROUTER.md section 3 now lists three leaves, `repl-api.md` first), but AD-R02 still declares the old two-resource list at line 8 and 
- [ ] C6 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55 ASIDE_AGENT_ID is read from the environment and changes the --agent value the script passes, yet it is absent from .env.example, from ENV-REFERENCE.md and from the script's own usage block, which docu
- [ ] ENV-01 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh:55 ASIDE_AGENT_ID is read in changed code but .env.example does not list it.
- [ ] B-5 P2 .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md:131 `aside settings` is a new 2.0 command group — four subcommands (`get`, `save-sessions`, `computer-use`, `analytics`) per references/aside-cli-reference.md section 2 — and it has no catalog entry and n

## Pre-existing or outside the scope

### unowned

- [ ] A-1 P0 .skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs:38 The ci-markdown-links step fails at HEAD because the guard's ROOTS (line 29) walk .skilled/skills and excluded() (line 88) tests EXCLUDE_SEGMENTS, which has no .state entry. All 442 broken links live  (pre-existing (critic))
  fix: 'node_modules', 'z_archive', 'z-future', '.worktrees', '_archive', 'review-archive', -> 'node_modules', 'z_archive', 'z-future', '.worktrees', '_archive', 'review-archive', '/.state/',
- [ ] C1 P2 README.md:299 The root README section for mcp-browser-use was not updated by the scope and now misdescribes the hub in three ways. It leads with 'Chrome DevTools for inspection, debugging, Lighthouse and traces', b (unchanged in range)
- [ ] C2 P2 .skilled/changelog/skilled/v4.3.0.0.md:44 The open root release note names neither skill that bumped in this commit. .skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md and .skilled/skills/mcp-browser-use/mcp-aside-devtools/changelog/v2.0.0 (unchanged in range)

### skill:.skilled/skills/mcp-browser-use

- [ ] B-3 P1 .skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/holdout-agentic-browser.md:22 The holdout still pins the routing rule this commit replaced. Line 22 says "Bare agentic phrasing is discovery-only in `hub-router.json`, so the hub defers and asks the caller to name the outcome", an (unchanged in range)
- [ ] D-03 P2 .skilled/skills/mcp-browser-use/ROUTER.md:54 The hub declares 'core web vitals' on three routing surfaces (ROUTER.md LIGHTHOUSE_TRACE at line 54, hub-router.json browser-debug at line 133, graph-metadata.json intent_signals) and loses that phras (pre-existing (critic))

