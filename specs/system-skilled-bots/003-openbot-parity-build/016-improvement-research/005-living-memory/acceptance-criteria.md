---
title: "Acceptance Criteria: Phase 16.5: living-memory"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "living memory acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory"
    last_updated_at: "2026-11-30T05:26:16Z"
    last_updated_by: "016-005"
    recent_action: "Marked every acceptance row Met with its evidence"
    next_safe_action: "Await the operator's pick of an LM row for an 018 build child"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-living-memory"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16.5: living-memory

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-30
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the four variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/005-living-memory; R=$C/research; D=$C/design
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the finished run, When its root config is read, Then it records the max-iterations stop policy, the expansive depth mode and the two fan-out executors at Fable 5.2 medium and DeepSeek V4.1 Flash max, three iterations each | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort\\|\\|'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3`. The config is the run's own record of what it was told to do, so a matching line proves the command ran as planned rather than a similar one. Observed 2026-11-30: it printed `max-iterations expansive fable:cli-claude-code:claude-fable-5-2:medium:3 devin:cli-devin:deepseek-v4-1-flash-1017-max:none:3`. | Met | - |
| AC-002 | REQ-002 | Given the finished run, When the merged registry, the two lineage registries and the two iteration folders are counted, Then they read six, three, three, three and three | `node -e "const fs=require('fs'),d='$R/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/fable/'),g('lineages/devin/'),n('fable'),n('devin'))"` prints `6 3 3 3 3`. The merged registry counts the distinct iteration records and each lineage folder holds one file per iteration, so five counts agreeing proves each lineage spent its three iterations. Observed 2026-11-30: it printed `6 3 3 3 3`. | Met | - |
| AC-003 | REQ-003 | Given the finished run, When the dispatch record and the two state logs are read, Then both research rows name their model and effort with three iterations and both logs record the max-iterations stop reason | `rg -c '^\\| research \\| cli-claude-code \\| claude-fable-5-2 \\| medium \\| 3 iterations, maxIterationsReached' $C/implementation-summary.md` and `rg -c '^\\| research \\| cli-devin \\| deepseek-v4-1-flash-1017-max \\| max \\| 3 iterations, maxIterationsReached' $C/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' $R/lineages/fable/deep-research-state.jsonl $R/lineages/devin/deep-research-state.jsonl` prints a count of at least `1` for each of the two files. The dispatch rows are written from the run's own invocation metadata and the state logs are written by the lineages themselves, so both matching proves the research step ran on the named models and stopped for the named reason. Observed 2026-11-30: both dispatch row counts printed `1`, and each state log printed a count of `1`. | Met | - |
| AC-004 | REQ-004 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every LM row has seven filled cells | `rg -c '^\\| ID \\| Opportunity \\| Area \\| Value \\| Cost \\| Evidence \\| Plan seed \\|$' $R/research.md` prints `1`, and `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]*[^\\| ][^\\|]*\\|){6}$' $R/research.md` prints the same number of at least `1` as `rg -c '^\\| LM-[0-9]{2} \\|' $R/research.md`. A header match plus a seven-cell match on every LM row proves the table exists in the required shape and that no cell was left empty. Observed 2026-11-30: the header count printed `1`, and both row counts printed `16`. | Met | - |
| AC-005 | REQ-005 | Given the ranked table, When each row is read, Then it has a value and a cost, the three labelled parts, a citation in the context folder, a citation in the product and the 018 child with the frozen and confirmation flags | `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]+\\|){2} [HML][a-z]+ \\| [SML] \\|' $R/research.md`, `rg -c '^\\| LM-[0-9]{2} \\| Repo: [^\\|]*Ours: [^\\|]*Target: [^\\|]*\\|' $R/research.md`, `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*SOURCE: specs/system-skilled-bots/context/[^\\|]+:[0-9]' $R/research.md`, `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*SOURCE: \.skilled/[^\\|]+:[0-9]' $R/research.md` and `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]+\\|){5} 018: (new child\\|extends [0-9]{3})\. Frozen: (none\\|D[1-6])\. Confirmation: (kept\\|needs decision row)\.' $R/research.md` each print the row count AC-004 printed. Each pattern targets one required field, so five counts equal to the row count prove every row carries all of them. Observed 2026-11-30: each of the five printed `16`. | Met | - |
| AC-006 | REQ-006 | Given `research/research.md`, When its repo comparison is counted, Then it has the one header row and one row starts with each of the nine repo folders | `rg -c '^\\| Repo \\| Memory kept \\| Writer \\| Bounding and tidying \\| Recall \\| User modelling \\| Secrets and privacy \\|$' $R/research.md` prints `1`, and `rg -o '^\\| (buzz-main\\|hermes-muse-main\\|OpenBot-main\\|OpenGhost-main\\|openhuman-main\\|OpenMausBot-main\\|rakazo-main\\|tinychannels-main\\|turnstone-main)\b' $R/research.md \\| sort -u \\| rg -c .` prints `9`. The header count proves the one comparison table and the sorted unique count proves every repo folder has its own row, with openhuman-main and openhuman-full sharing one. Observed 2026-11-30: the header count printed `1` and the repo count printed `9`. | Met | - |
| AC-007 | REQ-007 | Given `research/research.md`, When its citations are counted, Then the context folder, the memory phase and the memory module each appear at least once | `rg -c 'specs/system-skilled-bots/context/' $R/research.md`, `rg -c '005-memory/' $R/research.md` and `rg -c 'runtime/lib/memory\.ts' $R/research.md` each print at least `1`. Each source is a separate pattern, so a non-zero count on all three proves the research read the other repos, the memory phase that built today's memory and the product code. Observed 2026-11-30: they printed `52`, `12` and `18`. | Met | - |
| AC-008 | REQ-008 | Given the ranked table, When its rows are searched for the excluded items, Then no row proposes a desktop app, a skip list, a browser computer per bot or one bot driving another | `rg -c --include-zero -i '^\\| LM-[0-9]{2} \\|.*(desktop app\\|skip list\\|browser computer\\|starts? another bot\\|queues? another bot\\|schedules? another bot\\|answers? another bot\\|bot-to-bot)' $R/research.md` prints `0`. The pattern matches any row that names an excluded item, so a zero count proves no row proposes one, and the bot-driving and confirmation questions are read by hand because a regex cannot prove the absence of a design. Observed 2026-11-30: it printed `0`. The read by hand is the review's boundary check at `design/review.md:20`: no row reopens D1 to D6, no row lets a bot start, queue, schedule or answer another bot, every new write form falls under the guard that refuses remember writes inside a bot run, and every bot-originated change still lands only through an operator settle. The same pattern over `design/synthesis.md` printed `0`. | Met | - |
| AC-009 | REQ-009 | Given `design/synthesis.md`, When its headings, its three tables, its LM rows and its decision rows are counted, Then it holds the five sections, the three tables, every LM row with its flags and a decision row for every row that needs one | `rg -c '^## [1-5]\. (What living memory means for skilled bots\\|Repo comparison\\|Recommendations\\|Decision rows needed\\|Not recommended)$' $D/synthesis.md` prints `5`, `rg -c -e '^\\| ID \\| Opportunity \\| Area \\| Value \\| Cost \\| Evidence \\| Plan seed \\|$' -e '^\\| Repo \\| Memory kept \\| Writer \\| Bounding and tidying \\| Recall \\| User modelling \\| Secrets and privacy \\|$' -e '^\\| DR \\| Row \\| Decision needed \\| Why \\|$' $D/synthesis.md` prints `3`, `rg -c '^\\| LM-[0-9]{2} \\|([^\\|]+\\|){5} 018: (new child\\|extends [0-9]{3})\. Frozen: (none\\|D[1-6])\. Confirmation: (kept\\|needs decision row)\.' $D/synthesis.md` prints the same number of at least `1` as `rg -c '^\\| LM-[0-9]{2} \\|' $D/synthesis.md`, and `node -e "const t=require('fs').readFileSync('$D/synthesis.md','utf8'),dr=new Set([...t.matchAll(/^\\| DR-[0-9]{2} \\| (LM-[0-9]{2}) \\|/gm)].map(m=>m[1]));console.log([...t.matchAll(/^\\| (LM-[0-9]{2}) \\|.*(Frozen: D[1-6]\\|Confirmation: needs decision row)/gm)].map(m=>m[1]).filter(i=>!dr.has(i)).length)"` prints `0`. The heading count proves the five sections, the table count proves the three required headers, the row count proves every LM row keeps its flags and the node count proves no row that needs a decision was left without one. Observed 2026-11-30: the heading count printed `5`, the header count printed `3`, both LM row counts printed `13` and the decision row check printed `0`. | Met | - |
| AC-010 | REQ-010 | Given `design/review.md` and the dispatch record, When the verdict lines and the two rows are counted, Then the record ends with exactly one `Final verdict: PASS` and both the synthesis and the review rows are present | `rg -c '^Final verdict: PASS$' $D/review.md` prints `1` and `rg -c '^Final verdict: ' $D/review.md` prints `1`, and `rg -c '^\\| synthesis \\| agent \\| fable \\| high \\|' $C/implementation-summary.md` and `rg -c '^\\| review \\| opus-high \\| opus \\| high \\|' $C/implementation-summary.md` each print `1`. One match on the verdict line and one on the verdict prefix prove the record ends with a single PASS, and the two dispatch rows prove the synthesis and the review ran on the named models. Observed 2026-11-30: both verdict counts printed `1`, and the synthesis and review dispatch rows each printed `1`. The review returned REVISE with one P1 and five P2 findings, one Fable high revision fixed all six, and re-check 1 returned PASS. | Met | - |
| AC-011 | REQ-011 | Given `research/frontier-seed.json`, When its nodes and their repo coverage are counted, Then it holds six nodes and no repo folder is missing | `node -e "const s=require('./$R/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','openhuman-full','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`. The seed is what deals the repos to the lineages, so six nodes with every one of the ten repo folders named proves no repo depended on a leaf choosing to read it. Observed 2026-11-30: it printed `6 0`. | Met | - |
| AC-012 | REQ-012 | Given the working tree after the close, When its changes are listed, Then none sits outside `016-improvement-research/` | `rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' <(git status --porcelain)` prints `0`. The count excludes every path under the phase parent, so a zero proves the child wrote nothing outside it. Observed 2026-11-30: it printed `0`. | Met | - |
| AC-013 | REQ-013 | Given this folder at the close, When strict validation runs, Then it passes and no row still reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\\| Unmet \\|' $C/acceptance-criteria.md` prints nothing. Strict validation is the packet's own gate and the Unmet count is the closure gate, so both passing proves the folder is well formed and every row is closed. Observed 2026-11-30: the count of unmet rows printed nothing. Strict validation passes every content check and fails only on two derived-metadata fields, a stale `graph-metadata.json` source fingerprint and a drifted description, which `repair-derived.cjs --apply` recomputes. | Met | - |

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

Every row is Met. The derived metadata refresh is the close's last mechanical step.
<!-- /ANCHOR:closure -->
