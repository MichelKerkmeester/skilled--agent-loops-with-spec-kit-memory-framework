# Review Iteration 001 — glm lineage

Dispatcher: /deep:review fan-out lineage glm, session fanout-glm-1796352779668-mi7o2a, executor cli-pi (glm-5.3-flash), max 2 iterations, convergence threshold 0.1, stop policy convergence.

## Dimension

correctness — logic, state transitions, exit-code mapping, refusal behavior against observable intent. Operator review focus (how this iteration addressed it): every finding below is an operator-facing CLI UX defect in exactly the classes the focus names — inconsistent exit codes for the same idea (finding 1), a refusal that does not say what to do next or names a command that cannot work (findings 2, 4, 5), and an empty read that breaks the CLI's own teaching-line convention (finding 3). Help/parse agreement was checked verb by verb against VERB_SPECS and the USAGE lines; the agreement findings are recorded under Ruled Out.

## Files Reviewed

- .skilled/bin/bots.cjs (full read; parse table 185–294, refusals 300–545, verb bodies 813–3532)
- .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts (full read)
- .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts (full read)
- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts (full read)
- .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts (full read)

Context evidence (read-only, not findings targets): runtime/lib/run-context.ts EXIT_CODES (39–46) and setup-steps.ts SETUP_EXIT (90) confirm the exit-code table the usage line claims.

## Findings by Severity

### P0 Findings

None.

### P1 Findings

1. **Not-found drop requests exit three different ways across the three drop verbs** -- .skilled/bin/bots.cjs:1372-1375 -- `bots remember --forget <entry-id>` maps the runtime's `memory-entry-unknown` refusal to exit 2, the code the usage table (bots.cjs:177) reserves for a malformed command, although the id was already validated as well-formed by the parser (bots.cjs:375). The same not-found shape exits 4 (`EXIT_CODES.refused`) on `bots grants revoke <grant-id>` (bots.cjs:940-944) and exits 0 with the line "was not held" on `bots secret forget <name>` (bots.cjs:2518-2529). One idea, three exits; the usage line's own taxonomy (2 usage, 4 refused before dispatch) cannot describe all three, so a script keying on exit codes gets a different answer per verb for the same situation.
Finding class: correctness — exit-code contract (usage vs refusal) violated by one verb of a three-verb family.
Scope proof: all three call sites are inside the declared review target (.skilled/bin/bots.cjs); the exit codes they return are the runtime's documented table (run-context.ts:39-46), read as context evidence only.
Affected surface hints: bots CLI exit codes; operator scripts keying on exit status; the usage text's exit-code line.
Case: `bots remember --forget deadbeef` where no entry `deadbeef` exists — the id passes the parser's hex check (bots.cjs:375), the request is well-formed, yet the run exits 2 (usage) where `bots grants revoke 00000000-unknown` exits 4 and `bots secret forget no-such-name` exits 0.

```json
{"claim":"`bots remember --forget <well-formed-unknown-id>` exits 2 (usage) while `bots grants revoke <unknown>` exits 4 and `bots secret forget <unknown>` exits 0, so the not-found case of one drop idea maps to three different exit codes","evidenceRefs":[".skilled/bin/bots.cjs:1372-1375",".skilled/bin/bots.cjs:940-944",".skilled/bin/bots.cjs:2518-2529",".skilled/bin/bots.cjs:177",".skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-46",".skilled/bin/bots.cjs:375"],"counterevidenceSought":"a deliberate convention that remember treats an unknown entry id as a usage error while the other two verbs treat it as a refusal or a no-op; none found in the usage text (bots.cjs:177) or the verb help lines (bots.cjs:101-104)","alternativeExplanation":"memory-entry-unknown could be classified as shape-invalid because the id grammar is checked at parse time — but the grammar check passed, so the request shape was valid and only existence failed, which the other two verbs classify as refused (4) or idempotently absent (0)","finalSeverity":"P1","confidence":"high","downgradeTrigger":"if the usage line or the remember help documents exit 2 for an unknown entry id as intended, this becomes a P2 documentation/consistency note"}
```

### P2 Findings

2. **The bot-child refusal for ten verbs prints a bare reason with no verb name and no guidance** -- .skilled/bin/bots.cjs:3357-3360 -- `CHILD_REFUSED_VERBS` (answer, enable, skill, run, disable, pause, resume, enqueue, drain, schedule) print exactly `bots: child-write-refused` (bots.cjs:3358-3359), while every other child refusal names its verb and meaning: remember (bots.cjs:3338-3341), chat (bots.cjs:3345-3348), status (bots.cjs:3351-3354), secret (bots.cjs:3362-3366), channel (bots.cjs:2191-2194), setup (bots.cjs:1892-1897), intake (bots.cjs:1946-1950), grants (bots.cjs:1962-1966), workflow (bots.cjs:1978-1983). A reader of a bot run's log sees the bare line and cannot tell which verb was refused or that rerunning outside a bot run is the way forward.
Finding class: maintainability/clarity — inconsistent refusal wording between verbs for one refusal class.
Scope proof: bots.cjs only; the ten-verb list and the sibling messages are all in the target file.
Affected surface hints: bot run logs; operator debugging of child refusals.
Case: a bot run invokes `bots answer <item> <text>`; the log shows `bots: child-write-refused` with no verb and no next step, where the same run invoking `bots remember x` shows `bots: child-write-refused: remember runs no write inside a bot run`.

3. **`bots channel roster list` on a fresh checkout prints a dead-end line that breaks the CLI's own empty-read convention** -- .skilled/bin/bots.cjs:1620-1624 -- every other empty read prints a teaching line that says what would fill it, from the shared EMPTY_TEACHING table (bots.cjs:213-222): grants (bots.cjs:966-969), channel list (bots.cjs:1513-1516), inbox (bots.cjs:2796-2799), runs (bots.cjs:2987-2989), routines (bots.cjs:3083-3087), status (bots.cjs:2903). The roster read prints only `bots: no roster` to stderr (bots.cjs:1623) and returns 0, although the usage line names the command that fills it (bots.cjs:112-116: `channel roster add <name> [--role owner]`, "the only way to write operators.json").
Finding class: clarity — an empty read that does not say what to do next, inconsistent with the file's own convention.
Scope proof: bots.cjs only.
Affected surface hints: channel onboarding; first `bots channel roster list` on a new state root.
Case: fresh checkout with no roster file; `bots channel roster list` prints `bots: no roster` and nothing else, while `bots grants list` under the same conditions prints `bots: no live grants` plus the line naming the answer command that creates one (bots.cjs:967-968, 221).

4. **`resolveSecret`'s invalid-name refusal advises a command that would itself refuse the same name** -- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:954 -- a name that fails `isSecretName` is routed to `unknownName` (secrets.ts:184-186), whose detail says `run bots secret set <name>`; but `bots secret set` validates the identical grammar before anything else (bots.cjs:2460-2463; secrets.ts:815) and refuses that name with `secret-name-invalid`, so the suggested next step cannot succeed for exactly the input class that reaches this branch.
Finding class: correctness of guidance text — the refusal's next-step advice names a command that cannot work.
Scope proof: secrets.ts is a declared scope file; the set-side grammar it contradicts sits in bots.cjs, cited as the parser line the focus asks for.
Affected surface hints: run-time secret resolution refusals surfaced in run output and delivery messages.
Case: a caller resolves secret name `MyKey` (uppercase, outside `SECRET_NAME_PATTERN`, secrets.ts:50); the refusal reads `secret-unknown: MyKey is not stored, run bots secret set MyKey`, and running that command answers `bots: secret-name-invalid: MyKey`.

5. **Channel setup's roster step fails with `no operator name resolved` and no next step** -- .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:414 -- when no actor resolves the step fails with detail `no operator name resolved`; it does not name the recovery the CLI itself documents, running setup with `--as <name>` (bots.cjs:2096-2104 resolves the operator from that flag first). The failure detail is what a rerun's `setup-step-failed: roster: no operator name resolved` line shows.
Finding class: clarity — a setup refusal that does not say what to do next.
Scope proof: channel-setup.ts is a declared scope file; the `--as` recovery is cited from bots.cjs as the parser/option line.
Affected surface hints: `bots channel setup <channel>` on a host where the actor cannot resolve.
Case: `bots channel setup telegram` where `resolveActor({ as: null })` refuses (no OS user name available); the run stops with `setup-step-failed: roster: no operator name resolved`, and nothing on the line says `--as <name>` would have carried the run.

## Traceability Checks

None run this iteration. The core protocols (`spec_code`, `checklist_evidence`) are reserved for the last iteration under the cap, per the loop's dimension rule: this lineage's second and final iteration runs the traceability dimension and records both core protocols with file:line evidence.

## Integration Evidence

None. This iteration reviewed only the declared CLI surface and its runtime lib text; no command, workflow, skill, MCP/code tool, caller agent or mirror surface was relied on for a finding.

## Edge Cases

- `bots secret forget <unknown-name>` exiting 0 could be defended as deliberate idempotence ("was not held" is honest); the finding targets the three-way disagreement, not the idempotent choice alone. Adjudicated as one P1 because the disagreement, not any single code, is what a script cannot handle.
- `emptyValue` (secrets.ts:158-161) and the CLI's own `secret-empty` refusal (bots.cjs:2642) both cover the empty value; the CLI's normalize runs first, so the runtime copy is belt-and-braces, not a defect.
- The verify-token line (channel-setup.ts:301) prints a stored value once; the module header (channel-setup.ts:9-12) states this is Meta's panel requirement and the exception is documented at the line itself — treated as claimed-and-documented behavior, not a leak finding (a deeper security-dimension pass would still be the place to challenge it).

## Confirmed-Clean Surfaces

- Help/parse agreement: every verb and subverb in the USAGE text (bots.cjs:34-183) was checked against VERB_SPECS, FLAG_OPTIONS and the per-verb checks (bots.cjs:237-262, 583-674): no verb lacks coverage, no flag accepted by a verb is missing from its help line, and no help-documented flag is refused by the parser. Two near-misses checked and found correct: `--schedule-index` is accepted only from the installed schedule (bots.cjs:3367-3369) and the help says so (bots.cjs:40-41); `schedule preview drain` is refused with a reason that names the fact (bots.cjs:2717-2719).
- Exit-code documentation: the usage line's six codes (bots.cjs:177) match `EXIT_CODES` (run-context.ts:39-46) and `SETUP_EXIT` (setup-steps.ts:90: needsTty=4, waiting=5) for every mapping found in the verb bodies.
- Next-step quality of the setup path: the tunnel refusals (channel-setup.ts:574-583), the probe failures (channel-setup.ts:840-857), `secret-unknown` for a valid name (secrets.ts:184-186), and the first-run completion block (first-run-setup.ts:1085-1090) all name the exact command to run next; the two dead ends found are findings 3 and 5.
- The `/doctor:git setup` command named by the commit-trigger step (first-run-setup.ts:837) exists in this repository (`.skilled/commands/doctor/git.md`, target `setup`), so the step does not name a command that does not exist.

## Ruled Out

- `inbox --with` naming, `answer --scope/--expires` coupling, `schedule install --port/--team` restrictions, `channel setup --tunnel/--hostname` gating, `secret set --store` values, `remember --list/--forget` mutual exclusion: each help line matches its parser check (bots.cjs:383-394, 341-347, 600-603, 506-521, 541-543, 369-376). No help/parse disagreement found.
- Port validation difference between `schedule install intake:<provider>` (1024–65535, bots.cjs:600-601) and `intake listen` (1–65535, bots.cjs:639-641): intentional privilege difference, both messages state their own range. Not a defect.
- Machine-reason prefixes on some refusals (`intake-port-invalid`, `grant-scope-unsupported`, `secret-name-invalid`) versus plain prose on others: the prefixed ones are the reasons `--json` consumers classify (bots.cjs:796-802); the split is a documented convention, not drift. Not reported as style.
- The channel-offer answer grammar (`yes, no or later`, channel-setup.ts:1021) versus the typed-yes confirm (`Type yes to run them`, bots.cjs:1997-2002): each prompt states its own accepted answers at the point of ask. Not reported.
- `bot-id-invalid` detail without the id grammar (first-run-setup.ts:654): the menu above the prompt shows the valid names and the pattern is the gallery loader's shared rule. Terse but not a dead end; ruled out as style.

## Next Focus

- dimension: traceability
- focus area: run the two core traceability protocols (`spec_code`, `checklist_evidence`) against the packet docs for this review target, and re-verify the five findings' file:line anchors under the Hunter/Skeptic/Referee pass the synthesis reads
- reason: this is the last iteration under the cap and the registry holds these core protocols unfinished; the operator review focus stays covered by re-checking the findings' parser/help/command evidence
- rotation status: correctness completed this iteration; security and maintainability remain uncovered under the two-iteration cap and are named as follow-up work for the merge
- blocked/productive carry-forward: none blocked; the P1 exit-code finding and the four P2 wording findings carry to synthesis as active
- required evidence: file:line for each protocol result, per the traceability contract

## Verdict

Findings active after this iteration: 1 × P1, 4 × P2, 0 × P0. No active P0 exists; an active P1 remains.

Review verdict: CONDITIONAL
