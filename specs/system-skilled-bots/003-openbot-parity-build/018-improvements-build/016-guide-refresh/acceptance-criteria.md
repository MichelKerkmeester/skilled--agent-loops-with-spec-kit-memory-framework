---
title: "Acceptance Criteria: Phase 16: guide-refresh"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "guide refresh acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
    last_updated_at: "2026-12-02T20:30:00Z"
    last_updated_by: "018-016-orchestrator"
    recent_action: "Marked every criterion Met with the evidence observed at the close"
    next_safe_action: "Merge the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-016-guide-refresh"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 16: guide-refresh

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste this block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/016-guide-refresh
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the earlier children, When their acceptance files are read, Then every one is closed. | V-001 below prints `0` Observed at the close: prints `0`. | Met | - |
| AC-002 | REQ-002 | Given the install guide, When its class and the contract test are checked, Then both pass. | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`, `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0, and `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10` (a regression gate: it passes today and must still pass after the refresh) Observed at the close: exit 0 with `Total issues: 0`, 4 tests pass and 0 fail, and `10`. | Met | - |
| AC-003 | REQ-003 | Given the user guide, When its class is checked, Then it passes and the guide keeps twelve sections. | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0, and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12` (a regression gate: it passes today and must still pass after the refresh) Observed at the close: exit 0 with `Total issues: 0`, and `12`. | Met | - |
| AC-004 | REQ-004 | Given both guides, When the voice scan runs, Then neither holds a hard voice blocker. | `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c '\| publish \|$' $F/evidence/voice.md` prints `2` Observed at the close: exit 0 with 0 hard blockers in each guide, and `2`, `evidence/voice.md`. | Met | - |
| AC-005 | REQ-005 | Given the built surfaces, When both guides are searched, Then every one is named. | V-005 below prints nothing Observed at the close: prints nothing. | Met | - |
| AC-006 | REQ-006 | Given every refusal name and flag in the guides, When each is looked up in the code, Then each exists there. | V-006 below prints a third number of `0` Observed at the close: prints `76 46 0`. | Met | - |
| AC-007 | REQ-007 | Given every `bash` block in both guides, When the example runs table is read, Then each block has a row, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript. | V-007 below prints `0 true true` Observed at the close: prints `0 true true`, over 16 install blocks and 52 user blocks, `evidence/example-runs.md`. | Met | - |
| AC-008 | REQ-008 | Given both guides, When a Fable medium pass reads every claim, Then it records zero wrong claims. | `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `2` Observed at the close: prints `2`, `evidence/claim-review.md`. | Met | - |
| AC-009 | REQ-009 | Given the tunnel precheck, When it runs against an intake that answers and against one that does not, Then it exits 0 in the first case and 1 in the second. | `rg -c '^exit=0$' $F/evidence/transcripts/tunnel-up.txt` and `rg -c '^exit=1$' $F/evidence/transcripts/tunnel-down.txt` each print `1`, and `rg -c -F '/healthz' $SK/USER-GUIDE.md` prints at least `1` Observed at the close: each prints `1`, and `4`. | Met | - |
| AC-010 | REQ-010 | Given the user guide, When its recipes are counted and the example runs are checked, Then there are seven recipes and no launchd job is left behind. | `rg -c '^### Recipe [1-7]: ' $SK/USER-GUIDE.md` prints `7`, and V-010 below prints `clean` and no `loaded` or `file` line Observed at the close: prints `7`, and `clean` with no `loaded` or `file` line. | Met | - |
| AC-011 | REQ-011 | Given the scenario inventory, When each verdict is compared with its results row, Then every one matches. | V-011 below prints `0` Observed at the close: prints `0`. | Met | - |
| AC-012 | REQ-012 | Given the architecture map, When it is checked against the merged code, Then no connection is marked planned, a `Waived` row shows no connection and every module and top-level verb is named. | `rg -c '\[planned:' $SK/ARCHITECTURE.md` prints nothing, the module and verb checks of child 017 (its V-005 and V-006) print nothing, and `rg -c '^\| ARCHITECTURE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `1` Observed at the close: the first and the module and verb checks print nothing, and `1`, `evidence/claim-review.md`. | Met | - |
| AC-013 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED`, and nothing. | Met | - |

Every check of a Met row was run at the close. AC-002, AC-003 and AC-006 are regression gates that passed before the refresh and still pass.

**V-001.** It checks that no earlier child acceptance file holds an `Unmet` row, 018.017 included, and prints `0`.

```bash
rg -l '\| Unmet \|' $N/0{01,02,03,04,05,06,07,08,09,10,11,12,13,14,15,17,18,19}-*/acceptance-criteria.md | rg -c --include-zero .
```

**V-005.** It checks that both guides name every built surface, and prints nothing.

```bash
bash -c 'for s in "bots runs" "bots workflow check" "bots intake listen" "bots schedule preview" "bots grants list" "bots setup" "bots channel setup" "setup --check" "setup --remove" "listen:" "skilledTree" "fatigueThreshold"; do rg -q -F -- "$s" .skilled/skills/system-skilled-bots/USER-GUIDE.md .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md || echo "missing $s"; done'
```

**V-006.** It checks that every refusal name and flag in the guides exists in the code, and prints a third number of `0`.

```bash
node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',T='.skilled/crates/bots-tui/src/',g=['INSTALL-GUIDE.md','USER-GUIDE.md'].map(n=>f.readFileSync(S+n,'utf8')).join('\n'),c=['.skilled/bin/bots.cjs',S+'scripts/bot-check.cjs',S+'scripts/setup-bootstrap.cjs',S+'scripts/recipe-instantiate.cjs','.skilled/commands/bots/create.md',...f.readdirSync(S+'runtime/lib').filter(n=>n.endsWith('.ts')).map(n=>S+'runtime/lib/'+n),...f.readdirSync(T).filter(n=>n.endsWith('.rs')).map(n=>T+n)].map(p=>f.readFileSync(p,'utf8')).join('\n'),u=a=>[...new Set(a)],r=u([...g.matchAll(/bots: ([a-z]+(?:-[a-z0-9]+)+)/g)].map(m=>m[1])),o=u(g.match(/(?<![\w-])--[a-z][a-z-]+/g)||[]),x=['--http','--prefix','--locked','--branch'],m=[...r,...o.filter(v=>!x.includes(v))].filter(v=>!c.includes(v));console.log(r.length,o.length,m.length,m.join(' '))"
```

An outside-tool flag the setup sections document may join the list `x`, each with one recorded reason in `evidence/flag-exclusions.md`.

**V-007.** It checks that every `bash` block has a row in `evidence/example-runs.md`, and prints `0 true true`.

```bash
node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"
```

**V-010.** It checks that the example runs leave no launchd job behind, and prints `clean` with no `loaded` or `file` line.

```bash
n=0; for L in $(sed -n 's/^bots: installed \([^ ,]*\) at .*/\1/p' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/transcripts/*.txt); do n=$((n+1)); launchctl print "gui/$(id -u)/$L" >/dev/null 2>&1 && echo "loaded $L"; test -e "$HOME/Library/LaunchAgents/$L.plist" && echo "file $L"; done; test "$n" -ge 1 && echo clean
```

**V-011.** It checks that every inventory verdict matches its results row, and prints `0`.

```bash
node -e "const f=require('fs'),D='specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/',r=new Map(f.readFileSync(D+'results.csv','utf8').split('\n').slice(1).filter(Boolean).map(l=>{const c=l.split(',');return [c[0],c[2]]})),bad=f.readFileSync(D+'scenario-inventory.md','utf8').split('\n').filter(l=>/^\| BOT-\d{3} \|/.test(l)).filter(l=>{const c=l.split('|').map(s=>s.trim());return r.has(c[1])&&c[c.length-2]!==r.get(c[1])});console.log(bad.length)"
```

**V-012.** It checks the architecture map against the merged code.

```bash
rg -c '\[planned:' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html
for f in $RT/lib/*.ts; do rg -q -F "$(basename "$f")" $SK/ARCHITECTURE.md || echo "missing $f"; done
for v in $(node $B --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u); do rg -q -F "bots $v" $SK/ARCHITECTURE.md || echo "missing $v"; done
```

Expected: prints nothing.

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

Every row reads `Met`, each with the evidence observed at the close.
<!-- /ANCHOR:closure -->
