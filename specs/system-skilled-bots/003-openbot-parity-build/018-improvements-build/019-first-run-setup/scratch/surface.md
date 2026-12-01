# Surface record

Records the merged surfaces the first-run setup builds on, read at commit 7df3d5a1474.

## 1. Recipe gallery

| Symbol | Where | Shape |
| --- | --- | --- |
| `RECIPES_DIR` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:35` | `resolve(__dirname, '..', 'assets', 'recipes')` |
| `BOT_ID_PATTERN` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:45` | `/^[a-z0-9][a-z0-9-]*$/` |
| `VALUE_PATTERN` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:49` | `/^[A-Za-z0-9 ._\/*,@+-]+$/` |
| `loadRecipe` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:95` | `loadRecipe(recipesDir, name)`<br>`@param {string} recipesDir`<br>`@param {string} name`<br>`@returns {{ok: true, value: object} \| {ok: false, reason: string, detail: string}}` |
| `fillRecipe` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:202` | `fillRecipe(recipe, values)`<br>`@param {object} recipe`<br>`@param {Record<string, string>} values`<br>`@returns {{ok: true, value: {botId: string, text: string, commands: string[]}} \| {ok: false, reason: string, detail: string}}` |
| `checkRecipes` | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:250` | `checkRecipes(options = {})`<br>`@param {{recipesDir?: string}} [options]`<br>`@returns {{lines: string[], exitCode: 0\|1\|2}}` |
| `artifact-hand-off` | `.skilled/skills/system-skilled-bots/assets/recipes/artifact-hand-off/BOT.md:4`<br>`.skilled/skills/system-skilled-bots/assets/recipes/artifact-hand-off/recipe.json:5` | `trigger: {kind: queue, name: hand-off}`<br>parameters in order: `bot_id`, `artifact_path`, `output_path` |
| `ci-queue-worker` | `.skilled/skills/system-skilled-bots/assets/recipes/ci-queue-worker/BOT.md:4`<br>`.skilled/skills/system-skilled-bots/assets/recipes/ci-queue-worker/recipe.json:5` | `trigger: {kind: queue, name: "{{queue_name}}"}`<br>parameters in order: `bot_id`, `queue_name` |
| `commit-reviewer` | `.skilled/skills/system-skilled-bots/assets/recipes/commit-reviewer/BOT.md:4`<br>`.skilled/skills/system-skilled-bots/assets/recipes/commit-reviewer/recipe.json:5` | `trigger: {kind: cron, expression: "{{schedule}}"}`<br>parameters in order: `bot_id`, `branch`, `schedule` |
| `nightly-report` | `.skilled/skills/system-skilled-bots/assets/recipes/nightly-report/BOT.md:4`<br>`.skilled/skills/system-skilled-bots/assets/recipes/nightly-report/recipe.json:5` | `trigger: {kind: cron, expression: "{{schedule}}"}`<br>parameters in order: `bot_id`, `report_path`, `schedule` |
| `review-then-fix` | `.skilled/skills/system-skilled-bots/assets/recipes/review-then-fix/BOT.md:4`<br>`.skilled/skills/system-skilled-bots/assets/recipes/review-then-fix/recipe.json:5` | `trigger: {kind: manual}`<br>parameters in order: `bot_id`, `target_path` |
| loads one recipe by name | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:419` | yes, `loadRecipe(recipesDir, name)` at line 95 |

## 2. Skilled tree key

| Symbol | Where | Shape |
| --- | --- | --- |
| `RepoConfig.skilledTree` | `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:65` | `skilledTree?: string;` |
| `parseRepoConfig` skilledTree branch | `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:242` | `if ('skilledTree' in raw) {`<br>`  const tree = raw.skilledTree;`<br>`  if (typeof tree !== 'string' \|\| tree.trim() === '') {`<br>`    return invalid('skilledTree', 'expected a non-empty string');`<br>`  }`<br>`  config.skilledTree = tree;`<br>`}` |
| `TOP_LEVEL_KEYS` | `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:104` | `new Set(['allowedExecutorKinds', 'stateRoot', 'defaultIsolation', 'identity', 'gitHookTrigger', 'needsYou', 'retention', 'fatigueThreshold', 'worktreeSharedPaths', 'skilledTree'])` (module-local, not exported) |
| `SKILLED_KINDS` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:218` | `['checkout', 'symlink', 'vendored'] as const` |
| `SkilledTreeInfo` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:260` | `{ kind: SkilledKind; repoRunnerPath: string; repoRunnerRealPath: string; treeRoot: string; pinCommit: string \| null }` |
| `detectSkilledTree` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:508` | `function detectSkilledTree(checkoutRoot: string): Result<SkilledTreeInfo>` |
| `resolveSkilledTree` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:535` | `function resolveSkilledTree(input: { flag?: string \| null; configured?: string \| null; fallback: string }): { path: string; source: 'flag' \| 'config' \| 'default' }` |
| `DEFAULT_SKILLED_TREE` | `.skilled/bin/bots.cjs:28` | `path.resolve(__dirname, '..', '..')` |
| `skilledTreeFor` | `.skilled/bin/bots.cjs:576` | `function skilledTreeFor(rt, parsed, checkoutRoot)` |
| `configuredSkilledTree` | `.skilled/bin/bots.cjs:2447` | `function configuredSkilledTree(checkoutRoot)` |

## 3. Screen first-run page

| Symbol | Where | Shape |
| --- | --- | --- |
| `FIRST_RUN_TITLE` | `.skilled/crates/bots-tui/src/view/panes.rs:106` | `const FIRST_RUN_TITLE: &str = "First run \u{b7} no bot in this repository yet";` |
| `first_run` | `.skilled/crates/bots-tui/src/view/panes.rs:498` | `pub fn first_run(state: &State) -> bool` |
| `first_run_body` | `.skilled/crates/bots-tui/src/view/panes.rs:590` | `fn first_run_body(state: &State, theme: &Theme, area: Rect) -> Body` |
| `first_run_body` line 1 | `.skilled/crates/bots-tui/src/view/panes.rs:600` | `String::new()` |
| `first_run_body` line 2 | `.skilled/crates/bots-tui/src/view/panes.rs:601` | `format!("  {ok} bots CLI       answered the status read")` |
| `first_run_body` line 3, index built | `.skilled/crates/bots-tui/src/view/panes.rs:596` | `format!("  {ok} status index   built")` |
| `first_run_body` line 3, index missing | `.skilled/crates/bots-tui/src/view/panes.rs:597` | `format!("  {miss} status index   not built yet: bots status --rebuild builds it")` |
| `first_run_body` line 4 | `.skilled/crates/bots-tui/src/view/panes.rs:603` | `format!("  {miss} bot            none installed: /bots:create writes the first one")` |
| `first_run_body` line 5 | `.skilled/crates/bots-tui/src/view/panes.rs:604` | `String::new()` |
| `first_run_body` line 6 | `.skilled/crates/bots-tui/src/view/panes.rs:605` | `"  The tabs fill in once a bot is installed.".to_string()` |
| `first_run_body` detail line 1 | `.skilled/crates/bots-tui/src/view/panes.rs:612` | `Line::from(clip("Detail", DETAIL_WIDTH, theme.ascii))` |
| `first_run_body` detail line 2 | `.skilled/crates/bots-tui/src/view/panes.rs:613` | `Line::from("")` |
| `first_run_body` detail line 3 | `.skilled/crates/bots-tui/src/view/panes.rs:614` | `Line::from(clip(NO_ROW_SELECTED, DETAIL_WIDTH, theme.ascii))`, where `NO_ROW_SELECTED` is `"No row selected."` at line 112 |
| `io_30_a_repository_with_no_bot_draws_the_check_page` | `.skilled/crates/bots-tui/tests/panes/first_run.rs:31` | `#[test] fn io_30_a_repository_with_no_bot_draws_the_check_page()` |
| `io_30_a_repository_with_a_bot_never_draws_it` | `.skilled/crates/bots-tui/tests/panes/first_run.rs:49` | `#[test] fn io_30_a_repository_with_a_bot_never_draws_it()` |
| `io_30_the_index_line_says_built_when_it_is` | `.skilled/crates/bots-tui/tests/panes/first_run.rs:59` | `#[test] fn io_30_the_index_line_says_built_when_it_is()` |
| `io_30_no_status_read_draws_no_check_page` | `.skilled/crates/bots-tui/tests/panes/first_run.rs:76` | `#[test] fn io_30_no_status_read_draws_no_check_page()` |
| `io_30_the_check_page_is_ascii_under_the_flag` | `.skilled/crates/bots-tui/tests/panes/first_run.rs:90` | `#[test] fn io_30_the_check_page_is_ascii_under_the_flag()` |

## 4. Setup engine

| Symbol | Where | Shape |
| --- | --- | --- |
| `SETUP_SCHEMA_VERSION` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:25` | `1` |
| `STEP_STATES` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:28` | `['done', 'missing', 'manual', 'skipped', 'failed', 'unavailable'] as const` |
| `StepState` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:31` | `(typeof STEP_STATES)[number]` |
| `StepBy` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:34` | `'setup' \| 'found'` |
| `StepUndo` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:37` | `{ kind: 'job'; id: string } \| { kind: 'link'; channel: string } \| { kind: 'secret'; name: string } \| { kind: 'brew'; tool: string } \| null` |
| `StepEntry` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:45` | `{ state: StepState; by: StepBy \| null; at: string; detail: string \| null; undo: StepUndo }` |
| `ScopeRecord` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:59` | `{ startedAt: string; updatedAt: string; steps: Record<string, StepEntry> }` |
| `SetupRecord` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:69` | `{ schemaVersion: 1; scopes: Record<string, ScopeRecord> }` |
| `SETUP_EXIT` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:75` | `{ done: 0, failed: 1, needsTty: 4, waiting: 5 } as const` |
| `StepCheck` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:78` | `{ state: StepState; detail: string \| null }` |
| `StepApply` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:84` | `{ state: 'done' \| 'skipped' \| 'manual' \| 'failed' \| 'waiting'; detail: string \| null; undo?: StepUndo }` |
| `SetupStep` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:91` | `{ id: string; commands(): string[]; check(): Promise<StepCheck>; apply(): Promise<StepApply> }` |
| `RunOutcome` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:100` | `{ kind: 'done' } \| { kind: 'waiting'; step: string; detail: string \| null } \| { kind: 'failed'; step: string; detail: string \| null }` |
| `CheckRow` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:106` | `{ id: string; state: StepState; by: StepBy \| null; detail: string \| null; commands: string[] }` |
| `CheckDocument` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:115` | `{ version: 1; scope: string; steps: Array<{ id: string; state: StepState; by: StepBy \| null; detail: string \| null }>; next: string \| null }` |
| `readSetupRecord` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:148` | `function readSetupRecord(stateRoot: string, identity: string): Result<SetupRecord>` |
| `updateSetupScope` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:192` | `function updateSetupScope(stateRoot: string, identity: string, scope: string, mutate: (current: ScopeRecord \| null) => ScopeRecord \| null): Result<SetupRecord>` |
| `deleteSetupScope` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:230` | `function deleteSetupScope(stateRoot: string, identity: string, scope: string): Result<SetupRecord>` |
| `runSteps` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:306` | `async function runSteps(input: { stateRoot: string; identity: string; scope: string; steps: SetupStep[]; now: () => Date }): Promise<RunOutcome>` |
| `checkSteps` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:360` | `async function checkSteps(input: { stateRoot: string; identity: string; scope: string; steps: SetupStep[] }): Promise<Result<CheckRow[]>>` |
| `checkDocument` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:391` | `function checkDocument(scope: string, rows: CheckRow[], next: string): CheckDocument` |
| `checkExit` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:401` | `function checkExit(rows: CheckRow[]): number` |
| `outcomeExit` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:410` | `function outcomeExit(outcome: RunOutcome): number` |
| `removalPlan` | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:426` | `function removalPlan(scope: ScopeRecord, order: string[]): Array<{ id: string; undo: Exclude<StepUndo, null> }>` |
| `SetupIo` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80` | `{ out(line: string): void; confirm(commands: string[]): Promise<boolean>; promptSecret(name: string): Promise<string \| null>; runInteractive(argv: string[]): number \| null }` |
| `SetupHost` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:92` | `{ env: NodeJS.ProcessEnv; run(argv: string[]): { status: number \| null; stdout: string; stderr: string }; now(): Date; sleep(ms: number): Promise<void>; randomHex(bytes: number): string; fetch: typeof globalThis.fetch }` |
| `SetupJobs` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:108` | `{ installed(id: string): boolean; install(id: string, extra: { toolPath?: string; tunnel?: TunnelSpec }): Result<unknown>; enable(id: string): Result<unknown>; uninstall(id: string): Result<unknown> }` |
| `ChannelSetupOptions` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:124` | `{ stateRoot: string; identity: string; checkoutRoot: string; channel: ConfiguredChannel; actor: string \| null; secret?: string \| null; tunnel?: TunnelKind; hostname?: string \| null; secretStore?: SecretBackend; secretOptions?: SecretStoreOptions; io: SetupIo; host: SetupHost; jobs: SetupJobs }` |
| `setupChannel` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1045` | `async function setupChannel(options: ChannelSetupOptions): Promise<RunOutcome>` |
| `checkChannel` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1088` | `async function checkChannel(options: ChannelSetupOptions): Promise<Result<{ rows: CheckRow[]; document: CheckDocument; exit: number }>>` |
| `planChannel` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1123` | `async function planChannel(options: ChannelSetupOptions): Promise<Result<string[]>>` |
| `removeChannel` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1198` | `async function removeChannel(options: ChannelSetupOptions): Promise<RunOutcome>` |
| `channelScope` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:876` | `function channelScope(channel: ConfiguredChannel): string` returning `` `channel:${channel}` `` |
| `installerJobs` | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1271` | `function installerJobs(input: { checkoutRoot: string; skilledTree: string; stateRoot: string; identity: string; env: NodeJS.ProcessEnv; seams?: Partial<InstallerSeams> }): SetupJobs` |
| `HostTool` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:21` | `{ name: 'signal-cli' \| 'cloudflared'; formula: string; page: string }` |
| `HOST_TOOLS` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:33` | `Readonly<Record<'signal-cli' \| 'cloudflared', HostTool>>`, frozen as `{ 'signal-cli': { name: 'signal-cli', formula: 'signal-cli', page: 'https://formulae.brew.sh/formula/signal-cli' }, cloudflared: { name: 'cloudflared', formula: 'cloudflared', page: 'https://formulae.brew.sh/formula/cloudflared' } }` |
| `ToolPlan` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:43` | `{ kind: 'install'; argv: string[]; command: string } \| { kind: 'manual'; line: string }` |
| `findOnPath` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:71` | `function findOnPath(name: string, env: NodeJS.ProcessEnv): string \| null` |
| `installPlan` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:93` | `function installPlan(tool: HostTool, env: NodeJS.ProcessEnv): ToolPlan` |
| `uninstallPlan` | `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts:106` | `function uninstallPlan(tool: HostTool, env: NodeJS.ProcessEnv): ToolPlan` |
| `STATE_DIR_MODE` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:47` | `0o700` |
| `STATE_FILE_MODE` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:50` | `0o600` |
| `userStateRoot` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:117` | `function userStateRoot(config: Pick<RepoConfig, 'stateRoot'>, env: NodeJS.ProcessEnv = process.env): string` |
| `identityStatePaths` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:132` | `function identityStatePaths(stateRoot: string, identity: string): IdentityStatePaths` |
| `ensureIdentityState` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:173` | `function ensureIdentityState(stateRoot: string, identity: string): IdentityStatePaths` |
| `setupFile` | `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:230` | `function setupFile(stateRoot: string, identity: string): string`, returning `join(identityStatePaths(stateRoot, identity).base, 'setup.json')` |
| `DRAIN_ID` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:96` | `RESERVED_BOT_IDS[0] as string` |
| `isBotId` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131` | `function isBotId(botId: string): boolean`, returning `botId !== DRAIN_ID && listenChannel(botId) === null && serviceJob(botId) === null` |
| `InstallerSeams` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:246` | `{ agentsDir: string; accountHome: string; domain: string; launchctl(args: string[]): CommandResult; plutil(args: string[]): CommandResult; checker(checkoutRoot: string, env: NodeJS.ProcessEnv): { exitCode: number; lines: string[] } }` |
| `defaultSeams` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:432` | `function defaultSeams(): InstallerSeams` |
| `installSchedule` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1050` | `function installSchedule(input: InstallInput): Result<InstallReport>` |
| `enableSchedule` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1383` | `function enableSchedule(input: InstallInput): Result<SwitchReport>` |
| `uninstallSchedule` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1557` | `function uninstallSchedule(input: Omit<InstallInput, 'skilledTree'>): Result<UninstallReport>` |
| `readInstallRecord` | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:816` | `function readInstallRecord(stateRoot: string, identity: string, botId: string): InstallRecord \| null` |
| first install held disabled | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1040` | `` * A first install is held disabled and nothing fires until `bots enable`. A `` |
| `resolveIdentity` | `.skilled/skills/system-skilled-bots/runtime/lib/identity.ts:60` | `function resolveIdentity(input: IdentityInput): Result<ResolvedIdentity>` |
| `identityGuard` | `.skilled/skills/system-skilled-bots/runtime/lib/identity.ts:89` | `function identityGuard(checkoutRoot: string, env: NodeJS.ProcessEnv = process.env): Result<ResolvedIdentity>` |
| `setupBarRefusal` | `.skilled/bin/bots.cjs:1661` | `function setupBarRefusal(argv, env)`<br>`@param {string[]} argv`<br>`@param {Object} env`<br>`@returns {string\|null} The refusal line, or null when this is not a setup request` |
| `confirmChange` | `.skilled/bin/bots.cjs:1699` | `function confirmChange(commands, io)`<br>`@param {string[]} commands`<br>`@param {Object} io`<br>`@returns {boolean} True only when the answer is exactly `yes`` |
| `setupTerminal` | `.skilled/bin/bots.cjs:1731` | `function setupTerminal(io)`<br>`@returns {Object} The SetupIo the runtime's setup verbs take` |
| `setupHostFor` | `.skilled/bin/bots.cjs:1761` | `function setupHostFor(io)`<br>`@returns {Object} The SetupHost the runtime's setup verbs take` |
| `isBotChild` | `.skilled/bin/bots.cjs:280` | `function isBotChild(env)`, true when `env.SKILLED_BOT_RUN_ID` is a non-empty string or `env.AI_SESSION_CHILD === '1'` |
| `uiVerb` | `.skilled/bin/bots.cjs:2502` | `async function uiVerb(parsed)`, returning an exit code number |
| `main` ui dispatch | `.skilled/bin/bots.cjs:2584` | `if (parsed.verb === 'ui') return uiVerb(parsed);` |

## 5. Doctor install contract

| Symbol | Where | Shape |
| --- | --- | --- |
| `CHECKLIST_STEPS[0]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:63` | `command: '/doctor:symlink link --root <dir> --runtimes <list> --mode <shape>'`<br>`owner: '/doctor:symlink'`<br>`target: 'link'`<br>`mutating: 'mutates'` |
| `CHECKLIST_STEPS[1]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:69` | `command: '/doctor:agents-md embed --root <dir>'`<br>`owner: '/doctor:agents-md'`<br>`target: 'embed'`<br>`mutating: 'mutates'` |
| `CHECKLIST_STEPS[2]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:75` | `command: '/doctor:mcp install'`<br>`owner: '/doctor:mcp'`<br>`target: 'install'`<br>`mutating: 'mutates'` |
| `CHECKLIST_STEPS[3]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:81` | `command: '/doctor:git setup'`<br>`owner: '/doctor:git'`<br>`target: 'setup'`<br>`mutating: 'read-only'` |
| `CHECKLIST_STEPS[4]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:87` | `command: '/doctor:setup'`<br>`owner: '/doctor:setup'`<br>`target: 'setup'`<br>`mutating: 'read-only'` |
| `CHECKLIST_STEPS[5]` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:93` | `command: '/doctor:bots --root <dir>'`<br>`owner: '/doctor:bots'`<br>`target: 'bots-check'`<br>`mutating: 'read-only'` |
| test reading `CHECKLIST_STEPS` | `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs:139` | `test('the printed checklist names each route owner with its mutation class and reason', () => {` |
| `/doctor:bots` target | `.skilled/commands/doctor/_routes.yaml:719` | `bots-check` |
| `/doctor:bots` mutating | `.skilled/commands/doctor/_routes.yaml:723` | `read-only` |
| `/doctor:bots` script_invocations | `.skilled/commands/doctor/_routes.yaml:726` | two entries:<br>`'node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs <checkout-root>  # the workflow adds --strict only when the operator passed it; exit 0 = pass, 1 = an invariant failed, 2 = audit could not finish'`<br>`'node .skilled/bin/bots.cjs setup --check --json --repo <checkout-root>  # the read-only setup leg, run after the checker: local reads only, prints the setup check document; exit 0 = every step settled, 1 = a step is left; this route never runs setup itself'` |
| `/doctor:install` script_invocations count | `.skilled/commands/doctor/_routes.yaml:626` | 3 |
