---
title: "Acceptance Criteria: Phase 19.3: improvements-build"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "improvements-build acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build"
    last_updated_at: "2026-12-01T14:00:00Z"
    last_updated_by: "019-plan"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "019-plan-003-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 19.3: improvements-build

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/019-performance-audit/003-improvements-build`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-03
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the three variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/019-performance-audit; C=$N/003-improvements-build; C1=$N/001-measure-and-audit; C2=$N/002-synthesis; H=$C1/scratch/harness; RT=.skilled/skills/system-skilled-bots/runtime; L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given 002 and the 018 build, When the gates are read, Then 002 has closed with a passed review and an approval line and every 018 code unit has merged | `rg -c '^Final verdict: PASS$' $C2/research/peer-review.md` prints `1`, `rg -c '^Approved rows: ' $C2/research/research.md` prints `1`, `rg -c '\| Unmet \|' $C2/acceptance-criteria.md` prints nothing, and `for u in 012-channel-messages 013-grants-and-skills 014-trigger-extensions 019-first-run-setup; do rg -c '\| Unmet \|' $P/018-improvements-build/$u/acceptance-criteria.md; done` prints nothing. The 018.009 follow-up's merge sha is recorded under `### Probes` in `implementation-summary.md` Observed at the close: 1, 1, nothing, nothing for each of the four units, and the follow-up merge is recorded under Probes as aada42b8ac7, an ancestor of the head and the merge the ledger records. | Met | - |
| AC-002 | REQ-002 | Given the Approved rows table, When its ids are compared with 002's approval line, Then they are the same set | `node -e "const fs=require('fs'),a=(fs.readFileSync('$C2/research/research.md','utf8').match(/^Approved rows: .*$/m)??[''])[0].match(/PF-[0-9]{2}/g)??[],b=fs.readFileSync('$C/spec.md','utf8').split('\n').filter(l=>l.startsWith(String.fromCharCode(124)+' PF-')).map(l=>l.slice(2,7));console.log(a.sort().join()===b.sort().join())"` prints `true` Observed at the close: true. | Met | - |
| AC-003 | REQ-003 | Given the approved rows, When the test trees are searched, Then each row has a test named after it | `for r in $(rg -o -r '$1' '^\| (PF-[0-9]{2}) ' $C/spec.md); do if ! rg -q -e "describe\\('$r " -e "fn pf_${r#PF-}_" $RT/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src && ! rg -q "^## ADR-[0-9]{3}: $r is reverted\$" $C/decision-record.md; then echo "no test for $r"; fi; done` prints nothing. A row reverted by the operator-delegated ruling counts as covered by its ADR heading, which reads `is reverted`. AC-005's suites run every one of those tests Observed at the close: nothing, exit 0. PF-09 and PF-11 are covered by the headings of ADR-009 and ADR-008, and PF-02 and PF-12 still need and have their tests. | Met | - |
| AC-004 | REQ-004 | Given the Approved rows table and `scratch/after.md`, When they are counted, Then every row reads `better` against 002's re-measure past the noise margin, or `waived` against an ADR that names it, and every after row rests on three runs or more | `rg -c '^\| PF-[0-9]{2} \|' $C/spec.md` prints the same number as `rg -c -e '^\| PF-[0-9]{2} \|([^\|]+\|){6} better \|$' -e '^\| PF-[0-9]{2} \|([^\|]+\|){6} waived \|$' $C/spec.md`, `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|' $C/scratch/after.md` prints the same number as `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [1-9][0-9]* \| [0-9a-f]{11} \| [0-9]+[.][0-9]+ \|' $C/scratch/after.md`, and `rg -c '^\| [a-z0-9-]+ \| [a-z]+ \|([^\|]+\|){3} [12] \|' $C/scratch/after.md` prints nothing. `node -e "const b=String.fromCharCode(124),r=require('fs').readFileSync('$C/implementation-summary.md','utf8').split('\n').filter(l=>l.startsWith(b+' PF-')).map(l=>l.split(b).map(s=>s.trim()));console.log(r.every(c=>c[9]==='waived'?true:(Math.abs(c[7]-c[8])<=2&&c[4]-c[5]>c[6]&&c[9]==='better')))"` prints `true`, and `rg -c '^\| PF-[0-9]{2} \|' $C/implementation-summary.md` prints the same number as the first count. The `### Verdicts` table in `implementation-summary.md` has the columns `\| ID \| Case \| Metric \| Re-measure median \| After median \| Margin \| Re-measure load \| After load \| Verdict \|`, each median, margin and load a bare number. Margin is the larger max-minus-min spread of the re-measure and after sets, and lower is better for every harness metric. When the re-measure load and the after load differ by more than 2.0, T004 re-runs the case on 002's recorded head in a detached worktree beside the after run, and records both under `### Verdicts`, the re-run in the row's Re-measure columns and the after run in its After columns. A row whose two loads still differ by more than 2.0 after a second attempt reads `waived` in its Verdict cell in both tables, and an ADR in `decision-record.md` names its id and records both loads; the spec.md counts then read `(better\|waived)`, the `node -e` tests `c[9]==='waived'\|\|(...)`, and `for r in $(rg -o -r '$1' '^\| (PF-[0-9]{2}) .* waived \|$' $C/spec.md); do if ! rg -q "$r" $C/decision-record.md; then echo "no ADR for $r"; fi; done` prints nothing Observed at the close: 12 and 12 in spec.md, 74 and 74 in after.md, no row with one or two runs, true, 12 rows in implementation-summary.md and no waived row without its ADR. | Met | - |
| AC-005 | REQ-005 | Given the runtime and the crate, When the whole suites and the type check run through the suite lock, Then all pass | `bash $L "$PWD/$RT" npm test && (cd $RT && npm run typecheck) && bash $L "$PWD" cargo test --frozen --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0 Observed at the close: npm test 73 files and 1614 tests passed, typecheck exit 0, cargo test 483 passed and 1 ignored, each exit 0. | Met | - |
| AC-006 | REQ-006 | Given a bot run marker, When each write verb runs inside it, Then each is refused | `bash -c 'W=$(mktemp -d) && mkdir -p $W/home $W/state $W/root && git init -q $W/repo && git -C $W/repo -c user.name=t -c user.email=t@t.invalid commit -q --allow-empty -m seed && rg -c "^bots: child-write-refused" <(for v in "run x" drain "intake listen x" "workflow approve x" setup; do HOME=$W/home XDG_STATE_HOME=$W/state SKILLED_BOTS_STATE_ROOT=$W/root SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v --repo $W/repo </dev/null 2>&1; done)'` prints `5` Observed at the close: 5. | Met | - |
| AC-007 | REQ-007 | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: PASS with scenarios=58 and violations=0. | Met | - |
| AC-008 | REQ-008 | Given the phase diff, When one review reads it, Then it records a pass and no open failure | `rg -c -e '\| fable \| medium \| pass \|$' -e '\| opus \| high \| pass \|$' $C/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $C/evidence/review.md` prints nothing. An `opus \| high` row stands for Fable under Q049 Observed at the close: 8 fable medium pass rows, 11 pass rows in all and no fail row. | Met | - |
| AC-009 | REQ-009 | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $C/acceptance-criteria.md` prints nothing Observed at the close: RESULT: PASSED, and no Unmet row. | Met | - |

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

Every row is Met with the evidence observed at the close on 2026-12-03. Of the twelve approved rows seven read better, PF-02, PF-07 and PF-12 are kept and waived and PF-09 and PF-11 are reverted, each against its ADR.
<!-- /ANCHOR:closure -->
