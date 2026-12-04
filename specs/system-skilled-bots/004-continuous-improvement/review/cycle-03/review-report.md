---
title: "Review Report: cycle 03, the slash commands and their assets"
description: "Three-lineage deep-review fan-out plus a SWE-2 max pass over the /bots:* and /doctor:bots commands, their workflow and presentation assets and the command metadata, checked against bots.cjs, the runtime and the mode packets, with the triage of every finding."
trigger_phrases:
  - "bots cycle 03 review report"
importance_tier: "normal"
contextType: "implementation"
---
# Review Report: cycle 03, the slash commands and their assets

## 1. RUN

| Field | Value |
|-------|-------|
| Target | The `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status` and `/doctor:bots` command docs, their auto, confirm and presentation assets, and `command-metadata.json` (21 files), checked against `.skilled/bin/bots.cjs`, `runtime/lib`, `scripts/bot-check.cjs` and the four mode packets |
| Base | `bcb5fc91ce8`, the integration head after cycle 02 |
| Lineages | `deepseek` (cli-pi DeepSeek V4.1 Flash max), `glm` (cli-pi GLM 5.3 Flash max), `luna` (cli-codex GPT-6 Luna xhigh fast), 2 iterations each, stop policy max-iterations; a separate `swe` pass (cli-devin SWE-2 max) in `review/cycle-03-swe/` |
| Runner | `fanout-run.cjs` exit 0, all three lineages fulfilled: deepseek 7 min, glm 8 min, luna 59 min. The fix waves ran beside luna, so it read some command files mid-change; its containment advisory named the orchestrator's own packet-doc edits and nothing was reverted |
| Merge | `fanout-merge.cjs`: P0 0, P1 2, P2 11, failed gates `coverage` and `scope` at the 2-iteration cap. The SWE pass adds 15 findings, most of them the same defects |
| Pre-check | `command-catalog-mirror-check.cjs` reported `/bots:schedule` description and argument hint differ from the command frontmatter before the run |

The triage below is the orchestrator's: each finding was read against the code before it was fixed, held or rejected.

---

## 2. TRIAGE

| Finding | Sev | Disposition | Evidence |
|---------|-----|-------------|----------|
| `/bots:schedule` workflows, presentation, hint and metadata omit `drain`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`, `--port` and `--team` (deepseek R1-2, glm R1-2/3/4, swe 4-10, catalog check) | P1 | Fixed `ae8e8a8a6af` | `parseArgs` schedule arm `bots.cjs:596-604`; `installer.ts:105-115` id prefixes; `schedule-lifecycle.md:39`. An intake install with `--team` had no input slot, so the flag was dropped and the install refused `intake-poll-team-invalid` |
| Schedule read-back quotes a status row the drain, daemon, tunnel and intake jobs never draw (swe 11, 12) | P1 | Fixed `ae8e8a8a6af` | `status.ts:342` ("never a bot row"), `:554` |
| `/bots:run` hint and metadata omit `--as` (deepseek R1-3) | P2 | Fixed `17979ce5370` | `VERB_SPECS.run`, `bots.cjs:238`; the run presentation usage line already had it |
| Run workflows and presentation omit `channel setup` (glm R1-1, deepseek R2-3, luna I1/I2, swe 1-3) | P1 | Fixed `c021911e95f` | `run.md:15`; `parseChannel` setup arm `bots.cjs:506-521` |
| Run steps double-quote operator text, so a quote or `$( )` in third-party chat text is expanded (glm R2-5) | P2 | Fixed `3e6c980b685` | `bots-run-auto.yaml:52-55`; single quotes now, plus a step on escaping |
| `/bots:status` calls itself read-only while a first read builds the index and applies retention (deepseek R1-1) | P1 to P2 | Fixed `6c0bdff0e31` (docs) | `openSnapshot`, `status.ts:489-497`; `rebuildIndex`. Rated P2 after triage: the route runs no mutating verb and the write is the CLI's designed read path; the claim was the defect |
| Status command and hub routing entry say a Bash allowlist limits the commands; the frontmatter grants plain `Bash` (deepseek R2-1) | P2 | Fixed `d68ecdc56a7` (docs); enforcement held as 07:00 question 23 | `mode-registry.json` `toolSurface.bashAllowlist`; `status.md:4` |
| `/doctor:bots` workflow block omits `workflow-chain` lines (swe 13, 14) | P2 | Fixed `bba9b328383` | `WORKFLOW_LINE`, `bots.cjs:3115`; `bot-check.cjs:208-212` |
| `/bots:create` confirm Cancel comes after the draft is written (deepseek R2-2); checkpoint display lacks fields and recipe (swe 15) | P2 | Fixed `afc51ae4893` | `bots-create-confirm.yaml:48-53`; the checkpoint placement is deliberate (`create.md:73`), so the cancel now says the draft stays |
| `/bots:status` hint shows `--all` beside every view (luna I2-2) | P2 | Rejected | The hint is the union of the views' flags; both workflows and the presentation table say `activity` and `routines` take only `--json`, and the CLI refuses `--all` there with exit 2 |

---

## 3. HANDED ON

None to the crate units: no finding touched the terminal screen.
