# 2026-12-06--manual-testing-playbook--sub-profile-and-memory

> mcp-aside-devtools · manual-testing-playbook--sub-profile-and-memory · claude-fable-5-2-on-claude-code-aside-2.26.1206.512-macos

---

## 1. OVERVIEW

Verdict: PASS.

Tally: 2 PASS.

The recorder wrote this folder from `outside the repository and not kept (verdicts.csv)`. A field the run did not capture reads "not recorded".

---

## 2. RESULTS

| Scenario | File | Runtime | Verdict | Reason | Evidence |
|---|---|---|---|---|---|
| ASD-028 | `repl-evidence/sub-profile-second-account.md` | not recorded | PASS | one evaluation exited 0 and printed listed true, url https://example.com/ and removed true; a second evaluation found no tab and no asd028 left | outside the repository and not kept (REPL transcript) |
| ASD-030 | `cli-lifecycle/memory-history-search.md` | not recorded | PASS | memory search exited 0 with a count of 5; Context Awareness was off, so history search exited 1 with 0 lines and the stderr line Context Awareness is disabled, which the scenario names as the expected result when it is off; a history search with Context Awareness on was not run | outside the repository and not kept (counts and exit codes only) |

---

## 3. CROSS-LINKS

| File | Contents |
|---|---|
| `results.csv` | The same verdicts, one row per scenario and runtime |
| `source.md` | Where the corpus and the raw evidence live |
