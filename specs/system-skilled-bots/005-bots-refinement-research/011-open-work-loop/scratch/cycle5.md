# Cycle 5 review: the bots test suites

Review of `.skilled/skills/system-skilled-bots/runtime/tests` (vitest) and
`.skilled/skills/system-skilled-bots/runtime/bots-tui` (cargo test).

## Code Review Summary

**Files reviewed**: 2 suites, 116 test files (103 vitest, 13 cargo), plus the 5
source files their newest tests cover. Every command run is listed under Evidence.
**Overall assessment**: REQUESTED_CHANGES
**Baseline used**: sk-code (`sk-code-review`)
**Surface evidence used**: SKILLED
**Quality gate evidence**: absent
Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/skill-authoring.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/overview-and-p0-parity.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/p0-safety-and-boundary-discipline.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/p1-required.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/p2-evidence-validation-and-resources.md, hub:sk-code/sk-code-skilled/assets/checklists/typescript-checklist.md. Overrides: review.todo-tracking replace from hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none

## Findings

### P0 - Critical

None. No finding here destroys data, bypasses authentication or is exploitable.

### P1 - High

1. [`.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:1893`] The
   test reported as flaky fails on the first frame whenever the whole binary runs
   with `TERM` unset, and passes every time it runs alone, so its result is a
   property of the schedule and the launcher's environment rather than of the screen
   it names.

   - Case: run `pf_01_a_closed_terminal_without_a_signal_ends_the_screen` on its own
     and then in the full `pty_smoke` binary. Alone it passes in 1.7s. In the full
     binary it fails on the first frame with
     `the screen never drew "Inbox (" within 15s` at `tests/pty_smoke.rs:1899` and a
     completely blank last screen. With `TERM` unset that failure is certain, with
     `TERM=dumb` it comes and goes.
   - Evidence: six full runs with `TERM` unset each printed
     `test pf_01_a_closed_terminal_without_a_signal_ends_the_screen ... FAILED` with
     `37 passed; 1 failed` in about 61s, so there it fails every time. Under
     `TERM=dumb` the same case failed in one of three full runs, which is the
     intermittency the brief saw. Six solo runs passed in about 1.7s, across both
     `TERM` values. The blank screen matters: the failure is not a screen the case
     did not recognise, it is a byte buffer that stayed empty, so nothing reached
     the reader at all.
   - Narrowing, proven: the three sibling cases in the same file use the same
     first-frame wait, the same 15 second budget and the same fixture, and all three
     pass in every full run (`hangup_the_screen_exits_when_its_terminal_hangs_up`
     at `:1800`, `hangup_a_sigterm_with_the_terminal_open_still_ends_the_screen` at
     `:1829`, `hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code`
     at `:1863`). The one difference is `start_held_screen(&dir, false, false)`: it
     is the only case in the file that passes `own_session = false`, so its child
     keeps the test harness's session instead of taking its own through
     `setsid` at `tests/pty_smoke.rs:1690`. Four near-identical cases, one
     discriminator, and only the non-`setsid` case fails. The 15 second budget and
     the fixture are therefore ruled out as the cause.
   - Not resolved: what in the shared session suppresses the child's output. Two
     candidates were tested and dismissed. A stopped child was looked for and none
     exists: sampling the process table every 150ms through a full failing run found
     states `Ss+`, `S+`, `Rs+`, `Us+` and `R+` only, never `T`, so the
     `libc::kill(0, libc::SIGTSTP)` group stop at `src/terminal.rs:523` is not
     reaching it. A slow first frame was looked for and does not exist either: an
     external pty probe of `target/debug/bots-ui` records the first frame in under
     0.1s with `TERM` unset, with `TERM=dumb` and with `TERM=xterm-256color`. The
     remaining step is inside `start_held_screen`'s reader between
     `tests/pty_smoke.rs:1708` and `:1740`.
   - User impact: this is the "one test that failed once and passed on two reruns".
     It fails every time the whole binary runs with `TERM` unset and one time in
     three with `TERM=dumb`, so its result says nothing about the hang-up watch the
     case was written to guard. A red run is not a regression and a green run is not
     a pass.
   - Finding class: test-isolation
   - Scope proof: `rg -n "start_held_screen" tests/pty_smoke.rs` returns exactly four
     call sites, of which only `:1896` passes `own_session = false`. The other three
     are the control group above.
   - Affected surface hints: ["pty test harness", "held screen reader", "session setup"]
   - riskScore: 7 (advisory only)
   - Recommended fix: give the case its own session like its three siblings
     (`start_held_screen(&dir, false, true)`), which is what the case's own doc
     comment says it needs, or point the case at a session-scoped harness that does
     not share the harness's process group. Then re-read the comment at
     `tests/pty_smoke.rs:1905`, which currently explains why the shared session was
     wanted.

2. [`.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs:3134`] Two
   pty cases are a function of the inherited `TERM`, so the suite's verdict depends
   on how the person or CI job launched it rather than on the code under test.

   - Case: run the full `pty_smoke` binary from a shell whose `TERM` is unset and
     from one with `TERM=dumb`. Under `TERM` unset both cases pass. Under
     `TERM=dumb` both fail, every time, with
     `mouse capture was still on when the editor started` at
     `tests/pty_smoke.rs:3134` and `the wheel moved no row` at
     `tests/pty_smoke.rs:2831`.
   - Evidence: two full `TERM=dumb` runs printed
     `test tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file ... FAILED`
     and `test tx_26_mouse_capture_by_default_off_under_no_mouse_and_the_wheel_moves_a_row ... FAILED`,
     and six full `TERM` unset runs printed both as `ok`. The flip reproduces on a
     single test: `env -u TERM cargo test --test pty_smoke tx_15_ctrl_g` gives
     `1 passed ... ok`, `TERM=dumb cargo test --test pty_smoke tx_15_ctrl_g` gives
     `0 passed; 1 failed`, and two earlier solo runs under `TERM=dumb` failed the
     same way.
   - Mechanism, proven: `src/lib.rs:180` `with_env_mouse` sets
     `mouse = mouse && term != Some(OsStr::new("dumb"))`, and `src/terminal.rs:277`
     writes `Mode::MouseCapture, false` only when the `MOUSE` flag was set. Under
     `TERM=dumb` the app never turns mouse capture on, so it never writes
     `\x1b[?1006l`, and the assertion at `tests/pty_smoke.rs:3134` that the sequence
     appears before the editor's marker cannot hold. The same cause explains
     `:2831`, where a wheel report the app never asked for moves no row. An external
     pty probe of `target/debug/bots-ui` confirms it: the app emits `?1049h` and
     `?2004h` but no `?1006h` under `TERM=dumb`.
   - User impact: a developer in a plain terminal and CI on a richer one disagree
     about the same commit. A real regression in the mode-off path or in wheel
     handling cannot be told apart from a `TERM` difference, which is exactly the
     confusion the reported flake created.
   - Finding class: class-of-bug
   - Scope proof: the file already fixes exactly this for two cases and misses the
     rest. `tests/pty_smoke.rs:761` states the rule outright, that "the query cases
     pin the environment themselves, so a runner's own `TERM` or `NO_COLOR` cannot"
     change them, and `:916` and `:1079` carry the
     `command.env("TERM", "xterm-256color")` that does it. The two spawn helpers the
     other 36 cases use do remove `TERM_PROGRAM` at line 825 and `TMUX` at line 826
     but set no `TERM`. `rg -n '\bTERM\b' tests/pty_smoke.rs` returns six hits, all
     in the colour-query cases.
   - Affected surface hints: ["pty test harness", "app startup env", "mouse mode guard"]
   - riskScore: 6 (advisory only)
   - Recommended fix: set `command.env("TERM", "xterm-256color")` in
     `spawn_screen_env` and `start_held_screen`, the same line the query cases
     already carry at `:916` and `:1079`, and keep one dedicated case that sets
     `TERM=dumb` itself to cover the no-mouse path deliberately.

### P2 - Suggestion

3. [`.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:500`] The
   `definition-missing` and `definition-unreadable` split has a test for one arm
   only, so the regression the split was written to prevent can return green.

   - Case: make `readDefinition` return `definition-missing` for every read failure,
     which is the behaviour the split replaced. The whole suite still passes. A user
     whose `bots/<id>/BOT.md` exists but cannot be read (wrong mode, or a directory
     sitting at that path) is then told the file is missing and told to create a
     file that is already there.
   - Evidence: `lib/definition.ts:500` is
     `reason: code === 'ENOENT' ? 'definition-missing' : 'definition-unreadable'`.
     The only test of that line is `tests/definition.vitest.ts:132`, which asserts
     `readDefinition(join(FIXTURES, 'absent.md'))` gives
     `{ reason: 'definition-missing', detail: 'ENOENT' }` and cannot reach the other
     arm. `rg -n "definition-unreadable" tests/` returns no hit at all. A direct
     probe through the library confirms the uncovered arm is correct today: pointing
     `readDefinition` at a directory printed
     `EISDIR -> {"ok":false,"reason":"definition-unreadable","detail":"EISDIR"}`
     beside `ENOENT -> {"ok":false,"reason":"definition-missing","detail":"ENOENT"}`.
   - User impact: a future edit that collapses the ternary, the exact shape of the
     bug just fixed, ships with a green suite and a message that sends the operator
     to recreate a file that exists.
   - Finding class: class-of-bug
   - Scope proof: change `58937005fb4` introduced the split and touched only the
     ENOENT expectation at `tests/definition.vitest.ts:132`. The suite already uses
     `EACCES` and `EISDIR` fixtures elsewhere (`tests/skills.vitest.ts:98`,
     `tests/request-queue.vitest.ts:78`), so the technique is in its own idiom.
   - Affected surface hints: ["definition parser", "definition test", "CLI read failures"]
   - riskScore: 4 (advisory only)
   - Recommended fix: one assertion beside `tests/definition.vitest.ts:132` that
     points `readDefinition` at a directory and expects
     `{ reason: 'definition-unreadable', detail: 'EISDIR' }`.

4. [`.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:49`] The
   linked-worktree refusal sentence is asserted only against a hand-built outcome
   object, so the producer that makes it can change unnoticed.

   - Case: change `runBot` or `resolveRunFolder` so a linked Skilled tree is
     reported with another `cause` or another `detail`, or so the refusal stops
     happening at all. The test still passes, because it calls `describeOutcome`
     with a literal
     `{ kind: 'refused', cause: 'run-folder-refused', detail: 'skilled-tree-is-worktree' }`
     that it wrote itself.
   - Evidence: `rg -n "skilled-tree-is-worktree" lib/ tests/` shows the reason code
     covered at `lib/state-root.ts:856`, `tests/installer.vitest.ts:496`,
     `tests/retry.vitest.ts:77` and `tests/state-root.vitest.ts:141`, and the
     sentence only at `tests/cli-run.vitest.ts:56`. No test runs `bots run` from a
     linked worktree and reads the first stderr line. The sibling `identity-unknown`
     prose does have that end-to-end cover at `tests/cli-json-error.vitest.ts:44`.
   - User impact: the sentence an operator is told to act on can drift from the
     refusal that is meant to produce it, and only the formatter is guarded.
   - Finding class: instance-only
   - Scope proof: all three outcomes in the describe block at
     `tests/cli-run.vitest.ts:53` are hand-built, so the block is a formatter test,
     correctly, and the join to the producer is the missing part.
   - Affected surface hints: ["CLI refusal prose", "run refusal producer"]
   - riskScore: 3 (advisory only)
   - Recommended fix: one CLI case beside the existing schedule-preview refusal at
     `tests/cli-run.vitest.ts:680` that runs `bots run <id>` against a worktree
     Skilled tree and asserts the first stderr line is
     `bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json`.

5. [`.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts:298`] The
   quarantine cleanup that `finishRequest` owns is asserted only from two modules
   away, in a case with a 60 second budget.

   - Case: a reader of `lib/request-queue.ts` cannot tell that the cleanup at
     `:629` is covered, and a refactor that moved it out of `finishRequest` would
     pass until the answer flow happened to notice.
   - Evidence: `lib/request-queue.ts:623` `finishRequest` removes both quarantine
     files. `rg -n "finishRequest" tests/` finds `tests/request-queue.vitest.ts:105`
     (the vanished case) and `tests/request-queue.vitest.ts:271` (the done-folder
     bound, which asserts nothing about quarantine). The only assertion on the
     cleanup is `tests/answer.vitest.ts:298`.
   - User impact: slower feedback and a weaker guard on the line cycle 1 fixed, not
     a behaviour gap. The behaviour itself is covered and would fail without the fix.
   - Finding class: instance-only
   - Scope proof: `tests/quarantine.vitest.ts:52` already builds a queue and reads it
     back with `readQuarantineReasons`, so the unit-level fixture exists.
   - Affected surface hints: ["request queue", "quarantine"]
   - riskScore: 2 (advisory only)
   - Recommended fix: one case in `tests/request-queue.vitest.ts` that quarantines a
     claimed entry, finishes it, and expects `readQuarantineReasons(folders)` to be
     empty and `readdirSync(folders.quarantine)` to be empty.

## Evidence

Cargo exit status is 101 when a test fails. The environment decides the model here,
so it is named per leg. A foreground shell in this session has `TERM=dumb`, and the
background launcher used for the five repeat runs has `TERM=xterm-256color`, both
confirmed by printing `TERM`. Where a leg needed the other value it is a controlled
`env -u TERM` or `TERM=dumb` prefix on the same command.

| Command | Result |
| --- | --- |
| `cargo test` (whole crate), 5 consecutive runs, `TERM=xterm-256color` | exit 101 each, `37 passed; 1 failed` each, the one failure `pf_01` each, 60.6s to 61.1s |
| `env -u TERM cargo test --test pty_smoke` | exit 101, `37 passed; 1 failed`, the failure `pf_01` |
| `TERM=dumb cargo test --test pty_smoke`, two runs | exit 101 both, `36 passed; 2 failed` once (`tx_15`, `tx_26`), `35 passed; 3 failed` once (those two plus `pf_01`) |
| `cargo test --test pty_smoke pf_01...`, solo, 3 runs, `TERM=dumb` | exit 0 all, `1 passed` each |
| `env -u TERM cargo test --test pty_smoke pf_01...`, solo, 3 runs | exit 0 all, `1 passed` each |
| `env -u TERM cargo test --test pty_smoke tx_15_ctrl_g` | exit 0, `1 passed` |
| `TERM=dumb cargo test --test pty_smoke tx_15_ctrl_g` | exit 101, `0 passed; 1 failed`, on top of the two solo runs the shell's own `TERM=dumb` already produced |
| `cargo test --test pty_smoke -- --test-threads=1`, `TERM=dumb` | exit 101, `36 passed; 2 failed` (`tx_15`, `tx_26`) |
| `cargo test --test pty_smoke -- --test-threads=2`, `TERM=xterm-256color` | exit 101, the failure `pf_01` |
| `cargo test --test pty_smoke -- pf_01 hangup` (4 held cases), `TERM=dumb` | exit 0, `4 passed` in 1.71s |
| 20-case subset (a_, answers, dl_, hangup, interposer_), `TERM=dumb` | exit 0, `20 passed` |
| 9-case subset (scheme, tx_01, tx_06, tx_10, tx_11, tx_15_, tx_23), `TERM=dumb` | exit 101, the failure `tx_15` |
| 11-case subset (tx_25, tx_26, ui_16, ui_19, ui_32, version, vr_16), `TERM=dumb` | exit 101, the failure `tx_26` |
| `cargo test --test pty_smoke -- pf_01 tx_15_ctrl_g_edits`, 3 runs, `TERM=dumb` | exit 101 each, the failure `tx_15` each |
| `npm test` (vitest, whole suite) | exit 0, `Test Files 103 passed (103)`, `Tests 1959 passed (1959)`, 282.27s |
| pty probe of `target/debug/bots-ui`, 3 `TERM` values | first frame under 0.1s each, `?1049h` and `?2004h` present, `?1006h` absent under `TERM=dumb` and present otherwise, no colour query in any |
| `tsx` probe of `readDefinition` (ENOENT and EISDIR) | `definition-missing`/`ENOENT` and `definition-unreadable`/`EISDIR` |
| `ps` sample every 150ms through a failing `pty_smoke` run | 400 samples, no `T` state, so no stopped child |
| `quality-gate.cjs --explain` on the 6 reviewed files | exit 2 by contract, surfaces `SKILLED`, one override row, no refused row |
| `check-review-final-line.js` and `check-review-findings.js` on this report | both `OK`, exit 0 each |

## Observations

These were checked and are sound. They are recorded because the brief asked for
them, and because each is a place a later reader would otherwise re-derive.

- Quarantine cleanup in `finishRequest` has a test that fails without the fix.
  `tests/answer.vitest.ts:294` quarantines the entry, `:298` asserts the quarantine
  folder is empty after `finishRequest`, and `:306` deletes the done file to prove
  that retention pruning cannot resurrect the request. The folder holds two entries
  before the fix and none after, so the assertion is load-bearing.
- The `jobEnv` state-root pin has a test that fails without the fix.
  `tests/installer.vitest.ts:1116` covers a shell that pins the root before any
  install exists, asserts `userStateRoot(defaultRepoConfig(), verbs)` equals the pin,
  asserts it equals what the same shell resolves, then installs and reads the record
  back from the pinned root. Without the pin the fallback returns
  `XDG_STATE_HOME = dirname(pin)`, which does not resolve to `pin`.
- No skipped or focused test in either suite. `rg -n '\.(only|skip|todo|failing)\b'`
  over `tests/` returns nothing, and `rg -n '#\[ignore\]'` over `bots-tui/` returns
  nothing.
- No assertion-free test found. A brace-matching scan flagged 47 vitest cases and 24
  cargo cases, and every one resolved to a shared assertion helper (`expectRefusal`,
  `await contest(0)`, `assert_drawn`, `check(file, entries)`,
  `suspend_the_job_and_continue_it`), a table-driven wrapper, or a raw-string
  artefact that desynchronised the scanner.
- `tests/cron-translator.vitest.ts:73` compares a call against itself
  (`expect(translateCron(x)).toEqual(translateCron(x))`). It is the body of a test
  named `is deterministic`, so it is a real determinism check and not a tautology.
- `tests/cli-json-error.vitest.ts:78` asserts a reason is absent from
  `REFUSAL_CAUSES`, which reads like an assertion that can never fail. It is safe:
  the test reads the reason out of the prose line first, so the absence is about the
  value the CLI actually printed.
- The other four refusal-prose changes from cycle 4 all carry a test on the real
  path: `runner-unresolved` at `tests/installer.vitest.ts:1749`, `setup-waiting` at
  `tests/cli-setup.vitest.ts:143`, `channel-roster-missing` at
  `tests/cli-channel.vitest.ts:301`, and `definition-missing` at
  `tests/cli-run.vitest.ts:680`.
- `tests/golden.rs:528` `compare_or_write` panics when a golden file is missing and
  rewrites only under an explicit write flag, and `tests/golden.rs:509` records the
  text twice before comparing. That is the correct shape for a snapshot suite, so the
  usual auto-pass failure mode is not present.
- `tests/pty_smoke.rs:2418` `case_dir` names each folder with its own case name and
  the binary's pid, and all 39 call sites pass a distinct name, so there is no shared
  temp path inside the suite. No `#[ignore]` and no shared env var besides `TERM`
  above.

## Removal/Iteration Plan

Nothing to remove. Findings 1 and 2 are one-line harness changes, and findings 3, 4
and 5 are additions.

## Next Steps

1. Give `pf_01` its own session, then re-run the full `pty_smoke` binary six times
   with `TERM` unset and six with `TERM=dumb`. Both sets should be green before any
   red run is read as a regression.
2. Pin `TERM` in both spawn helpers, then confirm all three full-suite permutations
   (`TERM` unset, `dumb`, `xterm-256color`) reach the same pass set.
3. Add the `definition-unreadable` assertion beside `tests/definition.vitest.ts:132`.
4. Add the linked-worktree CLI refusal case beside `tests/cli-run.vitest.ts:680`.
5. Add the `finishRequest` quarantine case to `tests/request-queue.vitest.ts`.

Not checked: what inside `start_held_screen` suppresses the child's output when the screen keeps the harness's session. A stopped child and a slow first frame were both tested and dismissed, so the remaining step is in that function's reader, and settling it needs an edit to the test file this review is not allowed to make. Also unread: the vendored `tests/fixtures/channels` goldens and the `bots-tui/design` folder, neither of which the brief's three questions reach.

Review status: REQUESTED_CHANGES
