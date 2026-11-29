---
title: "Acceptance Criteria: Phase 17: user-and-install-guides"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "user and install guides acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides"
    last_updated_at: "2026-11-29T13:50:21Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-017-user-and-install-guides"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 17: user-and-install-guides

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides`
**Level:** 2
**Status:** In Progress
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the four variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; F=$P/017-user-and-install-guides; E=$F/evidence; SK=.skilled/skills/system-skilled-bots
```

A Verification cell never holds an alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe, so a cell that needs two patterns passes two `-e` flags. The three long commands sit in the labelled fences under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the build, When it is about to start, Then phases 015 and 016 have already merged into `system-skilled-bots` | `node -e "const s=require('./$P/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `ls $P/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exits 0. This is the gate on every other row: the guides describe the reviewed and researched code or the build does not start Observed: the registry prints `0 0` and the `ls` exits 0. | Met | - |
| AC-002 | REQ-002 | Given the skill root, When `INSTALL-GUIDE.md` is read, Then it exists there, passes the `install_guide` class and keeps the install-guide contract test green | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0 and prints `Total issues: 0`. `git ls-files --error-unmatch $SK/INSTALL-GUIDE.md` exits 0, and `node --test .skilled/skills/sk-doc/scripts/tests/install-guide-contract.test.cjs` exits 0 Observed: the validator exits 0 with `Total issues: 0`, `ls-files` exits 0 after commit `53c45803e70`, and the contract test reports `pass 4`, `fail 0`. | Met | - |
| AC-003 | REQ-003 | Given the skill root, When `USER-GUIDE.md` is read, Then it exists there, passes the `readme` class and holds the twelve H2 sections of `plan.md` section 3.2 in order | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0. `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`. `rg -c -e '^## 6\. THE TERMINAL APP$' -e '^## 7\. MESSAGING CLIENTS$' -e '^## 8\. LOOPS AND WORKFLOWS$' $SK/USER-GUIDE.md` prints `3` Observed: the validator exits 0 with `Total issues: 0`, the H2 count prints `12` and the three named headings print `3`. | Met | - |
| AC-004 | REQ-004 | Given both guides, When they are searched, Then neither holds a spec id, a `specs/` path or phase talk | `ls $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c --include-zero -i -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e '\bT0[0-9]{2}\b' -e '\bQ0[0-9]{2}\b' -e '\bphase [0-9]' -e 'this phase' -e '\bpacket\b' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` prints `0` for each file Observed: `ls` exits 0 and both files print `0`. | Met | - |
| AC-005 | REQ-005 | Given every refusal name after `bots: ` and every `--flag` in the guides, When each is looked up, Then it exists in `bots.cjs`, `runtime/lib/*.ts`, `scripts/bot-check.cjs` or the crate source, and four external-tool flags are excepted by name | V-005 prints three numbers: the first at least `25`, the second at least `15`, the third `0` Observed: V-005 prints `33 33 0`. | Met | - |
| AC-006 | REQ-006 | Given both guides, When a Fable medium pass reads every claim against the code, Then it records zero wrong claims after fixes | `rg -c -e '^\| INSTALL-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' -e '^\| USER-GUIDE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $E/claim-review.md` prints `2` Observed: prints `2`, from the round 2 rows (INSTALL-GUIDE.md 27 claims, USER-GUIDE.md 44 claims, both 0 wrong) in `evidence/claim-review.md`. | Met | - |
| AC-007 | REQ-007 | Given every `bash` block in both guides, When `evidence/example-runs.md` is read, Then each block has one row, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript file | V-007 prints `0 true true` Observed: V-007 prints `0 true true`, with 45 blocks run and the four provider blocks not run. | Met | - |
| AC-008 | REQ-008 | Given every example, When it has run, Then it leaves no launchd job, no job file and no keychain item, and no run names the real state root | V-008 prints `clean`, and `rg -c --include-zero -e '\.local/state/system-skilled-bots' -e '--store keychain' $E/transcripts` prints `0` for every file Observed: V-008 prints `clean` with no `loaded` or `file` line, and all 45 transcripts print `0`. | Met | - |
| AC-009 | REQ-009 | Given LOOPS AND WORKFLOWS, When it is read, Then it holds the mechanisms table and five recipes, each with a `BOT.md`, its commands, the result the operator sees, its mechanism and whether it was run | `rg -c '^### Recipe [1-5]: ' $SK/USER-GUIDE.md` prints `5`. `rg -c '^\| Mechanism \| Exists \| How you use it \|$' $SK/USER-GUIDE.md` prints `1`. `rg -c '^\| [^\|]+ \| Yes \|' $SK/USER-GUIDE.md` prints at least `9` and `rg -c '^\| [^\|]+ \| No \|' $SK/USER-GUIDE.md` at least `3`. `rg -c -F 'child-write-refused' $SK/USER-GUIDE.md` prints at least `2` Observed: `5`, `1`, `9`, `5` and `6`. Whether each recipe was run is recorded in `evidence/example-runs.md`, since the guide keeps product voice. | Met | - |
| AC-010 | REQ-010 | Given MESSAGING CLIENTS, When it is read, Then it covers the roster, link and unlink, Telegram, Slack, Signal, WhatsApp and the terminal transport, each with what to create, the secret names, how an approval looks and how a failed send looks | `rg -c -e '^### .*Telegram' -e '^### .*Slack' -e '^### .*Signal' -e '^### .*WhatsApp' -e '^### .*terminal transport' $SK/USER-GUIDE.md` prints `5`. `rg -c -F 'Documented, not run here' $SK/USER-GUIDE.md` prints `4`. `rg -c -e 'whatsapp-app-secret' -e 'whatsapp-verify-token' -e 'whatsapp-phone-number-id' $SK/USER-GUIDE.md` prints at least `3` Observed: `5`, `4` and `4`. | Met | - |
| AC-011 | REQ-011 | Given `README.md` and `SKILL.md`, When both are read, Then each links both guides, and the derived routing files are unchanged | `rg -c -e 'INSTALL-GUIDE\.md' -e 'USER-GUIDE\.md' $SK/README.md $SK/SKILL.md` prints `2` for each file. `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check .skilled/skills/system-skilled-bots` exits 0. `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-skilled-bots` prints `OK: parent-skill-check` Observed: `2` for each file, `leaf-manifest.json OK` with exit 0 and `OK: parent-skill-check`. | Met | - |
| AC-012 | REQ-012 | Given both guides, When the Human Voice Rules scan runs, Then neither holds a hard blocker and both carry a `publish` verdict | `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0, and `rg -c -e '^\| INSTALL-GUIDE\.md \| [0-9]+ \| 0 \| [0-9]+ \| publish \|$' -e '^\| USER-GUIDE\.md \| [0-9]+ \| 0 \| [0-9]+ \| publish \|$' $E/voice.md` prints `2` Observed: the scanner exits 0 with 0 hard blockers on both guides, and the publish rows print `2`. | Met | - |
| AC-013 | REQ-013 | Given the phase's diff, When its changed files are listed, Then none sits outside the four product files, its own folder, the parent's docs and a trigger index rebuild (`trigger-index.json` and `retrieval/fixtures/`), and its folder passes strict validation | `B=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$B"` exits 0. `rg -c --include-zero -v -e '^specs/system-skilled-bots/003-openbot-parity-build/' -e '^\.skilled/skills/system-skilled-bots/INSTALL-GUIDE\.md$' -e '^\.skilled/skills/system-skilled-bots/USER-GUIDE\.md$' -e '^\.skilled/skills/system-skilled-bots/README\.md$' -e '^\.skilled/skills/system-skilled-bots/SKILL\.md$' -e '^\.skilled/skills/system-spec-kit/runtime/data/trigger-index\.json$' -e '^\.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/' <(git diff --name-only "$B" HEAD)` prints `0`. `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` Observed: `Base:` is set and the strict validation runs, but the diff check prints `2`. The commit gate `gate:route-remint` re-minted `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/activation/system-skilled-bots/manifest.json` because `SKILL.md` changed. Both are derived routing files outside the allowlist, so the row is held for an operator ruling | Unmet | - |

None can pass early: each names a file that does not exist yet, or a count the work must reach. The scanner exits 2 on a missing file, and a zero count is always paired with an existence check.

**V-005.** The same logic, run over two existing references, printed `22 20 0`.

```bash
node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',T='.skilled/crates/bots-tui/src/',g=['INSTALL-GUIDE.md','USER-GUIDE.md'].map(n=>f.readFileSync(S+n,'utf8')).join('\n'),c=['.skilled/bin/bots.cjs',S+'scripts/bot-check.cjs',...f.readdirSync(S+'runtime/lib').filter(n=>n.endsWith('.ts')).map(n=>S+'runtime/lib/'+n),...f.readdirSync(T).filter(n=>n.endsWith('.rs')).map(n=>T+n)].map(p=>f.readFileSync(p,'utf8')).join('\n'),u=a=>[...new Set(a)],r=u([...g.matchAll(/bots: ([a-z]+(?:-[a-z0-9]+)+)/g)].map(m=>m[1])),o=u(g.match(/(?<![\w-])--[a-z][a-z-]+/g)||[]),x=['--http','--prefix','--locked','--branch'],m=[...r,...o.filter(v=>!x.includes(v))].filter(v=>!c.includes(v));console.log(r.length,o.length,m.length,m.join(' '))"
```

**V-007.** The row regex was tested in memory. The thresholds 30 and 12 follow the planned 49 blocks: 11 install, 38 user and 4 not run.

```bash
node -e "const f=require('fs'),S='.skilled/skills/system-skilled-bots/',E='specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides/evidence/',t=f.readFileSync(E+'example-runs.md','utf8');let bad=0,ran=0,skip=0;for(const [p,n] of [['I','INSTALL-GUIDE.md'],['U','USER-GUIDE.md']]){const k=(f.readFileSync(S+n,'utf8').match(/^\x60\x60\x60bash$/gm)||[]).length;for(let i=1;i<=k;i++){const id=p+'-'+String(i).padStart(2,'0'),m=t.match(new RegExp('^\\\\| '+id+' \\\\| ([^|]+) \\\\| (ran|not-run) \\\\| ([^|]+) \\\\| ([^|]+) \\\\|','m'));if(!m){bad++;continue}if(m[2]==='ran'){ran++;if(m[3].trim()==='-'||!f.existsSync(E+m[4].trim()))bad++}else{skip++;if(m[1].trim()!=='MESSAGING CLIENTS')bad++}}}console.log(bad,ran>=30,skip<=12)"
```

**V-008.** The label pattern is the one the playbook's cron scenario uses.

```bash
n=0; for L in $(sed -n 's/^bots: installed \([^ ,]*\) at .*/\1/p' specs/system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides/evidence/transcripts/*.txt); do n=$((n+1)); launchctl print "gui/$(id -u)/$L" >/dev/null 2>&1 && echo "loaded $L"; test -e "$HOME/Library/LaunchAgents/$L.plist" && echo "file $L"; done; test "$n" -ge 1 && echo clean
```

It must print `clean` and no `loaded` or `file` line.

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

**Closeable:** No

AC-001 to AC-012 are Met. AC-013 is held: its diff check prints `2` because the commit gate re-minted two compiled-routing activation manifests for the changed `SKILL.md`, and the row's allowlist names neither path. The guides and every other check are done. Closing needs an operator ruling: amend the allowlist to add the two activation manifest paths, the same class as the trigger index rebuild it already allows, or waive the row with an ADR.
<!-- /ANCHOR:closure -->
