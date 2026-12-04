---
title: "Cycles: Continuous improvement loop for system-skilled-bots"
description: "One row per overnight cycle: its area, executors and their outcome, findings by severity, fixed and held items, commits and gate numbers."
trigger_phrases:
  - "continuous improvement cycles"
  - "bots overnight cycle log"
importance_tier: "normal"
contextType: "implementation"
---
# Cycles: Continuous improvement loop for system-skilled-bots

The rotation is: 1 runtime logic and CLI commands, 2 the docs and guides against the code, 3 the slash commands and their assets, 4 CLI UX (help, errors, setup), 5 tests, then back to 1 with a new focus. Each cycle's review or research state is under `review/cycle-NN/` or `research/cycle-NN/`.

---

## 1. CYCLE LOG

| Cycle | Area | Executors and outcome | Findings (P0/P1/P2) | Fixed | Held | Commits | Gates |
|-------|------|-----------------------|---------------------|-------|------|---------|-------|
| 01 | 1. Runtime logic and CLI commands: `bots.cjs`, request queue, drain and record, first-run setup and setup steps | Review fan-out, 3 iterations each, all fulfilled: cli-pi DeepSeek V4.1 Flash max (6 min, 5 findings), cli-pi GLM 5.3 Flash max (10 min, 4), cli-codex Luna xhigh fast (21 min, 2), cli-devin SWE-2 max (about 50 min, 10; pass 3 flagged unexamined by the merge). Fix workers: DeepSeek 1 (finished), GLM 2 (finished), Luna 2 (finished; its sandbox cannot create a scratch keychain, so its secrets run had 1 environment failure that passes outside), SWE 1 (finished). The full `opencode-go/glm-5.3` smoke test ran before the 01:00 correction and answered `Model unavailable`; GLM ran on Flash only after that | Merged: 0 / 5 / 17. After triage: 1 P1 confirmed and fixed; 1 P1 held as a contract question; 1 P1 refuted to P2; 1 P1 (recycled pid) merged into a P2; 1 P1 rejected as documented | 6: enqueue producer-owned sources (P1), drained malformed request id, enqueue extra argument, setup record undo field, secret list writes no state, secret prompt Ctrl+C after typing | Cross-checkout drain (question 16); resume key namespace (question 17); enqueue `--prompt` secret check; recycled pid sidecar; chain-lock timeout; undo provenance after a failed record write; setup lock text match; activity load message; drain fast-path duplication; light-load list. Rejected: chain resume, workflow check filter, keychain exit code, intake port bounds, setup help order | `5be8a2e8941`, `52478d0d8d6`, `27bb7d0eae2`, `ab0d5dea451`, `f90bac17a23`, `b4ad1642af7`, plus the packet commit | On `b4ad1642af7`: npm test 73 files, 1628 passed (baseline 1614), exit 0; typecheck exit 0; playbook PASS scenarios=58 violations=0; packet strict RESULT: PASSED; `bots/` unchanged, so no `/doctor:bots` run |
| 02 | 2. The docs and guides against the code: `SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `USER-GUIDE.md`, the mode packet references and the request catalog entries, against `bots.cjs` and `runtime/lib` | Review fan-out, 3 iterations each, all fulfilled: cli-pi DeepSeek V4.1 Flash max (6 min, 7 findings), cli-pi GLM 5.3 Flash max (11 min, 3), cli-codex Luna xhigh fast (33 min, 4); separate cli-devin SWE-2 max pass (finished, 4). Fix workers: DeepSeek 2, GLM 3, SWE 2, Luna 1, all finished. The 134 architecture anchors were moved by a git-diff script, not a worker (ADR-004) | Merged: 0 / 1 / 13, plus 4 SWE P2. After triage: the P1 (stale `ARCHITECTURE.md` anchors) confirmed and fixed; 11 distinct P2 confirmed and fixed; 2 P2 rejected | 10: architecture anchors and the setup engine call sites (P1), enqueue refusals in the run verb table, secret prompt abort and keychain bound, every request producer, identity folder list, master hook switch, status JSON pointer, `--locked` manual build, `claim-orphaned` in the drain entry | Keychain refusal text says 1984 (a floor of the real 1985 to 2017 byte bound) and the CLI's `ui-not-built`/`ui-unavailable` lines omit `--locked`: both CLI text changes for cycle 04. Five crate anchors in `ARCHITECTURE.md` inside lines the screen units are changing (section 2). Rejected: README frontmatter version (doc's own version, raised by the commit gate), README `secret list` sentence (true as written) | `af697ab290b`, `6ab95f00325`, `9b763a09567`, `9160c1ad8af`, `f36e76c982e`, `14bc7cc6277`, `4c0cb308432`, `97cd76b67ef`, `17ba62195f3`, plus the packet commit | On `17ba62195f3`: npm test 73 files, 1628 passed (cycle 01 head 1628, doc-only cycle), exit 0; typecheck exit 0; playbook PASS scenarios=58 violations=0; packet strict RESULT: PASSED; `bots/` unchanged, so no `/doctor:bots` run |
| 03 | 3. The slash commands and their assets: the `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status` and `/doctor:bots` command docs, their auto, confirm and presentation assets and `command-metadata.json`, against `bots.cjs`, the runtime, `bot-check.cjs` and the mode packets | Review fan-out, 2 iterations each: cli-pi DeepSeek V4.1 Flash max (7 min, 4 findings, fulfilled), cli-pi GLM 5.3 Flash max (8 min, 5, fulfilled), cli-codex Luna xhigh fast (59 min, 2 findings, fulfilled; its containment advisory named the orchestrator's own packet-doc edits, nothing reverted). Merge: P0 0, P1 2, P2 11, failed gates coverage and scope at the 2-iteration cap; separate cli-devin SWE-2 max pass (finished, 15). Fix workers: DeepSeek 2, GLM 3 (one first run stopped at Gate 3 and was rerun with the gate pre-resolved), SWE 1, all finished; the metadata, index-row and bridge edits were the orchestrator's | Distinct after dedupe: 0 / 3 / 7 (P1: the schedule id and flag surface, the schedule read-back of jobs that draw no status row, the run workflows' missing `channel setup`; the status read-only claim came in as P1 and was rated P2 after triage) | 8: schedule ids, flags and read-back (P1), `--as` in the run hint, `channel setup` in the run workflows (P1), single-quoted operator text, what a status read writes, declared Bash allowlist, `workflow-chain` in the doctor block, create cancel keeps the draft | Narrowing the plain `Bash` frontmatter grant to the declared allowlist (question 23). Rejected: `/bots:status` hint shows `--all` beside every view (the hint is the union; inputs state the per-view flags) | `ae8e8a8a6af`, `17979ce5370`, `c021911e95f`, `3e6c980b685`, `6c0bdff0e31`, `d68ecdc56a7`, `bba9b328383`, `afc51ae4893`, plus the packet commit | On `d68ecdc56a7` (later commits touch command docs only, which no runtime test reads): npm test 73 files, 1628 passed (cycle 02 head 1628), exit 0; typecheck exit 0. On the final head: playbook PASS scenarios=58 violations=0; `compiled-route-sync.cjs --check` exit 0 (all 9 hubs resolve, 69 served copies match); runtime mirror checks PASS (271 mirrors, 51 prompts per runtime); command catalog check shows no `/bots:` divergence; packet strict RESULT: PASSED; `bots/` unchanged, so no `/doctor:bots` run |

---

## 2. HANDED TO THE CRATE UNITS

Terminal-app UI findings belong to the 020 units. Each row is research for them, not a fix made here.

| Cycle | Finding | For unit | Evidence |
|-------|---------|----------|----------|
| 01 | None: cycle 01 found no terminal-app UI defect | - | - |
| 02 | Five `ARCHITECTURE.md` crate anchors (`layout/overlay.rs:191`, `:221`, `:225`, `components/first_run.rs:47`, `:55`) sit inside lines changed since `87f448f4a6b`, so the git-diff remap left them; re-cite them when the screen units next touch the map | 020 screen units | `review/cycle-02/review-report.md` |
| 03 | None: cycle 03 found no terminal-app UI defect | - | - |

---

## 3. ROUTE NOTES

| Cycle | Route | Note |
|-------|-------|------|
| 01 | Fix workers beside live lineages | The first fix wave ran while the Luna and SWE lineages were still reviewing, so those two read some files mid-change. Write containment reports such edits and reverts nothing; both lineages completed |
| 01 | cli-opencode `opencode-go/glm-5.3` (full model) | Smoke test run on the full model before the 01:00 correction; it answered `provider.no-route` / `Model unavailable: opencode-go/glm-5.3`. Not used again: the GLM lane is GLM 5.3 Flash at max |
| 01 | cli-pi `llmgateway/glm-5.3-flash` max | Smoke test passed (`SMOKE OK 139`) |
| 01 | cli-pi `llmgateway/deepseek-v4.1-flash-1017` max | Smoke test passed (`SMOKE OK 139`) |
| 01 | cli-codex `gpt-6-luna` xhigh fast | Smoke test passed (`SMOKE OK 139`) |
| 01 | cli-devin `swe-2-max` | Smoke test passed in the coordinator's run of `devin-swe-worker.sh` |
| 03 | cli-pi `llmgateway/glm-5.3-flash` max fix worker | A brief with no spec-folder line made the worker stop at Gate 3 and ask; rerun with the gate named as pre-resolved, it finished. Fix briefs now open with that line |
| 03 | Fix workers beside the luna lineage | The fix waves ran while luna reviewed, so it read some command files mid-change, as in cycle 01 |
