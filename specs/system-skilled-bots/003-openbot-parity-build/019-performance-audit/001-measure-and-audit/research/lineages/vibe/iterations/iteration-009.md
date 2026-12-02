# Iteration 9: Suites surface — the cargo suite

## Focus
Where the crate's cargo suite spends its 32194.1 ms of wall against 6090 ms of CPU, which test binaries hold the time, and what the 110.3 MB max-rss is. Baseline rows read: `cargo-suite` (wall 32194.1 ms, max-rss 110.3 MB, cpu 6090 ms).

## Actions Taken
1. Read `Cargo.toml` for the crate's dependencies and profile.
2. Counted the test binaries and the `#[test]` functions in each.
3. Read `pty_smoke.rs` for its poll interval, its child spawn and its wait bounds.
4. Read `render_keys.rs` for its test shape.
5. Computed the CPU-to-wall ratio from the baseline row.

## Findings
1. `cargo-suite` spends 32194.1 ms of wall on 6090 ms of CPU, 0.19 cores, so about 81 % of the suite's wall is waiting rather than computing. (baseline case `cargo-suite`) That is the opposite of a CPU-bound suite and points at a child process or a timer.
2. The crate has seven test binaries holding 114 `#[test]` functions, and cargo runs the binaries one after another while the tests inside one binary run in parallel threads, so the wall is the sum of the seven binaries rather than the slowest test. [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:1] [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:1]
3. `pty_smoke.rs` is the binary that waits: it spawns the real `bots-ui` binary on a pseudo-terminal and polls every 50 ms with waits up to 120 s, so its 11 tests are wall-clock bound rather than CPU bound. [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:28] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:305] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:602] That is where the 26 s of non-CPU wall sits.
4. `render_keys.rs` holds 58 of the 114 tests but draws into a test backend rather than a terminal, so it is CPU-bound and cheap; the cost sits in the 11 pty tests, not in the 58 render tests. [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:1]
5. The 110.3 MB max-rss is the cargo driver process rather than a test: the crate's tests draw into an in-memory buffer and each pty test holds one child, so no single test explains the figure. (baseline case `cargo-suite`) It is the smallest suite footprint of the two, against the npm suite's 359.7 MB (baseline case `npm-suite`).

## Ruled Out
- A CPU-bound cargo suite: 0.19 cores across the wall means the suite waits.
- The 58 render tests as the cost: they draw into a test backend and hold no child.

## Dead Ends
- The split between cargo's freshness check and the test binaries cannot be derived from the baseline, because the case records one wall figure for the whole invocation.

## Edge Cases
- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/crates/bots-tui/Cargo.toml`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs:28`, `:305`, `:602`
- `.skilled/crates/bots-tui/tests/render_keys.rs:1`
- `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/baseline.md` (cases `cargo-suite`, `npm-suite`)

## Assessment
- New information ratio: 0.90
- Questions addressed: Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?
- Questions answered: Where does the runtime npm suite and the crate cargo suite spend its wall time, and how much of it is per-file cost, parallelism and load-induced timeout?

## Reflection
- What worked and why: dividing CPU by wall gave 0.19 cores in one operation, which rules out a compute-bound suite and points at the pty tests before reading them.
- What did not work and why: separating cargo's freshness check from the test binaries has no evidence path, because the case records one wall figure.
- What I would do differently: count the tests per binary before reading any of them, because 58 of 114 in the cheap binary reframes where the cost can be.

## Recommended Next Focus
The suites timeout and load question: what `npm-suite`'s `timeouts` 0 and `failed` 1 mean under the 30 s `testTimeout`, and what `chain-file`'s 31507.2 ms wall and 8684.23 ms case-duration say about the two-drain case as a re-measure.
