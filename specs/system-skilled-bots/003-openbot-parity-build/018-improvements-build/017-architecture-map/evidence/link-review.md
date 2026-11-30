# Link and plan-conflict review

Scope: the uncommitted W3 work of this child, read in one pass. It covers the two link lines in the skill's `README.md` and `SKILL.md`, the AR-13 citation fix in `ARCHITECTURE.md` and the 47 rows of `plan-conflicts.md` as applied to 28 spec files of 13 later children. Paths in the Finding cells are relative to `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/`.

What held:

- All 47 fixes are literal. Replaying every row on the committed files gives the working tree byte for byte in all 28 files, and no other file of those children changed apart from the generated `graph-metadata.json`.
- The code bears the rows out. 40 of the 47 rows were read at their cited `path:line` and each citation shows what the row says.
- The link lines change no routing file. `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` both exit 0, and the only skill files changed are `README.md`, `SKILL.md` and the two new map files.
- AR-13 reads as fixed: `ARCHITECTURE.md:600` cites `runtime/lib/runner.ts:1396`, which is the `findSecretLiteral` call.
- No edit lets a bot start, queue, schedule or answer another bot, and no edit adds a field that is not additive.

What did not hold is the third check, that each child's documents still agree after the edit. Six findings follow.

| Commit | Finding | Model | Effort | Verdict |
|---|---|---|---|---|
| uncommitted (W3) | P1. `008-record-provenance/plan.md:95` still gives `channel-approval.ts` the role "stores a channel answer and its `surface`" with action `update`, which rows 17 to 19 removed from the Files table, the Key Components and T001 because the module stores no answer. The same stale owner is in `plan.md:81`, `plan.md:128`, `plan.md:222`, `tasks.md:85` (the task title) and `tasks.md:112`. `spec.md:70` still lists `channel-approval.ts` and counts "the ten runtime files", while the Files table now names fifteen. Fix: add rows to `plan-conflicts.md` that replace the `plan.md:95` row with one for the five transports and one for `request-drain.ts`, reword the five other lines to name the transports, and rewrite `spec.md:70` to the fifteen files | fable | medium | revise |
| uncommitted (W3) | P1. `015-create-mode-rename/spec.md:147`, added by row 35, says the four symlink mirrors move through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs`, but no task runs the two skill sync scripts. T005 at `tasks.md:75`, `tasks.md:97` and `plan.md:121` runs "the five mirror sync scripts", the mirror check at `tasks.md:113` and `plan.md:152` lists the same five, and T005 names none of the four links as files it may write. The clean-rename check cannot see the gap, because `rg --files` lists no symlink. The build as planned leaves `.dsh/skills/bots-author` and `.vibe/skills/bots-author` pointing at a folder that has moved. Fix: add rows that put `dsh/sync-skills-dsh` and `vibe/sync-skills-vibe` in T005's command list and in the mirror check of `plan.md`, `tasks.md` and `acceptance-criteria.md` V-009, name the four links in T005's file list, and add `ls` of the four new links to AC-009 | fable | medium | revise |
| uncommitted (W3) | P2. `003-screen-fixes/plan.md:80` still says "`cli.rs` and `theme.rs` keep every byte below 0x80 under `--ascii`", and T003 at `tasks.md:59` still names `$CR/src/cli.rs` for `--ascii`, the claim rows 5, 6 and 44 removed elsewhere. After row 44 the affected-surfaces table of `plan.md` holds no `cli.rs` row at all, though the cancelled read of D3 lands there. Fix: reword `plan.md:80` to `theme.rs` alone, drop `$CR/src/cli.rs` from T003, and add a `$CR/src/cli.rs` row for the cancelled read (D3) to the table | fable | medium | pass |
| uncommitted (W3) | P2. `004-routine-clock/plan.md:66`, `plan.md:67` and `plan.md:81`, with `spec.md:145` and `spec.md:146`, still say `routine.ts` adds the fields to each routines row and `status.ts` puts them on the routines payload. Rows 8 and 9 corrected the same two claims only in the table at `plan.md:95` and `plan.md:96`, and no Files row gives `bots.cjs` the row it builds. Fix: reword the five lines to match rows 8 and 9, and give the `bots.cjs` Files row at `spec.md:153` the routines row and payload | fable | medium | pass |
| uncommitted (W3) | P2. The Deliverables list in four specs was not given the file its Files table gained, though row 30 did update that list for `cli.rs` in child 013. `007-channel-health/spec.md:64` lacks `label.ts`, `010-event-intake/spec.md:67` lacks `installer.ts` and `label.ts`, `013-grants-and-skills/spec.md:71` lacks `runner.ts` and `018-channel-setup/spec.md:84` lacks `label.ts`. Fix: add each file to its list | fable | medium | pass |
| uncommitted (W3) | P2. The owner tables and Key Components of four plans lack the same files. `007-channel-health/plan.md:64` to `plan.md:72` and `plan.md:89` to `plan.md:100` hold no `label.ts`. `010-event-intake/plan.md:70` lists `label.ts` but no `installer.ts`, and the table at `plan.md:101` holds neither. `013-grants-and-skills/plan.md:96`, `plan.md:105`, `plan.md:122` and `tasks.md:113` hold no `runner.ts`. `018-channel-setup/plan.md:96` holds no `label.ts`. Fix: add one owner row per file, and the Key Components line where it is missing | fable | medium | pass |
| uncommitted (W3) | Overall | fable | medium | revise |

### Round 2

Scope: the re-check of the six round 1 findings after rows 48 to 68 of `plan-conflicts.md` were applied, still uncommitted. The round 2 overall row decides.

What held:

- All 68 rows are literal. Replaying rows 1 to 68 on the committed files gives the working tree byte for byte in all 31 files, so rows 48 to 68 are exact and none of the 47 earlier edits regressed.
- The code bears the new rows out. `sync-skills-dsh.cjs:46` and `sync-skills-vibe.cjs:46` accept `--check`, the seven-script mirror loop prints nothing today, and rows 48 to 62, 67 and 68 rest on citations read in round 1.
- `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` exit 0. `validate.sh --strict` prints `RESULT: PASSED` for 008 and 015, and `check-goal.cjs` prints `RESULT: PASSED (5/5 checks)` for both.

| Commit | Finding | Model | Effort | Verdict |
|---|---|---|---|---|
| uncommitted (W3 r2) | 008 stale `channel-approval.ts` owner and file count fixed: `grep channel-approval` over `008-record-provenance/spec.md`, `plan.md` and `tasks.md` returns nothing, `plan.md:95` and `plan.md:97` own the five transports and `request-drain.ts`, and `spec.md:70` lists the fifteen runtime files the Files table names | fable | medium | pass |
| uncommitted (W3 r2) | 015 skill sync scripts fixed: the mirror loop names seven scripts in `015-create-mode-rename/tasks.md:113`, `plan.md:152`, `plan.md:161`, `acceptance-criteria.md:104` and `goal.md:64`, T005 at `tasks.md:75` names the four skill links, and AC-009 at `acceptance-criteria.md:75` runs `test -L` on the two new links and `! test -L` on the two old ones | fable | medium | pass |
| uncommitted (W3 r2) | 003 `cli.rs` and `--ascii` fixed: `003-screen-fixes/plan.md:80` gives the byte set to `theme.rs` alone, T003 at `tasks.md:59` no longer names `cli.rs`, and `plan.md:94` is the `cli.rs` owner row for the cancelled read | fable | medium | pass |
| uncommitted (W3 r2) | 004 row and payload owner fixed: `004-routine-clock/plan.md:66`, `plan.md:67` and `plan.md:81` and `spec.md:145`, `spec.md:146` and `spec.md:153` give the routines row and payload to `routinesVerb` in `bots.cjs` | fable | medium | pass |
| uncommitted (W3 r2) | Deliverables lists fixed: `007-channel-health/spec.md:64` and `018-channel-setup/spec.md:84` hold `label.ts`, `010-event-intake/spec.md:67` holds `installer.ts` and `label.ts`, and `013-grants-and-skills/spec.md:71` holds `runner.ts` | fable | medium | pass |
| uncommitted (W3 r2) | Plan owner tables fixed: `007-channel-health/plan.md:66` and `plan.md:92`, `010-event-intake/plan.md:71`, `plan.md:103` and `plan.md:104`, `013-grants-and-skills/plan.md:97`, `plan.md:106` and `plan.md:123`, and `018-channel-setup/plan.md:97` hold the missing files | fable | medium | pass |
| uncommitted (W3 r2) | New, P2. The Planned file list of five `implementation-summary.md` files was not swept. `008-record-provenance/implementation-summary.md:59` still names `channel-approval.ts` and lacks the transports and `request-drain.ts`, `007-channel-health/implementation-summary.md:59` and `018-channel-setup/implementation-summary.md:61` lack `label.ts`, `010-event-intake/implementation-summary.md:60` lacks `installer.ts` and `label.ts`, and `013-grants-and-skills/implementation-summary.md:59` lacks `runner.ts`. Fix: bring each list in line with its Files table | fable | medium | pass |
| uncommitted (W3 r2) | New, P2. Two lines of child 013 still lack `runner.ts`. `013-grants-and-skills/plan.md:235` reads "the ladder rung in `approval-ladder.ts` and `needs-you.ts` with their tests", and the CHK-011 command at `tasks.md:202` lists one file fewer than the same command at `plan.md:106`. Fix: add `runner.ts` to both | fable | medium | pass |
| uncommitted (W3 r2) | New, P2. Child 015 still counts "the four runtime mirrors" at `015-create-mode-rename/spec.md:55`, `plan.md:74` and `plan.md:95`, which leaves out the four symlink mirrors of `spec.md:147`. T005 at `tasks.md:75` and AC-009 name the two skill links but not `.claude/commands/bots/create.md` and `.cursor/commands/bots-create.md`, which only the `sync-runtime-mirrors` drift check covers. Fix: name the symlink mirrors in the three lines, and the two command links in T005 and AC-009 | fable | medium | pass |
| uncommitted (W3 r2) | Overall | fable | medium | pass |

### Round 3

Scope: the re-check of the three round 2 P2 findings after rows 69 to 81 of `plan-conflicts.md` were applied, read from commit `6213ab5252a`, and the two activation manifests its pre-commit hook re-minted. The round 3 overall row decides.

What held:

- All 81 rows are literal. Replaying rows 1 to 81 on the commit's parent gives the committed content byte for byte in all 38 files, and the working tree matches the commit. The only other change under the later children is the status cell of row 17 in the parent `spec.md`, from `Pending` to `Complete`.
- `generate-leaf-manifest.cjs --check`, `parent-skill-check.cjs` and `compiled-route-sync.cjs --check` exit 0.

| Commit | Finding | Model | Effort | Verdict |
|---|---|---|---|---|
| 6213ab5252a | Planned lists fixed: `implementation-summary.md:59` of 007, 008, 010, 013 and 018 (`:61` in 018, `:60` in 010) hold the files their Files tables gained, 008 no longer names `channel-approval.ts`, 013 `:61` holds `src/cli.rs`, and `004-routine-clock/implementation-summary.md:60` gives `bots.cjs` the routines row and payload | fable | medium | pass |
| 6213ab5252a | 013 `runner.ts` lines fixed: `013-grants-and-skills/plan.md:235` names `runner.ts` in the Wave 2 row, and the CHK-011 command at `tasks.md:202` lists the same files as `plan.md:106` | fable | medium | pass |
| 6213ab5252a | 015 symlink mirrors fixed: `015-create-mode-rename/spec.md:55`, `plan.md:75`, `plan.md:96` and `implementation-summary.md:65` name the four symlink mirrors, T005 at `tasks.md:75` names the `.claude` and `.cursor` command links, and AC-009 at `acceptance-criteria.md:75` runs `test -L` on the four new links and `! test -L` on the four old ones | fable | medium | pass |
| 6213ab5252a | D8 holds for the re-minted activation manifests. The one field that changed in each is `effectivePolicyHash`, a hash the compiled-routing build derives from `mode-registry.json`, `hub-router.json` and `SKILL.md` (`.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/harness/build-artifacts.cjs:49`), so the `SKILL.md` link line moves it. No mode, router or leaf-manifest file is in the commit, the route for "create a bot that posts a daily digest" still resolves to the same mode, and the README version step to `1.0.7.0` is a doc version | fable | medium | pass |
| 6213ab5252a | New, P2. D8 at `017-architecture-map/spec.md:143` reads "no mode, router or manifest file changes", and no document of this child says that the two activation manifests under `013-live-activation/activation/system-skilled-bots/` are re-minted when `SKILL.md` changes. Fix: add one row to the decisions table of `017-architecture-map/implementation-summary.md` that names the two files, the hash and why D8 still holds | fable | medium | pass |
| 6213ab5252a | Overall | fable | medium | pass |
