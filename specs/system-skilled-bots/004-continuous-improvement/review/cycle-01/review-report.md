---
title: "Review Report: cycle 01, runtime logic and the bots CLI"
description: "Four-lineage deep-review fan-out over the bots CLI front door, the request queue and drain, and first-run setup, with the triage of every merged finding."
trigger_phrases:
  - "bots cycle 01 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 01, runtime logic and the bots CLI

## 1. RUN

| Field | Value |
|-------|-------|
| Target | `.skilled/bin/bots.cjs`, `runtime/lib/request-queue.ts`, `request-drain.ts`, `request-record.ts`, `first-run-setup.ts`, `setup-steps.ts` |
| Base | `587f2cb0707` |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max), `glm` (cli-pi GLM 5.3 Flash max), `luna` (cli-codex GPT-6 Luna xhigh fast), `swe` (cli-devin SWE-2 max), 3 iterations each, stop policy max-iterations |
| Runner | `fanout-run.cjs` exit 0, all four lineages fulfilled; `swe` took about 50 minutes, the others 6 to 21 |
| Merge | `fanout-merge.cjs`: verdict FAIL, P0 0, P1 5, P2 17, failed gates `coverage` and `scope`, `swe` pass 3 flagged unexamined by the merge |

The merged verdict counts every lineage finding as active. The triage below is the orchestrator's: each finding was read against the code before it was fixed, held or rejected.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| Operator enqueue takes the answer producer's dedupe slot (deepseek R1-P1-001) | P1 | Fixed `5be8a2e8941` | `deriveIdempotencyKey` uses `--key` raw and a resume keys on the bare item id (`request-record.ts:123,231`); the CLI now refuses `--source answer` and `--source git-commit` |
| Drain can run a request queued by another checkout with the same identity (luna I2-P1-001) | P1 | Held, operator question 16 | The queue is keyed by identity by design, so worktree commits may rely on the shared drain; `target.path` is never compared (`request-drain.ts:388`) |
| `bots enqueue --prompt` skips the secret-literal check (swe R2-P1-001) | P2 (from P1) | Held for the CLI UX cycle | Partly refuted: the drain quarantines such a request as `body-secret` before any run (`queued-run.vitest.ts`); the value does reach the 0600 queue file |
| Recycled pid keeps a dead claim alive (swe R1-P1-002, deepseek R2-P2-001) | P2 (from P1) | Held for the tests cycle | Needs pid reuse; a dead owner's sidecar is already removed (`request-queue.ts:385-398`). A start-time check would close it |
| Parked chain step never advances its chain on resume (swe R1-P1-001) | P1 | Rejected | Documented: "The resumed run never moves the chain" (USER-GUIDE, chain section) |
| Malformed drained request keeps `.json` in its id (glm I1-P2-001) | P2 | Fixed `52478d0d8d6` | The orphaned-claim and lost-claim lines strip the suffix (`request-drain.ts`, `drainQueue`) |
| Enqueue with an extra positional says `needs a bot id` (glm I1-P2-002) | P2 | Fixed `27bb7d0eae2` | `bots run a b` names the extra word; enqueue now does too |
| Setup record accepts a job undo without its id (luna I2-P2-001) | P2 | Fixed `ab0d5dea451` | `first-run-setup.ts:1240` and `channel-setup.ts:1150` read the field |
| `bots secret list` creates the state tree (swe R1-P2-003) | P2 | Fixed `f90bac17a23` | `ensureIdentityState` ran before the list branch (`bots.cjs:2472` at the base) |
| Secret prompt keeps Ctrl+C or Ctrl+D once a byte is typed (swe R2-P2-001) | P2 | Fixed `b4ad1642af7` | `bots.cjs:2562` aborts only on an empty buffer |
| Chain-lock wait past 10 s drops a step completion (swe R3-P2-001) | P2 | Held | `followChain` returns the fallback list on a lock timeout (`chain.ts:347`); needs contention past `CHAIN_LOCK_WAIT_MS` |
| Record write failure after apply drops undo provenance (swe R1-P2-002) | P2 | Held | Real edge: the rerun records the step as found with undo null (`setup-steps.ts:389`) |
| Setup lock refusal matched by another module's message text (glm I3-P2-003) | P2 | Held | Works today; a typed error from the lock module is the better fix |
| No keychain program reported as a usage error (deepseek R1-P2-001) | P2 | Rejected | Deliberate: `--store keychain` on a host without one is in `SECRET_USAGE_REASONS` |
| Intake port bounds differ between listen and install (deepseek R1-P2-002) | P2 | Rejected | Deliberate: `INTAKE_PORT_MIN` applies to an installed intake only (`bots.cjs:210`) |
| Setup help promises dependencies first (deepseek R3-P2-001) | P2 | Rejected | `setup-bootstrap.cjs` runs the `npm ci` commands before the step table |
| `workflow check` filters out non-workflow FAIL lines (swe R1-P2-001) | P2 | Rejected | Its usage line says it prints only the workflow files' lines; BOT.md failures are `/doctor:bots`' |
| Activity load-failure message names the wrong modules (swe R2-P2-002) | P2 | Held for the CLI UX cycle | Not yet read against the code |
| Empty-drain fast path duplicates the drain's pre-pass reads (swe R2-P2-003) | P2 | Held | Maintainability; covered by the drain tests today |
| Drain light-load list lives outside `LIGHT_VERBS` (swe R2-P2-004) | P2 | Held | Maintainability |
| Packet scaffold unfilled (glm I3-P2-004) | P2 | Fixed in the cycle 01 packet commit | The packet docs were written after the fan-out |

---

## 3. VERDICT

CONDITIONAL. No P0. The one P1 confirmed as a defect is fixed. The other P1s were refuted, rejected as documented behavior, or held as contract questions for the operator.
