---
# Origin: recipe commit-reviewer 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
id: {{bot_id}}
trigger: {kind: cron, expression: "{{schedule}}"}
runtime: {kind: cli-codex}
budget: {maxIterations: 6, timeoutSeconds: 900}
isolation: shared
delivery: local-only
secrets: github-token
version: 1.0.0.0
---
Review the commits on {{branch}} that landed since your last review. Read each diff with git, and for each commit write a short review to reviews/<short-sha>.md that says what changed, any bug or risk you see and one fix you suggest. Skip a commit that already has a review file. The vault secret github-token reaches you as SKILLED_BOT_SECRET_GITHUB_TOKEN: pass it as GH_TOKEN to gh only when you read the pull request behind a commit, and never print it or write it to a file. Change no file outside reviews/.
