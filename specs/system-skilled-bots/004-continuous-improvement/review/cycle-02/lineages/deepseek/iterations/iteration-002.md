# Review Iteration 2

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 2 of 3, status `complete`
- Session: `fanout-deepseek-1796345003084-kjg7y1`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimension: **traceability** (D3)
- Focus coverage: this iteration addressed the operator focus through the traceability dimension. Every concrete cross-reference a reader uses to find behavior was checked against the file it names: the 124 `bots.cjs:NNN` citations and the `runtime/lib/*.ts:NNN` citations in `ARCHITECTURE.md`, the version-authority claim in `SKILL.md:16` against the frontmatter, `changelog/` and the metadata files, the mode table's packet and command pointers against `mode-registry.json` and `.skilled/commands/bots/`, the tie-break order in `README.md:62` against `hub-router.json`, and every document link in the eleven scope files resolved from its own directory. The focus's five code changes were re-checked on the traceability axis: the enqueue source refusal is now documented in `USER-GUIDE.md:2394` and cross-referenced from the chain section at `:2619`; changes 2 to 5 carry no doc claim to trace (recorded in iteration 1).
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:20-120` — the CLI chapter: verb count, handler column, main's bars and the load-on-demand paragraph
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:160-310` — the module table and its `runtime/lib/*.ts:NNN` citations
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:420-450,570-590,680-800` — the drain path, the state-table, the safety chapter and the child-refusal table
- `.skilled/skills/system-skilled-bots/SKILL.md:1-45,127-139` — frontmatter version, version-authority claim and the reference list
- `.skilled/skills/system-skilled-bots/README.md:1-100` — frontmatter version, mode table, navigation table and changelog table
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:35-113` — the verb table, the exit-code section and the `--json` contract sentence
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:1-110` — the channel surface and its cross-references
- `.skilled/bin/bots.cjs:230-270,680-760,820-900,1880-1900,2820-3000,3260-3420` — every cited line and its containing function
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:1-60,110-180,220-240,340-430` — the cited drain lines
- `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:40-60,405-425` — the cited queue lines
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1900-1980` — the cited scheduled-drain lines
- `.skilled/skills/system-skilled-bots/mode-registry.json` — `modes[]`, packet and command fields
- `.skilled/skills/system-skilled-bots/hub-router.json` — `routerPolicy.tieBreak`
- `.skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md` — the only release entry
- `.skilled/skills/system-skilled-bots/description.json`, `mode-registry.json` frontmatter versions

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **`ARCHITECTURE.md`'s per-verb handler column and its `main` citations point at lines that hold something else** -- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:76` -- The CLI chapter maps each verb to the line that implements it, and the column is stale throughout while the surrounding prose and the `runtime/lib/*.ts` citations beside it are correct. The `bots status` row cites `.skilled/bin/bots.cjs:2830`, which is a `stdout` stub object (`.skilled/bin/bots.cjs:2830`), while `statusVerb` is declared at 2854; `bots drain` cites `:846`, a `printEnqueued('', result)` call inside `enqueueVerb` (`.skilled/bin/bots.cjs:846`), while `drainVerb` starts at 850; `bots runs` cites `:2931` and `bots routines` cites `:2975`, both of which are `return rt.runner.EXIT_CODES.refused;` lines (`runsVerb` is at 2955, `routinesVerb` at 2999); `bots activity` cites `:2887`, a bare `return 0;` (`activityVerb` is at 2911); `bots run` cites `:3394`, a comment about launchd's PATH (the run branch starts at 3413). The prose sentences carry the same drift: "`main` runs four bars ... (`.skilled/bin/bots.cjs:3263`)" lands on `return run.status;` while `main` is declared at 3287, and `setupBarRefusal` is cited at `:1888`, a JSDoc `@param` line, while the function is at 1892. The same chapter's `runtime/lib` citations resolve exactly (`request-drain.ts:343` is `drainQueue`, `request-queue.ts:415` is `claimRequest`, `installer.ts:1946` is `scheduledDrain`), so a reader cannot tell the stale anchors from the good ones.
    - Finding class: `stale-cross-reference`
    - Scope proof: the finding's doc lines are in scope and every contradicting line is quoted from the code file named by the doc itself; no other file is asserted about.
    - Affected surface hints: `ARCHITECTURE.md` sections on the CLI and the child-refusal table, `README.md:77` ("See where behavior lives and what a change touches"), and any follow-on change that starts from a cited line.
    - Case: an operator told to change how `bots status` builds its rows opens `.skilled/bin/bots.cjs:2830` and finds `stdout: { write: (text) => { stdout += text; return true; } }`, part of the screen refresh helper, instead of the status verb; four nearby citations are equally displaced, so the first hour of the change is spent re-finding the entry points.

2. **The hub `README.md` carries a version with no release entry behind it** -- `.skilled/skills/system-skilled-bots/README.md:8` -- The README frontmatter states `version: 1.0.18.0`, while the same file says "Releases live in `changelog/` with one file per release, named `v[version].md`" and lists a single release, `1.0.0.0` (`.skilled/skills/system-skilled-bots/README.md:90-94`). `changelog/` holds exactly one file, `v1.0.0.0.md`, and the two files `SKILL.md:16` calls "the hub metadata files" (`description.json`, `mode-registry.json`) both carry `1.0.0.0`.
    - Finding class: `broken-release-reference`
    - Scope proof: both quoted lines are in scope files, and the contradicting evidence is the directory listing of `changelog/` plus the two metadata versions that `SKILL.md:16` declares authoritative.
    - Affected surface hints: the hub `README.md`, `changelog/`, `SKILL.md:16` version authority, and the release note a reader looks for when a documented surface changes.
    - Case: a reader who sees `version: 1.0.18.0` in the README and wants to know what 1.0.18.0 changed opens `changelog/` and finds only `v1.0.0.0.md`, so the version that the hub README reports has no entry to read.

3. **The status packet's `--json` refusal shape is attributed to a `cli-json.md` the packet does not hold** -- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:101` -- The exit-code section says of the JSON refusal object: "Its shape is in the packet's `cli-json.md` contract." The status packet's `references/` holds `status-and-inbox.md` and `terminal-screen.md` only, and no `cli-json.md` exists anywhere under `system-skilled-bots/`; the only file of that name is `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`, a contract of a different spec packet.
    - Finding class: `unresolvable-cross-reference`
    - Scope proof: the quoted sentence is in a scope file; the contradiction is the directory listing of the packet the sentence names, which is read-only evidence and not modified.
    - Affected surface hints: the status packet's exit-code section, `bots status --json`, `bots activity --json`, `bots inbox --json`, and any reader or test that looks for the refusal envelope inside the packet.
    - Case: an author adding a new exit-4 refusal to `bots status` follows the packet's own pointer to learn the envelope's shape and cannot find `cli-json.md` in the packet, so the envelope is reconstructed from the four key names printed in the previous sentence rather than from the contract the doc cites.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:76`, `.skilled/skills/system-skilled-bots/README.md:8`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:101`, `.skilled/bin/bots.cjs:2854`.
  - Summary: the doc-to-code trace holds for every `runtime/lib` citation checked and for the verb count, the module count and the tie-break order; it fails for the CLI handler anchors, the README release pointer and one packet-internal contract reference, which are the three recorded findings.
- `skill_agent` (**overlay**) -- status `pass`, applicable: true, gateClass `soft`
  - Evidence: `.skilled/skills/system-skilled-bots/SKILL.md:26`, `.skilled/commands/doctor/bots.md:33`, `.skilled/commands/bots/create.md:15`.
  - Summary: every command the mode table names exists (`/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status`), `/doctor:bots` exists and runs the same `bot-check.cjs` the table and `bots workflow check` claim, and the create command names its packet explicitly.
- `checklist_evidence` (**core**) -- status `notApplicable`, applicable: false, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/SKILL.md:1`.
  - Summary: no packet checklist exists for a files target; recorded again as not applicable rather than as a pass.

## Integration Evidence

Checked and named because the findings route through them:

- `ARCHITECTURE.md` — the only skill file that maps behavior to a line, so its anchors are the integration surface between the docs and `.skilled/bin/bots.cjs`.
- `changelog/` — the release ledger the hub version claims to point at.
- `skilled-bot-status/references/status-and-inbox.md` — the status packet's contract file, which the status mode loads.
- `.skilled/skills/system-skilled-bots/mode-registry.json` — the packet and command each mode table row names.
- `.skilled/skills/system-skilled-bots/hub-router.json` — the tie-break order `README.md:62` restates.

## Edge Cases

- **Ambiguity: what counts as a stale anchor versus a deliberate pointer into a function body.** A citation like `.skilled/bin/bots.cjs:3303` points inside `main`, so landing within the function is correct. Chosen interpretation: an anchor is stale only when the symbol the sentence names is absent from the cited line and its immediate neighbourhood, and the symbol it does name is declared elsewhere. Every example in finding 1 meets that test.
- **Ambiguity: which version the README frontmatter tracks.** If `version` on a doc means the doc's own revision rather than the hub release, then `1.0.18.0` is not a release claim. The README's own sentence ties the two together ("Releases live in `changelog/` with one file per release, named `v[version].md`"), so the finding is recorded at P2 with that reading stated; it would be withdrawn if the repo documents doc-level versions that are independent of releases.
- **Line-anchor scan and its limits.** I extracted every `bots.cjs:NNN` citation in `ARCHITECTURE.md` (124), kept the 42 that sit beside a backticked identifier, and tested whether that identifier appears on the cited line or within two lines of it: 28 do not. Nine of those 28 were then read by hand and each confirmed to be genuinely displaced. The remaining 19 were not individually verified, so the count is reported as a scan result, not as a per-citation audit.
- **`runtime/lib` anchors are current.** `request-drain.ts:5,117,169,232,343,426`, `request-queue.ts:44,415`, `installer.ts:1063,1946,1959`, `conversation.ts:32,35,101`, `chain.ts:37` and `request-record.ts:39,42` were each read and each holds the symbol or sentence the doc cites. The drift in finding 1 is confined to the CLI file, so the two anchor families must not be treated alike.

## Confirmed-Clean Surfaces

- `ARCHITECTURE.md:76` — "The CLI has 24 verbs (`.skilled/bin/bots.cjs:237`)" is correct: `VERB_SPECS` starts at 237 and holds exactly 24 keys.
- `ARCHITECTURE.md:102` — "`loadRuntimeOnce` ... imports sixteen modules" matches the sixteen-entry destructure at `bots.cjs:711-728`, and the light-load claim matches `LIGHT_VERBS` plus `loadLight` (`bots.cjs:745-762`): three modules, four for `inbox`.
- `README.md:62` — the tie-break order "status, create, schedule, then run" matches `routerPolicy.tieBreak` in `hub-router.json`.
- `SKILL.md:16` — the hub file's `1.0.0.0` matches the only `changelog/` entry and both metadata files; the violated claim is the README's own release pointer, not this one.
- `SKILL.md:26-29` — all four packet folders and all four `/bots:*` commands exist, and each command names its packet.
- `SKILL.md:44` — `/doctor:bots` runs `bot-check.cjs` (`doctor/bots.md:33`), the same checker `bots workflow check` spawns (`bots.cjs:3110-3112`).
- Document links — every markdown link in the eleven scope files resolves from its own directory; the only unresolved paths are consumer-checkout paths (`BOT.md`, `bots/config.json`, `operators.json`) that no skill-relative resolution should find.

## Ruled Out

- **`status-and-inbox.md:44` claiming `bots status --rebuild` rebuilds the index first.** `statusVerb` calls `status.rebuildStatusIndex` before `statusReport` under `--rebuild` (`bots.cjs:2891,2897`). Claim holds.
- **`status-and-inbox.md:101` claiming every exit 4 under `--json` writes the object.** `writeRefusal` is used for the config refusal and for the index failure in `statusVerb` (`bots.cjs:2867,2874`), so the object form holds; only the file the sentence points at is wrong (finding 3).
- **`ARCHITECTURE.md:439` drain-path citations.** `request-drain.ts:343` is `drainQueue`, `:169` is `routeOutcome`, `:426` holds the chat-retry rule and `request-queue.ts:44` is `RETRY_BOUND = 3`. All four hold.
- **`SKILL.md:39` claiming `bots schedule uninstall` takes service and listener ids.** `labelFor` maps `listen:`, `intake:`, `daemon:` and `tunnel:` ids to their own labels (`installer.ts:189-199`), and `uninstallSchedule` routes through it. Claim holds.

## Next Focus

- Dimension: maintainability (D4), with a security pass over the documented trust boundaries
- Focus area: `INSTALL-GUIDE.md` and `ARCHITECTURE.md`'s install and state sections, the `--locked` build command the guide prints twice, the `messaging-channels.md` and `schedule-lifecycle.md` setup steps, and the security claims the docs make about the child-write bar, `--as` and secret redaction
- Reason: two dimensions remain for one iteration; the untraced files left are `INSTALL-GUIDE.md`, `bot-definition.md`, `messaging-channels.md` and `schedule-lifecycle.md`
- Rotation status: correctness and traceability reviewed; security and maintainability remain
- Blocked/productive carry-forward: productive -- resolving each citation from the doc's own directory found the packet-contract break, so the same method is applied to the install guide's next-command claims
- Required evidence: doc line plus the code line or file listing that contradicts it
- Recovery note: none

Review verdict: PASS
