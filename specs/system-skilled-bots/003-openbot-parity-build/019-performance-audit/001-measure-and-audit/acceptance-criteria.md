---
title: "Acceptance Criteria: Phase 19.1: measure-and-audit"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "performance audit acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-001-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 19.1: measure-and-audit

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit`
**Level:** 2
**Status:** Draft
**Date:** 2026-12-01
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the five variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; C=$P/019-performance-audit/001-measure-and-audit; R=$C/research; B=$C/scratch; H=$B/harness
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the session that starts the run, When the Fable and Vibe dispatches are probed, Then both answer | `claude -p --model claude-fable-5-2 --effort high "Reply with OK" </dev/null 2>&1` prints `OK`, `vibe --version </dev/null` prints `vibe 3.1.2`, and `rg -A1 '^alias = "deepseek-flash"$' .vibe/config.toml` prints `thinking = "max"` [SOURCE: .vibe/config.toml:20] Observed 2026-12-02T01:19Z: the Fable probe printed `OK`, `vibe --version` printed `vibe 3.1.2` and the `rg` printed `thinking = "max"`. | Met | - |
| AC-002 | REQ-002 | Given the harness and its records, When they are searched and read, Then the harness names no host call, every run used a temp state root and `cli-status-json` reported the seeded runs | `rg -c -e launchctl -e 'brew ' -e '/usr/bin/security' -e 'https?://' -e LaunchAgents $H` prints nothing, and `node -e "const os=require('os'),l=require('fs').readFileSync('$B/baseline.jsonl','utf8').trim().split('\n').map(JSON.parse);console.log(l.length>0&&l.every(r=>r.stateRoot.startsWith(os.tmpdir())))"` prints `true`. The state root is pinned through `SKILLED_BOTS_STATE_ROOT` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:44]. `node -e "const fs=require('fs'),os=require('os'),s=require('./$B/baseline-cli-status-json.json'),r=s.rows.filter(x=>x.kind==='bot');console.log([os.tmpdir(),fs.realpathSync(os.tmpdir())].some(t=>s.indexPath.startsWith(t))&&r.some(x=>x.lastRun!==null)&&r.every(x=>x.identity==='acme/tool'))"` prints `true`: the `cli-status-json` output came from its temp state root and reports the runs seeded there. Status shows one last run per bot rather than a count, so the check reads the bots' last runs, not the number 200 Observed 2026-12-02: the harness `rg` printed nothing (exit 1) and both `node -e` checks printed `true` over all 186 baseline lines. | Met | - |
| AC-003 | REQ-003 | Given `scratch/baseline.md`, When its rows are counted, Then every surface has a row and every row holds a median over three runs or more, the head and the load | `for s in runtime jobs screen suites; do rg -c "^\| [a-z0-9-]+ \| $s \|" $B/baseline.md; done` prints four counts each at least `1`, `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|' $B/baseline.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [1-9][0-9]* \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $B/baseline.md`, and `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [12] \|' $B/baseline.md` prints nothing, so no row rests on fewer than three runs. No cell command uses a pipe or an alternation, so each runs as written Observed 2026-12-02: the four counts read 15, 20, 14 and 13, all 62 rows match the full row pattern and no row holds fewer than 3 runs. | Met | - |
| AC-004 | REQ-004 | Given `scratch/baseline.md`, When its case ids are listed, Then every minimum case is there, the dead-tty residual among them | `for c in cli-help cli-status-json cli-drain-empty bot-run-stub queue-drain-10 soak-intake-idle soak-listener-idle ui-idle ui-inbox-large ui-redraw ui-dead-tty npm-suite cargo-suite chain-file; do if ! rg -q "^\| $c \|" $B/baseline.md; then echo "missing $c"; fi; done` prints nothing, and `rg -c '^### Dead-tty residual$' $C/implementation-summary.md` prints `1` Observed 2026-12-02: the case loop printed nothing and `implementation-summary.md` holds one `### Dead-tty residual` section. | Met | - |
| AC-005 | REQ-005 | Given the run's root config and the dispatch record, When both are read, Then the config records the stop policy, the default depth mode and the two-lineage matrix, and the record holds one row per lineage | `node -e "const c=require('./$R/deep-research-config.json');console.log(c.stopPolicy,c.antiConvergence.depthMode,c.fanout.executors.map(e=>[e.label,e.kind,e.model,e.reasoningEffort??'-',e.iterations].join(' ')).join(', '))"` prints `max-iterations default vibe cli-mistral-vibe deepseek-flash - 12, fable cli-claude-code claude-fable-5-2 high 1`, or after the fallback in plan.md section 7 the same line with `pi-fallback cli-pi deepseek-v4.1-flash-1017 max 12` in place of the `vibe` entry. `rg -c '^\| fable \| cli-claude-code \| claude-fable-5-2 \| high \| 1 \|' $C/implementation-summary.md` prints `1`, and `rg -c -e '^\| vibe \| cli-mistral-vibe \| deepseek-flash \| max \| 12 \|' -e '^\| pi-fallback \| cli-pi \| deepseek-v4.1-flash-1017 \| max \| 12 \|' $C/implementation-summary.md` prints `1` Observed 2026-12-02: the config line read `max-iterations default vibe cli-mistral-vibe deepseek-flash - 12, fable cli-claude-code claude-fable-5-2 high 1` and each `### Dispatches` row count printed `1`. | Met | - |
| AC-006 | REQ-006 | Given the finished run, When its merged and lineage registries and its iteration files are read, Then they hold thirteen iterations, one of them Fable's | `node -e "const fs=require('fs'),d='$R/';const r=require('./'+d+'findings-registry.json'),f=require('./'+d+'lineages/fable/findings-registry.json');const n=fs.readdirSync(d+'lineages').reduce((s,l)=>s+fs.readdirSync(d+'lineages/'+l+'/iterations').filter(x=>/^iteration-[0-9]{3}[.]md$/.test(x)).length,0);console.log(r.metrics.iterationsCompleted,f.metrics.iterationsCompleted,n)"` prints `13 1 13` Observed 2026-12-02: the count printed `13 1 13`. | Met | - |
| AC-007 | REQ-007 | Given `research/research.md`, When its ranked table is counted, Then it has the one header row and every row has seven filled cells | `rg -c '^\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|$' $R/research.md` prints `1`, `rg -c '^\| PF-[0-9]{2} \|' $R/research.md` prints at least `1`, and `rg -c '^\| PF-[0-9]{2} \|([^\|]*[^\| ][^\|]*\|){6}$' $R/research.md` prints the same number. How many rows the table holds is a finding of the research, so the row is a relation and not a number Observed 2026-12-02: the header count printed `1` and the row and filled-row counts each printed `18`. | Met | - |
| AC-008 | REQ-008 | Given the ranked table, When each row is read, Then it has an area, a value, a cost and at least one citation or baseline case | `rg -c -e '^\| PF-[0-9]{2} \|[^\|]+\| runtime \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| jobs \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| screen \| [HML][a-z]+ \| [SML] \|' -e '^\| PF-[0-9]{2} \|[^\|]+\| suites \| [HML][a-z]+ \| [SML] \|' $R/research.md` and `rg -c -e '^\| PF-[0-9]{2} \|([^\|]+\|){4}[^\|]*SOURCE: [^\|]+:[0-9]' -e '^\| PF-[0-9]{2} \|([^\|]+\|){4}[^\|]*https?://' -e '^\| PF-[0-9]{2} \|([^\|]+\|){4}[^\|]*baseline' $R/research.md` each print the row count AC-007 printed, and `for a in runtime jobs screen suites; do if ! rg -q "^\| PF-[0-9]{2} \|[^\|]+\| $a \|" $R/research.md; then echo "no row for $a"; fi; done` prints nothing, so every surface has a row. Whether each plan seed names its scope, its files, its harness case and its first acceptance check is read by hand at the close Observed 2026-12-02: both counts printed `18` and the surface loop printed nothing. Read by hand: each of the 18 plan seeds names its scope, its files, its proof case and a first check with a number. | Met | - |
| AC-009 | REQ-009 | Given `research/research.md`, When its citations are counted, Then the baseline, the web, the crate and the runtime each appear | `rg -c 'scratch/baseline.md' $R/research.md`, `rg -c 'https?://' $R/research.md`, `rg -c '.skilled/crates/bots-tui/' $R/research.md` and `rg -c 'system-skilled-bots/runtime/' $R/research.md` each print at least `1` Observed 2026-12-02: the four counts read 3, 20, 29 and 44. | Met | - |
| AC-010 | REQ-010 | Given the ranked table, When its rows are searched for the excluded items and for one bot driving another, Then no row matches | `rg -c --include-zero -i -e '^\| PF-[0-9]{2} \|.*desktop app' -e '^\| PF-[0-9]{2} \|.*skip list' -e '^\| PF-[0-9]{2} \|.*browser computer' -e '^\| PF-[0-9]{2} \|.*another bot' -e '^\| PF-[0-9]{2} \|.*bot-to-bot' $R/research.md` prints `0`, and each row is also read by hand at the close, because a regex cannot prove the absence of a design Observed 2026-12-02: the count printed `0`, and all 18 rows were read by hand with none adding an excluded item or letting one bot drive another. | Met | - |
| AC-011 | REQ-011 | Given the working tree after the run, When its changes are listed, Then none sits outside this folder apart from generated metadata | `ls $R/research.md` exits 0, so the run has happened, and `rg -c --include-zero -v -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/[a-z-]+[.]json$' -e '^.. specs/system-skilled-bots/003-openbot-parity-build/[a-z-]+[.]json$' <(git status --porcelain)` prints `0`. The input is a process substitution rather than a shell pipe, so the cell holds no pipe and the command runs as written Observed 2026-12-02: `ls` exited 0 and the count printed `0`. | Met | - |
| AC-012 | REQ-012 | Given this folder after the run and the close, When strict validation runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. The `SOURCE_TAGS` rule in that run also checks that every `[SOURCE: path:line]` tag under `research/` resolves Observed 2026-12-02: `validate.sh --strict` printed `RESULT: PASSED` with 0 errors, the `SOURCE_TAGS` rule among its checks, and all 84 distinct `[SOURCE: path:line]` tags in `research/research.md` resolve. | Met | - |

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

Every row is Met. Each Verification cell names the evidence observed on 2026-12-02.
<!-- /ANCHOR:closure -->
