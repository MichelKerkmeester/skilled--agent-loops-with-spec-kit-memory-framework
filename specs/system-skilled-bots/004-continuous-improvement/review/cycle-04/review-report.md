---
title: "Review Report: cycle 04, CLI UX"
description: "Three-lineage deep-review fan-out plus a SWE-2 max pass over the bots CLI's help, refusals, exit codes and setup flow, with the triage of every finding."
trigger_phrases:
  - "bots cycle 04 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 04, CLI UX

## 1. RUN

| Field | Value |
|-------|-------|
| Target | `.skilled/bin/bots.cjs` and the runtime text it prints: `runtime/lib/first-run-setup.ts`, `setup-steps.ts`, `secrets.ts` and `channel-setup.ts` |
| Base | `d69bb25f9fc`, the integration head after cycle 03 |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max), `glm` (cli-pi GLM 5.3 Flash max), `luna` (cli-codex GPT-6 Luna xhigh fast), 2 iterations each, stop policy convergence; a separate `swe` pass (cli-devin SWE-2 max) in `review/cycle-04-swe/` |
| Runner | `fanout-run.cjs` exit 0, all three lineages fulfilled: deepseek 8 min, glm 11 min, luna 42 min. The fix waves ran beside the lineages; glm's containment advisory named `first-run-setup.vitest.ts`, the orchestrator's own test edit, and nothing was reverted |
| Merge | `fanout-merge.cjs`: P0 0, P1 2, P2 16, failed gate `coverage` at the 2-iteration cap. The SWE pass adds 23 findings, several of them the same defects |

The triage below is the orchestrator's: each finding was read against the code before it was fixed, held or rejected. The two items cycle 02 held for this cycle were fixed first.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| Keychain refusal says 1984 bytes (held from cycle 02) | P2 | Fixed `396b39929a1` | `secrets.ts` `checkValue`: the bound is the 4095-byte line, so it runs from 1985 bytes to 2017 by name length |
| `ui-unavailable`, `ui-not-built`, `ui-contract-mismatch` and the `ui` usage line name `cargo build` without `--locked` (held from cycle 02) | P2 | Fixed `0cbaa7a219b`, `33846770add` | `bots.cjs` `uiBuildOffer` and setup run the locked build |
| Setup commit-trigger step names `/doctor:git setup`, a read-only route, as the hook installer (deepseek) | P1 | Fixed `f933c133baf` | `doctor/git.md` setup row: "with nothing written"; the user guide names `install-git-hooks.sh` |
| Not-found removals exit 0, 2 or 4 by verb (glm P1, deepseek, swe 15) | P2 | Held, question 24 | Documented per verb; rated P2 because each code is documented |
| `bots setup --check` shows a pending channel as missing with no detail (deepseek) | P2 | Fixed `0bfa5256135` | `first-run-setup.ts` channel check dropped the rows `checkChannel` returned |
| Channel `--secret` takes a name the vault refuses, caught after the prompt (deepseek, swe 4) | P1 (swe) / P2 | Fixed `ba9f6cb3395` | `parseChannel` had no name check; `intake listen` did |
| Grant expiry refusals give no next step (deepseek) | P2 | Fixed `14325713c09` | `answer.ts` returned the bare reason |
| Channel setup roster step fails with no `--as` hint (glm) | P2 | Fixed `dd3ad4859d1` | `channel-setup.ts` `rosterStep` |
| `channel roster list` prints a dead-end `no roster` (glm) | P2 | Fixed `5b424a271d1` | Every other empty read prints an `EMPTY_TEACHING` line |
| `enqueue` takes `--event-id` and `--key` together and the key wins (swe 1) | P1 | Fixed `d91b4451087` | `deriveIdempotencyKey` prefers the key |
| `bots <typo> --help` exits 0 with the usage (swe 13) | P2 | Fixed `d91b4451087` | `parseArgs` returned help before the verb lookup |
| `identity-unknown` has no remedy on inbox, routines and the switch verbs (swe 2) | P1 | Fixed `a8866cd4ae9` | Those paths built the line from the bare reason, bypassing `describeRefusal` |
| Own tunnel still walks the cloudflared tool step (swe 7) | P1 | Fixed `085d97e5f57` | `channel-setup.ts` whatsapp step list |
| `channel send` to an unlinked chat names no link command (swe 21) | P2 | Fixed `1d13f569f2e` | `bots.cjs` channel send branch |
| `channel setup --remove` takes `--as` silently (swe 14) | P2 | Fixed `7d7afc1e215` | Its three siblings were refused |
| Bad `--hostname`, malformed `--expires`, broken store exit codes (deepseek, swe 3, 5, 6) | P1 (swe) / P2 | Held, question 24 | Documented exit codes; a contract sweep |
| State root differs between `bots setup` and the reads under an exported `SKILLED_BOTS_STATE_ROOT` (swe 11) | P1 (swe) | Held, question 25; not confirmed | Needs a runtime-logic read of `state-root.ts` |
| Bare `child-write-refused` line (glm) | P2 | Rejected | The user guide documents the bare line as deliberate for verbs with no read form |
| `bots setup --help` refused inside a bot run (luna) | P2 | Rejected | Every `bots setup` form is refused inside a run, as documented |
| Keychain program resolved from `PATH` (deepseek) | P2 | Rejected | Whoever controls `PATH` controls every program the CLI starts |
| `resolveSecret` invalid-name hint, secret-name grammar in the refusal, index path in store errors, `--port` ranges, setup waiting line, `remember --list` extra flags, keychain-less hint, listen probe remediation, `setup --as`, chat usage scoping, state-root warning, setup record path on a run, whatsapp challenge text, commit-trigger check ignores the hook, first-run config echo (deepseek, glm, luna, swe) | P2 | Held | Cheap but each needs its own test and doc sweep; left for a later CLI cycle |
