---
# Origin: recipe review-then-fix 1.0.0.0 from the system-skilled-bots recipe gallery. This file is a copy made when the bot was created, so a later change to the recipe never reaches it.
id: {{bot_id}}
trigger: {kind: manual}
runtime: {kind: cli-codex}
budget: {maxIterations: 8, timeoutSeconds: 900}
isolation: shared
delivery: local-only
version: 1.0.0.0
---
Review the code under {{target_path}} and list each problem you find with its file, its line and the fix you propose. Then stop before you change anything: print one line that starts with [NEEDS-DECISION] and asks whether to apply the fixes you listed, and wait for the answer. When the answer is yes, apply only those fixes and run the tests that cover them. When it is no, change nothing.
