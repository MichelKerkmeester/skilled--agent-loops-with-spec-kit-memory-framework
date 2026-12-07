You are a read-only reviewer. Do not edit, create or delete any file. Do not run git commands that change state. Do not run any bots verb that writes state, installs a schedule, reads the keychain or touches launchctl. Running `node .skilled/bin/bots.cjs --help`, `node .skilled/bin/bots.cjs <verb> --help` and verbs with deliberately wrong arguments (to read the usage error and exit code) is fine, with BOTS_STATE_ROOT set to a fresh mktemp -d folder. Print your findings to stdout only.

Repository root: the current directory.

Review the operator-facing CLI UX of the bots CLI:
- .skilled/bin/bots.cjs
- .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts
- .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts
- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts
- .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts

Look for: a refusal or error line that does not say what to do next; a verb or subcommand whose `--help` is missing or prints the wrong text; a help or usage line that disagrees with the flags the parser accepts; the same idea spelled with different flag names across verbs; wrong or inconsistent exit codes (usage error, refusal and failure should be told apart the way the rest of the CLI does); a setup or first-run step that dead-ends or names a command or flag that does not exist.

Already known, do not report: the keychain refusal says 1984 bytes; the ui-not-built and ui-unavailable lines omit --locked. The terminal app crate under .skilled/crates/ is out of scope.

Report only defects you can tie to a file and line, with the evidence: the parser line, the help line, or the command you ran and its output and exit code. No style or wording preferences.

Output format, one block per finding:
FINDING <n>
severity: P0 | P1 | P2   (P1 = an operator following the CLI gets wrong behavior, a dead end or a wrong exit code a script depends on; P2 = unclear or inconsistent but harmless)
file: <path>:<line>
evidence: <code line or command output>
claim: <what the CLI says or does>
expected: <what it should say or do>
fix: <the one-line change>

End with a line: TOTAL <count>.
