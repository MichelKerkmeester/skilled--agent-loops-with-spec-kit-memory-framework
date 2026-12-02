# Iteration 1: Runtime cold-start path — CLI startup and module load

## Focus
The runtime surface's cold-start cost: what `bots` pays before it does any work, and how that splits between bare Node, the CLI's own parse, the tsx loader and the runtime module graph. Baseline rows read: `cli-help` (31.5 ms wall, 53.1 MB max-rss, 20 ms cpu), `cli-status-json` (268.2 ms, 146.5 MB, 410 ms), `cli-drain-empty` (345.6 ms, 139.4 MB, 560 ms), `bot-run-stub` (1170.9 ms, 169.4 MB, 790 ms).

## Actions Taken
1. Read `.skilled/bin/bots.cjs` end to end for the entry point, the help short-circuit and the runtime loader.
2. Read the runtime module list under `.skilled/skills/system-skilled-bots/runtime/lib/` to size the eager import set.
3. Read `scratch/harness/cases.json` for the exact argv and setup of the four runtime cases.
4. Web search for the published tsx cold-start cost.

## Findings
1. `--help` returns before any runtime work, so `cli-help` measures bare Node plus the CLI's own 3082-line parse and nothing else: `if (parsed.help) { process.stdout.write(...); return 0; }` sits above `const rt = await loadRuntime()`. [SOURCE: .skilled/bin/bots.cjs:2797] [SOURCE: .skilled/bin/bots.cjs:2858] The gap between `cli-help` at 31.5 ms / 53.1 MB and `cli-status-json` at 268.2 ms / 146.5 MB is therefore the runtime load plus the verb, about 237 ms and 93 MB (baseline cases `cli-help`, `cli-status-json`).
2. `loadRuntimeOnce` registers the tsx ESM loader and then imports sixteen runtime modules in one `Promise.all`, so a verb that needs one module pays for all sixteen. [SOURCE: .skilled/bin/bots.cjs:629] [SOURCE: .skilled/bin/bots.cjs:635] The set is `runner`, `switches`, `needs-you`, `request-queue`, `request-drain`, `answer`, `installer`, `memory`, `actor`, `dispatch`, `repo-config`, `state-root`, `identity`, `secrets`, `skill-proposal` and `conversation`; `installer.ts` alone is 1996 lines and `runner.ts` 1879. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1]
3. The tsx loader is a per-process floor on every verb that is not `--help`: published figures put tsx cold start at about 50 ms against about 500 ms for ts-node and under 5 ms for Bun's native TypeScript. [SOURCE: https://www.pkgpulse.com/guides/tsx-vs-ts-node-vs-bun-running-typescript-directly-2026] That is roughly 16 percent of `cli-status-json`'s 268.2 ms and about 4 percent of `cli-drain-empty`'s 345.6 ms (baseline cases `cli-status-json`, `cli-drain-empty`).
4. Every verb that reaches the runtime also spawns a synchronous `git rev-parse --show-toplevel` before doing anything else, so each command pays one extra process launch on top of the Node launch. [SOURCE: .skilled/bin/bots.cjs:610] [SOURCE: .skilled/bin/bots.cjs:612] The same pattern repeats inside the runtime: `state-root.ts` and `isolation.ts` each spawn `git` synchronously with `core.fsmonitor=false`. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:179]
5. `cli-drain-empty` costs more than `cli-status-json` (345.6 ms against 268.2 ms) while doing strictly less work, because the drain path resolves the job environment and the bot context before it discovers the queue is empty. [SOURCE: .skilled/bin/bots.cjs:748] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:340] Its 560 ms of CPU against 410 ms for status is the same asymmetry on the CPU axis (baseline cases `cli-drain-empty`, `cli-status-json`).

## Ruled Out
- Treating `cli-help`'s 31.5 ms as the CLI's startup cost: it is the floor, not the cost, because the help path never loads the runtime.
- Attributing the status-to-help gap to `better-sqlite3`: the index module is imported by the same eager `Promise.all` as everything else, so the gap cannot separate the SQLite binding from the other fifteen modules without a measurement this lineage may not run.

## Dead Ends
- No published per-module import cost exists for this runtime, and this lineage may not measure, so the split inside the 237 ms gap stays an inference from the import graph rather than a measured decomposition.

## Edge Cases
- Ambiguous input: none. The topic names the CLI startup path explicitly.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/bin/bots.cjs:610`, `:612`, `:625`, `:629`, `:635`, `:748`, `:2797`, `:2858`
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:340`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518`
- `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:179`
- `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1`, `runner.ts:1`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `cli-help`, `cli-status-json`, `cli-drain-empty`, `bot-run-stub`)
- https://www.pkgpulse.com/guides/tsx-vs-ts-node-vs-bun-running-typescript-directly-2026

## Assessment
- New information ratio: 0.90
- Questions addressed: Which runtime startup and per-command costs dominate cold-start wall time, peak RSS and CPU in the bots CLI and its drain, runner, status and request-queue paths?
- Questions answered: none fully; the startup half is answered, the per-command half is not.

## Reflection
- What worked and why: reading the entry point top to bottom located the help short-circuit and the single eager loader in one pass, which turns two baseline rows into a decomposition without measuring anything.
- What did not work and why: trying to split the 237 ms gap by module has no evidence path, because the loader imports all sixteen at once and no published figure covers this graph.
- What I would do differently: read the verb bodies before the loader next time, so the per-verb work is already in hand when the shared cost is established.

## Recommended Next Focus
The per-command half of the runtime surface: what `bot-run-stub`'s 1170.9 ms and `queue-drain-10`'s 7209.7 ms are spent on inside `runner.ts` and `request-drain.ts`, and whether the per-request cost of about 721 ms in `queue-drain-10` is the run itself or the drain's per-request bookkeeping.
