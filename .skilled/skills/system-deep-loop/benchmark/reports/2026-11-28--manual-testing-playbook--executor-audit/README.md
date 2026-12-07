# 2026-11-28--manual-testing-playbook--executor-audit

> system-deep-loop · manual-testing-playbook--executor-audit · Mistral Vibe deepseek-flash workers on macOS, node 26, no tty

---

## 1. OVERVIEW

Verdict: FAIL.

Tally: 2 PASS, 1 FAIL.

The recorder wrote this folder from `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-deep-loop.csv`. A field the run did not capture reads "not recorded".

---

## 2. RESULTS

| Scenario | File | Runtime | Verdict | Reason | Evidence |
|---|---|---|---|---|---|
| DLR-002 | `executor/executor-audit.md` | not recorded | PASS | Suite exits 0 with 99 passed and 0 failed. Every function and type the feature catalog names still exists in lib/deep-loop/executor-audit.ts, including validateExecutorDispatchAllowed at line 1027, buildExecutorAuditRecord at line 1184, emitDispatchFailure at line 1404 and runAuditedExecutorCommand at line 1589. | specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/DLR-002.txt |
| DLR-023 | `fanout/fanout-config-schema.md` | not recorded | FAIL | Suite exits 0 with 112 passed and 0 failed. The scenario's 36 is a stale count, the real count is 112. The four executor-config.ts anchors exist at lines 1069, 1146, 1266 and 1378 and the lineageId spread at executor-audit.ts line 1207 is conditional. Missing case: no test covers the expanded-label collision in parseFanoutConfig, the only collision assertion in the suite is the compiled-manifest one at line 946. | specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/DLR-023.txt |
| DLR-064 | `executor/research-claude-config-dir.md` | not recorded | PASS | Both suites exit 0. dispatch-iteration.vitest reports 47 passed and 2 skipped, the 2 skips being the two dispatch cases the scenario names under the Claude ancestry guard. executor-audit-cli-branch-receipts.test reports 9 passed and 0 skipped including the research case. The flag is validated before the prompt is read and exported as CLAUDE_CONFIG_DIR. | specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/transcripts/DLR-064.txt |

---

## 3. CROSS-LINKS

| File | Contents |
|---|---|
| `results.csv` | The same verdicts, one row per scenario and runtime |
| `source.md` | Where the corpus and the raw evidence live |
