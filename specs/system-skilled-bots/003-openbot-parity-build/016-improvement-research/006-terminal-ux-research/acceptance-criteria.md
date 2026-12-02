---
title: "Acceptance Criteria: Phase 16.6: terminal-ux-research"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "terminal ux research acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research"
    last_updated_at: "2026-12-02T03:00:00Z"
    last_updated_by: "016-am3"
    recent_action: "Closed the child after the Fable review passed"
    next_safe_action: "Await the coordinator's merge of the unit branch"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-terminal-ux-research"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16.6: terminal-ux-research

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the three variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/016-improvement-research/006-terminal-ux-research; R=$C/research
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the finished run, When its root config is read, Then it records the max-iterations stop policy, the expansive depth mode and the two fan-out executors at DeepSeek Flash max with ten iterations and Opus 5.5 medium with five | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort\\|\\|'none',e.iterations].join(':')).join(' '))"` prints `max-iterations expansive vibe:cli-mistral-vibe:deepseek-flash:none:10 opus:cli-claude-code:claude-opus-5-5:medium:5`. The config is the run's own record of what it was told to do, so a matching line proves the command ran as planned rather than a similar one. Observed 2026-12-02: it printed `max-iterations expansive vibe:cli-mistral-vibe:deepseek-flash:none:10 opus:cli-claude-code:claude-opus-5-5:medium:5`. | Met | - |
| AC-002 | REQ-002 | Given the finished run, When the merged registry, the two lineage registries and the two iteration folders are counted, Then they read fifteen, ten, five, ten and five | `node -e "const fs=require('fs'),d='$R/',g=p=>require('./'+d+p+'findings-registry.json').metrics.iterationsCompleted,n=l=>fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length;console.log(g(''),g('lineages/vibe/'),g('lineages/opus/'),n('vibe'),n('opus'))"` prints `15 10 5 10 5`. The merged registry counts the distinct iteration records and each lineage folder holds one file per iteration, so five counts agreeing proves each lineage spent its ten and its five iterations. Observed 2026-12-02: it printed `15 10 5 10 5`. | Met | - |
| AC-003 | REQ-003 | Given the finished run, When the dispatch record and the two state logs are read, Then both research rows name their model and effort with their iteration count and both logs record the max-iterations stop reason | `rg -c '^\\| research \\| cli-mistral-vibe \\| deepseek-flash \\| max \\| 10 iterations, maxIterationsReached' $C/implementation-summary.md` and `rg -c '^\\| research \\| cli-claude-code \\| claude-opus-5-5 \\| medium \\| 5 iterations, maxIterationsReached' $C/implementation-summary.md` each print `1`, and `rg -c '"stopReason":"maxIterationsReached"' $R/lineages/vibe/deep-research-state.jsonl $R/lineages/opus/deep-research-state.jsonl` prints a count of at least `1` for each of the two files. The dispatch rows are written from the run's own invocation metadata and the state logs are written by the lineages themselves, so both matching proves the research step ran on the named models and stopped for the named reason. Observed 2026-12-02: the two dispatch counts printed `1` and `1` and each state log printed `1`. | Met | - |
| AC-004 | REQ-004 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every TX row has seven filled cells | `rg -c '^\\| ID \\| Opportunity \\| Area \\| Value \\| Cost \\| Evidence \\| Plan seed \\|$' $R/research.md` prints `1`, and `rg -c '^\\| TX-[0-9]{2} \\|([^\\|]*[^\\| ][^\\|]*\\|){6}$' $R/research.md` prints the same number of at least `15` as `rg -c '^\\| TX-[0-9]{2} \\|' $R/research.md`. A header match plus a seven-cell match on every TX row proves the table exists in the required shape and that no cell was left empty. Observed 2026-12-02: the header count printed `1` and both row counts printed `28`. | Met | - |
| AC-005 | REQ-005 | Given the ranked table, When each row is read, Then it has a value and a cost, the three labelled parts, a product citation, a context folder citation or a URL and a plan seed with the key map flag, the licence flag and the files | `rg -c '^\\| TX-[0-9]{2} \\|([^\\|]+\\|){2} [HML][a-z]+ \\| [SML] \\|' $R/research.md`, `rg -c '^\\| TX-[0-9]{2} \\| Source: [^\\|]*Ours: [^\\|]*Target: [^\\|]*\\|' $R/research.md`, `rg -c '^\\| TX-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*SOURCE: \.skilled/[^\\|]+:[0-9]' $R/research.md`, `rg -c '^\\| TX-[0-9]{2} \\|([^\\|]+\\|){4}[^\\|]*(SOURCE: specs/system-skilled-bots/context/[^\\|]+:[0-9]\\|https://)' $R/research.md` and `rg -c '^\\| TX-[0-9]{2} \\|([^\\|]+\\|){5} Key map: (unchanged\\|changes)\. Licence: (none\\|MIT\\|Apache-2\.0)\. Files: ' $R/research.md` each print the row count AC-004 printed. Each pattern targets one required field, so five counts equal to the row count prove every row carries all of them. Observed 2026-12-02: all five counts printed `28`. | Met | - |
| AC-006 | REQ-006 | Given `research/research.md`, When its TUI survey is counted, Then it has the one header row and one row starts with each of the nine context repo folders | `rg -c '^\\| Source \\| Terminal UI \\| Better than ours \\| Licence \\| Evidence \\|$' $R/research.md` prints `1`, and `rg -o '^\\| (buzz-main\\|hermes-muse-main\\|OpenBot-main\\|OpenGhost-main\\|openhuman-main\\|OpenMausBot-main\\|rakazo-main\\|tinychannels-main\\|turnstone-main)\b' $R/research.md \\| sort -u \\| rg -c .` prints `9`. The header count proves the one survey table and the sorted unique count proves every context repo folder has its own row. Observed 2026-12-02: the header count printed `1` and the repo count printed `9`. | Met | - |
| AC-007 | REQ-007 | Given `research/research.md`, When its citations are counted, Then the bots-tui crate, the 004 key map, the context folder and a web URL each appear at least once | `rg -c '\.skilled/crates/bots-tui/' $R/research.md`, `rg -c 'key-map\.md' $R/research.md`, `rg -c 'specs/system-skilled-bots/context/' $R/research.md` and `rg -c 'https://' $R/research.md` each print at least `1`. Each source is a separate pattern, so a non-zero count on all four proves the research read our crate, the approved key map, the other repos and the public sources. Observed 2026-12-02: the four counts printed `77`, `10`, `18` and `118`. | Met | - |
| AC-008 | REQ-008 | Given the ranked table, When its rows are searched for the excluded items, Then no row proposes a desktop app, a skip list, a browser computer per bot, one bot driving another or a copied logo | `rg -c --include-zero -i '^\\| TX-[0-9]{2} \\|.*(desktop app\\|skip list\\|browser computer\\|starts? another bot\\|queues? another bot\\|schedules? another bot\\|answers? another bot\\|bot-to-bot\\|logo)' $R/research.md` prints `0`. The pattern matches any row that names an excluded item, so a zero count proves no row proposes one, and the bot-driving and branding questions are read by hand because a regex cannot prove the absence of a design. Observed 2026-12-02: it printed `0`, and a read by hand found no row that lets a bot drive another bot or copies branding. | Met | - |
| AC-009 | REQ-009 | Given `research/research.md`, When its closing tables are counted, Then it holds the Top 15 header, the Rejected header and fifteen ranked rows | `rg -c -e '^\\| Rank \\| ID \\| Why \\|$' -e '^\\| Pattern \\| Source \\| Why rejected \\|$' $R/research.md` prints `2`, and `rg -c '^\\| ([1-9]\\|1[0-5]) \\| TX-[0-9]{2} \\|' $R/research.md` prints `15`. The two header matches prove both closing tables and the fifteen ranked rows prove the Top 15 is complete and in rank order. Observed 2026-12-02: it printed `2` and `15`. | Met | - |
| AC-010 | REQ-010 | Given `research/review.md` and the dispatch record, When the verdict lines and the review row are counted, Then the record ends with exactly one `Final verdict: PASS` and the review row is present | `rg -c '^Final verdict: PASS$' $R/review.md` prints `1` and `rg -c '^Final verdict: ' $R/review.md` prints `1`, and `rg -c '^\\| review \\| agent \\| fable \\| medium \\|' $C/implementation-summary.md` prints `1`. One match on the verdict line and one on the verdict prefix prove the record ends with a single PASS, and the dispatch row proves the review ran on the named model. Observed 2026-12-02: the three counts printed `1`, `1` and `1`. | Met | - |
| AC-011 | REQ-011 | Given `research/frontier-seed.json`, When its nodes and their repo coverage are counted, Then it holds six nodes and no context repo folder is missing | `node -e "const s=require('./$R/frontier-seed.json'),t=JSON.stringify(s);console.log(s.length,['buzz-main','hermes-muse-main','OpenBot-main','OpenGhost-main','openhuman-main','OpenMausBot-main','rakazo-main','tinychannels-main','turnstone-main'].filter(r=>!t.includes(r)).length)"` prints `6 0`. The seed is what deals the repos to the lineages, so six nodes with every one of the nine repo folders named proves no repo depended on a leaf choosing to read it. Observed 2026-12-02: it printed `6 0`. | Met | - |
| AC-012 | REQ-012 | Given the working tree after the close, When its changes are listed, Then none sits outside `016-improvement-research/` | `rg -c --include-zero -v '^.. specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/' <(git status --porcelain)` prints `0`. The count excludes every path under the phase parent, so a zero proves the child wrote nothing outside it. Observed 2026-12-02: it printed `0`. | Met | - |
| AC-013 | REQ-013 | Given this folder at the close, When strict validation runs, Then it passes and no row still reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\\| Unmet \\|' $C/acceptance-criteria.md` prints nothing. Strict validation is the packet's own gate and the Unmet count is the closure gate, so both passing proves the folder is well formed and every row is closed. Observed 2026-12-02: validation printed `RESULT: PASSED` and the Unmet count printed nothing. | Met | - |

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

Every row is Met with evidence observed on 2026-12-02, after the Fable 5.2 medium review ended `Final verdict: PASS`.
<!-- /ANCHOR:closure -->
