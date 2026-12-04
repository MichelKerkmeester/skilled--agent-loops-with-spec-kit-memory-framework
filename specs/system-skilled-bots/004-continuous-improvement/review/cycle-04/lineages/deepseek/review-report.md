# Deep Review Report - system-skilled-bots CLI UX

- Run: `fanout-deepseek-1796352779668-mi7o2a` (generation 1, lineageMode `new`), fan-out lineage `deepseek`
- Spec folder: `specs/system-skilled-bots/004-continuous-improvement`
- Candidate folder: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-04/lineages/deepseek/`
- Iterations: 2 of 2 | Stop reason: `maxIterationsReached`
- Review target: the bots CLI (`.skilled/bin/bots.cjs`) and the runtime text it prints, plus the first-run and guided setup flow (`runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `secrets.ts`, `channel-setup.ts`)

## 1. Executive Summary

- **Overall verdict: FAIL**
- **hasAdvisories: false** (the verdict is FAIL, so the advisory flag does not apply)
- **Active findings: P0 = 0, P1 = 1, P2 = 9** — these are the counts the verdict used, read from `deep-review-findings-registry.json` after the adversarial self-check and the post-adjudication reducer pass.
- **Why FAIL with no P0:** the required coverage gate failed at the terminal stop (`failedRequiredGateIds: ["coverage"]`, reason `traceability-incomplete`), because the core `spec_code` protocol is `partial`: the review verified every documented CLI form and found nine places where the printed text or the exit code disagrees with the parser, the runtime or the governing route contract. The two other required gates passed (`evidence`: all findings cited; `scope`: all findings inside the pre-bound scope).
- **Self-check outcomes:** one active P0/P1 finding was re-checked by the Referee. `R1-P1-001` (the commit-trigger step naming a read-only route as the hook installer) was re-read against `.skilled/commands/doctor/git.md:89` and `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837`, confirmed at **P1**, not disproved, and no downgrade was recorded. Nothing was called a false positive.
- **Review scope:** 5 pre-bound files (`review-scope-files.txt`): `.skilled/bin/bots.cjs`, and the four runtime libs behind the setup and vault text. The contradicting surfaces read as evidence were `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts`, `state-root.ts`, `switches.ts`, `run-context.ts`, the doctor git route and its setup battery, and `.skilled/scripts/install-git-hooks.sh`.
- **Operator review focus (verbatim):** "Operator-facing CLI UX defects in .skilled/bin/bots.cjs and the runtime lib text it prints. Look for: unclear or inconsistent wording between verbs; a refusal or error that does not say what to do next; a verb or subcommand with no --help or a help line that disagrees with what the parser accepts; inconsistent flag names for the same idea; wrong or inconsistent exit codes (usage error vs refusal vs failure); and setup or first-run steps that dead-end or name a command that does not exist. Already known, do not report: the keychain refusal says 1984 bytes; the ui-not-built and ui-unavailable lines omit --locked. The terminal app crate (.skilled/crates/**) is out of scope. Report only defects tied to a file and line plus the evidence (the parser line, the help line, or the command run). No style preferences."

## 2. Planning Trigger

`/speckit:plan` **is required**: the run carries one active P1 and nine active P2 findings, and the coverage gate failed at the stop.

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    { "id": "R1-P1-001", "severity": "P1", "file": ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837", "findingClass": "behavior-contract", "title": "The first-run commit-trigger step names /doctor:git setup as the post-commit hook installer, and that route installs nothing" },
    { "id": "R1-P2-001", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:816", "findingClass": "check-coverage", "title": "bots setup --check reports the commit-trigger step done without looking at the hook" },
    { "id": "R1-P2-002", "severity": "P2", "file": ".skilled/bin/bots.cjs:906", "findingClass": "refusal-clarity", "title": "The --expires refusal collapses three causes into a bare grant-expiry-required, and the over-cap refusal names no cap" },
    { "id": "R1-P2-003", "severity": "P2", "file": ".skilled/bin/bots.cjs:1373", "findingClass": "exit-code-drift", "title": "A well-formed id that names nothing exits 2, 4 and 0 across remember, grants and secret" },
    { "id": "R1-P2-004", "severity": "P2", "file": ".skilled/bin/bots.cjs:640", "findingClass": "flag-contract-drift", "title": "--port has two ranges on the two verbs that start an intake listener, and only one is documented" },
    { "id": "R1-P2-005", "severity": "P2", "file": ".skilled/bin/bots.cjs:250", "findingClass": "validation-order", "title": "channel setup|link --secret accepts a name the vault refuses, so the value is typed before the name is rejected" },
    { "id": "R2-P2-001", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1054", "findingClass": "validation-class", "title": "A bad --hostname is a failed step named hostname at exit 1, a refusal at exit 4 and a usage error at exit 2" },
    { "id": "R2-P2-002", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1018", "findingClass": "diagnostic-loss", "title": "bots setup --check reports a pending channel with no detail while the channel check names the failing step" },
    { "id": "R2-P2-003", "severity": "P2", "file": ".skilled/bin/bots.cjs:2363", "findingClass": "message-composition", "title": "The setup waiting line is composed three times, so a channel wait ends on a line that names no cause" },
    { "id": "R2-P2-004", "severity": "P2", "file": ".skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:239", "findingClass": "secret-exposure", "title": "The keychain program is resolved from PATH and receives the stored value on stdin with no check it is the platform's own" }
  ],
  "remediationWorkstreams": [
    { "id": "W1", "priority": 1, "findingIds": ["R1-P1-001"], "summary": "Make the commit-trigger step install, or correctly name, the post-commit hook" },
    { "id": "W2", "priority": 2, "findingIds": ["R1-P2-002", "R1-P2-003", "R1-P2-004", "R1-P2-005", "R2-P2-001"], "summary": "Make one cause print one line at one code across verbs" },
    { "id": "W3", "priority": 3, "findingIds": ["R1-P2-001", "R2-P2-002", "R2-P2-003"], "summary": "Make the setup checks and the waiting line name the step and its remedy" },
    { "id": "W4", "priority": 4, "findingIds": ["R2-P2-004"], "summary": "Pin or verify the keychain program before it receives a value" }
  ],
  "specSeed": [
    "The bots CLI text contract: one exit code per cause, one rendering of a refusal, one range per flag, and a stated range wherever a flag has one.",
    "The setup flow contract: a setup step that enables a capability names the command that installs it, and its check reads that capability's own surface.",
    "The waiting-line contract: every setup wait names the step that waited and the command that resumes it."
  ],
  "planSeed": [
    "Change the commit-trigger step to print or run `.skilled/scripts/install-git-hooks.sh`, and make its check read the hook surface.",
    "Give `--expires` a parse-time 1-24 check with a line that names the flag and the range, and give the over-cap refusal the cap.",
    "Pick one exit code for a well-formed id that names nothing and apply it to remember, grants and secret.",
    "Give `intake listen --port` the same 1024-65535 range as the installed intake, or state why the two differ.",
    "Validate `--secret` against the vault grammar in the channel parser, before any prompt.",
    "Refuse a bad `--hostname` at exit 2 in the parser, and stop naming `hostname` as a setup step.",
    "Carry the channel check's failing-step detail into the first-run row.",
    "Compose the waiting line once, from the step's own record entry.",
    "Prefer the platform keychain path (or verify the resolved program) before piping a value to it."
  ],
  "findingClasses": [
    "behavior-contract",
    "check-coverage",
    "refusal-clarity",
    "exit-code-drift",
    "flag-contract-drift",
    "validation-order",
    "validation-class",
    "diagnostic-loss",
    "message-composition",
    "secret-exposure"
  ],
  "affectedSurfacesSeed": [
    ".skilled/bin/bots.cjs",
    ".skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/secrets.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts",
    ".skilled/skills/system-skilled-bots/INSTALL-GUIDE.md",
    ".skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md",
    ".skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

| ID | Sev | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | Finding class | Scope proof | Affected surface hints |
|----|-----|-------|-----------|-----------|----------|--------|--------------------|-------------|---------------|-------------|------------------------|
| R1-P1-001 | P1 | The commit-trigger step names `/doctor:git setup` as the post-commit hook installer, and that route installs nothing | correctness | `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:837` | `doctor/git.md:89` (read-only pass, nothing written), `doctor-git-setup.yaml:28` ("MUST NOT install hooks"), `git-setup-check.cjs:420` (prints `install-git-hooks.sh` as repair), `install-git-hooks.sh:13` (the installer) | A git-hook bot is never queued after a successful setup; `gitHookTrigger` claims the feature is on | Print or run the installer; or name `/doctor:git setup` only as the diagnostic, with the repair command | active | behavior-contract | printed line in scope; route contract and installer are contradicting evidence | first-run-setup.ts, INSTALL-GUIDE.md, setup-steps.ts |
| R1-P2-001 | P2 | `bots setup --check` reports the commit-trigger step done without looking at the hook | traceability | `first-run-setup.ts:816` | check body 813-818 reads only `gitHookTrigger`; hook surface `install-git-hooks.sh:5`, `git-setup-check.cjs:420` | The setup report can say done while commits queue nothing | Read the hook surface (or the installer's status form) in the check | active | check-coverage | check body in scope; hook surface is contradicting evidence | first-run-setup.ts, setup-steps.ts, doctor/bots.md |
| R1-P2-002 | P2 | The `--expires` refusal collapses three causes into a bare `grant-expiry-required`; the over-cap refusal names no cap | correctness | `.skilled/bin/bots.cjs:906` | `bots.cjs:347` (no numeric validation), `bots.cjs:82` (documented 1-24), `answer.ts:345-346` (both reasons, no detail); observed exit 4 for missing, `0`, `abc`, and `25` | The line reads "you did not pass --expires" even when you did, and names no remedy | Validate 1-24 in `checkActorOptions`; give both refusals the flag, the range and the next step | active | refusal-clarity | forwarding line in scope; runtime reasons are evidence | bots.cjs, run-queue-and-answer.md |
| R1-P2-003 | P2 | A well-formed id that names nothing exits 2, 4 and 0 across `remember`, `grants` and `secret` | traceability | `.skilled/bin/bots.cjs:1373` | observed: `remember --forget deadbeef` → 2; `grants revoke mybot.pay` → 4; `secret forget nope` → 0; `bots.cjs:177` (the exit table) | A script cannot classify not-found once across the CLI | Pick one code for not-found and apply it in all three verbs | active | exit-code-drift | three return sites in scope; grant reasons are evidence | bots.cjs, run-queue-and-answer.md |
| R1-P2-004 | P2 | `--port` has two ranges on the two verbs that start an intake listener, and only one is documented | traceability | `.skilled/bin/bots.cjs:640` | `bots.cjs:601` (1024-65535), `bots.cjs:212` (`INTAKE_PORT_MIN`), `bots.cjs:118-121` (help states the range for install only); parser observed accepting `--port 80` for `intake listen` | A listener can be started on a port the installed job refuses, with no usage refusal | Share the range and state it on both help lines | active | flag-contract-drift | both parsers and both help lines in scope | bots.cjs, messaging-channels.md |
| R1-P2-005 | P2 | `channel setup\|link --secret` accepts a name the vault refuses, so the value is typed before the name is rejected | correctness | `.skilled/bin/bots.cjs:250` | `bots.cjs:505-516` (no grammar check), `channel-setup.ts:269-277` (prompt then store), `bots.cjs:2459-2462` (secret verb checks first, exit 2), `secrets.ts:150-160` (the grammar) | The operator pastes a real token, then loses it to a name typo; exit 1 versus 2 for the same name | Check the name in the channel parser, before any prompt | active | validation-order | option table and sub-parser in scope; grammar is evidence | bots.cjs, channel-setup.ts, secrets.ts |
| R2-P2-001 | P2 | A bad `--hostname` is a failed step named `hostname` at exit 1, a refusal at exit 4 and a usage error at exit 2 | correctness | `channel-setup.ts:1054` | `channel-setup.ts:1026-1035` (the refusal), `:1051-1055` (returned as a failed step), `:1096-1097` (`--check` returns it), `bots.cjs:516` (bad `--tunnel` is exit 2), `bots.cjs:2134`, `bots.cjs:2337` (the prints) | Three outcomes for one class of bad flag value; a "hostname step" no table lists | Refuse it in the parser at exit 2, or make `--check` answer at the same code | active | validation-class | refusal and both consumers in scope | channel-setup.ts, bots.cjs, INSTALL-GUIDE.md |
| R2-P2-002 | P2 | `bots setup --check` reports a pending channel with no detail while the channel check names the failing step | traceability | `first-run-setup.ts:1018` | `first-run-setup.ts:1015-1018` (detail discarded), `channel-setup.ts:1105-1118` (the rows with details), `bots.cjs:2337`, `bots.cjs:2134` | The one report an operator runs to decide what to do next says only "missing" | Carry the channel check's failing-step detail into the row | active | diagnostic-loss | reduction in scope; discarded rows in scope | first-run-setup.ts, channel-setup.ts, doctor/bots.md |
| R2-P2-003 | P2 | The setup waiting line is composed three times, so a channel wait ends on a line that names no cause | maintainability | `.skilled/bin/bots.cjs:2363` | `channel-setup.ts:766`, `:227`, `:447` (generic `setup-waiting`), `first-run-setup.ts:1026` (re-wrap), `bots.cjs:2160-2166`, `:2357-2363` (the prints) | The exit-5 line a log keeps names neither the waiting step nor the next action | Compose once from the record entry; name the step and the resume command | active | message-composition | three composers in scope | bots.cjs, first-run-setup.ts, channel-setup.ts |
| R2-P2-004 | P2 | The keychain program is resolved from `PATH` and receives the stored value on stdin with no check it is the platform's own | security | `secrets.ts:239` | `secrets.ts:239-250` (PATH walk), `:257-270` (`resolveProgram`), `:696-712` (value on stdin), `bots.cjs:2476-2478` (the CLI passes `process.env`), `bots.cjs:2408` (the stated reason) | A `PATH` entry earlier than the system bin receives every stored value in hex | Prefer the system path, or verify the resolved program before writing | active | secret-exposure | lookup and write path in scope; CLI environment is evidence | secrets.ts, bots.cjs, channel-setup.ts |

## 4. Remediation Workstreams

**W1 (P0/P1 first): make the commit trigger true.** `R1-P1-001` — the setup step either runs the installer or names it; the message must not claim a read-only route installs a hook. Any fix here should also settle `R1-P2-001` in the same change, because the check that cannot see the hook is what makes the wrong message survivable.

**W2: one cause, one line, one code.** `R1-P2-002` (expiry), `R1-P2-003` (not-found), `R1-P2-004` (port range), `R1-P2-005` (secret name), `R2-P2-001` (hostname). These share a root: a value is validated in one layer and reported in another, so the cause and the line drift apart. The fix is a small parse-time validation pass and one refusal shape.

**W3: the setup report and the waiting line.** `R2-P2-002` and `R2-P2-003` both drop the step name from what the operator keeps; `R1-P2-001` is the same loss on the check side.

**P2 advisories not in a workstream:** none; every P2 is assigned to W2, W3 or W4.

**W4 (security hardening): the keychain lookup.** `R2-P2-004` — prefer the platform path or verify the program before it receives a value. This is hardening rather than an open exploit: nothing outside the operator's own shell can set `PATH`.

## 5. Spec Seed

- State one exit code per cause in the CLI's own contract, and make the banner's exit table the authority every verb is checked against.
- State that a setup step which enables a capability names the command that installs it, and that its check reads that capability's surface.
- State that a flag with a range carries the same range in every verb that accepts it, and states it in help.
- State that a value checked by the vault is checked before the operator is asked to supply its secret.
- State that a setup wait names the step that waited and the command that resumes it.

## 6. Plan Seed

- Commit-trigger: change the printed line (or the behavior) so the hook is actually installed; extend the check to read the hook surface.
- Expiry: parse-time 1-24 validation with a refusal that names `--expires`, `1 to 24` and the resumption; give the over-cap line the cap.
- Not-found: choose one code (4 is the refusal family the docs already use for `grant-unknown`) and apply it to `memory-entry-unknown` and `secret ... was not held`.
- Port: share `INTAKE_PORT_MIN` with the `intake listen` parser and state the range on both help lines.
- Secret name: apply `SECRET_NAME_PATTERN` and `SECRET_NAME_MAX` in `parseChannel` for `link` and `setup`.
- Hostname: refuse in the parser at exit 2; remove `hostname` from the failed-step space.
- First-run channel row: pass the channel check's failing-step detail through.
- Waiting line: build it once, from the step's record entry.
- Keychain: prefer `/usr/bin/security` and the Secret Service binary, or verify ownership before writing.

## 7. Traceability Status

**Core protocols**

- `spec_code` — **partial**. Every documented verb form parses to the ids and options the references name (`.skilled/bin/bots.cjs:248-252`, `:601-640`); nine claims about that surface drift (the registry above). The drift is the finding set, so the protocol cannot be recorded `pass`.
- `checklist_evidence` — **notApplicable** (`applicable: false`). No `checklist.md` governs a CLI target; there is no checklist row to evidence.

**Overlay protocols**

- `skill_agent` — **pass**. The CLI loads its runtime under the owning `system-skilled-bots` skill, and every id the setup text names (`drain`, `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`) exists in that skill's mode packets (`.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:935-1005`).
- `agent_cross_runtime` — **notApplicable** (`applicable: false`). The CLI has no canonical-agent mirror; runtime mirrors were treated as read-only packaging surfaces and none was read as a source of truth.
- `feature_catalog_code` — **partial**. The catalog's exit-code and step rows match the code (`.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:70`); its commit-trigger row repeats the wrong installer belief, and its "ends by naming the next commands" claim holds on the done path only.
- `playbook_capability` — **notApplicable** (`applicable: false`). The playbook names CLI capability flows, not the CLI's own refusal text or exit codes.

**AC_COVERAGE** — **exempt**: the review target is a CLI surface, not a Level 2+ spec folder with `acceptance-criteria.md`.

## 8. Deferred Items

- **The `gitHookTrigger` mechanism on a machine with no git hooks at all.** The review verified the message and the check, not the hook's behavior under a bare `core.hooksPath`; a follow-up review over `.skilled/scripts/git-hooks/**` would close that.
- **The remaining setup steps' text under a real terminal.** `cargo`/brew offers and the screen build were read, not exercised; a run with a terminal would confirm the yes prompts read as the code composes them.
- **The `PATH` hardening beyond the keychain lookup.** The setup verbs also spawn `brew`, `cargo`, `cloudflared` and `signal-cli` from `PATH`; that is ordinary tool discovery, not a value-bearing spawn, so it is out of this review's scope.

**Dimension Expansion Map**

- Saturated directions: none (a two-iteration run; no pivot ran, because `convergenceMode` is `default`).
- Completed pivots: 0 | Failed pivots: 0 | Audited overrides: 0.
- Remaining frontier: none recorded.
- Selected review directions: CLI parser and exit codes (iteration 1), setup and vault text (iteration 2).

## 9. Search Ledger

- `searchCoverage`: `{ requiredBugClasses: [], covered: [], ruledOut: [], deferred: [], blocked: [], graphCoverageMode: "graph" }` — this review's bug classes were named by the operator focus rather than discovered by search, so no required-bug-class ledger rows exist.
- `candidateCoverage`: every finding names a candidate class in the iteration rows (parser/help, refusal, exit code, validation order, diagnostic loss, message composition, secret exposure).
- `searchDebt`: none. `hasSearchDebt: false`.
- `ruledOutCandidates`: nine directions, listed in `## 10. Audit Appendix` and in each iteration's `Ruled Out` section.
- `cleanSearchProof`: the five clean surfaces in iteration 2 (no value in argv or stdout, 0600 file store, set-then-read-back ordering, temp sweep under the lock, no write outside the checkout) are cited file and line in that narrative.

*No search-depth state captured (legacy v1 record)* applies to the machine-owned `searchCoverage` block only; the narrative above is this lineage's ledger.

## 10. Audit Appendix

**Convergence summary**

| Iteration | Dimensions | New findings | P0/P1/P2 | Ratio | Decision |
|-----------|-----------|--------------|----------|-------|----------|
| 1 | correctness, traceability | 6 | 0 / 1 / 5 | 1.00 | CONTINUE (`noStopCandidate`) |
| 2 | security, maintainability | 4 | 0 / 0 / 4 | 1.00 | STOP at cap (`maxIterationsReached`) |

The weighted vote never formed a candidate: iteration 2 still produced four new findings, and the run's cap is 2. `stopPolicy: convergence` was reached through the cap, which the workflow checks before every veto.

**Coverage summary** — 4 of 4 configured dimensions covered (`correctness`, `traceability`, `security`, `maintainability`); 5 of 5 pre-bound files reviewed; 10 active findings; 0 resolved.

**Terminal gates** — `evidence: pass` (`all-findings-cited`), `scope: pass` (`all-findings-in-scope`), `coverage: fail` (`traceability-incomplete`). Recorded through the append gateway as `deep_review.terminal_gates_recorded` for `iteration-2`.

**Ruled-out claims** (nine): a secret value in an argv or a spawned environment; a traversal through a secret or channel name; a setup step that writes outside the checkout; a check a run could pass by lying; a setup command that does not exist; a help line offering a flag the parser rejects; a wrong recursion-guard code; a report/help line that offers a flag the parser rejects in the reverse direction; and the iteration-1 variant of the secret-in-argv direction. Each is recorded in the iteration that ruled it out with its evidence.

**Sources reviewed** — 5 pre-bound files read end to end across both iterations; 12 evidence files read as the contradiction for a finding or a ruled-out direction; 6 commands run against the CLI or its exported parser on this host (three unknown-id verbs, four parse probes, `bots help`), each read-only and with the child marker cleared where it would have masked the code under test.

**Cross-reference appendix — Core Protocols**

- Spec vs code: every documented form parses; nine claims drift (findings above).
- Checklist vs evidence: not applicable (no checklist).

**Cross-reference appendix — Overlay Protocols**

- SKILL.md vs agent: pass (runtime modules and ids match the owning packets).
- Agent cross-runtime: not applicable (no mirror).
- Feature catalog vs code: partial (the commit-trigger row and the waiting-path claim).
- Playbook vs support: not applicable (no page covers the CLI text).

**Process record**

- `phase_save` (continuity) was **not** run: the dispatch forbids `generate-context.js` and any write outside the lineage directory. The lineage's continuity lives in its own packet (report, strategy, registry, state log), and the parent cycle's continuity is refreshed by the root run.
- No packet lock was acquired or released by this lineage; the fan-out runner owns the lineage's `locks-and-fencing-v1` fencing, so `step_release_lock` had nothing it owns to release.
- The `deep_review.graph_convergence_evaluated` row was not appended in either iteration: its `convergence-signals` schema requires a novelty ratio this loop does not compute, and inventing one would be worse than its absence. The decisions are recorded in each iteration record and in this report.
