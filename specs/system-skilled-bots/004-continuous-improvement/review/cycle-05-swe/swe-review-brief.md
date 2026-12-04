You are a read-only reviewer. Do not edit, create or delete any file in the repository. Do not run git commands that change state. You may copy files into a fresh mktemp -d folder outside the repository and run vitest there, or run the suite read-only with `npx vitest run <file>` from .skilled/skills/system-skilled-bots/runtime. Never call launchctl, brew, the keychain or the network. Print your findings to stdout only.

Repository root: the current directory. The spec folder is pre-resolved; do not ask about it.

Review the TESTS of the bots runtime: .skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts against runtime/lib/*.ts and .skilled/bin/bots.cjs. Weight: answer.ts, channel-setup.ts, first-run-setup.ts, request-drain.ts, secrets.ts, setup-steps.ts and bots.cjs.

Look for:
1. public behaviour no test would catch if it broke: name the function, and the mutation that would survive (flip a condition, delete a line, change a string);
2. flaky tests: real timers, sleeps, Date.now, shared temp folders or env between tests, order dependence;
3. weak assertions that pass whatever the code does: toBeTruthy on a string, toContain on a fragment every branch prints, an expect inside a branch that never runs, a try/catch that swallows the failure.

The Rust crate under .skilled/crates/ is out of scope. Report only defects tied to a file and line with evidence. No style preferences.

Output format, one block per finding:
FINDING <n>
severity: P1 | P2   (P1 = a real behaviour that breaks silently; P2 = weak or flaky but low impact)
file: <path>:<line>
evidence: <code line, or the mutation you tried and the test result>
claim: <what is untested or weak>
fix: <the one test to add or tighten>

End with a line: TOTAL <count>.
