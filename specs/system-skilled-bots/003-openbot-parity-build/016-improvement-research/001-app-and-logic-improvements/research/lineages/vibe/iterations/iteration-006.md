# Iteration 6: the bots ui verb and the terminal screen's data contract

## Focus
Broadened angle after the dealt frontier drained. The iteration asked what the `bots ui` verb and the `bots-tui` crate actually contract to each other, how the binary is discovered and built, and where that contract is thin. Scope read: the `uiVerb` implementation in `.skilled/bin/bots.cjs`, the `bots-tui` crate's `cli.rs` and `data.rs`, plus web search on comparable terminal tools.

## Actions Taken
1. Read `uiVerb` for the binary discovery path, the contract check and the flag translation.
2. Read the crate manifest for the binary name, the dependency set and the release profile.
3. Read `cli.rs` and `data.rs` headers for how the screen obtains its data.
4. Read the `status` verb's `--json` handling as the in-repo pattern for separating machine output from human notes.
5. Searched the web for comparable terminal tools and read one distribution note and two TUI issues that record the shell-out failure mode.

## Findings
1. The screen shells out to the CLI for every read: `cli.rs` runs the bots verbs as child processes, the two chat calls included, and `data.rs` is the worker thread that runs every read and the one write, so each refresh spawns a Node process and inherits its cold-start cost. [SOURCE: .skilled/crates/bots-tui/src/cli.rs:4] [SOURCE: .skilled/crates/bots-tui/src/data.rs:4]
2. The screen is not shipped: `ui-unavailable` states the screen ships only in a source checkout, so an installed bot tree has no screen at all and the operator must build it. [SOURCE: .skilled/bin/bots.cjs:1985]
3. The contract check is a version-string regex that reads a missing match as `unknown`: the verb matches `contract (\d+)` at the end of the first `--version` line, so a binary that prints nothing is reported as speaking `unknown` rather than as broken. [SOURCE: .skilled/bin/bots.cjs:1997]
4. The screen reads no environment variable of its own: the CLI translates `NO_COLOR` into `--mono` and `--ascii` into a flag, so a user who runs `bots-ui` directly gets colour regardless of `NO_COLOR`. [SOURCE: .skilled/bin/bots.cjs:2003]
5. `BOTS_UI_BIN` is documented as a test seam but read unconditionally in the shipped verb, so any process that sets it can redirect the screen binary. [SOURCE: .skilled/bin/bots.cjs:1978]
6. The screen's whole data surface is four JSON reads plus the transcript: `cli.rs` imports `ActivityPayload`, `InboxPayload`, `RoutinesPayload`, `StatusPayload` and `Transcript`, so a new surface needs both a CLI verb and a model type. [SOURCE: .skilled/crates/bots-tui/src/cli.rs:19]
7. `status --json` already separates machine output from human notes by sending the rebuild notes to stderr, which is the pattern the other verbs should follow rather than the exception. [SOURCE: .skilled/bin/bots.cjs:1832]
8. A comparable terminal tool ships as a single static binary through many package managers, while `bots-ui` requires a cargo build from a source checkout. [SOURCE: https://hivebook.wiki/wiki/lazygit-v061-terminal-ui-for-git]
9. The shell-out failure mode is documented in the wild: one TUI's issue records that its UI loop blocks on CLI subprocesses and auth probes, and another records idle redraws spawning terminal-size subprocesses over SSH. [SOURCE: https://github.com/rcieri/glab-tui/issues/570] [SOURCE: https://github.com/suiflex/arsy-code/issues/111]
10. The 013 run confirms the build gate behaves as designed: BOT-043 records `ui-unavailable` and `ui-not-built` both exiting 4 with the build command and the stub exit 7 passing through. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:5]

## Ruled Out
- Replacing the shell-out with a direct library call: the crate is Rust and the runtime is TypeScript, so the child-process boundary is the only shared surface without a new binding.
- Treating the missing binary as a packaging defect: the verb's own message says the screen ships only in a source checkout, so the opportunity is a distribution decision, not a bug fix.

## Dead Ends
- Looking for a cache or debounce in `data.rs`: the worker runs one job per read with no coalescing, so the refresh cost is unbounded by design.

## Edge Cases
- Ambiguous input: the broadened focus was chosen by this lineage because the dealt frontier drained; the alternative was to stop early, which the run's max-iterations policy forbids.
- Contradictory evidence: none.
- Missing dependencies: none. Web search returned three usable sources.
- Partial success: none.

## Sources Consulted
- `.skilled/bin/bots.cjs:1832`
- `.skilled/bin/bots.cjs:1978`
- `.skilled/bin/bots.cjs:1985`
- `.skilled/bin/bots.cjs:1997`
- `.skilled/bin/bots.cjs:2003`
- `.skilled/crates/bots-tui/src/cli.rs:4`
- `.skilled/crates/bots-tui/src/cli.rs:19`
- `.skilled/crates/bots-tui/src/data.rs:4`
- `https://hivebook.wiki/wiki/lazygit-v061-terminal-ui-for-git`
- `https://github.com/rcieri/glab-tui/issues/570`
- `https://github.com/suiflex/arsy-code/issues/111`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-activity-screen.csv:5`

## Assessment
- New information ratio: 0.95
- Questions addressed: What does the bots ui verb and the bots-tui crate contract to each other, how is the binary discovered and built, and where is that contract thin?
- Questions answered: What does the bots ui verb and the bots-tui crate contract to each other, how is the binary discovered and built, and where is that contract thin?

## Reflection
- What worked and why: reading the verb before the crate made the contract visible as a version-string handshake plus a flag translation, which is a much smaller surface than the crate's ten thousand lines suggest.
- What did not work and why: the crate has no cache or debounce, so the refresh-cost finding had to rest on the worker's job model rather than on a measured latency.
- What I would do differently: read `data.rs` before `cli.rs`, because the worker's job model explains why every read is a process spawn.

## Recommended Next Focus
Broadened angle: the routine surface as the operator sees it through `bots routines` and `bots activity`, covering missed-run catch-up, fatigue visibility and what the routine state file records.
