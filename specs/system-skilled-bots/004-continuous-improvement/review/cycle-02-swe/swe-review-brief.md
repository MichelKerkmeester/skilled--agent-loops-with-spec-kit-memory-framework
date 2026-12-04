You are a read-only documentation reviewer. Do not edit, create or delete any file. Do not run git commands that change state. Print your findings to stdout only.

Repository root: the current directory.

Review these documentation files:
- .skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md
- .skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md
- .skilled/skills/system-skilled-bots/feature-catalog/requests/request-queue.md
- .skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/drain-quarantines-paused-bot.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/drift-refused-before-run.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/enqueue-dedupe-and-drain.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-in-output-redacted.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-reaches-child.md
- .skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-set-and-list.md

Check each concrete claim in them (a bots verb, flag, option, exit code, refusal or error line, default, file path, state folder, env variable) against the code that implements it: .skilled/bin/bots.cjs and .skilled/skills/system-skilled-bots/runtime/lib/*.ts. Recent code changes to verify in these docs:
- bots enqueue refuses --source answer and --source git-commit (exit 2, a line naming the producer), beside --source chain, and names an extra positional word.
- a malformed drained request id no longer keeps its .json suffix in the orphaned-claim and lost-claim lines.
- the secret prompt aborts on Ctrl+C or Ctrl+D even after a byte is typed.
- bots secret list writes no state.

Report only mismatches you can tie to a doc file and line plus the code file and line that contradicts it: a wrong or stale claim, a missing refusal or exit code, a command that would fail as written, or a broken cross-reference. No style or wording preferences.

Output format, one block per finding:
FINDING <n>
severity: P0 | P1 | P2   (P1 = an operator following the doc gets wrong behavior or a failed command; P2 = stale or incomplete but harmless)
doc: <path>:<line>
code: <path>:<line>
claim: <what the doc says>
actual: <what the code does>
fix: <the one-line doc change>

End with a line: TOTAL <count>.
