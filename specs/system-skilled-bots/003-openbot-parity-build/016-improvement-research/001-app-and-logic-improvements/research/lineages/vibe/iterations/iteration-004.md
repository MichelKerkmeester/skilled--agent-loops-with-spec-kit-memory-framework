# Iteration 4: a machine-readable error envelope and an exit-code map for the bots CLI

## Focus
Frontier node F-2-007. The iteration asked what single machine-readable error envelope every `bots` verb should emit under `--json`, and which exit code each refusal reason should map to so a script can branch without parsing prose. Scope read: `.skilled/bin/bots.cjs`, `runner.ts`, plus web search on comparable CLI error contracts.

## Actions Taken
1. Read `REFUSAL_CAUSES` in `runner.ts` for the refusal taxonomy and the failure class each cause carries.
2. Counted the CLI's error write sites and the distinct reason prefixes they print.
3. Read the `--json` flag table and the documented exit-code line in `.skilled/bin/bots.cjs`.
4. Searched the web for comparable CLI error contracts and read the lark-cli error contract, the oclif command reference and one CLI issue that records the prose-only failure mode.

## Findings
1. The runtime already holds a 38-cause refusal taxonomy with a failure class, but the CLI never exposes it: `REFUSAL_CAUSES` maps each cause to a `reason` and a `class` of `author`, `operator`, `environment` or null, and the CLI prints only the `bots: <reason>: <detail>` prose line, so the class never reaches a caller. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:144]
2. There is no shared error constructor: `stderr.write` with a `bots: ` prefix appears at 67 call sites and the reason prefixes span 21 distinct names, and the shapes disagree — `child-write-refused` carries a detail at one site and is printed bare at another. [SOURCE: .skilled/bin/bots.cjs:1543] [SOURCE: .skilled/bin/bots.cjs:2076]
3. `--json` is a read-only flag: eight verbs accept it and every one is a read path, so a failing `--json` call still writes prose to stderr and nothing to stdout, and a caller cannot tell success from failure by parsing stdout alone. [SOURCE: .skilled/bin/bots.cjs:175] [SOURCE: .skilled/bin/bots.cjs:186]
4. Six exit codes cover 38 refusal causes, so a caller cannot distinguish `definition-drifted` from `secret-unknown` or `skill-too-large` without reading the prose, even though the runtime already knows which class each belongs to. [SOURCE: .skilled/bin/bots.cjs:130] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:144]
5. A comparable CLI derives its exit code from a category and emits one JSON object on stderr per process exit: lark-cli's error contract defines an RFC 7807-aligned typed taxonomy, renders typed errors to stderr as one JSON object per exit, and maps exit codes from `Category` only, with a deliberate bare silent-exit for predicate commands. [SOURCE: https://raw.githubusercontent.com/larksuite/cli/main/errs/ERROR_CONTRACT.md]
6. A CLI framework makes the error envelope a first-class option: oclif's `this.error(message, { code, exit, ref, suggestions })` plus `enableJsonFlag` routes both parse errors and thrown errors through `toErrorJson`, so a `--json` caller receives a structured error rather than prose. [SOURCE: https://oclif.io/docs/commands/]
7. The prose-only failure mode is documented in the wild: one CLI's issue records that `--json` was machine-readable only on success, that the reason went to stderr as a hard-wrapped message, and that exit 1 was shared by several distinct failures. [SOURCE: https://github.com/plx/quiet-choir/issues/49]
8. The `suggestions` field is the missing piece for the unknown-verb case: oclif's error options carry `suggestions`, which is exactly what `unknown verb: <verb>` lacks today. [SOURCE: https://oclif.io/docs/commands/] [SOURCE: .skilled/bin/bots.cjs:454]

## Ruled Out
- Inventing a new exit-code vocabulary: the runtime's existing `class` field already separates author, operator and environment faults, so the smallest change is to map the existing classes onto the existing codes rather than to add codes.
- Emitting the envelope on stdout for failures: the comparable contract keeps results on stdout and errors on stderr, which preserves the current read-path contract.

## Dead Ends
- Looking for an existing error-envelope helper in the CLI: no shared constructor exists, so the 67 sites would each have to move to one.

## Edge Cases
- Ambiguous input: none. The node named two files and both were readable.
- Contradictory evidence: none. The web sources agree that a typed envelope plus a category-derived exit code is the established shape.
- Missing dependencies: none. Web search returned three usable sources.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:144`
- `.skilled/bin/bots.cjs:130`
- `.skilled/bin/bots.cjs:175`
- `.skilled/bin/bots.cjs:186`
- `.skilled/bin/bots.cjs:454`
- `.skilled/bin/bots.cjs:1543`
- `.skilled/bin/bots.cjs:2076`
- `https://raw.githubusercontent.com/larksuite/cli/main/errs/ERROR_CONTRACT.md`
- `https://oclif.io/docs/commands/`
- `https://github.com/plx/quiet-choir/issues/49`

## Assessment
- New information ratio: 0.88
- Questions addressed: What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose?
- Questions answered: What single machine-readable error envelope should every bots verb emit under --json, and which exit code should each refusal reason map to so a script can branch without parsing prose?

## Reflection
- What worked and why: counting the error sites and the distinct prefixes turned a vague "errors are prose" observation into a measurable consolidation task, and the web sources supplied the target shape.
- What did not work and why: the exit-code finding overlaps iteration 1's, so it was kept only as the mapping half of the envelope question rather than as a new discovery.
- What I would do differently: read `REFUSAL_CAUSES` before the CLI, because the taxonomy is the asset the envelope should carry and it was found last.

## Recommended Next Focus
Frontier node F-2-008: how the CLI should persist `--skilled-tree` and `--repo` defaults so the operator stops re-passing them, and which refusal messages must name the fix rather than the symptom.
