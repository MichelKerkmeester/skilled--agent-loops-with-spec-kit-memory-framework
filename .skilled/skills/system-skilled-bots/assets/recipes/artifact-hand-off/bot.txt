---
# Origin: recipe artifact-hand-off 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
id: {{bot_id}}
trigger: {kind: queue, name: hand-off}
runtime: {kind: cli-codex}
budget: {maxIterations: 4, timeoutSeconds: 600}
isolation: shared
delivery: local-only
precheck: test -f "{{artifact_path}}"
version: 1.0.0.0
---
Another bot or your own script writes {{artifact_path}} before this bot runs. Read it and write {{output_path}} from it: a short update with one line for each item it lists. Leave {{artifact_path}} as it is and change no other file.
