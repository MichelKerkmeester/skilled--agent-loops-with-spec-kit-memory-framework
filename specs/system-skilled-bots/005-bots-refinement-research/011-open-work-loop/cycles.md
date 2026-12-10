---
title: "Cycles: Bots refinement research open work loop"
description: "One row per refinement cycle, with its review area, executors, findings, fixes, held work, commits and gate results."
trigger_phrases:
  - "bots refinement cycles"
  - "bots open work loop cycles"
importance_tier: "normal"
contextType: "implementation"
---
# Cycles: Bots refinement research open work loop

The six-area rotation is runtime logic and CLI commands, docs against the code, slash commands and assets, CLI UX, tests, then terminal app UI and UX.

---

## 1. CYCLE LOG

| Cycle | Area | Executors and outcome | Findings (P0/P1/P2) | Fixed | Held | Commits | Gates |
|-------|------|-----------------------|---------------------|-------|------|---------|-------|

---

## 2. SCENARIO RESULTS

The current live-check report confirms drain and forget. The create and channel-listen results below use orchestrator-supplied evidence because the report file does not include those checks.

| Scenario | Command | Output | Verdict |
|----------|---------|--------|---------|
| Drain with one request left | `/bots:run drain` | CLI exit 1. stderr: “bots: 1 request(s) remain in the watched folder for the next pass”. Route: `STATUS=OK`. | PASS |
| Reject an invalid bot id | `/bots:create ../x` | `STATUS=FAIL ERROR="Invalid bot id: ../x"`. Git status was clean and no `bots/` directory was created. | PASS |
| Refuse a forget request | `/bots:run forget request` | `STATUS=FAIL` named `bots remember --forget <entry-id>`. Before and after `bots remember --list` outputs were unchanged. | PASS |
| Refuse channel listen through run | `/bots:run channel listen telegram` | `STATUS=FAIL` before the channel verb ran. | PASS |
