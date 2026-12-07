---
# Origin: recipe ci-queue-worker 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
id: {{bot_id}}
trigger: {kind: queue, name: "{{queue_name}}"}
runtime: {kind: cli-codex}
budget: {maxIterations: 4, timeoutSeconds: 600}
isolation: shared
delivery: local-only
version: 1.0.0.0
---
Each run carries one CI event in its prompt. Read it, find the job or test it names as failing and append one paragraph to triage/notes.md that says what failed, the most likely cause and the file to look at first. Create the file if it is missing. Change no other file.
