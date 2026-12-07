---
id: review-bot
trigger: {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}
runtime: {kind: cli-codex}
budget: {maxIterations: 2, timeoutSeconds: 60}
isolation: shared
delivery: local-only
version: 1.0.0.0
---
Review the task the event names and write nothing outside reviews/.
