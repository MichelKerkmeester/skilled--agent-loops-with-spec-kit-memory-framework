---
# Origin: recipe nightly-report 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
id: {{bot_id}}
trigger: {kind: cron, expression: "{{schedule}}"}
runtime: {kind: cli-codex}
budget: {maxIterations: 4, timeoutSeconds: 600}
isolation: shared
delivery: local-only
version: 1.0.0.0
---
Write tonight's report to {{report_path}}, and create its folder if it is missing. Give it three short sections: the commits merged since the last report, the pull requests still open and any check that is failing. Replace the file each night rather than adding to it. Change no other file.
