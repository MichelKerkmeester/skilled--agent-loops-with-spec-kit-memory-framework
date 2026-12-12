[0m
> build · deepseek-v4.1-flash
I'll start by reading the contract, spec, and the two target files.
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md 
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs 
> build · deepseek-v4.1-flash
Now the spec section 3 and the test file.
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/003-runner/spec.md 
[0m→ [0mRead .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs 
> build · deepseek-v4.1-flash
Now let me check the previous round findings.
[0m$ [0mfind specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings -type f | head -50
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-packet-docs.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.log
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md.raw
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.fix.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-packet-docs.md.raw
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/2-runner.md.raw
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.fix.log
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-packet-docs.fix.log
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-command.md.raw
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md
specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.md
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md 
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/2-runner.md.raw 
> build · deepseek-v4.1-flash
[0m→ [0mRead specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.fix.md 
[0m$ [0mtail -60 specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/findings/1-runner.md
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-strand-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| review | | a | no | b | c |','| report | review | a | no | b | c |','','repeat: review over a',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return x.status+' '+x.stdout.trim();}
console.log(r(['record','--packet',d,'--item','review','--status','verified','--area','a','--verify-cmd','c','--exit','0']));
console.log(r(['status','--packet',d]));
console.log(r(['next','--packet',d]));
NODE
0 {"ts":"2026-12-10T20:04:17.294Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-strand-l4by2g","round":1,"item":"review","area":"a","status":"verified","verify":{"cmd":"c","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}
0 {"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}
0 {"round":2,"ready":[],"stop":"done"}
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-dup2-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | a | no | b | c |','','repeat: inspect, inspect over a',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return x.status+' '+x.stdout.trim();}
console.log(r(['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','c','--exit','0','--p0','1','--p1','0','--fixed','1']));
console.log(r(['status','--packet',d]));
NODE
0 {"ts":"2026-12-10T20:04:26.534Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-dup2-1TBR1t","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"c","exit":0,"diff_read":false},"findings":{"p0":1,"p1":0,"fixed":1},"repair":null,"note":null}
0 {"shape":"rotation","cap":3,"round":2,"items_done":0,"items_total":2,"stop":"continue","reason":"work remains"}
> build · deepseek-v4.1-flash
[0m$ [0mcd /Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode && node - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-pipe-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report no progress. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | a | no | b | c |','','Note: pipe output with cmd | tee out',''].join('\n'));
const x=cp.spawnSync(process.execPath,[S,'check','--packet',d],{encoding:'utf8'});
console.log(x.status, x.stdout.trim());
NODE
1 {"ok":false,"errors":["loop.md must contain exactly one markdown table"]}
> build · deepseek-v4.1-flash
I ran the suite (39/39 pass, `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0) and probed the runner with temporary packets. The findings below are the untested edges.

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:181` - The repeat-line check rejects a line if **any** area entry is empty, while the contract requires only that the area list contain at least one non-empty area (`loop-contract.md:30`); a trailing comma is doc-valid but fails `check` - loop.md with `repeat: inspect over source files,` returns `{"ok":false,"errors":["loop.md repeat line must name a non-empty area list"]}` and exits 1.

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:582` - `roundFindings` sums only `contract.repeat.items`/`areas`, so P0/P1 recorded on a non-repeat row in the same completed round are invisible to `done`/`no_progress`, although the spec defines the decision from "the last completed round's rows" (`003-runner/spec.md:105-106`, `loop-contract.md:107-108`) - rotation with repeat `review` over `a` plus non-repeat `audit`; record `audit` verified with `--p0 1` at round 1 and `review`/`a` verified with no findings; `status` prints `"stop":"done"` where the round has p0=1 and fixed=0 (expected `no_progress`).

[P1] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:601` - `latestRowsByItem` keys only by item id, so a repeat item's `failed` row is "latest" only until another area of the same item is appended; the same per-unit state yields different stop values and `next` can return a failed unit - rotation `inspect`/`fix` over `a,b`; verify `inspect/a`, fail `fix/a`, verify `inspect/b`, verify `fix/b` → `status` `"stop":"continue"` and `next` returns `fix` area `a` (its latest row is `failed`); append `fix/b` before `fix/a` and the same state reports `"stop":"blocked"` with `ready:[]`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:615` - A rotation reports `done` as soon as the last completed round has zero findings even when a non-repeat item that depends on the repeat items is unverified; `stop` then suppresses `ready`, so the item never runs (contract gap between spec:105 and the `next` dependency rule) - rotation `review` repeat over `a` plus `report` after `review`; verify `review/a` with zero findings → `status` `"stop":"done"`, `items_done:1`, `items_total:2`, `next` `ready:[]` forever.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:247` - A list table with no data rows passes `check` and immediately reports done - goal `Loop: list ...` with loop.md containing only the header and separator → `{"ok":true,...,"items":[]}` and `status` `"stop":"done"` with `items_total:0`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:318` - Duplicate ids in the repeat line are not rejected; `items_total` counts the duplicate while `doneUnits` and `roundFindings` iterate `contract.items` once, so progress is permanently wrong and findings/fixed are double-counted - `repeat: inspect, inspect over a`; record `inspect/a` verified → `status` `items_done:1`, `items_total:2`; with `--p0 1 --fixed 1`, `roundFindings` sees p0=2 and fixed=2 from one row.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:137` - The no-progress requirement matches the label alone, so a row that names no exit passes - `Loop: list. Cap: 3 rounds. No-progress exit: none.` → `check` exits 0 with `ok:true`.

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:148` - `collectPipeBlocks` treats any line containing `|` as part of a table block, so a prose note or title containing a pipe makes a valid loop.md fail - table followed by a blank line and `Note: pipe output with cmd | tee out` → `check` exits 1 with "loop.md must contain exactly one markdown table".

[P2] `.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:487` - The suite has no test for `record --status verified` with `--verify-cmd` and a nonzero `--exit`, and none of the edge cases above (empty area entry, non-repeat findings, a failed repeat unit followed by another area); the guard's nonzero-exit half and those behaviors can regress silently - no test invokes `record --item inspect --status verified --verify-cmd true --exit 1`, so a regression that accepted any exit for verified would keep the suite green.

COUNTS p0=0 p1=3
> build · deepseek-v4.1-flash
Let me run the test suite as a baseline and inspect the workflow file the tests assert against.
[0m$ [0mls -la .skilled/skills/system-deep-loop/deep-loop/scripts/ .skilled/skills/system-deep-loop/deep-loop/; grep -n "record_command\|area_argument\|repair_arguments" .skilled/commands/deep/assets/deep-loop.yaml 2>/dev/null | head
.skilled/skills/system-deep-loop/deep-loop/:
total 32
drwxr-xr-x@  8 michelkerkmeester  staff   256 Dec 10 19:58 .
drwxr-xr-x@ 24 michelkerkmeester  staff   768 Dec 10 20:04 ..
drwxr-xr-x@  3 michelkerkmeester  staff    96 Dec 10 19:58 changelog
-rw-r--r--@  1 michelkerkmeester  staff  4075 Dec 10 19:58 README.md
drwxr-xr-x@  3 michelkerkmeester  staff    96 Dec 10 19:32 references
-rw-r--r--@  1 michelkerkmeester  staff  3568 Dec 10 20:01 ROUTER.md
drwxr-xr-x@  4 michelkerkmeester  staff   128 Dec 10 19:32 scripts
-rw-r--r--@  1 michelkerkmeester  staff  5499 Dec 10 20:00 SKILL.md

.skilled/skills/system-deep-loop/deep-loop/scripts/:
total 56
drwxr-xr-x@ 4 michelkerkmeester  staff    128 Dec 10 19:32 .
drwxr-xr-x@ 8 michelkerkmeester  staff    256 Dec 10 19:58 ..
-rw-r--r--@ 1 michelkerkmeester  staff  27958 Dec 10 21:12 loop.cjs
drwxr-xr-x@ 3 michelkerkmeester  staff     96 Dec 10 19:32 tests
47:          - "Pass area_argument only when item.area is not null."
49:        record_command: "node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs record --packet {spec_folder} --item {item.id} --status {status} --verify-cmd \"{item.verify}\" --exit {verify_exit} --diff-read --p0 {p0_count} --p1 {p1_count} --fixed {fixed_count}"
50:        area_argument: 'Add --area "{item.area}" only when item.area is not null.'
51:        repair_arguments: 'When status is repaired, append --old-cmd "{old_verify}" --reason "{repair_reason}" --new-cmd "{new_verify}". Do not append these for other statuses.'
55:          repaired: "Use when a repair changes the verify command. Set old_verify, repair_reason and new_verify to the observed values, append repair_arguments and include the real exit code. This row is not completion; call next again and record verified only after the current verify command exits 0."
[0m$ [0mnode --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ 2>&1 | tail -20
✔ counts findings from non-repeat rows in the completed rotation (69.075834ms)
✔ tracks failed repeat items by area regardless of record order (235.886ms)
✔ next returns only the first ready writer in table order (69.984166ms)
✔ next walks repeat areas in their declared order (321.119708ms)
✔ repeat items wait for their non-repeat dependencies (167.518333ms)
✔ record appends one timestamped row and prints the row (74.38825ms)
✔ verified without --verify-cmd and --exit 0 refuses without changing state (69.794459ms)
✔ repaired requires old command, reason and new command (217.289417ms)
✔ deep-loop workflow records findings and quotes repeat and repair arguments (0.321583ms)
✔ record refuses every invalid item and area binding without changing state (221.675083ms)
✔ existing rows bound to another packet path or worktree are refused (317.318167ms)
✔ each runner subcommand checks the contract before reading or writing state (123.879042ms)
ℹ tests 43
ℹ suites 0
ℹ pass 43
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2800.806958
> build · deepseek-v4.1-flash
Tests pass (43/43). Now let me probe edge behaviors not covered by the suite, focusing on the contract.
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop, git=true){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);if(git)cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
function table(rows, repeat){return ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|',...rows.map(x=>'| '+x.join(' | ')+' |'),'',...(repeat||[])].join('\n');}
function decision(row){return ['### Decisions','','| ID | Decision |','|---|---|','| D1 | '+row+' |',''].join('\n');}

console.log('--- A: exit with "2 rotations" before cap "3 rotations" ---');
{
 const d=packet(decision('Loop: rotation. No-progress exit: stop after 2 rotations with no fix. Cap: at most 3 rotations.'),
   table([['inspect','','agent','no','finding','cmd']],['repeat: inspect over a']));
 console.log(r(['check','--packet',d]));
}

console.log('--- B: second Decisions row mentions Loop: with no shape ---');
{
 const goal=['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |','| D2 | Loop: retries use the same executor. |',''].join('\n');
 const d=packet(goal, table([['inspect','','agent','no','finding','cmd']]));
 console.log(r(['check','--packet',d]));
}

console.log('--- C: duplicate repeat ids ---');
{
 const d=packet(decision('Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report.'),
   table([['inspect','','agent','no','finding','cmd']],['repeat: inspect, inspect over a']));
 console.log('check',r(['check','--packet',d]));
 console.log('record',r(['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','cmd','--exit','0','--p0','1','--fixed','1']));
 console.log('status',r(['status','--packet',d]));
}

console.log('--- D: one-dash markdown separator ---');
{
 const goal=decision('Loop: list. Cap: 3 rounds. No-progress exit: stop and report.');
 const loop=['| id | after | executor | mutates | evidence bar | verify |','|-|-|-|-|-|-|','| inspect | | agent | no | finding | cmd |',''].join('\n');
 const d=packet(goal,loop);
 console.log(r(['check','--packet',d]));
}

console.log('--- E: empty list table ---');
{
 const goal=decision('Loop: list. Cap: 3 rounds. No-progress exit: stop and report.');
 const loop=['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|',''].join('\n');
 const d=packet(goal,loop);
 console.log('check',r(['check','--packet',d]));
 console.log('status',r(['status','--packet',d]));
}

console.log('--- F: note line with pipe after table ---');
{
 const goal=decision('Loop: list. Cap: 3 rounds. No-progress exit: stop and report.');
 const loop=table([['inspect','','agent','no','finding','cmd']])+'\nNote: pipe output with cmd | tee out\n';
 const d=packet(goal,loop);
 console.log(r(['check','--packet',d]));
}

console.log('--- G: cap declared after exit with word "one rotation" ---');
{
 const d=packet(decision('Loop: rotation. No-progress exit: stop after one full rotation with no fix. Cap: at most 3 rotations.'),
   table([['inspect','','agent','no','finding','cmd']],['repeat: inspect over a']));
 console.log(r(['check','--packet',d]));
}
NODE
--- A: exit with "2 rotations" before cap "3 rotations" ---
[
  0,
  '{"ok":true,"shape":"rotation","cap":2,"items":[{"id":"inspect","after":[],"executor":"agent","mutates":false,"evidenceBar":"finding","verify":"cmd"}],"repeat":{"items":["inspect"],"areas":["a"]}}'
]
--- B: second Decisions row mentions Loop: with no shape ---
[
  1,
  '{"ok":false,"errors":["goal.md Decisions table must contain only one Loop row"]}'
]
--- C: duplicate repeat ids ---
check [
  0,
  '{"ok":true,"shape":"rotation","cap":3,"items":[{"id":"inspect","after":[],"executor":"agent","mutates":false,"evidenceBar":"finding","verify":"cmd"}],"repeat":{"items":["inspect","inspect"],"areas":["a"]}}'
]
record [
  0,
  '{"ts":"2026-12-10T21:08:24.704Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-kNRtzP","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"cmd","exit":0,"diff_read":false},"findings":{"p0":1,"p1":0,"fixed":1},"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"rotation","cap":3,"round":2,"items_done":0,"items_total":2,"stop":"continue","reason":"work remains"}'
]
--- D: one-dash markdown separator ---
[
  1,
  '{"ok":false,"errors":["loop.md table must have a six-column markdown separator row","loop.md item id \\"-\\" must match ^[a-z0-9][a-z0-9-]*$","loop.md item \\"-\\" mutates value must be yes or no","loop.md after edges must not form a cycle","list shape does not allow after edges"]}'
]
--- E: empty list table ---
check [ 0, '{"ok":true,"shape":"list","cap":3,"items":[],"repeat":null}' ]
status [
  0,
  '{"shape":"list","cap":3,"round":1,"items_done":0,"items_total":0,"stop":"done","reason":"every item is verified"}'
]
--- F: note line with pipe after table ---
[
  1,
  '{"ok":false,"errors":["loop.md must contain exactly one markdown table"]}'
]
--- G: cap declared after exit with word "one rotation" ---
[
  0,
  '{"ok":true,"shape":"rotation","cap":3,"items":[{"id":"inspect","after":[],"executor":"agent","mutates":false,"evidenceBar":"finding","verify":"cmd"}],"repeat":{"items":["inspect"],"areas":["a"]}}'
]
> build · deepseek-v4.1-flash
[0m$ [0msed -n '1,80p' .skilled/skills/system-deep-loop/deep-loop/SKILL.md; echo '=== router'; sed -n '1,80p' .skilled/skills/system-deep-loop/deep-loop/ROUTER.md
---
name: deep-loop
description: Builds bounded, verified work loops from a situation and records progress in the packet that owns it.
argument-hint: "[situation]"
version: 1.0.0.0
allowed-tools: [Read, Write, Edit, Bash, Grep, Glob, Task]
---

# Bounded Deep Loop

Turn a situation into a small, bounded sequence of work with explicit verification and recorded progress.

---

## 1. WHEN TO USE

Use the `loop` mode when work needs a concrete plan, ordered dispatch, verification and a clear stop condition.

Use it to:

- Build a loop on the spot from the current situation.
- Place its goal row, work table and state log beside the packet, phase child or goal that owns the work.
- Coordinate assistant dispatch while keeping each item tied to evidence and a verification command.

Do not use it when an existing mode already owns a specialized lifecycle, such as a deep research or deep review run.

The command for this mode is `/deep:loop`.

---

## 2. SMART ROUTING

Use the `loop` mode to build and run a bounded, verified work loop from the current situation.
The `/deep:loop` command creates the loop in the packet, phase child or goal that owns the work.
Load [`references/loop-contract.md`](./references/loop-contract.md) on every invocation.
That contract defines the `goal.md` Loop decision, the `loop.md` table and the state log.
The runner is [`scripts/loop.cjs`](./scripts/loop.cjs), which checks the contract and reports ready work and status.
The orchestrator dispatches ready work to assistants; the script never spawns them.
Read [`ROUTER.md`](./ROUTER.md) before choosing packet-local resources.
The router discovers local markdown and guards every load with `_guard_in_skill`; it has one leaf and no other packet resource loads.
If the request does not establish a loop intent or owner, use its `UNKNOWN_FALLBACK` checklist instead of guessing.

---

## 3. HOW IT WORKS

### Build the Loop

1. Put the loop in the packet, phase child or goal that owns the work. Keep `goal.md`, `loop.md` and `loop-state.jsonl` together.
2. Add one `Loop:` row to the `Decisions` table in `goal.md`. Declare `list`, `rotation` or `graph`, an explicit cap and a no-progress exit.
3. Write `loop.md` with the contract's six columns: `id`, `after`, `executor`, `mutates`, `evidence bar` and `verify`.
4. Match the table to the declared shape. A list has no dependencies or repeat line. A rotation has a repeat line. A graph has at least one dependency and no repeat line.
5. Run `node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet <dir>`. Continue only when it reports `ok: true`.

### Run the Loop

After the check passes, repeat this sequence:

1. Run `next --packet <dir>` and read the returned `ready` items and `stop` value.
2. The orchestrator dispatches the ready items to assistants. The script never spawns them. It returns at most one ready mutating item so only one writer changes the worktree at a time.
3. Run each item's declared `verify` command and inspect the resulting evidence. Read the diff for changes before closing the item.
4. Run `record` for each result. A `verified` record requires `--verify-cmd` and `--exit 0`. Record `failed` or `repaired` only when that is the actual result, and never treat either as verified closure.
5. Run `status`. Continue when `stop` is `continue`. Stop when it is `done`, `blocked`, `no_progress` or `capped`.

`loop.cjs` does not run verification commands or dispatch assistants. The orchestrator owns both actions and records the command it actually ran. The runner appends state to `loop-state.jsonl` and refuses rows bound to another packet or worktree.

---

## 4. RULES

### ✅ ALWAYS

- Keep one mutating writer active per worktree. Do not dispatch another mutating item until the current item is verified and recorded.
- Verify every item before recording it as `verified`. Include the actual verification command and its zero exit status.
- Keep the loop files under the packet, phase child or goal that owns the work.
- Use `loop.cjs record` as the only writer for `loop-state.jsonl`.
- Keep the packet path and worktree binding unchanged when resuming a loop.

### ❌ NEVER

=== router
---
title: "Deep Loop Mode Router"
description: "Routes deep-loop requests to the loop contract and returns a clear fallback when the intent is unknown."
trigger_phrases:
  - "deep-loop router"
  - "deep-loop routing"
importance_tier: normal
contextType: general
version: 1.0.0.0
router_state: active
skill_pointer: SKILL.md
---

# Deep Loop Mode Router

The machine router for [`SKILL.md`](./SKILL.md). The packet has one leaf, [`references/loop-contract.md`](./references/loop-contract.md), which loads on every invocation. No other packet resource is routed.

---

## 1. OVERVIEW

Requests reach this packet when the `loop` mode is selected to build or run bounded work. The router always loads the loop contract, which defines the owned goal row, work table, state log, runner commands and stop conditions. It then returns either the matched loop mode or `UNKNOWN_FALLBACK`.

---

## 2. INTENT MODEL

- **`LOOP_MODE`** (weight 4) fires on `/deep:loop`, `bounded verified loop`, `dynamic loop mode` or `create a loop in a packet`; it loads `references/loop-contract.md`.
- **`UNKNOWN_FALLBACK`** is returned when none of those signals match. The contract still loads because it is the `ALWAYS` leaf. Ask for the owning goal and the result the loop should deliver instead of guessing.

---

## 3. MACHINE ROUTER

The two outcomes are `LOOP_MODE` and `UNKNOWN_FALLBACK`. The contract is the only resource in either outcome and the only `ALWAYS` leaf.

```python
from pathlib import Path

SKILL_ROOT = Path(__file__).resolve().parent
RESOURCE_BASES = (SKILL_ROOT / "references",)
DEFAULT_RESOURCE = "references/loop-contract.md"

INTENT_SIGNALS = {
    "LOOP_MODE": {
        "weight": 4,
        "keywords": ["/deep:loop", "bounded verified loop", "dynamic loop mode", "create a loop in a packet"],
    },
}

RESOURCE_MAP = {
    "LOOP_MODE": ["references/loop-contract.md"],
}

LOADING_LEVELS = {
    "ALWAYS": [DEFAULT_RESOURCE],
}

UNKNOWN_FALLBACK_CHECKLIST = [
    "Confirm the packet, phase child or goal that owns the work",
    "State the result the loop should deliver",
]

def discover_markdown_resources() -> set[str]:
    return {
        path.relative_to(SKILL_ROOT).as_posix()
        for base in RESOURCE_BASES if base.exists()
        for path in base.rglob("*.md") if path.is_file()
    }

def _guard_in_skill(relative_path: str) -> str:
    resolved = (SKILL_ROOT / relative_path).resolve()
    resolved.relative_to(SKILL_ROOT)
    if resolved.suffix.lower() != ".md":
        raise ValueError(f"Only skill-local markdown resources are routable: {relative_path}")
    return resolved.relative_to(SKILL_ROOT).as_posix()

def route_loop_resources(task):
    inventory = discover_markdown_resources()
    loaded = []
[0m$ [0mrg -n "^#{1,6} .*Decision" --glob 'goal.md' . 2>/dev/null | head -30; echo '---'; rg -l "Loop:" --glob 'goal.md' . 2>/dev/null | head -20
./specs/hooks-plugins-extensions/decision-capture/001-decision-capture/003-codex-and-pi-capture/goal.md:38:### Decisions
./specs/hooks-plugins-extensions/decision-capture/001-decision-capture/008-project-scoped-state/goal.md:39:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/013-review-follow-ups/goal.md:41:### Decisions
./specs/hooks-plugins-extensions/decision-capture/001-decision-capture/005-chat-question-detection/goal.md:38:### Decisions
./specs/hooks-plugins-extensions/decision-capture/001-decision-capture/010-decision-routing-vocabulary/goal.md:38:### Decisions
./specs/hooks-plugins-extensions/hook-platform/008-hook-library-cleanup-and-readme-rewrite/003-literal-hook-renames/goal.md:39:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/004-headless-fallback-status-and-dedup/goal.md:41:### Decisions
./specs/hooks-plugins-extensions/decision-capture/001-decision-capture/004-opencode-devin-live-capture/goal.md:38:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/018-ollama-lane-off-and-daemon-liveness/goal.md:39:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/007-python-scorer-strip-parity/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/016-doc-alignment-check/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/020-review-p1-fixes/goal.md:39:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/002-pasted-context-stripping/goal.md:40:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/017-ollama-advisor-analysis/goal.md:38:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/013-drift-guard-probe-script-errors/goal.md:40:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/016-pi-context-decisions-based-research-refinement/014-review-p2-fixes/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/005-follow-up-fixes/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/012-reverify-follow-ups/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/009-test-findings-remediation/goal.md:41:### Decisions
./specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/goal.md:38:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/007-docs-and-standards-alignment/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/003-pi-skill-orchestrator-based-research-refinement/011-observation-fixes/goal.md:41:### Decisions
./specs/system-deep-loop/loop-architecture/006-sk-code-and-readme-alignment/goal.md:41:### Decisions
./specs/system-skilled-advisor/host-integrations/001-mcp-decommission-cli-front-door/007-docs-and-residue-sweep/goal.md:45:### Decisions
./specs/system-skilled-advisor/host-integrations/001-mcp-decommission-cli-front-door/goal.md:44:### Decisions
./specs/system-deep-loop/loop-architecture/004-workflow-logic-hardening/004-workflow-single-source-and-drift-guard/goal.md:39:### Decisions
./specs/system-skilled-advisor/host-integrations/001-mcp-decommission-cli-front-door/001-transport-and-consumer-inventory/goal.md:45:### Decisions
./specs/system-skilled-advisor/host-integrations/001-mcp-decommission-cli-front-door/008-verification-and-closeout/goal.md:45:### Decisions
./specs/system-deep-loop/loop-architecture/004-workflow-logic-hardening/005-command-and-skill-doc-alignment/goal.md:38:### Decisions
./specs/system-skilled-advisor/host-integrations/001-mcp-decommission-cli-front-door/004-caller-rewire/goal.md:45:### Decisions
---
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-graph/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract/goal.md
./specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md
> build · deepseek-v4.1-flash
[0m$ [0mfor f in specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation/goal.md specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-graph/goal.md specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/goal.md; do echo "==== $f"; cat "$f"; done
==== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation/goal.md
# Goal

## Objective
Express the five-area bots 004 review and repair cycle as a bounded rotation and expose its first ready work.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full five-area rotation with no accepted fix stops and reports held findings as follow-ups. |
| D2 | The source states no rotation cap, so this contract uses the required default of 3. |
==== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-graph/goal.md
# Goal

## Objective
Express the bots 005 research work as a bounded graph in source phase order and expose its first ready node.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: graph. Round cap: at most 3 rounds. No-progress exit: a full graph pass with no verified node stops and reports the remaining nodes. |
| D2 | The sources give no graph-round cap; the 30 iterations cap the inner fan-out item, so this graph uses the required default of 3 rounds. |
==== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/goal.md
# Goal

## Objective
Express the pending bots 005-011 task rows as a bounded list and expose its first ready work.

### Decisions

| ID | Decision |
|---|---|
| D1 | Loop: list. Round cap: at most 3 rounds. No-progress exit: one full six-area rotation with no evidence-bar fix, or two consecutive cycles with no P0 or P1, stops and reports open findings as follow-ups. |
| D2 | The task source gives a convergence rule but no hard round cap, so this contract uses the required default of 3. |
| D3 | Task rows use the executor roles from the worked example where they map; the remaining rows use the orchestrator because tasks.md does not assign individual executors. |
[0m$ [0mcat specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract/goal.md; echo '===='; cat specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md | sed -n '1,80p'
---
title: "Goal: Phase 2: contract"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/002-contract"
    last_updated_at: "2026-12-10T18:17:54Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "claude-opus-2026-12-10"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Phase 2: contract

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Ship the dynamic loop contract: a linted goal Loop row, a loop.md item table and a checker that refuses a broken contract.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The worker is GPT Luna at xhigh effort on the fast tier through cli-codex, and the orchestrator verifies by reading the diff and rerunning the tests. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `node --test .skilled/skills/sk-doc/sk-create-goal/scripts/tests/` exits 0 with a test for an uncapped `Loop:` row.
- [x] `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` exits 0.
- [x] The workspace `loop_cap_violations` count is unchanged from its baseline.
- [x] validate.sh --strict on this folder prints RESULT: PASSED.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Phase work | Pending | Not started |

### Deviations and findings

| Item | Note |
|------|------|
| None yet | No deviation so far |
<!-- /ANCHOR:log -->
====
---
title: "Goal: Dynamic loop mode for system-deep-loop"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode"
    last_updated_at: "2026-12-10T17:31:03Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "claude-opus-2026-12-10"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Goal: Dynamic loop mode for system-deep-loop

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Give operators one system-deep-loop command that builds a bounded, verified loop on the spot from the situation and nests inside the packet, phase child or goal that owns it, starting with research that the operator approves before anything is built.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Research came first. The operator approved the build phases with the recommended options on 2026-12-10. |
| D2 | No Claude agent does the work. Build workers run GPT Luna at xhigh effort on the fast tier through cli-codex, or DeepSeek V4.1 Flash max through cli-opencode's opencode-go route or cli-mistral-vibe, and the orchestrator verifies every result. Operator exception, 2026-12-10: fresh Opus agents orchestrate and finalize the 007 research, and DeepSeek runs its iterations. |
| D3 | The mode composes existing primitives (goals, phase children, the deep-loop runtime, fan-out, validate.sh) and adds no framework a small loop spec could replace. |
| D4 | All work happens in worktree 673-dynamic-loop-mode, and nothing is committed or pushed unless the operator asks. |
| D5 | The command is `/deep:loop`. A loop's bounds live in a goal.md `Loop:` row, its items in `loop.md` and its round state in `loop-state.jsonl`. |
| D6 | A change must improve UX, automation, reliability or effectiveness. An addition that prevents no failure seen in a real loop is overengineering. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:binding -->
## 2. BINDING
<!-- FILL: List each child phase and its goal path. Name the precedence rule. GOOD: 001 and 002. Decisions here outrank child detail. WEAK: Children are bound. -->

**Read the child goal before working a phase.** Each is authoritative for its
phase and binds as if written here.

| Phase | Goal document |
|-------|---------------|
| 001-research | `001-research/goal.md` |
| 002-contract | `002-contract/goal.md` |
| 003-runner | `003-runner/goal.md` |
| 004-wiring | `004-wiring/goal.md` |
| 005-docs-playbook | `005-docs-playbook/goal.md` |
| 006-live-trials | `006-live-trials/goal.md` |
| 007-graph-teachings-research | `007-graph-teachings-research/goal.md` |

**Precedence.** Decisions above outrank child detail. Child detail outranks any
summary of it. Name a conflict rather than resolving it silently.

**Stop.** Only the criteria below decide done. An evaluator sees the objective
string, not these files.
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-mention-'));
const goal=['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Round cap: at most 3 rounds. No-progress exit: stop and report. |','| D2 | A loop\'s bounds live in a goal.md `Loop:` row and its items in loop.md. |',''].join('\n');
fs.writeFileSync(path.join(d,'goal.md'),goal);
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | agent | no | finding | cmd |',''].join('\n'));
const x=cp.spawnSync(process.execPath,[S,'check','--packet',d],{encoding:'utf8'});
console.log(x.status,x.stdout.trim());
NODE
1 {"ok":false,"errors":["goal.md Decisions table must contain only one Loop row"]}
> build · deepseek-v4.1-flash
[0m$ [0mgrep -n "LOOP_EXIT_PATTERN" .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs | head -5; echo '---'; grep -n "const LOOP_EXIT_PATTERN" -A2 .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
78:const LOOP_EXIT_PATTERN = /\bno[- ]progress\b|\bstall(?:s|ed)?\b|\bfollow-?ups?\b|\b(?:stops?|halts?) and (?:asks?|escalates?|reports?)\b|\bremaining findings (?:go|are reported|are recorded)\b|\bthe review stops\b/iu;
317:  const hasExit = scanned.some((entry) => LOOP_EXIT_PATTERN.test(entry.text));
---
78:const LOOP_EXIT_PATTERN = /\bno[- ]progress\b|\bstall(?:s|ed)?\b|\bfollow-?ups?\b|\b(?:stops?|halts?) and (?:asks?|escalates?|reports?)\b|\bremaining findings (?:go|are reported|are recorded)\b|\bthe review stops\b/iu;
79-
80-const LOOP_GAP_CAP = 'round cap';
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
function decision(row){return ['### Decisions','','| ID | Decision |','|---|---|','| D1 | '+row+' |',''].join('\n');}
function table(rows, repeat){return ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|',...rows.map(x=>'| '+x.join(' | ')+' |'),'',...(repeat||[])].join('\n');}

console.log('--- full rotation walk, findings fixed>0 then clean ---');
{
 const d=packet(decision('Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report.'),
   table([['inspect','','agent','no','finding','cmd-inspect'],['repair','inspect','agent','yes','fix','cmd-fix']],['repeat: inspect, repair over a, b']));
 const rec=(item,status,area,extra=[])=>r(['record','--packet',d,'--item',item,'--status',status,'--area',area,...extra]);
 console.log('next',r(['next','--packet',d]));
 console.log(rec('inspect','verified','a',['--verify-cmd','ci','--exit','0','--p0','2','--fixed','1']));
 console.log('next',r(['next','--packet',d]));
 console.log(rec('repair','verified','a',['--verify-cmd','cf','--exit','0','--fixed','1']));
 console.log('status',r(['status','--packet',d]));
 console.log('next',r(['next','--packet',d]));
 console.log(rec('inspect','verified','b',['--verify-cmd','ci','--exit','0','--p0','1','--fixed','0']));
 console.log(rec('repair','verified','b',['--verify-cmd','cf','--exit','0','--fixed','0']));
 console.log('status',r(['status','--packet',d]));
 console.log('next',r(['next','--packet',d]));
}
NODE
--- full rotation walk, findings fixed>0 then clean ---
next [
  0,
  '{"round":1,"ready":[{"id":"inspect","area":"a","mutates":false,"executor":"agent","evidence_bar":"finding","verify":"cmd-inspect"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:11:28.794Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-H0ISOE","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"ci","exit":0,"diff_read":false},"findings":{"p0":2,"p1":0,"fixed":1},"repair":null,"note":null}'
]
next [
  0,
  '{"round":1,"ready":[{"id":"repair","area":"a","mutates":true,"executor":"agent","evidence_bar":"fix","verify":"cmd-fix"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:11:28.911Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-H0ISOE","round":1,"item":"repair","area":"a","status":"verified","verify":{"cmd":"cf","exit":0,"diff_read":false},"findings":{"p0":0,"p1":0,"fixed":1},"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"rotation","cap":3,"round":1,"items_done":2,"items_total":4,"stop":"continue","reason":"work remains"}'
]
next [
  0,
  '{"round":1,"ready":[{"id":"inspect","area":"b","mutates":false,"executor":"agent","evidence_bar":"finding","verify":"cmd-inspect"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:11:29.079Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-H0ISOE","round":1,"item":"inspect","area":"b","status":"verified","verify":{"cmd":"ci","exit":0,"diff_read":false},"findings":{"p0":1,"p1":0,"fixed":0},"repair":null,"note":null}'
]
[
  0,
  '{"ts":"2026-12-10T21:11:29.134Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-H0ISOE","round":1,"item":"repair","area":"b","status":"verified","verify":{"cmd":"cf","exit":0,"diff_read":false},"findings":{"p0":0,"p1":0,"fixed":0},"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"rotation","cap":3,"round":2,"items_done":0,"items_total":4,"stop":"continue","reason":"work remains"}'
]
next [
  0,
  '{"round":2,"ready":[{"id":"inspect","area":"a","mutates":false,"executor":"agent","evidence_bar":"finding","verify":"cmd-inspect"}],"stop":"continue"}'
]
> build · deepseek-v4.1-flash
Let me run `check` against the existing real trial packets to see whether realistic inputs pass.
[0m$ [0mfor d in specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/*/; do if [ -f "$d/loop.md" ]; then echo "== $d"; node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs check --packet "$d" | head -c 400; echo; fi; done
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-004-rotation/
{"ok":true,"shape":"rotation","cap":3,"items":[{"id":"review-area","after":[],"executor":"fanout-run.cjs with cli-pi DeepSeek V4.1 Flash max, cli-pi GLM 5.3 Flash max, cli-codex Luna xhigh fast and cli-devin SWE-2 max","mutates":true,"evidenceBar":"The cycle report records ranked P0/P1/P2 findings and each confirmed finding has code-read or failing-test evidence.","verify":"Review state is under r
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-011-list/
{"ok":true,"shape":"list","cap":3,"items":[{"id":"t001","after":[],"executor":"Operator","mutates":false,"evidenceBar":"Observed source outcome: worktrees/671-bots-refinement-research; the named command exits 0","verify":"git branch --show-current prints worktrees/671-bots-refinement-research and git merge-base --is-ancestor 03be0cd9913 HEAD exits 0."},{"id":"t002","after":[],"executor":"Orchestra
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/bots-005-graph/
{"ok":true,"shape":"graph","cap":3,"items":[{"id":"t001","after":[],"executor":"Fable 5.2 medium planner","mutates":true,"evidenceBar":"The research plan contains 20 question headings.","verify":"rg -c '^### Q[0-9]+' $P/scratch/research-plan.md prints 20."},{"id":"t002","after":["t001"],"executor":"fanout-run.cjs","mutates":false,"evidenceBar":"Preview status is preview and names three lineages.",
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-1-verify-build/
{"ok":true,"shape":"list","cap":1,"items":[{"id":"runner-tests","after":[],"executor":"orchestrator shell","mutates":false,"evidenceBar":"node:test reports fail 0","verify":"node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/"},{"id":"lint-tests","after":[],"executor":"orchestrator shell","mutates":false,"evidenceBar":"node:test reports fail 0","verify":"node --test .skilled/skil
== specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/006-live-trials/scratch/trials/run-2-review-rotation/
{"ok":true,"shape":"rotation","cap":2,"items":[{"id":"review","after":[],"executor":"cli-opencode opencode-go/deepseek-v4.1-flash#max, read-only","mutates":false,"evidenceBar":"findings file ends with a COUNTS line","verify":"tail -1 findings/<round>-<area>.md matches ^COUNTS p0=[0-9]+ p1=[0-9]+$"},{"id":"fix","after":["review"],"executor":"cli-codex gpt-6-luna xhigh fast","mutates":true,"evidence
> build · deepseek-v4.1-flash
[0m$ [0mrg -n "cap|Cap" .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md | head -20; echo '---'; rg -n "cap" .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs | head -20
56:A Decisions row whose text contains `Loop:` followed by `list`, `rotation` or `graph` declares a loop. The row names the shape, a round cap (a number before `rounds`, `rotations`, `cycles`, `passes` or `generations`) and a no-progress exit. Goal lint treats the row as a loop, so a row missing the cap or the exit is a blocking `loop_cap` finding. The loop's items live in `loop.md` beside `goal.md`, as documented in the [Loop Contract](../../../system-deep-loop/deep-loop/references/loop-contract.md). Example: `| D3 | Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full rotation with no fix stops and reports. |`
72:Rule: When a decision or criterion repeats a review or a fix-and-review pass until no P0 or P1 is left, cap it in rounds or generations and give it an exit for a round that makes no progress. The exit keeps the unresolved findings as follow-ups. An iteration count does not cap the loop: it limits one review run, not how often the run repeats. The cap and the exit may sit in another decision or criterion of the same goal.
74:Failure it prevents: An uncapped "review again until clean" ran one packet for 25 rounds. Each round reviewed the records of the round before it and found new P1s in them, so the loop never reached zero.
76:Reader check: Does every loop that runs until zero P0 or P1 name its round cap and its no-progress exit? Yes or no. `lint-goal-criteria.cjs` reads the Decisions and Completion Criteria sections, prints a `loop_cap` row for a loop that misses either and exits 1. Quoted or backticked wording and the log are not read.
---
118:// fix until a round reports zero, with no round cap and no exit.
285:      loop_cap_violations: 0,
347:test('an uncapped review loop in the decisions is flagged with both gaps', () => {
353:  assert.deepEqual(findings[0].missing, ['round cap', 'no-progress exit']);
364:  assert.deepEqual(findings[0].missing, ['round cap', 'no-progress exit']);
367:test('a rotation loop with a round cap and no-progress exit passes', () => {
370:    decision: 'Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full rotation with no fix stops and reports.'
376:test('a list loop can use rotations as its cap unit', () => {
385:test('an uncapped loop in a completion criterion is flagged on its own line', () => {
399:test('a per-run iteration count is not a round cap', () => {
405:  assert.deepEqual(findings[0].missing, ['round cap']);
408:test('a loop with a round cap and a no-progress exit passes', () => {
409:  const capped = readLoopCapFindings(loopGoal({
417:  assert.deepEqual(capped.findings, []);
421:test('a cap given in a separate criterion counts for the whole goal', () => {
445:    decision: 'Never write "review again until 0 active P1" without a cap'
456:test('an uncapped loop exits 1 and prints a loop_cap row; rule 4 and 5 rows stay advisory', () => {
465:    assert.ok(lines.includes('loop_cap_violations=1'));
466:    assert.ok(lines.includes('loop_cap specs/a/goal.md:10: missing round cap | no-progress exit'));
470:    assert.ok(advisory.stdout.split('\n').includes('loop_cap_violations=0'));
[0m$ [0mrg -n "0 rotations|zero|one through twelve|cap" .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md .skilled/skills/system-deep-loop/deep-loop/README.md .skilled/skills/system-deep-loop/deep-loop/SKILL.md | head -30
.skilled/skills/system-deep-loop/deep-loop/SKILL.md:50:2. Add one `Loop:` row to the `Decisions` table in `goal.md`. Declare `list`, `rotation` or `graph`, an explicit cap and a no-progress exit.
.skilled/skills/system-deep-loop/deep-loop/SKILL.md:63:5. Run `status`. Continue when `stop` is `continue`. Stop when it is `done`, `blocked`, `no_progress` or `capped`.
.skilled/skills/system-deep-loop/deep-loop/SKILL.md:74:- Verify every item before recording it as `verified`. Include the actual verification command and its zero exit status.
.skilled/skills/system-deep-loop/deep-loop/SKILL.md:90:- An item cannot be verified, a failure blocks the work or the loop reaches `no_progress` or `capped` with work open.
.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20:A row in the Decisions table that contains `Loop:` followed by `list`, `rotation` or `graph` declares the loop shape. The same row gives a cap and a no-progress exit. The cap is the first number word from one through twelve, or the first digit value, immediately before `rounds`, `rotations`, `cycles`, `passes` or `generations`.
.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:22:For example, `Loop: rotation. Cap: at most 3 rotations. No-progress exit: stop after one full rotation with no fix and report open findings as follow-ups.` declares a rotation loop with a cap of three.
.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:102:Run `node .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs status --packet <dir>`. It prints `shape`, `cap`, `round`, `items_done`, `items_total`, `stop` and `reason`. For a rotation, `round` is completed rounds plus one. Progress counts each non-repeat item once and each repeated item once per area.
.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:109:4. `capped` when completed rotations reach the cap.
.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:117:{"ok":true,"shape":"graph","cap":3,"items":[{"id":"define-contract","after":[],"executor":"local agent","mutates":false,"evidenceBar":"contract fields are listed","verify":"node check-contract.cjs"}],"repeat":null}
.skilled/skills/system-deep-loop/deep-loop/README.md:27:| **Stops on** | `done`, `blocked`, `no_progress` or `capped` |
.skilled/skills/system-deep-loop/deep-loop/README.md:53:| **Setup** | Declare a list, rotation or graph shape, cap and no-progress exit. |
.skilled/skills/system-deep-loop/deep-loop/README.md:58:| **Status** | Continue on `continue`; stop on `done`, `blocked`, `no_progress` or `capped`. |
> build · deepseek-v4.1-flash
[0m$ [0msed -n '240,335p' .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
});
    cursor = j + 1;
  }

  return { criteria, error: null };
}

/**
 * Find the line indexes of a goal's Decisions section and its completion
 * section inside the durable slice, using the same boundaries
 * getGoalSections reads.
 *
 * @param {string[]} lines - Durable-slice lines.
 * @returns {number[]} Indexes of every line in either section, ascending.
 */
function getLoopScanIndexes(lines) {
  const indexes = new Set();
  const addHeadingSection = (pattern) => {
    const start = lines.findIndex((line) => pattern.test(line));
    if (start < 0) return;
    const heading = lines[start].match(/^(#{1,6})\s+/u);
    const depth = heading ? heading[1].length : 6;
    for (let index = start + 1; index < lines.length; index += 1) {
      const nextHeading = lines[index].match(/^(#{1,6})\s+/u);
      if (nextHeading && nextHeading[1].length <= depth) break;
      indexes.add(index);
    }
  };

  addHeadingSection(/^#{2,6}\s+(?:\d+(?:\.\d+)*\.\s*)?Decisions\b/iu);

  const open = lines.findIndex((line) => line.includes('<!-- ANCHOR:completion -->'));
  const close = lines.findIndex((line) => line.includes('<!-- /ANCHOR:completion -->'));
  if (open >= 0 && close > open) {
    for (let index = open + 1; index < close; index += 1) indexes.add(index);
  } else {
    addHeadingSection(/^#{1,6}\s+(?:\d+(?:\.\d+)*\.\s*)?Completion Criteria\b/iu);
  }

  return [...indexes].sort((a, b) => a - b);
}

/**
 * Flag every review or remediation loop in a goal's durable Decisions and
 * Completion Criteria that runs until zero active P0 or P1 without a round
 * cap and an explicit no-progress exit. The cap and the exit may sit on any
 * line of those two sections, because a goal often states them in a separate
 * criterion. Quoted and backticked text is masked first, so an example of the
 * unsafe wording is not itself flagged, and the volatile log is never read.
 *
 * @param {string} content - Raw goal.md content.
 * @returns {{ findings: Array<{ line: number, missing: string[] }>, error: string | null }} One finding per loop line with the gaps it leaves, or an empty list and the read error.
 */
function readLoopCapFindings(content) {
  const { body, broken } = splitFrontmatter(content);
  if (broken) {
    return { findings: [], error: 'goal frontmatter opener has no closing fence' };
  }

  const durableSlice = extractDurableSlice(content);
  const normalized = String(content).replace(/\r\n?/g, '\n');
  const prefix = normalized.slice(0, normalized.length - body.length);
  const lineOffset = (prefix.match(/\n/gu) || []).length;
  const lines = durableSlice.replace(/\r\n?/g, '\n').split('\n');

  const scanned = getLoopScanIndexes(lines).map((index) => ({
    index,
    text: maskNamedText(lines[index])
  }));
  const loops = scanned.filter(
    (entry) =>
      (LOOP_REPEAT_PATTERN.test(entry.text) && LOOP_CLEAN_PATTERN.test(entry.text)) ||
      LOOP_DECISION_PATTERN.test(entry.text)
  );
  if (loops.length === 0) return { findings: [], error: null };

  const hasCap = scanned.some((entry) => LOOP_CAP_PATTERNS.some((pattern) => pattern.test(entry.text)));
  const hasExit = scanned.some((entry) => LOOP_EXIT_PATTERN.test(entry.text));
  const missing = [];
  if (!hasCap) missing.push(LOOP_GAP_CAP);
  if (!hasExit) missing.push(LOOP_GAP_EXIT);
  if (missing.length === 0) return { findings: [], error: null };

  return {
    findings: loops.map((entry) => ({ line: lineOffset + entry.index + 1, missing: [...missing] })),
    error: null
  };
}

/**
 * Flag definite references a criterion cannot resolve on its own: a leading
 * bare "It" or "They", or a determiner phrase whose head names neither the
 * packet nor the run and is not itself a named token. Backticked and
 * double-quoted text counts as named.
 *
 * @param {string} line - One criterion line.
> build · deepseek-v4.1-flash
[0m$ [0mgrep -n "function maskNamedText" -A 30 .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs
149:function maskNamedText(line) {
150-  return String(line)
151-    .replace(/`[^`]*`/gu, ' ' + NAMED_TOKEN + ' ')
152-    .replace(/"[^"]*"/gu, ' ' + NAMED_TOKEN + ' ');
153-}
154-
155-function bareWord(token) {
156-  return String(token)
157-    .replace(/^[("'[]+/u, '')
158-    .replace(/[.,;:!?)"'\]]+$/u, '')
159-    .replace(/['’]s$/u, '');
160-}
161-
162-function isNamedToken(token) {
163-  const word = bareWord(token);
164-  return (
165-    word === NAMED_TOKEN ||
166-    word.includes('/') ||
167-    /^[\w.-]+\.[a-z0-9]{1,6}$/iu.test(word) ||
168-    /^\d/u.test(word)
169-  );
170-}
171-
172-function hasNamedArtifact(line) {
173-  return maskNamedText(line).split(/\s+/u).filter(Boolean).some(isNamedToken);
174-}
175-
176-// Report paths relative to the workspace root with forward slashes, so an id
177-// reads the same on every platform and matches what a user would type.
178-function toPosixRelative(root, absolutePath) {
179-  return path.relative(root, absolutePath).split(path.sep).join('/');
> build · deepseek-v4.1-flash
[0m$ [0mrg -n "Decisions" .skilled/skills/sk-doc/sk-create-goal/references/goal-template.md .skilled/skills/sk-doc/sk-create-goal/SKILL.md 2>/dev/null | head -10; rg -l "SPECKIT_TEMPLATE_SOURCE: goal" .skilled/skills/system-spec-kit | head -5
.skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl
.skilled/skills/system-spec-kit/runtime/tests/spec-doc-structure.vitest.ts
.skilled/skills/system-spec-kit/runtime/cli/tests/snapshots/scaffold-golden-snapshots.vitest.ts.snap
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
const loop=['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | agent | no | finding | cmd |',''].join('\n');

console.log('--- numbered multi-part Decisions heading ---');
{
 const goal=['## 3.1. Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |',''].join('\n');
 console.log(r(['check','--packet',packet(goal,loop)]));
}
console.log('--- Decisions heading with suffix ---');
{
 const goal=['## Decisions and open questions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |',''].join('\n');
 console.log(r(['check','--packet',packet(goal,loop)]));
}
NODE
--- numbered multi-part Decisions heading ---
[
  1,
  '{"ok":false,"errors":["goal.md Decisions table has no Loop row declaring list, rotation or graph"]}'
]
--- Decisions heading with suffix ---
[
  1,
  '{"ok":false,"errors":["goal.md Decisions table has no Loop row declaring list, rotation or graph"]}'
]
> build · deepseek-v4.1-flash
[0m$ [0mgrep -n "Decisions" -B2 -A8 .skilled/skills/system-spec-kit/templates/addons/goal.md.tmpl | head -40
41-**Objective:** [One sentence. What this packet is for. Not how, not progress.]
42-
43:### Decisions
44-
45-Frozen choices. Changing one is an amendment.
46-
47-| ID | Decision |
48-|----|----------|
49-| D1 | [The decision, stated so a reader can tell whether work honors it] |
50-
51-<!-- /ANCHOR:directive -->
--
56-<!-- ANCHOR:binding -->
57-## 2. BINDING
58:<!-- FILL: List each child phase and its goal path. Name the precedence rule. GOOD: 001 and 002. Decisions here outrank child detail. WEAK: Children are bound. -->
59-
60-**Read the child goal before working a phase.** Each is authoritative for its
61-phase and binds as if written here.
62-
63-| Phase | Goal document |
64-|-------|---------------|
65-| [NNN-phase-slug] | `[NNN-phase-slug]/goal.md` |
66-
67:**Precedence.** Decisions above outrank child detail. Child detail outranks any
68-summary of it. Name a conflict rather than resolving it silently.
69-
70-**Stop.** Only the criteria below decide done. An evaluator sees the objective
71-string, not these files.
72-<!-- /ANCHOR:binding -->
73-
74----
75-<!-- /IF -->
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
function decision(row){return ['### Decisions','','| ID | Decision |','|---|---|','| D1 | '+row+' |',''].join('\n');}
function table(rows, repeat){return ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|',...rows.map(x=>'| '+x.join(' | ')+' |'),'',...(repeat||[])].join('\n');}

console.log('--- rotation: repeat dep on non-repeat that dep on repeat (indirect cross-type wait cycle) ---');
{
 const d=packet(decision('Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report.'),
   table([['inspect','','agent','no','finding','ci'],['report','inspect','agent','no','report','cr'],['repair','report','agent','yes','fix','cf']],['repeat: inspect, repair over a']));
 console.log('next1',r(['next','--packet',d]));
 console.log('rec inspect',r(['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','ci','--exit','0']));
 console.log('status',r(['status','--packet',d]));
 console.log('next2',r(['next','--packet',d]));
}

console.log('--- rotation: non-repeat item with no deps ready in round 1 while repeat work is renewable ---');
{
 const d=packet(decision('Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report.'),
   table([['inspect','','agent','no','finding','ci'],['report','','agent','no','report','cr']],['repeat: inspect over a']));
 console.log('next',r(['next','--packet',d]));
 console.log('rec inspect',r(['record','--packet',d,'--item','inspect','--status','verified','--area','a','--verify-cmd','ci','--exit','0','--p0','0']));
 console.log('status',r(['status','--packet',d]));
 console.log('next',r(['next','--packet',d]));
}
NODE
--- rotation: repeat dep on non-repeat that dep on repeat (indirect cross-type wait cycle) ---
next1 [
  0,
  '{"round":1,"ready":[{"id":"inspect","area":"a","mutates":false,"executor":"agent","evidence_bar":"finding","verify":"ci"}],"stop":"continue"}'
]
rec inspect [
  0,
  '{"ts":"2026-12-10T21:13:49.018Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-Ny5hGG","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"ci","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"rotation","cap":3,"round":1,"items_done":1,"items_total":3,"stop":"continue","reason":"work remains"}'
]
next2 [ 0, '{"round":1,"ready":[],"stop":"continue"}' ]
--- rotation: non-repeat item with no deps ready in round 1 while repeat work is renewable ---
next [
  0,
  '{"round":1,"ready":[{"id":"inspect","area":"a","mutates":false,"executor":"agent","evidence_bar":"finding","verify":"ci"},{"id":"report","area":null,"mutates":false,"executor":"agent","evidence_bar":"report","verify":"cr"}],"stop":"continue"}'
]
rec inspect [
  0,
  '{"ts":"2026-12-10T21:13:49.234Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-OdyOD3","round":1,"item":"inspect","area":"a","status":"verified","verify":{"cmd":"ci","exit":0,"diff_read":false},"findings":{"p0":0,"p1":0,"fixed":0},"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"rotation","cap":3,"round":2,"items_done":1,"items_total":2,"stop":"done","reason":"the last completed round has no open findings"}'
]
next [ 0, '{"round":2,"ready":[],"stop":"done"}' ]
> build · deepseek-v4.1-flash
[0m$ [0msed -n '50,120p' .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md
REPO_ROOT="$(git rev-parse --show-toplevel)"
TEMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TEMP_ROOT"' EXIT
git init -q "$TEMP_ROOT"
cat > "$TEMP_ROOT/goal.md" <<'EOF'
# Goal

## Decisions

| Decision | Choice |
|---|---|
| Loop: list. Cap: at most 1 round. No-progress exit: stop after one pass without progress and report open work. | bounded workflow |
EOF
cat > "$TEMP_ROOT/loop.md" <<'EOF'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| inspect | | local agent | no | findings are recorded | node inspect.cjs |
EOF
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status failed
cp "$TEMP_ROOT/loop-state.jsonl" "$TEMP_ROOT/state-before.jsonl"
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified
missing_both_status=$?
set -e
printf 'missing_both_exit=%s\n' "$missing_both_status"
test "$missing_both_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_both=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --exit 0
missing_command_status=$?
set -e
printf 'missing_command_exit=%s\n' "$missing_command_status"
test "$missing_command_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_command=yes\n'
set +e
node "$REPO_ROOT/.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs" record --packet "$TEMP_ROOT" --item inspect --status verified --verify-cmd true
missing_exit_status=$?
set -e
printf 'missing_exit_status=%s\n' "$missing_exit_status"
test "$missing_exit_status" -eq 1
cmp "$TEMP_ROOT/state-before.jsonl" "$TEMP_ROOT/loop-state.jsonl"
printf 'state_unchanged_after_missing_exit=yes\n'
```

### Expected Signals

| Step | Signal |
|---|---|
| 1 | The failed seed record exits 0 and creates `loop-state.jsonl`. |
| 2 | Each verified attempt exits 1 with the verification requirement error. |
| 3 | Each `cmp` succeeds and the matching state-unchanged line prints. |

### Evidence

- The four runner JSON results, three exit statuses and three successful state-file comparisons.

### Pass/Fail Criteria

- **PASS** iff every verified attempt is refused with exit 1 and the state file remains byte-identical after each attempt.
- **FAIL** iff a verified record is appended, a refusal has another exit status or a `cmp` fails.

### Failure Triage

1. If a verified attempt succeeds, inspect the runner's verification option checks.
2. If a state comparison fails, compare the state file before and after the refused record.
3. If the seed record fails, confirm that the goal row and loop table are valid.

---
[0m$ [0mls .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/; sed -n '1,120p' .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-round-advance.md 2>/dev/null
check-contract-shape.md
rotation-stop-status.md
single-writer-next.md
verified-record-guard.md
> build · deepseek-v4.1-flash
[0m$ [0mfind . -path '*system-deep-loop*' -name 'loop.cjs' -not -path './.git/*' 2>/dev/null | head; echo '--- skills roots'; ls -d .claude .opencode .codex .cursor .pi .devin .dsh .vibe 2>/dev/null
./.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs
--- skills roots
.claude
.codex
.cursor
.devin
.dsh
.opencode
.pi
.vibe
[0m$ [0mfind . -path '*deep-loop/scripts/tests/loop.test.cjs' -not -path './.git/*' 2>/dev/null; echo '---'; find . -name 'deep-loop.yaml' -not -path './.git/*' 2>/dev/null | head
./.skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs
---
./.skilled/commands/deep/assets/deep-loop.yaml
> build · deepseek-v4.1-flash
[0m$ [0mls -la .claude/skills 2>/dev/null | head; ls -la .opencode/skills 2>/dev/null | head
lrwxr-xr-x@ 1 michelkerkmeester  staff  18 Dec 10 18:25 .claude/skills -> ../.skilled/skills
lrwxr-xr-x@ 1 michelkerkmeester  staff  18 Dec 10 18:25 .opencode/skills -> ../.skilled/skills
> build · deepseek-v4.1-flash
[0m→ [0mRead .skilled/commands/deep/assets/deep-loop.yaml 
> build · deepseek-v4.1-flash
Let me run a graph walk and a few contract-example scenarios to confirm normal-path behavior, then probe the remaining candidates.
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
const goal=['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: graph. Cap: 12 generations. No-progress exit: stop and report. |',''].join('\n');
const loop=['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| define | | agent | no | fields | c1 |','| implement | define | agent | yes | checker | c2 |','| review | define, implement | agent | no | result | c3 |',''].join('\n');
const d=packet(goal,loop);
console.log('next1',r(['next','--packet',d]));
console.log(r(['record','--packet',d,'--item','define','--status','verified','--verify-cmd','c1','--exit','0']));
console.log('next2',r(['next','--packet',d]));
console.log(r(['record','--packet',d,'--item','implement','--status','verified','--verify-cmd','c2','--exit','0']));
console.log('next3',r(['next','--packet',d]));
console.log(r(['record','--packet',d,'--item','review','--status','verified','--verify-cmd','c3','--exit','0']));
console.log('status',r(['status','--packet',d]));

console.log('--- graph with a failed node blocks dependents ---');
const d2=packet(goal,loop);
console.log(r(['record','--packet',d2,'--item','define','--status','failed','--verify-cmd','c1','--exit','1']));
console.log('next',r(['next','--packet',d2]));
console.log('status',r(['status','--packet',d2]));
NODE
next1 [
  0,
  '{"round":1,"ready":[{"id":"define","area":null,"mutates":false,"executor":"agent","evidence_bar":"fields","verify":"c1"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:19:44.299Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-K0uX5e","round":1,"item":"define","area":null,"status":"verified","verify":{"cmd":"c1","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
next2 [
  0,
  '{"round":1,"ready":[{"id":"implement","area":null,"mutates":true,"executor":"agent","evidence_bar":"checker","verify":"c2"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:19:44.397Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-K0uX5e","round":1,"item":"implement","area":null,"status":"verified","verify":{"cmd":"c2","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
next3 [
  0,
  '{"round":1,"ready":[{"id":"review","area":null,"mutates":false,"executor":"agent","evidence_bar":"result","verify":"c3"}],"stop":"continue"}'
]
[
  0,
  '{"ts":"2026-12-10T21:19:44.493Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-K0uX5e","round":1,"item":"review","area":null,"status":"verified","verify":{"cmd":"c3","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
status [
  0,
  '{"shape":"graph","cap":12,"round":1,"items_done":3,"items_total":3,"stop":"done","reason":"every item is verified"}'
]
--- graph with a failed node blocks dependents ---
[
  0,
  '{"ts":"2026-12-10T21:19:44.607Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-x0w4Cx","round":1,"item":"define","area":null,"status":"failed","verify":{"cmd":"c1","exit":1,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
next [ 0, '{"round":1,"ready":[],"stop":"blocked"}' ]
status [
  0,
  '{"shape":"graph","cap":12,"round":1,"items_done":0,"items_total":3,"stop":"blocked","reason":"latest row for define is failed"}'
]
> build · deepseek-v4.1-flash
A promising data-integrity path: appending to a state file whose last line lacks a trailing newline. Let me test it.
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-noeol-'));
fs.writeFileSync(path.join(d,'goal.md'),['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |',''].join('\n'));
fs.writeFileSync(path.join(d,'loop.md'),['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | agent | no | finding | cmd |',''].join('\n'));
cp.execFileSync('git',['init','-q'],{cwd:d});
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
// First record creates a proper file.
console.log('rec1', r(['record','--packet',d,'--item','inspect','--status','failed']));
const p=path.join(d,'loop-state.jsonl');
let txt=fs.readFileSync(p,'utf8');
console.log('ends with newline?', JSON.stringify(txt.slice(-3)));
// Strip the trailing newline, as a hand-edit or copy would.
fs.writeFileSync(p, txt.replace(/\n$/,''));
console.log('after strip ends with newline?', JSON.stringify(fs.readFileSync(p,'utf8').slice(-3)));
console.log('rec2', r(['record','--packet',d,'--item','inspect','--status','verified','--verify-cmd','cmd','--exit','0']));
console.log('file after rec2:', JSON.stringify(fs.readFileSync(p,'utf8')));
console.log('status', r(['status','--packet',d]));
console.log('next', r(['next','--packet',d]));
NODE
rec1 [
  0,
  '{"ts":"2026-12-10T21:23:22.057Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-noeol-PBwYtb","round":1,"item":"inspect","area":null,"status":"failed","verify":{"cmd":null,"exit":null,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
ends with newline? "l}\n"
after strip ends with newline? "ll}"
rec2 [
  0,
  '{"ts":"2026-12-10T21:23:22.114Z","packet_path":".","worktree":"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-noeol-PBwYtb","round":1,"item":"inspect","area":null,"status":"verified","verify":{"cmd":"cmd","exit":0,"diff_read":false},"findings":null,"repair":null,"note":null}'
]
file after rec2: "{\"ts\":\"2026-12-10T21:23:22.057Z\",\"packet_path\":\".\",\"worktree\":\"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-noeol-PBwYtb\",\"round\":1,\"item\":\"inspect\",\"area\":null,\"status\":\"failed\",\"verify\":{\"cmd\":null,\"exit\":null,\"diff_read\":false},\"findings\":null,\"repair\":null,\"note\":null}{\"ts\":\"2026-12-10T21:23:22.114Z\",\"packet_path\":\".\",\"worktree\":\"/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/probe-noeol-PBwYtb\",\"round\":1,\"item\":\"inspect\",\"area\":null,\"status\":\"verified\",\"verify\":{\"cmd\":\"cmd\",\"exit\":0,\"diff_read\":false},\"findings\":null,\"repair\":null,\"note\":null}\n"
status [
  1,
  '{"ok":false,"errors":["loop-state.jsonl contains invalid JSON on line 1"]}'
]
next [
  1,
  '{"ok":false,"errors":["loop-state.jsonl contains invalid JSON on line 1"]}'
]
> build · deepseek-v4.1-flash
[0m$ [0mnode - <<'NODE'
const cp=require('node:child_process');const fs=require('node:fs');const os=require('node:os');const path=require('node:path');
const S='.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs';
function packet(goal, loop){const d=fs.mkdtempSync(path.join(os.tmpdir(),'probe-'));fs.writeFileSync(path.join(d,'goal.md'),goal);fs.writeFileSync(path.join(d,'loop.md'),loop);cp.execFileSync('git',['init','-q'],{cwd:d});return d;}
function r(a){const x=cp.spawnSync(process.execPath,[S,...a],{encoding:'utf8'});return [x.status,x.stdout.trim()];}
const goal=['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report. |',''].join('\n');
const table=['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | agent | no | finding | cmd |',''].join('\n');
console.log('--- repeat prose note after real repeat line ---');
{
 const d=packet(goal, table+'\nrepeat: inspect over a\n\nRepeat the check until clean.\n');
 console.log(r(['check','--packet',d]));
}
console.log('--- graph file with a "Repeat the check" note ---');
{
 const g=['### Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: graph. Cap: 3 rounds. No-progress exit: stop and report. |',''].join('\n');
 const t=['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| a | | agent | no | finding | cmd |','| b | a | agent | yes | fix | cmd2 |',''].join('\n');
 const d=packet(g, t+'\nRepeat the check until clean.\n');
 console.log(r(['check','--packet',d]));
}
console.log('--- decisions heading with partial dots ---');
{
 const g=['## 3.1. Decisions','','| ID | Decision |','|---|---|','| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |',''].join('\n');
 const d=packet(g, ['| id | after | executor | mutates | evidence bar | verify |','|---|---|---|---|---|---|','| inspect | | agent | no | finding | cmd |',''].join('\n'));
 console.log(r(['check','--packet',d]));
}
NODE
--- repeat prose note after real repeat line ---
[
  1,
  '{"ok":false,"errors":["loop.md may contain only one repeat line"]}'
]
--- graph file with a "Repeat the check" note ---
[
  1,
  '{"ok":false,"errors":["loop.md repeat line must use the form repeat: <id>, <id> over <area>, <area>","graph shape does not allow a repeat line"]}'
]
--- decisions heading with partial dots ---
[
  1,
  '{"ok":false,"errors":["goal.md Decisions table has no Loop row declaring list, rotation or graph"]}'
]
> build · deepseek-v4.1-flash
Verified findings against the contract, spec section 3, and the runtime behavior (baseline: `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/` passes 43/43, so the suite does not catch these).

[P1] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:97 - `findDecisionLoopRows` counts every Decisions row containing `Loop:` as a loop declaration, then rejects more than one (lines 112-114); the contract (`loop-contract.md:20`) only counts rows where `Loop:` is followed by `list`, `rotation` or `graph`, and the goal lint masks backticked text. Concrete input: `goal.md` Decisions rows `| D1 | Loop: list. Cap: 3 rounds. No-progress exit: stop and report. |` and `| D2 | A loop's bounds live in a goal.md \`Loop:\` row and its items in loop.md. |` (the parent packet's own D5 wording), with a valid `loop.md`: `check --packet` exits 1 with `{"ok":false,"errors":["goal.md Decisions table must contain only one Loop row"]}`.

[P1] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:686 - `dependencyIsDone` requires `completed > 0` (a whole finished round) when a non-repeat item depends on a repeat item; combined with a repeat item downstream of that non-repeat item, an acyclic, `check`-valid rotation deadlocks and `next` returns `stop:"continue"` with an empty `ready` forever. Concrete input: `Loop: rotation. Cap: 3 rotations. No-progress exit: stop and report.`; table `inspect` (no after), `report` (after inspect), `repair` (after report); `repeat: inspect, repair over a`; `check` is ok, `next` returns `inspect`/`a`, recording `inspect`/`a` verified makes `next` print `{"round":1,"ready":[],"stop":"continue"}` with no way to advance. (The same completed-round gate also strands a non-repeat item after a repeat item once the round is clean.)

[P1] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:803 - `record` appends `JSON.stringify(row) + '\n'` without ensuring the existing file ends with a newline; `readState` accepts a final line with no terminator, so the append joins two JSON objects on line 1 and every later command refuses. Concrete input: a valid list packet whose `loop-state.jsonl` holds one valid row with no trailing newline (`status` exits 0); `record --item inspect --status failed` exits 0 and writes `{...old}{...new}` on line 1; `status` and `next` then exit 1 with `{"ok":false,"errors":["loop-state.jsonl contains invalid JSON on line 1"]}`, losing access to the existing state.

[P2] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:166 - `isSeparatorCell` requires at least three dashes, so a valid GFM separator such as `|-|-|-|-|-|-|` (or `|:--|`) is rejected and then parsed as a data row with id `-`; `check` exits 1 with `loop.md table must have a six-column markdown separator row` plus spurious id, mutates and cycle errors. Concrete input: the contract list table with separator `|-|-|-|-|-|-|`.

[P2] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:309 - every line starting with `repeat` is treated as the repeat line, so a prose note breaks a valid file. Concrete input: a rotation table with `repeat: inspect over a` followed by `Repeat the check until clean.` makes `check` exit 1 with `loop.md may contain only one repeat line`; the same note in a graph file makes `check` exit 1 with `graph shape does not allow a repeat line` and `loop.md repeat line must use the form ...`.

[P2] .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:72 - the Decisions heading regex accepts only `Decisions` with an optional single `\d+.` prefix, narrower than the goal lint's `/^#{2,6}\s+(?:\d+(?:\.\d+)*\.\s*)?Decisions\b/iu`; a goal the lint accepts is rejected. Concrete input: heading `## 3.1. Decisions` with a valid Loop row and table makes `check` exit 1 with `goal.md Decisions table has no Loop row declaring list, rotation or graph`.

[P2] .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs:73 - `writeState` always terminates rows with a newline, and the suite has no case for a state file without a trailing newline, a second `Loop:` mention row, a non-repeat-after-repeat deadlock, a single-dash separator, or a `Repeat ...` prose line; a regression in any finding above keeps the suite green. Concrete input: no test writes a one-row `loop-state.jsonl` without a final newline before calling `record`; none tests a goal with two `Loop:` rows.

COUNTS p0=0 p1=3
