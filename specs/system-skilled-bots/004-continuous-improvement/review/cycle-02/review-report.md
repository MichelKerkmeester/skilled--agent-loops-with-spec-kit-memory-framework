---
title: "Review Report: cycle 02, the docs and guides against the code"
description: "Three-lineage deep-review fan-out plus a SWE-2 max pass over the bots skill's docs and guides, checked against bots.cjs and the runtime, with the triage of every finding."
trigger_phrases:
  - "bots cycle 02 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 02, the docs and guides against the code

## 1. RUN

| Field | Value |
|-------|-------|
| Target | `SKILL.md`, `README.md`, `ARCHITECTURE.md`, `INSTALL-GUIDE.md`, `USER-GUIDE.md` and the mode packet references, checked against `.skilled/bin/bots.cjs` and `runtime/lib/*.ts` |
| Base | `d178b3546f0`, merged with `origin/system-skilled-bots` at `345b19f822e` before the fixes |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max), `glm` (cli-pi GLM 5.3 Flash max), `luna` (cli-codex GPT-6 Luna xhigh fast), 3 iterations each, stop policy max-iterations; a separate `swe` pass (cli-devin SWE-2 max) in `review/cycle-02-swe/` |
| Runner | `fanout-run.cjs` exit 0, all three lineages fulfilled: deepseek 6 min, glm 11 min, luna 33 min. Luna's containment check reported the orchestrator's own `ARCHITECTURE.md` edit, made while it ran; nothing was reverted |
| Merge | `fanout-merge.cjs`: verdict FAIL, P0 0, P1 1, P2 13, failed gate `coverage` (maintainability not reached at the 3-iteration cap). The SWE pass adds 4 P2 |

The merged verdict counts every lineage finding as active. The triage below is the orchestrator's: each finding was read against the code before it was fixed, held or rejected.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| `ARCHITECTURE.md` child-write-bar evidence cites stale `bots.cjs` lines (glm R1-P1-001); handler column and `main` citations stale (deepseek R2-P2-001) | P1 | Fixed `af697ab290b` | The CLI grew about 24 lines since `87f448f4a6b`; 134 anchors moved by git diff, 423 already right, 5 crate anchors in changed lines left for the screen units. Sampled: `main` 3287, `setupBarRefusal` 1892, `statusVerb` 2854, `drainVerb` 850, the five child-refusal lines 3339 to 3364 |
| Setup engine sentence cites imports and a closing brace (luna I3 P2) | P2 | Fixed `af697ab290b` | Now `channel-setup.ts:1072` (`runSteps`), `:1059` (`checkSteps`), `:1213` (`removalPlan`), `setup-steps.ts:374` |
| Run verb table omits the producer-owned source refusals (deepseek R1-P2-001, luna I1 P2) | P2 | Fixed `6ab95f00325` | `checkEnqueue`, `bots.cjs:405-411` |
| `secret-no-input` on Ctrl+C or Ctrl+D undocumented (deepseek R1-P2-002, glm R1-P2-001, luna I2 P2) | P2 | Fixed `9b763a09567` | `secretPromptBytes` and `readSecretFromPrompt`, `bots.cjs:2560-2591` |
| Keychain bound stated as 1984 bytes, enforced as a 4095-byte line (glm R2-P2-001) | P2 | Fixed in the guide `9b763a09567`; refusal text held | `secrets.ts:68,708-712`: the value travels hex-encoded, so the bound runs from about 1985 bytes (64-character name) to about 2017 (one character). The refusal's 1984 is a floor; rewording it is a CLI change for the UX cycle |
| Queue entry lists four producers and no enqueue refusals (swe 1, swe 2) | P2 | Fixed `9160c1ad8af` | `conversation.ts:32` chat source, `request-drain.ts` chain source |
| Identity folder list omits five folders (deepseek R3-P2-002) | P2 | Fixed `f36e76c982e` | `state-root.ts` `channelFolder`, `deliveryClaimFolder`, approvals, `grantsFolder`, `cursorFile` |
| Commit leg omits the master hook switch (swe 4) | P2 | Fixed `14bc7cc6277` | `hook-flags.sh:95-101`, `post-commit:148` |
| Status reference cites a `cli-json.md` the packet lacks (deepseek R2-P2-003) | P2 | Fixed `4c0cb308432` | The contract lives only in the 003 epic's folder; the runtime test pins the shape |
| Manual screen build drops `--locked` (deepseek R3-P2-001) | P2 | Fixed `97cd76b67ef` | `uiBuildOffer`, `bots.cjs:3198`. The CLI's own `ui-not-built` and `ui-unavailable` lines still print the command without `--locked`: held for the CLI UX cycle |
| Drain routing omits `claim-orphaned` (swe 3) | P2 | Fixed `17ba62195f3` | `ORPHANED_CLAIM_REASON`, `request-drain.ts:126`; `CLAIM_GRACE_MS`, `request-queue.ts:61` |
| README `version: 1.0.18.0` has no release entry (deepseek R2-P2-002) | P2 | Rejected | The frontmatter version is the doc's own, raised by the `doc-version-bump` commit gate on every edit; the version authority sentence is about `SKILL.md` |
| README says no mode or command runs `bots secret list` (luna I2 P2) | P2 | Rejected | True as written: no mode or command runs it. A bot child may run it, which `USER-GUIDE.md` already says |

---

## 3. VERDICT

CONDITIONAL. No P0. The one P1, the stale architecture anchors, is fixed. Every other finding is fixed in the docs or rejected with its evidence; the two held items are CLI text changes for the CLI UX cycle.
