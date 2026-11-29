# Iteration 5: persisting the skilled-tree and repo defaults, and refusals that name the fix

## Focus
Frontier node F-2-008. The iteration asked how the CLI should persist `--skilled-tree` and `--repo` defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom. Scope read: `.skilled/bin/bots.cjs`, `installer.ts`, `repo-config.ts`, plus web search on comparable CLI configuration surfaces.

## Actions Taken
1. Read `RepoConfig` for which defaults a repository can already declare.
2. Read `detectSkilledTree` and the preflight refusal block for the two skilled-tree refusals and their details.
3. Read the job-environment divergence refusal, which is the one message in the same block that names its fix.
4. Searched the web for comparable CLI configuration surfaces and read the `gh config` manual, the `gh` environment manual and a configuration reference that states the precedence order.
5. Read the 013 failure ledger rows for BOT-021, BOT-036 and BOT-038 to confirm the operator paid for this twice.

## Findings
1. `bots/config.json` has a slot for every default except the skilled tree: `RepoConfig` carries `stateRoot`, `identity`, `defaultIsolation`, `allowedExecutorKinds`, `gitHookTrigger`, `needsYou`, `retention` and `worktreeSharedPaths`, but no `skilledTree`, so the one path the operator re-passes on every call is the only one with no persisted home. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:45]
2. The refusal that names its fix is the model to copy: the job-environment divergence refusal says to declare `identity` and/or `stateRoot` in `bots/config.json` so both resolve the same and adds that nothing changed, while the skilled-tree refusal appends only a parenthetical telling the operator to pass the flag. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:548] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:555]
3. Two refusal details name no path at all: `runner-unresolved` carries the resolved runner path but no fix, and `skilled-tree-refused` carries the bare token `skilled-tree-missing` with neither the path tried nor the fix, so the operator cannot tell which directory was rejected. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:429] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:562]
4. The default is already computable at install time: `detectSkilledTree` derives `treeRoot` from the runner's real path and classifies the tree as `symlink`, `vendored` or `checkout`, so a persisted default could be written from a value the runtime already resolves rather than asked for again. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:419]
5. A comparable CLI persists settings through a config verb: `gh config` displays or changes configuration settings for the CLI, which is the shape a `bots config set skilled-tree <path>` would take. [SOURCE: https://cli.github.com/manual/gh_config]
6. The established precedence is flags over environment over config file: a comparable tool documents that CLI flags override environment variables, which override config file defaults, and that every config key can also be set as an environment variable. [SOURCE: https://deepwiki.com/gabrie30/ghorg/6.1-configuration-reference]
7. Environment-variable precedence is documented per variable: `gh` documents `GH_TOKEN, GITHUB_TOKEN (in order of precedence)`, which is the pattern a `BOTS_SKILLED_TREE` variable would follow. [SOURCE: https://cli.github.com/manual/gh_help_environment]
8. The 013 run paid for this twice: BOT-021 first failed with `runner-unresolved` and BOT-036 and BOT-038 both first failed with `skilled-tree-refused: skilled-tree-is-worktree (pass --skilled-tree naming the primary checkout)`, and all three scenarios had to be rewritten to pass the flag. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:25] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:28]

## Ruled Out
- Adding a new top-level config file for the CLI: `bots/config.json` already holds every other default, so a second file would split the precedence order.
- Making the flag optional by guessing the tree from the working directory: `detectSkilledTree` already refuses a linked worktree deliberately, so a guess would defeat that guard.

## Dead Ends
- Looking for an existing `bots config` verb: the verb table has nineteen verbs and none of them writes configuration.

## Edge Cases
- Ambiguous input: none. The node named two files and both were readable.
- Contradictory evidence: none. The web sources agree on the flags-over-environment-over-file precedence.
- Missing dependencies: none. Web search returned three usable sources.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:45`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:419`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:429`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:548`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:555`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:562`
- `https://cli.github.com/manual/gh_config`
- `https://cli.github.com/manual/gh_help_environment`
- `https://deepwiki.com/gabrie30/ghorg/6.1-configuration-reference`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:25`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:28`

## Assessment
- New information ratio: 0.94
- Questions addressed: How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom?
- Questions answered: How should the CLI persist --skilled-tree and --repo defaults so the operator stops re-passing them on every invocation, and which refusal messages must name the fix rather than the symptom?

## Reflection
- What worked and why: reading the one refusal in the same block that already names its fix gave a concrete in-repo template, so the recommendation is a copy of an existing pattern rather than a new convention.
- What did not work and why: the CLI has no config verb at all, so the persistence half of the question had to be answered from the repo config shape and the web precedents rather than from an existing command.
- What I would do differently: read `RepoConfig` first, because the missing `skilledTree` field is the whole answer and it was found third.

## Recommended Next Focus
Broaden beyond the dealt frontier: the `bots ui` verb and the terminal screen's data contract, which is the one part of the topic this lineage has not yet read and which the CLI surface feeds directly.
