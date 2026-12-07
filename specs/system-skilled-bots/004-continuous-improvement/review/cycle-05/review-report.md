---
title: "Review Report: cycle 05, tests"
description: "Three-lineage deep-review fan-out plus a SWE-2 max pass over the bots runtime tests, with the mutation proof and triage of every finding."
trigger_phrases:
  - "bots cycle 05 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 05, tests

## 1. RUN

| Field | Value |
|-------|-------|
| Target | The vitest suite under `runtime/tests/` against `runtime/lib/` and `.skilled/bin/bots.cjs`, weighted to the files cycles 01 to 04 changed: `answer.ts`, `channel-setup.ts`, `first-run-setup.ts`, `request-drain.ts`, `secrets.ts`, `setup-steps.ts` and `bots.cjs` |
| Base | `bd643b759d4`, the integration head after cycle 04 |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max), `glm` (cli-pi GLM 5.3 Flash max), `luna` (cli-codex GPT-6 Luna xhigh fast), 2 iterations each, stop policy max-iterations; a separate `swe` pass (cli-devin SWE-2 max) in `review/cycle-05-swe/` |
| Runner | deepseek finished in 5 min and glm in 9 min. luna wrote both iterations by 37 min, but its lineage synthesis was still running at 50 min, past the 40-minute cap, so the run was stopped and triage used its two iteration files |
| Merge | `fanout-merge.cjs`: P0 0, P1 2, P2 12, failed gate `coverage` at the 2-iteration cap. The SWE pass adds 10 findings, three of them the same gaps |

The triage below is the orchestrator's. Before a gap was filled, the code was changed in place from a scratch copy, the suites that could see it were run green, and the copy was restored with an empty diff. The new test was then shown red under the same change.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| `channel roster --as`, the `channel drain` and `channel listen` takes-no guards and the `setup --remove` secret, tunnel and hostname arms have no test (deepseek, glm) | P1 | Fixed `c00be69b488` | Deleting all of them left `cli-run`, `cli-channel`, `cli-channel-setup` and `channel` green, 97 tests |
| `bots <typo> --help` exit checked only at parse level (deepseek, glm) | P1 | Fixed `c00be69b488` | An end-to-end run now pins exit 2 and no usage |
| A no-resume answer must drop a resume an earlier answer queued (swe 4) | P1 | Fixed `17656056470` | Deleting the unlink left 54 of 55 answer tests green; only the new test fails |
| The drain stops on an environment refusal only when no run exists (swe 5) | P1 | Fixed `1b0aa26270f` | Dropping the run id check left the queue and queued-run suites green |
| The secret verb is untested (swe 1) | P1 | Partly rejected; the real gap fixed `855ffb33270` | `secrets.vitest.ts` drives set, list and forget through the CLI. Removing the trim and the carriage return drop left it green, so that part is now pinned |
| The chat transcript output is untested (swe 2) | P1 | Rejected | `cli-chat.vitest.ts` asserts `(no reply yet)` and the torn-line warning |
| The answer id guard has no traversal test (swe 3) | P1 | Held | Read, not run: without the guard the lock would be taken outside the folder and released in the `finally`, so no state a test reads would change; a later tests cycle can assert it with a lock seam |
| Answer race barrier and elapsed check use the wall clock (deepseek, luna, swe 9) | P2 | Barrier fixed `d4d672079ec`; elapsed and intake deadline held | With one child pointed at a ready file that never appears, the old test passed; the child now exits 3 |
| Enqueue identity refusal asserts only a non-zero exit (deepseek) | P2 | Fixed `444a6de0c60` | The sibling test pins 4 |
| The origin remote remedy in the identity refusal is unprotected (luna) | P2 | Fixed `1854982433e` | Dropping it from the line left the tests green |
| The grant is not checked at its expiry (luna) | P2 | Rejected | Changing `>=` to `>` at the expiry fails `approval-ladder.vitest.ts` "asks again at the hour" |
| The channel link `--as` checks run only on Darwin (luna) | P2 | Rejected | macOS is the supported host and the pty helper uses `script`, the finding's own downgrade trigger |
| The keychain kill asserts an elapsed bound under 15 s (deepseek, glm) | P2 | Rejected | It is the only check that the kill fires near 10 s rather than when the fake's sleep ends, and it did not fail in any run tonight |
| The drain verb's claimed and remaining warnings are unasserted (swe 7) | P2 | Fixed `562d397b376` | Deleting the claimed warning left the suite green |
| The `--with` fan-out is untested (swe 6) | P2 | Held | A later tests cycle |
| The channel setup manual sheet and handshake check gates survive mutation (swe 10) | P2 | Held | A later tests cycle |
| `race.vitest.ts` asserts a probabilistic lost-claim count (swe 8) | P2 | Held | A later tests cycle |
| The handshake mismatch test asserts only the prefix (the fix worker) | P2 | Fixed `408d4724d33` | The reason assertions moved into the existing test |

### Cycle 04 P2s

| Item | Disposition |
|------|-------------|
| `remember --list` takes `--type` and `--as` | Fixed `b67efe8bbad` |
| `channel listen` probe failures name no fix | Fixed `fab6107452b` |
| Secrets index refusals name no file | Fixed `043e98b99af` |
| Keychain-less host not pointed at the file store | Fixed `779b918d66e` |
| Secret name refusal gives no grammar | Fixed `ca3be0c855c` |
| WhatsApp 200 with the wrong echo reads `HTTP 200` | Fixed `79e6ddb099b` |
| `resolveSecret` advises setting a name the vault refuses | Fixed `e8348daf316` |
| `--port` ranges differ between intake listen and an installed intake | Rejected: deliberate, a foreground listener against an installed job |
| `chat` usage line scopes `--conversation` wrongly | Held: `terminal-screen.md` quotes the line and is out of bounds |
| Setup waiting line, commit-trigger check ignoring the hook, first-run config echo, `setup --as`, setup record path on a run, state-root warning | Held for a later CLI cycle; the state root is question 25 |

---

## 3. CRATE

No crate test idea came up; the crate was out of bounds for this cycle.
