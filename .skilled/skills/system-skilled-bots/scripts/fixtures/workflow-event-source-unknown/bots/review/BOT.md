---
id: review
trigger: {kind: manual}
runtime: {kind: cli-codex}
budget: {maxIterations: 4, timeoutSeconds: 600}
isolation: shared
delivery: local-only
precheck: "test -f notes/ready.md"
---
Review the sorted issues and note the next step.
