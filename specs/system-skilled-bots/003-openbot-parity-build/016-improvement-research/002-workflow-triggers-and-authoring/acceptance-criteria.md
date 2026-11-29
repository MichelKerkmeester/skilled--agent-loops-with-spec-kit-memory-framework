---
title: "Acceptance Criteria: Phase 16.2: workflow-triggers-and-authoring"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "workflow triggers and authoring acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring"
    last_updated_at: "2026-11-29T14:31:26Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-workflow-triggers-and-authoring"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16.2: workflow-triggers-and-authoring

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the three variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/002-workflow-triggers-and-authoring; R=$C/research
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given phase 015 on `system-skilled-bots`, When the run is about to start, Then 015's findings registry reads 0 P0 and 0 P1 and 015's folder validates | `node -e "const s=require('./$P/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $P/015-deep-review --strict` prints `RESULT: PASSED`. This is the gate on every other row: the research reads the final reviewed code or it does not start Observed 2026-11-29: printed `0 0` and `RESULT: PASSED` at 2026-11-29T16:17Z, before the run | Met | - |
| AC-002 | REQ-002 | Given the run's root config and the dispatch record, When both are read, Then the config records the stop policy, the expansive depth mode and the two-lineage matrix, and the record holds one row per lineage | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort\|\|'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations expansive vibe cli-mistral-vibe deepseek-flash - 15, fable cli-claude-code claude-fable-5-2 medium 5`, or after the fallback in plan.md section 7 the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 15` in place of the `vibe` entry. `rg -c '^\| fable \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 \|' $C/implementation-summary.md` prints `1`, and `rg -c -e '^\| vibe \| cli-mistral-vibe \| deepseek-flash \| max \| 15 \|' -e '^\| pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017 \| max \| 15 \|' $C/implementation-summary.md` prints `1`. Each Dispatches row is written from its lineage's `invocation-metadata.json` `effectiveConfig`. The Vibe row's effort reads `max` because its roster row fixes it [SOURCE: .vibe/config.toml:20] Observed 2026-11-29: printed `max-iterations expansive vibe cli-mistral-vibe deepseek-flash - 15, fable cli-claude-code claude-fable-5-2 medium 5`, and both greps printed `1` | Met | - |
| AC-003 | REQ-003 | Given the finished run, When its merged and lineage registries and its iteration files are read, Then they hold twenty iterations, five of them Fable's | `node -e "const fs=require('fs'),d='$R/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `20 5 20`: the merged registry's total, the Fable lineage's own count and the iteration files across every lineage. The merged registry sums every lineage's own count [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs:908], and each lineage counts distinct iteration records in its own state log [SOURCE: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs:2934]. A fan-out root keeps no iteration state log of its own Observed 2026-11-29: printed `20 5 20` | Met | - |
| AC-004 | REQ-004 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every row has seven filled cells | `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| WF-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| WF-[0-9]{2} \|([^\|]*[^\| ][^\|]*\|){6}$' $R/research.md` prints the same number. How many rows the table holds is a finding of the research, so the row is a relation and not a number Observed 2026-11-29: printed `1`, `20` and `20` | Met | - |
| AC-005 | REQ-005 | Given the ranked table, When each row is read, Then it has a value, a cost, at least one citation and a plan seed | `rg -c '^\| WF-[0-9]{2} \|([^\|]+\|){2} [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c -e '^\| WF-[0-9]{2} \|([^\|]+\|){4}[^\|]*SOURCE: [^\|]+:[0-9]' -e '^\| WF-[0-9]{2} \|([^\|]+\|){4}[^\|]*https?://' $R/research.md` each print the row count AC-004 printed. AC-004's seven-cell count proves only that every cell, the Plan seed cell included, holds at least one character other than a space. Whether each plan seed names its scope, its files and its first acceptance check is read by hand at the close Observed 2026-11-29: both printed `20`, and a hand read of all 20 Opportunity and Plan seed cells found scope, files and a first check in each, after two Vibe seeds were aligned to the intake file WF-09 names | Met | - |
| AC-006 | REQ-006 | Given the working tree after the run, When its changes are listed, Then none sits outside this folder apart from the generated metadata of `016-improvement-research/` and of the build parent | `ls $R/research.md` exits 0, so the run has happened, and `rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/00[12]-[^/]+/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/(graph-metadata\|description)[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/(graph-metadata\|description)[.]json$' <(git status --porcelain)` prints `0`. The input is a process substitution rather than a shell pipe, so the cell holds no pipe and the command runs as written Observed 2026-11-29: `ls` exited 0 and the count printed `0` | Met | - |
| AC-007 | REQ-007 | Given this folder after the run and the close, When strict validation runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. The `SOURCE_TAGS` rule in that run also checks that every `[SOURCE: path:line]` tag under `research/` resolves Observed 2026-11-29: printed `RESULT: PASSED` | Met | - |
| AC-008 | REQ-008 | Given `research/research.md`, When its citations are counted, Then each of the three sources appears | `rg -c -e '[.]skilled/bin/bots[.]cjs' -e 'system-skilled-bots/runtime/lib/' $R/research.md`, `rg -c 'context/OpenBot-main/' $R/research.md` and `rg -c 'https?://' $R/research.md` each print at least `1` Observed 2026-11-29: printed `37`, `6` and `21` | Met | - |
| AC-009 | REQ-009 | Given the ranked table, When its rows are searched for the excluded items, Then no row proposes a desktop app, a research skip list or a browser computer per bot | `rg -c --include-zero -i -e '^\| WF-[0-9]{2} \|.*desktop app' -e '^\| WF-[0-9]{2} \|.*skip list' -e '^\| WF-[0-9]{2} \|.*browser computer' $R/research.md` prints `0` Observed 2026-11-29: printed `0` | Met | - |
| AC-010 | REQ-010 | Given the ranked table, When its rows are searched for one bot driving another, Then no row lets a bot start, queue, schedule or answer another bot | `rg -c --include-zero -i '^\| WF-[0-9]{2} \|.*(starts? another bot\|queues? another bot\|schedules? another bot\|answers? another bot\|bot-to-bot)' $R/research.md` prints `0`, and each row is also read by hand at the close, because a regex cannot prove the absence of a design Observed 2026-11-29: printed `0`, and a hand read of all 20 rows found every row operator-started, read-only or run by the operator-side runtime. WF-10, the declared chain the drain follows under the approved hash, is the judgement row and is flagged in `research/research.md` section 13 | Met | - |
| AC-011 | REQ-011 | Given `research/research.md`, When the seven areas the topic names are searched, Then each one is covered: external event triggers, event-to-run intake, a create-workflow command, templates and a recipe gallery, multi-bot composition under the child-write bar, hub and advisor routing and `/doctor:bots` checks | `for t in webhook polling signature replay 'bots:author' recipe 'doctor:bots' advisor; do rg -c -i -- "$t" $R/research.md; done` prints eight counts of at least `1` Observed 2026-11-29: printed `25`, `7`, `11`, `13`, `7`, `20`, `7` and `8` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

Every row is Met with the evidence observed on 2026-11-29.
<!-- /ANCHOR:closure -->
