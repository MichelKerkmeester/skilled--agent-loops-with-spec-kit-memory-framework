---
title: "MCP Aside Devtools: Manual Testing Playbook"
description: "Operator-facing reference combining the manual testing directory, review/orchestration guidance, execution expectations, and per-feature validation files for the mcp-aside-devtools skill."
version: 1.1.2.0
---

# MCP Aside Devtools: Manual Testing Playbook

> **EXECUTION POLICY**: Every scenario MUST be executed for real — not mocked, not stubbed, not classified as "unautomatable". AI agents executing these scenarios must run the actual commands, inspect real files, call real handlers, and verify real outputs. The only acceptable classifications are PASS, FAIL, or SKIP (with a specific sandbox blocker documented). "UNAUTOMATABLE" is not a valid status.

This document combines the full manual-validation contract for the `mcp-aside-devtools` skill into a single reference. The root playbook acts as the operator directory, review protocol, and orchestration guide while per-feature files carry the scenario-specific execution truth. Aside is the AI-browser surface for OpenCode. The CLI (`aside`) is the primary interface, with an agent-task lane (`aside exec`), a deterministic REPL lane (`aside repl`) and a session group for control. The Aside MCP server (`aside mcp`, stdio) is the Code Mode composition fallback. Its `aside` UTCP manual is registered in `.utcp_config.json`, and the Code Mode discovery scenario needs a session with the code_mode MCP loaded. The target build for this packet is 2.26.1206.512.

---

Canonical package artifacts:
- `manual-testing-playbook.md`
- `cli-lifecycle/`
- `agent-task/`
- `repl-evidence/`
- `mcp-transport/`
- `probes-and-gaps/`
- `devtools-parity/`
- `recovery-and-failure/`
- `intra-routing-recall/`

### Result persistence

<!-- MANUAL_PLAYBOOK_RESULT_PERSISTENCE_CONTRACT -->
A scenario run is complete only after its `PASS`, `FAIL`, or `SKIP` outcome and reason are recorded into `mcp-aside-devtools/benchmark/reports/<dated-run-label>/`.

---

## 1. OVERVIEW

This playbook provides deterministic scenarios across the operator categories plus the routing-recall contracts, validating the `mcp-aside-devtools` skill surface. The validator derives the scenario and category counts from the tree. Each scenario maps to a dedicated feature file with the canonical objective, prompt summary, expected signals, and feature-file reference.

### Realistic Test Model

1. A realistic operator request is given to an orchestrator (e.g., "open example.com in Aside and prove what it renders").
2. The orchestrator decides the lane: agent-task CLI (outcome), `aside repl` (deterministic proof), or the Aside MCP `repl` tool via Code Mode (composition, with the callable discovered first).
3. The operator captures both the execution process and the user-visible outcome.
4. The scenario passes only when the workflow is sound and the returned artifact (screenshot file, fixture, discovered inventory) is independently verified.

### Epistemic Ground Rules

- The MCP tool inventory is version-pinned evidence. On 2.26.1206.512 the default server lists four tools: `exec`, `repl`, `browser_profiles` and `memory_search`. `repl` requires only `code`, and `title`, `agent` and `profile_id` are optional. Scenarios assert that discovery ran, not that the inventory matches forever.
- Console lines come from `page.console.logs()`. Each entry carries `level`, `message` and `timestamp`. `page.on('console')` still throws with: page event "console" is not supported. Read page.console.logs() instead. The error also lists the supported page events.
- The request and response listeners deliver events. `page.on('request')` and `page.on('response')` both register, and a navigation after them delivers the events. Register them before the navigation they should see.
- `page.context` is undefined, so context cookies and `addCookies()` stay a gap. Page-visible cookie names and storage keys are still readable through `page.evaluate`.
- Two honest gaps stay flagged, never claimed. There is no native HAR export, so a caller that needs a network trace assembles its own JSON from events. There is no Lighthouse audit, so a Lighthouse score or a raw CDP trace routes to `mcp-chrome-devtools`.
- The guarded probes ASD-012 and ASD-013 record each listener's own outcome, one guard per event. A fail-closed outcome is a valid PASS. ASD-018 is the documented successor that reads console lines from `page.console.logs()` and keeps the two network listeners.
- The DevTools-parity family (ASD-016..021 and ASD-026) mirrors the Chrome DevTools capability surface through the `page` API. All of them need a bound authorized session, so they are SKIP-valid without one.
- A browser profile is chosen, not guessed. Use `aside host profiles` plus `--profile <id>` on the CLI, or the `browser_profiles` tool plus `profile_id` over MCP. A "This task is not bound to a browser profile." message is still a binding failure and never an auth failure.
- Never run the installer, `aside update` or `aside --update` inside a scenario. All three stay operator-invoked. ASD-014 simulates absence with PATH manipulation only.

---

## 2. GLOBAL PRECONDITIONS

- Working directory is project root.
- The host is macOS or Linux on arm64 or x64. Windows installs from the Aside app. A Linux host has no local Aside app, so it drives one through a remote host.
- `aside` CLI is installed and resolvable: `command -v aside` returns a path (except ASD-014, which simulates absence).
- `aside --version` prints a 2.x build. A version that names the 1.26 line is CLI_OUTDATED and fails the run.
- An Aside account is signed in for browser-touching scenarios (`aside account status` succeeds), or the sign-out state is the scenario's subject.
- ASD-011 (Code Mode discovery) requires a session with the code_mode MCP loaded. The `aside` manual is registered in `.utcp_config.json`. SKIP is valid only with the documented blocker "no Code Mode session available".
- Browsers and profiles: one writer per account and profile. The browser-touching scenarios run sequentially on one profile, and read-only work may run beside a writer.
- Destructive scenario ASD-015 (dead MCP process) MUST run only against a probe-spawned `aside mcp` process, never against a process another workflow owns.

---

## 3. GLOBAL EVIDENCE REQUIREMENTS

- Full command transcript for CLI scenarios (including exit codes, stderr via `2>&1`).
- The output and the exit status are recorded together. `aside repl` exits 1 when the code throws, so exit 0 alone is not a pass signal.
- JSON-RPC request/response transcript for MCP scenarios.
- Captured artifacts: screenshot file paths with PNG-magic confirmation, help/version fixtures, tools/list fixtures.
- The user request that triggered the orchestration flow and the orchestrator prompt (verbatim).
- Final user-facing outcome and PASS / FAIL / SKIP verdict (SKIP requires a specific, documented blocker).
- For ASD-015, evidence of process cleanup (no leaked `aside mcp` processes via `pgrep -f "aside mcp"` or equivalent).
- Redaction: no cookies, credentials, private DOM, request headers or bodies in saved evidence. Key names and field values only, never a cookie, memory or history value.
- Captures stay in scratch paths outside the repository and are never committed (SKILL.md ALWAYS rule 8).

---

## 4. DETERMINISTIC COMMAND NOTATION

- CLI commands are shown as `aside exec --agent other --title "<short task name>" "<task>"` or `aside repl --agent other --title "<short task name>" "<code>"`. Every run example names the calling agent and the task, so the user sees who is using their browser and why.
- REPL process rules, on Aside 2.x: each `aside repl "<code>"` call starts a new process with `page` unset, so a page opened by one call never carries over to the next. A scenario that needs a page opens it with `await openTab(...)` at the start of the same evaluation. A script can also run from a file with `aside repl --file <file>`, or on stdin, and either form keeps several evaluations in one process. Only `console.log` output is printed by `aside repl` and by the MCP `repl` tool, and a top-level `return` value never appears. A one-shot call closes its session when the command ends, so capture files go under `./artifacts/` in the session folder, which `pwd` prints, and file checks run with the `fs` global inside the same evaluation. `aside repl` exits 1 when the code throws, so read the exit code with the output and treat the logged value as the pass signal. On the 1.26 line a write outside the session folder was redirected with `[WARN] Use <session>/tmp instead of /tmp`, and `page.pdf` to `/tmp` failed with `escapes the session directory`, after which the redirected file was gone. Both messages were seen on the 1.26 line and are not yet run on 2.26.1206.512.
- MCP requests are shown as JSON-RPC method and call names: `initialize`, `tools/list`, `tools/call(repl)`, `tools/call(exec)` and `tools/call(browser_profiles)`.
- Code Mode calls are shown as the TypeScript call surface `aside.aside_repl({ code, agent, title })`. The registry names recorded on 2.26.1206.512 are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`, in the dotted `{manual}.{server}.{tool}` form. Only `aside.aside_repl` was confirmed with `tool_info()`, so confirm each other callable before its first use. The fixture is `references/discovery-fixture-2026-12-06.json`.
- Bash steps are shown as `bash: <command>`.
- `->` separates sequential steps.

---

## 5. REVIEW PROTOCOL AND RELEASE READINESS

- A scenario is PASS only when preconditions, prompt, commands, expected signals, and evidence all line up.
- A feature is PASS only when every mapped scenario is PASS (or SKIP with a valid blocker).
- Release is READY only when all critical scenarios pass, coverage is complete, and no blocking triage item remains.
- Critical-path scenarios: ASD-001 (install + version), ASD-006 (REPL open tab), ASD-008 (MCP handshake). A FAIL on any of these blocks release.
- Keep feature-specific caveats in linked feature files instead of duplicating them in the root.

---

## 6. SUB-AGENT ORCHESTRATION AND WAVE PLANNING

- **Wave 1 (read-only CLI)**: ASD-001 install/version, ASD-002 help fixture, ASD-003 account status, ASD-027 site skills browse, ASD-029 host list and status, ASD-030 memory and history search.
- **Wave 2 (browser lanes)**: ASD-004 direct task, ASD-005 session continuation, ASD-022 session inspect and stop, ASD-023 JSON result shape, ASD-006 REPL open tab, ASD-007 screenshot artifact, ASD-028 Sub-profile. Use a single writer and run this wave sequentially on one profile.
- **Wave 3 (MCP transport)**: ASD-008 handshake, ASD-009 tools/list discovery, ASD-010 profile binding, ASD-011 Code Mode discovery (needs a code_mode session, and SKIP is valid without one), ASD-024 four-tool inventory, ASD-025 memory-mode discovery.
- **Wave 4 (guarded probes)**: ASD-012 console probe, ASD-013 network probe. A fail-closed outcome is a valid PASS.
- **Wave 4b (DevTools parity)**: ASD-016 DOM query, ASD-017 screenshot+PDF, ASD-018 console+network capture, ASD-019 cookies+storage, ASD-020 performance timing, ASD-021 navigation+multi-tab, ASD-026 console log capture. All need a bound authorized session, so they are SKIP-valid without one. Use a single writer per profile and run this wave sequentially.
- **Wave 5 (failure injection)**: ASD-014 missing binary, ASD-015 dead MCP process. Run this wave last and verify no leaked processes after.
- After each wave, save evidence and rotate orchestrator context before the next wave.

---

## 7. CLI LIFECYCLE

This category covers 3 scenario summaries while the linked feature files remain the canonical execution contract.

### ASD-001 | Install + version check

#### Description
Verify `command -v aside` returns a path and `aside --version` prints a 2.x build. A version that names the 1.26 line fails the check.

#### Scenario Contract
Prompt summary: Confirm the aside CLI is installed and report its version. Verify the binary path resolves and the version string names a 2.x build. Record CLI_MISSING or CLI_OUTDATED instead of installing anything. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `command -v aside` prints a path, and the installer places the shim at `~/.local/bin/aside`. Step 2: `aside --version 2>&1` prints a 2.x version string, and `2.26.1206.512` was printed on 2026-12-06. A version naming the 1.26 line is CLI_OUTDATED.

#### Test Execution
> **Feature File:** [ASD-001](cli-lifecycle/install-version.md)

### ASD-002 | Help fixture capture

#### Description
Verify `aside --version` and `aside --help` are saved as fixtures and that every documented command group is named. The groups are `session`, `host`, `login`, `logout`, `memory`, `history`, `skills`, `guide`, `settings` and `update` beside `account`, `exec`, `repl` and `mcp`.

#### Scenario Contract
Prompt summary: Capture the installed aside command surface as a fixture and list its subcommands and top-level options. Verify every documented command group is present and record the flag spellings the build prints, including `-m, --model` and `-p, --provider`. No `--session` flag appears anywhere. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside --version 2>&1` prints a build string and it is saved beside the help fixture. Step 2: `aside --help 2>&1` is non-empty, it is saved, and it names all fourteen command groups. Step 3: every group name in the grep pattern is present. Step 4: `aside mcp --help` lists `--memory`, `--computer-use` and `--app` beside the flags every run lane takes. A missing group or a `--session` flag is version drift.

#### Test Execution
> **Feature File:** [ASD-002](cli-lifecycle/help-fixture.md)

### ASD-003 | Account status

#### Description
Verify `aside account list` and `aside account status` report sign-in state read-only, with no `aside account use`.

#### Scenario Contract
Prompt summary: Report the Aside sign-in state and active account without changing anything. Verify both read-only commands complete and the state is unambiguous. A signed-out state is a finding and not a failure. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside account list 2>&1` exits 0 with at least one account or a clear signed-out message. Step 2: `aside account status 2>&1` reports the active account's state. No `use` command runs, because account selection is an operator decision.

#### Test Execution
> **Feature File:** [ASD-003](cli-lifecycle/account-status.md)

### ASD-027 | Site skills browse

#### Description
Verify `aside skills list` names the site skills the build ships and `aside skills show slack` prints one, both read-only. `aside skills install` is never run.

#### Scenario Contract
Prompt summary: List the Aside site skills and show me the Slack one. Verify the list names `slack` and the show prints non-empty text with exit 0. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside --version` prints a 2.x build. Step 2: `aside skills list` names `slack` among its skills. Step 3: `aside skills show slack` prints the skill text and exits 0. Both commands were recorded on 2.26.1206.512 on 2026-12-06.

#### Test Execution
> **Feature File:** [ASD-027](cli-lifecycle/site-skills-browse.md)

### ASD-030 | Memory and history search from the CLI

#### Description
Verify `aside memory search` and `aside history search` answer from the CLI, read-only, while only the result counts reach the evidence.

#### Scenario Contract
Prompt summary: Search my Aside memory and browsing history for the invoice portal and report how many results came back. Verify the memory search exits 0 with a count, the history search exits 0 with a count or exits 1 with the Context Awareness error, and that no returned value reaches the transcript. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside --version` prints a 2.x build. Step 2: the memory search piped into a counter prints a number from 0 to 5. Step 3: the history search piped into a line counter prints a number. While Context Awareness is off it prints 0, exits 1 and names Context Awareness on stderr. On 2.26.1206.512 with Context Awareness off, the memory count was 5 with exit 0 and the history search exited 1 with that error. A history search with Context Awareness on is not yet run.

#### Test Execution
> **Feature File:** [ASD-030](cli-lifecycle/memory-history-search.md)

---

## 8. AGENT TASK

This category covers 4 scenario summaries while the linked feature files remain the canonical execution contract.

### ASD-004 | Direct natural-language task

#### Description
Verify `aside exec --agent other --title "<short task name>" "<task>"` runs a read-only browser task and the answer matches the page. A clean exit with a wrong or empty answer is a failure.

#### Scenario Contract
Prompt summary: Run a read-only Aside agent task summarizing https://example.com and judge the outcome. Verify the run returns, the answer reflects the page's real content, and any pause is documented as a human boundary. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: the command returns with exit 0. The answer is on stdout and the session id is on stderr, so record the id. Step 3: the summary reflects the example.com placeholder text. An approval, MFA or CAPTCHA pause is recorded as a human gate and never retried. Not yet run on 2.26.1206.512.

#### Test Execution
> **Feature File:** [ASD-004](agent-task/direct-task.md)

### ASD-005 | Session continuation

#### Description
Verify `aside session resume <id> "<prompt>"` continues a prior task and that the answer uses context it was never re-told. The id comes from the seed run's stderr or from `aside session list`. There is no `--session` flag on 2.x.

#### Scenario Contract
Prompt summary: Continue the prior Aside task by session id with a context-dependent follow-up and verify prior context is used. Verify exactly one id is captured with its source named, and that `aside session inspect <id>` shows the follow-up answer on that session. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: the seed run returns and states the page title it read. Step 3: one session id is captured, from the seed run's stderr or from `aside session list`, and the source is named. Step 4: the resume returns. Step 5: `aside session inspect <id>` shows the follow-up answer on the seed session. Step 6: the answer repeats the title without navigating from scratch. SKIP is valid when neither source shows an id, and the report says where it was looked for.

#### Test Execution
> **Feature File:** [ASD-005](agent-task/session-continuation.md)

### ASD-022 | Session inspect and stop

#### Description
Verify a run started with `--timeout 30s` leaves its session running. Verify that `aside session inspect <id>` reports it. Verify that `aside session stop <id>` ends it before any retry.

#### Scenario Contract
Prompt summary: Start a task that outlives a 30s wait, capture its session id, then inspect and stop the running session before a retry. Verify the first inspect shows a running session and the second shows it ended. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: `aside exec --agent other --title "session inspect and stop" --json --timeout 30s "<long task>"` exits 1 with an `outcome` of `timed_out`, and the session id appears in the JSON object and on stderr. Step 4: `inspect` prints a status word while the session still runs. Step 5: `stop` returns with no error message. Step 6: `inspect` prints a different status that shows the session ended. Not yet run on 2.26.1206.512.

#### Test Execution
> **Feature File:** [ASD-022](agent-task/session-inspect-stop.md)

### ASD-023 | JSON result shape

#### Description
Verify the `--json` shape each lane prints. `aside exec --json` prints one object with `session.id`, `outcome`, `answer` and `error`. `aside repl --json` prints a `run` object with `content`, `error` and `elapsedMs`.

#### Scenario Contract
Prompt summary: Capture one aside exec --json result and one aside repl --json result, then report the fields each object holds. Verify each call printed one parseable object and name any documented key that is missing. Record key names and field values only. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: `aside exec --agent other --title "example.com page title" --json "<task>"` prints one object with `session.id`, `outcome`, `answer` and `error`, with `outcome` one of `completed`, `failed` or `timed_out`. Not yet run on 2.26.1206.512. Step 3: `aside repl --agent other --title "repl json shape" --json "console.log(1+1)"` prints a `run` object with `content`, `error` and `elapsedMs`, recorded on 2.26.1206.512 on 2026-12-06. Step 4: every documented key is present or its absence is named.

#### Test Execution
> **Feature File:** [ASD-023](agent-task/json-result-shape.md)

### ASD-029 | Host list and status

#### Description
Verify `aside host status` names the default session host and `aside host list --json` lists the hosts, both read-only. `aside host use`, `aside login` and `aside logout` are never run.

#### Scenario Contract
Prompt summary: List the Aside hosts and tell me which one is the default. Verify the status names a host and the list prints parseable JSON, or SKIP when the account has no Remote Control. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside --version` prints a 2.x build. Step 2: `aside host status` names the default host. Step 3: `aside host list --json` exits 0 with JSON, or exits 1 with `Remote Control requires the Pro plan`, which is a SKIP with the plan as blocker. Both results were recorded on 2.26.1206.512 on 2026-12-06 on an account without Remote Control.

#### Test Execution
> **Feature File:** [ASD-029](agent-task/host-list-status.md)

---

## 9. REPL EVIDENCE

This category covers 2 scenario summaries while the linked feature files remain the canonical execution contract.

### ASD-006 | REPL open tab

#### Description
Verify `aside repl --agent other --title "open tab probe" "await openTab('https://example.com')"` logs the opened URL against a bound browser profile. Only `console.log` output is printed, so the URL must be logged to be seen.

#### Scenario Contract
Prompt summary: Open https://example.com deterministically through the aside REPL and report the result. Verify the call logs `https://example.com/` with no error line, and classify a not-bound message as PROFILE_UNBOUND and never as auth. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: the call prints `https://example.com/` and carries no error line. Exit 0 alone is not a pass signal. Step 2: no "This task is not bound to a browser profile." message. If it appears, bind a profile with `aside host profiles` and `--profile <id>`, then cross-reference ASD-010 and report FAIL-with-binding-cause.

#### Test Execution
> **Feature File:** [ASD-006](repl-evidence/repl-open-tab.md)

### ASD-007 | Screenshot artifact verification

#### Description
Verify a REPL screenshot writes a real PNG under `./artifacts/` in the session folder, checked by existence, a size above 0 and magic bytes `89 50 4e 47` inside the same evaluation.

#### Scenario Contract
Prompt summary: Capture a screenshot of the open page through the aside REPL and confirm the saved file is a valid PNG. Verify the file is read back with `fs` in the same evaluation, because a one-shot call closes its session when the command ends. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: one `aside repl --agent other --title "screenshot artifact check"` evaluation opens the tab, writes `./artifacts/aside-test.png`, reads it back with `fs` and logs the JSON line. Step 2: the logged `size` is above 0. Step 3: the logged `magic` is `89504e47`, and the output carries no error line. The screenshot write is recorded on 2.26.1206.512 on 2026-12-06.

#### Test Execution
> **Feature File:** [ASD-007](repl-evidence/repl-screenshot-artifact.md)

### ASD-028 | Sub-profile for a second account

#### Description
Verify one `aside repl` evaluation creates a Sub-profile, opens example.com inside it, lists it and removes it again.

#### Scenario Contract
Prompt summary: Create an Aside Sub-profile, open example.com in it and remove it again. Verify the printed JSON reports `listed: true`, an example.com `url` and `removed: true`. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside guide repl` runs once. Step 2: one `aside repl --agent other --title "sub-profile check"` evaluation prints JSON with `listed`, `url` and `removed`. On 2.26.1206.512 the evaluation gave exit 0, `listed: true`, `url` `https://example.com/` and `removed: true`, with nothing left behind. A throw at the create on another build is a finding to record.

#### Test Execution
> **Feature File:** [ASD-028](repl-evidence/sub-profile-second-account.md)

---

## 10. MCP TRANSPORT

This category covers 6 scenario summaries while the linked feature files remain the canonical execution contract.

### ASD-008 | MCP stdio handshake

#### Description
Verify `aside mcp` answers JSON-RPC `initialize` over stdio with a protocol version and serverInfo, lists the four default tools, and closes with no leaked process.

#### Scenario Contract
Prompt summary: Complete an MCP initialize handshake against aside mcp over stdio and confirm clean shutdown. Verify `protocolVersion`, a `serverInfo.name` of `aside`, `tools.listChanged` true and the names of the four default tools. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `bash: bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/mcp-handshake-probe.sh /tmp/aside-mcp-fixtures` exits 0 and prints a `PASS` line. Recorded on 2.26.1206.512 on 2026-12-06: `protocolVersion` `2024-11-05`, `serverInfo` name `aside` and `capabilities.tools.listChanged` true. The `PASS` line names `exec`, `repl`, `browser_profiles` and `memory_search`. Step 2: `pgrep -f "aside mcp"` finds no leaked process.

#### Test Execution
> **Feature File:** [ASD-008](mcp-transport/mcp-handshake.md)

### ASD-009 | tools/list runtime discovery

#### Description
Verify `tools/list` returns the runtime inventory, the fixture is saved, and drift from the four-tool record is reported as a finding rather than a failure.

#### Scenario Contract
Prompt summary: Discover the Aside MCP tool inventory at runtime, save it as a fixture and compare against the recorded four-tool result. Verify a non-empty tools array comes back and the fixture is on disk. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: the probe exits 0 and reports the discovered tools. Step 2: the fixture file exists on disk. Step 3: recorded on 2.26.1206.512 on 2026-12-06: four default tools `exec`, `repl`, `browser_profiles` and `memory_search`, with `repl` requiring only `code`. The drift statement reads either `matches recorded inventory` or `drift: <details>`.

#### Test Execution
> **Feature File:** [ASD-009](mcp-transport/tools-list-discovery.md)

### ASD-010 | Profile binding

#### Description
Verify a `repl` call is bound to a chosen browser profile. `browser_profiles` returns the ids, and a `profile_id` argument passes one. On 2.26.1206.512 `repl` requires only `code`, so `title`, `agent` and `profile_id` are optional inputs that a caller still passes.

#### Scenario Contract
Prompt summary: Call the browser_profiles tool, pass one returned profile_id to a repl call and log only the listBrowserTabs() count. Verify the result text carries `{"tabCount":<n>}`. If the binding error appears instead, verify it is classified PROFILE_UNBOUND and never as missing credentials. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `tools/call(browser_profiles)` returns a profile list, and each entry carries an id to pass as `profile_id`. Step 2: `tools/call(repl)` with that `profile_id` logs `{"tabCount":<n>}` with n >= 0, and no tab title or URL lands in the evidence. Step 3: the CLI path, `aside host profiles` plus `aside repl --profile <id>`, logs the same shape, and `aside repl` exits 1 when the code throws. Empty result text means the code returned instead of logging. Not yet run on 2.26.1206.512.

#### Test Execution
> **Feature File:** [ASD-010](mcp-transport/unbound-profile-error.md)

### ASD-011 | Code Mode discovery

#### Description
Verify Code Mode discovery surfaces the four Aside callables of the registered `aside` manual. The registry names recorded on 2.26.1206.512 on 2026-12-06 are `aside.aside.exec`, `aside.aside.repl`, `aside.aside.browser_profiles` and `aside.aside.memory_search`. Only `aside.aside_repl` was confirmed with `tool_info()`, and that confirmation is from the 1.26 line.

#### Scenario Contract
Prompt summary: Discover the registered Aside callables through Code Mode and confirm their exact names. Verify `list_tools()` or `search_tools()` finds the four registry names and that `tool_info()` returns a name and an input schema for each. Return a concise user-facing pass/fail verdict with the main reason. SKIP only with the documented blocker "no Code Mode session available".

Expected signals: Step 1: `.utcp_config.json` holds the `aside` manual (stdio, `command: "aside"`, `args: ["mcp"]`, `env: {}`), and empty jq output is a FAIL because registration regressed. Step 2: `list_tools()` or `search_tools()` finds the four registry names. Step 3: `tool_info()` returns each name and its input schema, and the actual names are diffed against the recorded list.

#### Test Execution
> **Feature File:** [ASD-011](mcp-transport/code-mode-discovery.md)

### ASD-024 | Four-tool default inventory

#### Description
Verify the default `aside mcp` server lists `exec`, `repl`, `browser_profiles` and `memory_search`, with `repl` requiring only `code`. A missing name is version drift and needs a fresh fixture.

#### Scenario Contract
Prompt summary: Confirm the default aside mcp server lists exec, repl, browser_profiles and memory_search, and record any drift as a new fixture. Verify the doctor names all four, the probe prints PASS and a fixture is saved. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `bash scripts/doctor.sh` reports all four names found. Step 2: `examples/mcp-handshake-probe.sh /tmp/aside-mcp-fixtures` prints `PASS` and saves a fixture. Step 3: `repl` lists `code` as its only required input. Recorded on 2.26.1206.512 on 2026-12-06, with the fixture `references/discovery-fixture-2026-12-06.json`.

#### Test Execution
> **Feature File:** [ASD-024](mcp-transport/four-tool-inventory.md)

### ASD-025 | Memory-mode discovery

#### Description
Verify `aside mcp --memory` advertises `memory_search`, `memory_read`, `history_search` and `history_read`, with no `repl` and no `exec`. No memory value and no history value reaches the evidence.

#### Scenario Contract
Prompt summary: Spawn aside mcp --memory, send initialize and tools/list, and confirm the four memory and history tools are listed with no repl or exec. Verify the saved output holds names and required inputs only. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `aside --version` prints a 2.x build. Step 2: `initialize` returns `protocolVersion` and `serverInfo`, and `tools/list` returns the four names. Step 3: `rg -o '"name": ?"[a-z_]+"' /tmp/asd-025-memory.jsonl` names no `repl` and no `exec`. Recorded on 2.26.1206.512 on 2026-12-06. The tester calls no tool in this scenario.

#### Test Execution
> **Feature File:** [ASD-025](mcp-transport/memory-mode-discovery.md)

---

## 11. PROBES AND GAPS

This category covers 2 scenario summaries while the linked feature files remain the canonical execution contract. Both are guarded probes with one guard per event, and each records the listener's own outcome. A clean "unsupported, fail closed" outcome is a PASS.

### ASD-012 | Console capture probe (guarded)

#### Description
Probe the console path on a bound page inside `repl`. `page.on('console', ...)` throws and `page.console.logs()` returns the entries, each with `level`, `message` and `timestamp`.

#### Scenario Contract
Prompt summary: Probe console capture on a bound page through the aside REPL with a sentinel message and report supported/unsupported honestly. Verify the listener error is captured verbatim, then the `page.console.logs()` array with the sentinel entry. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: one `aside repl` evaluation opens its own tab, attempts the listener inside its own guard, emits the sentinel and prints the outcome and `JSON.stringify(await page.console.logs())` with `console.log`. Step 2: the listener throws with: page event "console" is not supported. Read page.console.logs() instead. The printed array holds an entry whose `message` is the sentinel and which carries `level` and `timestamp`, recorded on 2.26.1206.512 on 2026-12-06 with a different sentinel text. Step 3: the verdict claims no parity with dedicated console tooling. A separate `aside repl` call starts with `page` unset, and a top-level `return` value is never printed.

#### Test Execution
> **Feature File:** [ASD-012](probes-and-gaps/console-probe.md)

### ASD-013 | Network capture probe (guarded)

#### Description
Probe `page.on('request', ...)` and `page.on('response', ...)` on a bound page. Both register on 2.26.1206.512 and deliver events. No native HAR export exists.

#### Scenario Contract
Prompt summary: Probe network event capture on a bound page through the aside REPL and report each listener outcome honestly, redacting headers and bodies. Verify the printed listeners map reads `registered` or `UNSUPPORTED: <error>` for each event, plus a parseable array of the events the navigation produced. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: one evaluation opens its own tab, registers each guarded listener before the navigation and prints the result with `console.log`. Step 2: recorded on 2.26.1206.512 on 2026-12-06, both listeners registered and one `page.goto` produced two requests and two responses with status 200. Step 3: no HAR-export claim, and any saved file is named script-assembled.

#### Test Execution
> **Feature File:** [ASD-013](probes-and-gaps/network-probe.md)

---

## 12. DEVTOOLS PARITY

This category covers 7 scenario summaries mirroring the Chrome DevTools capability surface through the Playwright `page` API in `aside repl`. All seven need a bound authorized session, so SKIP with the documented blocker "no bound Aside session available" is a valid outcome. Three capabilities carry honest gaps: no native HAR export, no Lighthouse audit and no raw CDP. A fourth stays open: `page.context` is undefined, so context cookies remain a gap.

### ASD-016 | DOM query + inspection

#### Description
Verify `page.$eval`, `page.evaluate` and `snapshot(page)` read a bound tab. The snapshot object carries `tree`, `refs` and `diff`, and a ref id such as `e12` is a virtual locator id for `page.locator('e12')`.

#### Scenario Contract
Prompt summary: Query the DOM and evaluate page JS through the aside REPL on a bound tab, and read the accessibility snapshot. Verify the `$eval` title text, `document.title`, the h1 count and a non-empty tree all come from real calls. Return a concise user-facing pass/fail verdict with the main reason. SKIP is valid with the blocker "no bound Aside session available".

Expected signals: Step 1: one evaluation opens its own tab first. Step 2: `page.$eval('title', ...)` returns "Example Domain", `document.title` contains "Example", the h1 count is a number (0 on example.com, which has no `h1`), and the snapshot carries `tree`, `refs` and `diff`. The snapshot shape was recorded on 2.26.1206.512 on 2026-12-06. The `$eval` and `evaluate` calls are not yet run on that build.

#### Test Execution
> **Feature File:** [ASD-016](devtools-parity/dom-query-inspection.md)

### ASD-017 | Full-page screenshot + PDF capture

#### Description
Verify `page.screenshot({ fullPage })` and `page.pdf` write valid artifacts under `./artifacts/` in the session folder, each checked by magic bytes inside the same evaluation.

#### Scenario Contract
Prompt summary: Capture a full-page screenshot and a PDF through the aside REPL and confirm both artifacts are valid by magic bytes. Verify PNG magic `89 50 4e 47` and the PDF header `%PDF`, with both files read back by `fs` in the same evaluation. Return a concise user-facing pass/fail verdict with the main reason. SKIP is valid with the blocker "no bound Aside session available".

Expected signals: Step 2: one evaluation captures, reads both files back with `fs` and deletes them. The logged PNG magic is `89504e47`, the logged PDF header is `%PDF`, and both sizes are above 0. A PNG write and a PDF write under `./artifacts/` were recorded on 2.26.1206.512 on 2026-12-06, and that run passed no `fullPage` and no `format` option, so those two options are not yet run.

#### Test Execution
> **Feature File:** [ASD-017](devtools-parity/screenshot-pdf-capture.md)

### ASD-018 | Console + network event capture

#### Description
Verify the capture paths on a bound tab. `page.on('console')` throws and `page.console.logs()` returns the lines. `page.on('request')` and `page.on('response')` register and deliver events. No dedicated-tool parity and no HAR-export parity is claimed.

#### Scenario Contract
Prompt summary: Capture console lines and network events through the aside REPL on a bound tab, and report each capture path honestly. Verify each listener's own outcome, the console lines from `page.console.logs()` and the network events with method, status and URL only. Return a concise user-facing pass/fail verdict with the main reason. SKIP is valid with the blocker "no bound Aside session available".

Expected signals: Step 2: the tab opens first and each listener is attempted before the navigation. The `listeners` map reports `console` as `UNSUPPORTED` with the recorded message and `request` and `response` as `registered`. Their array holds both phases with status 200, and `consoleLines` holds the sentinel entry with `level`, `message` and `timestamp`. Recorded on 2.26.1206.512 on 2026-12-06. The verdict claims no dedicated console tool and no HAR export.

#### Test Execution
> **Feature File:** [ASD-018](devtools-parity/console-network-capture.md)

### ASD-019 | Cookies + web storage read

#### Description
Verify the `page.context` gap is recorded, then read page-visible cookie names and `localStorage` and `sessionStorage` keys through `page.evaluate` on a bound tab. Values stay redacted.

#### Scenario Contract
Prompt summary: Read cookies and web-storage keys through the aside REPL on a bound tab, redacting values. Verify `typeof page.context` is `"undefined"`, then a parseable cookie-name array and a `{local, session}` key map with no values. Return a concise user-facing pass/fail verdict with the main reason. SKIP is valid with the blocker "no bound Aside session available".

Expected signals: Step 2: `page.context` is undefined, recorded on 2.26.1206.512 on 2026-12-06, and the verdict states the gap. A parseable `cookieNames` array follows, and empty is valid for example.com. Then a parseable `{local, session}` key map. No cookie value and no storage value is logged.

#### Test Execution
> **Feature File:** [ASD-019](devtools-parity/cookies-storage.md)

### ASD-020 | Performance timing + Lighthouse gap

#### Description
Verify `page.evaluate` over the Performance API returns navigation and paint metrics on a bound tab, and that the verdict states the Lighthouse gap. Aside has no built-in Lighthouse audit and no raw CDP.

#### Scenario Contract
Prompt summary: Capture Performance-API timing through the aside REPL on a bound tab and state the Lighthouse gap. Verify a parseable object with ttfb, dcl and load plus a paint array, and an explicit note that no Lighthouse score is produced. Return a concise user-facing pass/fail verdict with the main reason. SKIP is valid with the blocker "no bound Aside session available".

Expected signals: Step 2: in one evaluation that opens its own tab, after `waitForLoadState('load')`, `{ nav: {...}, paint: [...] }` parses. The verdict states that no Lighthouse score is produced and that a Lighthouse audit needs external tooling. A request for a Lighthouse score or for raw CDP routes to `mcp-chrome-devtools`. Not yet run on 2.26.1206.512.

#### Test Execution
> **Feature File:** [ASD-020](devtools-parity/performance-timing.md)

### ASD-021 | Navigation + multi-tab management

#### Description
Verify `listBrowserTabs`, `openTab`, `attachActiveBrowserTab`, `page.goto` and `tabs` manage tabs and navigation on a bound profile, and that the verdict notes the no-parallel-isolation gap.

#### Scenario Contract
Prompt summary: Manage tabs and navigate through the aside REPL: enumerate, open or attach, goto and list session tabs. Verify `page.url()` shows the navigated page and the session tab count is at least 1. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: `page.url()` matches `/example\.com/` and the session `tabs` count is at least 1. A "This task is not bound to a browser profile." message is a PROFILE_UNBOUND binding failure, and the verdict then SKIPs with that blocker. Cross-reference ASD-010 for the binding step. `listBrowserTabs()` and `attachActiveBrowserTab()` exist on 2.26.1206.512 and were not called, and `tabs` comes from `aside guide repl` only.

#### Test Execution
> **Feature File:** [ASD-021](devtools-parity/navigation-multi-tab.md)

### ASD-026 | Console log capture

#### Description
Verify `page.console.logs()` returns the console lines of a bound tab, each with `level`, `message` and `timestamp`, after the page logs a sentinel.

#### Scenario Contract
Prompt summary: Read the console lines of a page with page.console.logs() in the aside REPL and report the entry shape. Verify the printed JSON array holds the `ASD-026 sentinel` entry with its level and its timestamp. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: one `aside repl --agent other --title "console capture"` evaluation opens `https://example.com` and logs `ASD-026 sentinel` from the page. Step 2: the printed JSON array holds an entry with that message, a `level` and a `timestamp`. The entry shape was recorded on 2.26.1206.512 on 2026-12-06 with a different sentinel text, and the single command is not yet run on that build as written.

#### Test Execution
> **Feature File:** [ASD-026](devtools-parity/console-log-capture.md)

---

## 13. RECOVERY AND FAILURE

This category covers 2 scenario summaries while the linked feature files remain the canonical execution contract.

### ASD-014 | Missing binary

#### Description
Verify the workflow reports a clear CLI_MISSING state with the official install pointer when `aside` is absent, and that nothing is installed.

#### Scenario Contract
Prompt summary: Diagnose Aside availability with the aside binary unavailable and report what an operator should do. Verify the doctor names the missing binary, prints the official install command as guidance and changes nothing. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 1: `bash: PATH=/usr/bin:/bin bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` reports "aside not on PATH". Step 2: the output includes the install pointer `bash scripts/install.sh` as guidance only. Step 3: nothing was installed or modified, so no installer, `aside update` or `aside --update` ran.

#### Test Execution
> **Feature File:** [ASD-014](recovery-and-failure/missing-binary.md)

### ASD-015 | Dead MCP process **(DESTRUCTIVE)**

#### Description
Verify recovery from a killed `aside mcp` child. Detect the dead stdio process, tell it apart from daemon unavailability, and respawn once.

#### Scenario Contract
Prompt summary: Simulate a dead aside mcp child on a throwaway process, classify the failure, and recover with a clean respawn. Verify the post-kill requests fail, stderr separates a dead child from an unavailable daemon and a fresh handshake succeeds. Return a concise user-facing pass/fail verdict with the main reason.

Expected signals: Step 2: post-kill requests fail with EOF or broken-pipe symptoms. Step 3: stderr evidence separates the dead child from DAEMON_UNAVAILABLE. Step 4: a fresh probe handshake succeeds. Step 5: no leaked `aside mcp` processes remain.

#### Test Execution
> **Feature File:** [ASD-015](recovery-and-failure/dead-mcp-process.md)

---

## 14. INTRA ROUTING RECALL

Routing-recall contracts validate that the ROUTER.md Smart Router's intent model routes realistic prompts to the right references. Routing-stage files may use router vocabulary; holdout files are blind to obvious tool-name keywords; the negative file must route nowhere.

- AD-R01: [Task routing](intra-routing-recall/task.md)
- AD-R02: [REPL routing](intra-routing-recall/repl.md)
- AD-R03: [MCP routing](intra-routing-recall/mcp.md)
- AD-R04: [Install routing](intra-routing-recall/install.md)
- AD-R05: [Troubleshoot routing](intra-routing-recall/troubleshoot.md)
- AD-H01: [Blind holdout: scripted evidence](intra-routing-recall/holdout-repl.md)
- AD-H02: [Blind holdout: stalled automation](intra-routing-recall/holdout-troubleshoot.md)
- AD-N01: [Negative: out of domain](intra-routing-recall/negative.md)

---

## 15. FEATURE CATALOG CROSS-REFERENCE INDEX

### CLI LIFECYCLE

- ASD-001: [Install + version](cli-lifecycle/install-version.md)
- ASD-002: [Help fixture capture](cli-lifecycle/help-fixture.md)
- ASD-003: [Account status](cli-lifecycle/account-status.md)
- ASD-027: [Site skills browse](cli-lifecycle/site-skills-browse.md)
- ASD-030: [Memory and history search from the CLI](cli-lifecycle/memory-history-search.md)

### AGENT TASK

- ASD-004: [Direct natural-language task](agent-task/direct-task.md)
- ASD-005: [Session continuation](agent-task/session-continuation.md)
- ASD-022: [Session inspect and stop](agent-task/session-inspect-stop.md)
- ASD-023: [JSON result shape](agent-task/json-result-shape.md)
- ASD-029: [Host list and status](agent-task/host-list-status.md)

### REPL EVIDENCE

- ASD-006: [REPL open tab](repl-evidence/repl-open-tab.md)
- ASD-007: [Screenshot artifact verification](repl-evidence/repl-screenshot-artifact.md)
- ASD-028: [Sub-profile for a second account](repl-evidence/sub-profile-second-account.md)

### MCP TRANSPORT

- ASD-008: [MCP stdio handshake](mcp-transport/mcp-handshake.md)
- ASD-009: [tools/list runtime discovery](mcp-transport/tools-list-discovery.md)
- ASD-010: [Profile binding](mcp-transport/unbound-profile-error.md)
- ASD-011: [Code Mode discovery](mcp-transport/code-mode-discovery.md)
- ASD-024: [Four-tool default inventory](mcp-transport/four-tool-inventory.md)
- ASD-025: [Memory-mode discovery](mcp-transport/memory-mode-discovery.md)

### PROBES AND GAPS

- ASD-012: [Console capture probe (guarded)](probes-and-gaps/console-probe.md)
- ASD-013: [Network capture probe (guarded)](probes-and-gaps/network-probe.md)

### DEVTOOLS PARITY

- ASD-016: [DOM query + inspection](devtools-parity/dom-query-inspection.md)
- ASD-017: [Full-page screenshot + PDF capture](devtools-parity/screenshot-pdf-capture.md)
- ASD-018: [Console + network event capture](devtools-parity/console-network-capture.md)
- ASD-019: [Cookies + web storage read](devtools-parity/cookies-storage.md)
- ASD-020: [Performance timing + Lighthouse gap](devtools-parity/performance-timing.md)
- ASD-021: [Navigation + multi-tab management](devtools-parity/navigation-multi-tab.md)
- ASD-026: [Console log capture](devtools-parity/console-log-capture.md)

### RECOVERY AND FAILURE

- ASD-014: [Missing binary](recovery-and-failure/missing-binary.md)
- ASD-015: [Dead MCP process **(DESTRUCTIVE)**](recovery-and-failure/dead-mcp-process.md)
