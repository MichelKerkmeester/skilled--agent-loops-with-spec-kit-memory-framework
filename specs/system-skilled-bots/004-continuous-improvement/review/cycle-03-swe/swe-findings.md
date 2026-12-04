I'll review the bots command files against the real CLI. Starting with the command docs and metadata.

Now the workflow YAMLs and presentation contracts.

Now the implementation side — the CLI and runtime.

The CLI is ~3.5k lines. Let me find its dispatch table and verb definitions.

USAGE gives the verb surface. Now let me check for `daemon:`, `tunnel:`, `listen:`, `intake:` ids and refusal reasons in the CLI and runtime.

`daemon:`/`tunnel:`/`intake:` are real id prefixes in the runtime. Now let me see the verb dispatch and which ids each verb accepts.

Now the schedule verb, preview verb, and parseArgs sections.

Now the schedule verb, preview verb and status verbs in the CLI.

Let me check `installSchedule` handling of service/intake ids and the refusal reasons.

`daemon:`/`tunnel:`/`intake:` ids are all real. Now the checker script and the setup verb.

Checker contract confirmed. Now the `setup --check --json` output shape and `workflow check`.

Now the setup check document shape in the runtime.

Let me verify the referenced mode contracts and the exit-code reference file exist.

The setup leg runs `setup --check --json` — but stage-one bootstrap runs first. Let me check what it does in check mode, since the YAML says to parse stdout as one JSON document.

Let me verify that `bots status` actually prints listener/daemon/tunnel/intake/drain lines.

Now the mode contracts for the id lists and channel verbs.

The scheduling SKILL.md documents `daemon:`/`tunnel:`/`intake:` — let me check the exit-code constants and the channel-setup jobs list.

Checking recipe parameter validation against `recipe-instantiate.cjs`.

Checking `PREVIEW_SLOT_COUNT` and the cron translator preview size.

Let me check whether `/doctor:bots` has its own metadata entry elsewhere.

Review complete. Findings below — each tied to a command-file claim and the code/mode-packet line that contradicts it.

FINDING 1
severity: P1
file: .skilled/commands/bots/assets/bots-run-auto.yaml:38
code: .skilled/bin/bots.cjs:444 (parseChannel accepts `link, unlink, roster, list, send, drain, listen or setup`); also .skilled/commands/bots/run.md:15 and .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md:10
claim: `channel_args` enumerates the channel subverbs as "link, unlink, roster, list, send, drain or listen"
actual: `channel setup <channel>` is a valid subverb the router and mode contract explicitly cover; it is missing from the enumerated list
fix: add `setup` to the channel_args subverb list

FINDING 2
severity: P1
file: .skilled/commands/bots/assets/bots-run-confirm.yaml:40
code: .skilled/bin/bots.cjs:444
claim: same channel subverb list without `setup`
actual: `channel setup` is accepted by the parser and documented in run.md:15
fix: add `setup` to the channel_args subverb list

FINDING 3
severity: P1
file: .skilled/commands/bots/assets/bots-run-presentation.txt:22
code: .skilled/bin/bots.cjs:444
claim: Auto Resolution Table lists channel subverbs "link, unlink, roster, list, send, drain or listen"
actual: `setup` is a valid subverb (run.md:15 describes it); an operator prompted from this table cannot see it
fix: add `setup` to the subverb list in the channel_args row

FINDING 4
severity: P1
file: .skilled/commands/bots/assets/bots-schedule-auto.yaml:32
code: .skilled/bin/bots.cjs:60-64 (USAGE: `drain`, `listen:<channel>`, `intake:<provider>`) and .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:105-115 + .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:51
claim: `bot_id` special ids are only `drain` and `listen:<channel>`
actual: `daemon:signal`, `tunnel:whatsapp` (documented by the router and mode contract) and `intake:<provider>` (USAGE, INTAKE_ID_PREFIX) are also valid install/enable/disable/uninstall ids
fix: add `daemon:signal`, `tunnel:whatsapp` and `intake:<provider>` to the bot_id input description

FINDING 5
severity: P1
file: .skilled/commands/bots/assets/bots-schedule-confirm.yaml:34
code: .skilled/bin/bots.cjs:60-64 and .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:105-115
claim: same enumeration of only `drain` and `listen:<channel>`
actual: `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>` are valid ids (skilled-bot-scheduling/SKILL.md:51 names the first two as taking the same verbs)
fix: add the missing ids to the bot_id input description

FINDING 6
severity: P1
file: .skilled/commands/bots/schedule.md:17
code: .skilled/bin/bots.cjs:254 (`schedule` options: `full-access, port, team`) and bots.cjs:600-603
claim: "Two optional flags pass through to the workflow. `--repo <path>` … `--full-access`"
actual: `schedule install intake:<provider>` also accepts `--port <n>` and `--team <id>` (team is required for intake:clickup when a bot holds a cron start beside its clickup event start, installer.ts:1205-1207)
fix: document `--port <n>` and `--team <id>` as install-only flags for `intake:<provider>` ids

FINDING 7
severity: P2
file: .skilled/commands/bots/schedule.md:3
code: .skilled/bin/bots.cjs:60-64
claim: argument-hint `<bot-id|listen:<channel>|daemon:signal|tunnel:whatsapp>`
actual: `drain` and `intake:<provider>` are also valid ids (`schedule install drain`, `schedule install intake:<provider>`)
fix: extend the hint to `<bot-id|drain|listen:<channel>|daemon:signal|tunnel:whatsapp|intake:<provider>>`

FINDING 8
severity: P2
file: .skilled/commands/bots/schedule.md:15
code: .skilled/bin/bots.cjs:62-64
claim: §0 describes the special ids `listen:<channel>`, `daemon:signal` and `tunnel:whatsapp`
actual: the reserved id `drain` and `intake:<provider>` are valid schedule ids but never named in the router prose (drain is only named in the YAML)
fix: name `drain` and `intake:<provider>` alongside the other special ids in §0

FINDING 9
severity: P2
file: .skilled/skills/system-skilled-bots/command-metadata.json:106
code: .skilled/bin/bots.cjs:62-64
claim: argumentHint `<bot-id|listen:<channel>>` (the missing `daemon:signal`/`tunnel:whatsapp` is the already-known issue)
actual: the hint also omits `drain` and `intake:<provider>`, both valid schedule ids
fix: add `drain` and `intake:<provider>` to the argumentHint

FINDING 10
severity: P2
file: .skilled/commands/bots/assets/bots-schedule-presentation.txt:16
code: .skilled/bin/bots.cjs:62-64 and .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:51
claim: `bot_id` row names only `drain` and `listen:<channel>` as special ids
actual: `daemon:signal`, `tunnel:whatsapp` and `intake:<provider>` are also valid; the fail-fast usage on line 36 shows only `<bot-id>` likewise
fix: add the missing ids to the `bot_id` row (and the usage line if ids are enumerated there)

FINDING 11
severity: P1
file: .skilled/commands/bots/assets/bots-schedule-auto.yaml:44
code: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:342 and status.ts:554-555,912-913
claim: after the verb, run `bots status` and "quote the bot's row or, for a listener job, its channel's listener line"
actual: `bots status` never draws a row for the drain job ("the drain job … never a bot row") nor for daemon/tunnel/intake jobs — only `listen:<channel>` produces a `listener` line; for `drain` (a documented id in this YAML) the step yields nothing to quote
fix: state that `drain` and service/intake jobs produce no status row, or name the read-back that does show them

FINDING 12
severity: P1
file: .skilled/commands/bots/assets/bots-schedule-confirm.yaml:55
code: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:342 and status.ts:554-555,912-913
claim: same status read-back step
actual: same gap — no status output exists for `drain`, `daemon:signal`, `tunnel:whatsapp` or `intake:<provider>`
fix: same as FINDING 11

FINDING 13
severity: P2
file: .skilled/commands/doctor/assets/doctor-bots-presentation.txt:55
code: .skilled/bin/bots.cjs:3115 (`WORKFLOW_LINE` matches `workflow|workflow-steps|workflow-chain|workflow\.*`) and .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:199-212 (emits `workflow-chain` PASS/INFO lines)
claim: the workflow findings block holds lines whose invariant id is `workflow`, `workflow-steps` or starts with `workflow.`
actual: the checker also emits `workflow-chain` lines, which `bots workflow check` itself includes, but the stated filter excludes them from the block
fix: add `workflow-chain` to the invariant-id set for the workflow findings block

FINDING 14
severity: P2
file: .skilled/commands/doctor/bots.md:71
code: .skilled/bin/bots.cjs:3115 and .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:208-212
claim: "Lines whose invariant id is `workflow`, `workflow-steps` or starts with `workflow.` report the declared workflow files"
actual: `workflow-chain` lines also report the declared workflow files but are excluded by this id set
fix: include `workflow-chain` in the listed invariant ids

FINDING 15
severity: P2
file: .skilled/commands/bots/assets/bots-create-presentation.txt:57
code: .skilled/commands/bots/assets/bots-create-confirm.yaml:51
claim: checkpoint template shows only `Bot`, `File`, `Next check`
actual: the confirm workflow's checkpoint `show` requires "Bot id, file path, the fields set and the recipe when one was used" — the fields set and the recipe are not in the template
fix: add `Fields` and `Recipe` lines to the checkpoint template

Verified consistent (no findings): verb/flag spellings and argument order for `run/enqueue/drain/answer/chat/remember/skill propose`; exit-code table (0-5) vs run-context.ts:39-46 and run-queue-and-answer.md:77-84; `schedule-not-cron`/`listen-channel-invalid`/`tool-path-invalid`/`tunnel-kind-invalid` refusal reasons; checker usage `bot-check.cjs <root> [--strict]`, its PASS/FAIL/WARN/INFO lines and 0/1/2 exits; `setup --check --json` document shape (steps + `next`) and 0/1 exits plus the `child-write-refused` handling; `--rebuild`/`--unregister`/`bots ui` correctly excluded from the read-only status route; auto/confirm YAML pairs agree step-for-step; confirm checkpoints gate the mutating verbs (run, schedule) and reads (status, doctor).

TOTAL 15
