You are a read-only reviewer. Do not edit, create or delete any file in the repository. Do not run git commands that change state. You may copy files into a fresh mktemp -d folder outside the repository and run code there, or run the suite read-only with `npx vitest run <file>` from .skilled/skills/system-skilled-bots/runtime. Never call launchctl, brew, the keychain or the network. Print your findings to stdout only.

Repository root: the current directory. The spec folder is pre-resolved; do not ask about it.

Review the bots RUNTIME LOGIC for correctness under failure. Files: .skilled/bin/bots.cjs and, in .skilled/skills/system-skilled-bots/runtime/lib/: state-root.ts, request-queue.ts, request-drain.ts, request-record.ts, answer.ts, run-record.ts, result-ledger.ts, routine.ts, routine-state.ts, cron-translator.ts, slot-accounting.ts, chain.ts, activity.ts, run-history.ts.

Look for:
1. concurrency and file locking in the state root: two processes racing a read-modify-write, a lock not released on an exception path, a check-then-act gap;
2. crash and partial-write recovery: a run killed mid-write leaving a half file, a torn last JSONL line that makes a reader throw or drop every row, a write that is not temp-then-rename, a stale lock from a dead pid that blocks forever or is stolen from a live owner;
3. idempotency: the same key enqueued twice, a drain item claimed twice or lost if the process dies between claim and record, an answer applied twice;
4. clock and timezone edges in schedules and routines: DST gaps and repeats, UTC versus local day, the clock going backwards, cron fields that never fire or fire twice.

Already fixed, do not report: producer-owned enqueue sources, malformed drained request id, cross-checkout drain, resume key namespace, recycled pid sidecar, chain-lock timeout, undo provenance after a failed record write.

The Rust crate under .skilled/crates/ is out of scope. Report only defects tied to a file and line with the failing sequence. No style preferences.

Output format, one block per finding:
FINDING <n>
severity: P0 | P1 | P2   (P0 = data loss or a hang; P1 = a real wrong result under a plausible failure; P2 = narrow or low impact)
file: <path>:<line>
evidence: <code line, and the sequence of events that breaks it>
claim: <what goes wrong>
fix: <the smallest change>

End with a line: TOTAL <count>.
