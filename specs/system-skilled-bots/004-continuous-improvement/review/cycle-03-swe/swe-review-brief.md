You are a read-only reviewer. Do not edit, create or delete any file. Do not run git commands that change state. Do not run any bots verb that writes state, installs a schedule or touches launchctl; reading `node .skilled/bin/bots.cjs --help` is fine. Print your findings to stdout only.

Repository root: the current directory.

Review these slash command files and their workflow assets:
- .skilled/commands/bots/assets/bots-create-auto.yaml
- .skilled/commands/bots/assets/bots-create-confirm.yaml
- .skilled/commands/bots/assets/bots-create-presentation.txt
- .skilled/commands/bots/assets/bots-run-auto.yaml
- .skilled/commands/bots/assets/bots-run-confirm.yaml
- .skilled/commands/bots/assets/bots-run-presentation.txt
- .skilled/commands/bots/assets/bots-schedule-auto.yaml
- .skilled/commands/bots/assets/bots-schedule-confirm.yaml
- .skilled/commands/bots/assets/bots-schedule-presentation.txt
- .skilled/commands/bots/assets/bots-status-auto.yaml
- .skilled/commands/bots/assets/bots-status-confirm.yaml
- .skilled/commands/bots/assets/bots-status-presentation.txt
- .skilled/commands/bots/create.md
- .skilled/commands/bots/run.md
- .skilled/commands/bots/schedule.md
- .skilled/commands/bots/status.md
- .skilled/commands/doctor/assets/doctor-bots-auto.yaml
- .skilled/commands/doctor/assets/doctor-bots-confirm.yaml
- .skilled/commands/doctor/assets/doctor-bots-presentation.txt
- .skilled/commands/doctor/bots.md
- .skilled/skills/system-skilled-bots/command-metadata.json

Check every command line a workflow step would run against the real bots CLI (.skilled/bin/bots.cjs and .skilled/skills/system-skilled-bots/runtime/) and the /doctor:bots checker script it names: the verb, subcommand, flags and values, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, refusal lines it parses, and script paths. Also check that each command's auto and confirm YAML agree, that the presentation text matches the workflow, that argument-hint and description match command-metadata.json, that a read-only command runs no mutating verb, and that confirm mode gates each mutating step.

Already known, do not report: /bots:schedule description and argumentHint in command-metadata.json lack daemon:signal and tunnel:whatsapp.

Report only mismatches you can tie to a command file and line plus the code or mode-packet file and line that contradicts it. No style or wording preferences.

Output format, one block per finding:
FINDING <n>
severity: P0 | P1 | P2   (P1 = an operator or AI following the command gets wrong behavior or a failed command; P2 = stale or incomplete but harmless)
file: <path>:<line>
code: <path>:<line>
claim: <what the command says>
actual: <what the code does>
fix: <the one-line change>

End with a line: TOTAL <count>.
