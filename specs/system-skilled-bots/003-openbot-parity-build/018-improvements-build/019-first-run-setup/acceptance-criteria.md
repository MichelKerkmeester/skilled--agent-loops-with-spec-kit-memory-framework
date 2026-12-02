---
title: "Acceptance Criteria: Phase 19: first-run-setup"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "first run setup acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
    last_updated_at: "2026-12-02T12:00:00Z"
    last_updated_by: "018-019-orchestrator"
    recent_action: "Marked every criterion Met with the evidence observed at the close"
    next_safe_action: "Merge the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-019-first-run-setup"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 19: first-run-setup

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup`
**Level:** 3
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
F=$N/019-first-run-setup
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a bot run marker, When `setup`, `setup --check`, `setup --remove` and `setup --bogus` run, Then all four are refused before any argument check | V-001 below prints `4` Observed at the close: prints `4`, `.skilled/bin/bots.cjs:1826` | Met | - |
| AC-002 | REQ-002 | Given no tty, When setup runs, Then every pending command prints and the exit is 4, with the repo and state root unchanged | `vt cli-setup.vitest.ts "FS-01 no tty"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:142` | Met | - |
| AC-003 | REQ-003 | Given `tsx` is unresolvable, When `setup --check` runs, Then it reports `missing deps` with both `npm ci` commands and never prints `Cannot find module` | `vt setup-bootstrap.vitest.ts FS-02` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/setup-bootstrap.vitest.ts:183` | Met | - |
| AC-004 | REQ-004 | Given the dependency consent question, When the answer is yes, Then exactly the two `npm ci --prefix` calls run in order and any other answer runs none | `vt setup-bootstrap.vitest.ts "FS-02 consent"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/setup-bootstrap.vitest.ts:400` | Met | - |
| AC-005 | REQ-005 | Given a repo, When setup writes the config, Then a fresh repo gets a config that `parseRepoConfig` accepts, an existing key is kept and a linked worktree gains `skilledTree`. A repo whose origin resolves gets no `identity` key, a repo with no remote gets one, and any answer but `yes` writes no config | `vt first-run-setup.vitest.ts FS-03` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:196` | Met | - |
| AC-006 | REQ-006 | Given the state root, When setup writes it, Then state folders are 0700 and `setup.json` is 0600, with a rerun after the config step writing nothing twice | `vt first-run-setup.vitest.ts "FS-03 modes"` prints `1` and `vt first-run-setup.vitest.ts "FS-03 resume"` prints `1` Observed at the close: each prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:330` and `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:345` | Met | - |
| AC-007 | REQ-007 | Given a repo, When the first bot step runs, Then with no bot the chosen recipe lands and the checker passes while with a bot the step reads `done` by `found` and nothing is written. Any answer but `yes` writes no bot | `vt first-run-setup.vitest.ts FS-04` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:369` | Met | - |
| AC-008 | REQ-008 | Given the drain job question, When the answer is yes, Then install then enable reach the launchd fake while a no sends nothing, and no bot run starts and no bot's schedule is enabled | `vt first-run-setup.vitest.ts FS-05` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:578` | Met | - |
| AC-009 | REQ-009 | Given a bot whose trigger is `git-hook`, When the commit trigger step runs, Then the offer appears only there and no test ever sees a hook installer spawn, while a yes sets the key and prints `/doctor:git setup` | `vt first-run-setup.vitest.ts FS-06` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:776` | Met | - |
| AC-010 | REQ-010 | Given the screen step, When the answer is yes, Then one cargo build spawns with `--release --locked`, a vendored tree reads `unavailable` and `bots ui` offers the build at a tty. Any answer but `yes` spawns no build. Inside a bot run `bots ui` offers nothing and exits 4 with `ui-not-built` | `vt first-run-setup.vitest.ts FS-07` prints `1`, and `vt cli-ui.vitest.ts FS-07` prints `1` Observed at the close: each prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:854` and `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:283` | Met | - |
| AC-011 | REQ-011 | Given the channel questions, When telegram is answered yes, Then `setupChannel` is called once while a no records `skipped` | `vt first-run-setup.vitest.ts FS-08` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1185` | Met | - |
| AC-012 | REQ-012 | Given a setup run, When `--check --json` runs, Then the document parses, lists every step and gives one `next`, while a full fake setup exits 0 with `next` null | `vt cli-setup.vitest.ts FS-09` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:266` | Met | - |
| AC-013 | REQ-013 | Given the screen, When its first-run page renders, Then it names `bots setup` | `ct fs_09_` prints at least `1` Observed at the close: prints `1`, `.skilled/crates/bots-tui/tests/panes/first_run.rs:49` | Met | - |
| AC-014 | REQ-014 | Given a completed setup, When `--remove` runs, Then it uninstalls the drain job, deletes unchanged files and keeps an edited `BOT.md` with a message, leaving the state root in place. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt first-run-setup.vitest.ts FS-10` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1339` | Met | - |
| AC-015 | REQ-015 | Given the install checklist, When it is read, Then it has step 6 and its contract test passes | `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1` (prints nothing today), and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1` Observed at the close: prints `1`, exit 0 and `1`, `.skilled/commands/doctor/assets/doctor-install-presentation.txt:127` and `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:618` | Met | - |
| AC-016 | REQ-016 | Given the bots doctor route, When it runs, Then it runs the check leg and names the command | `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` (prints nothing today), and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` Observed at the close: prints `1` and `3`, `.skilled/commands/doctor/_routes.yaml:728` and `.skilled/commands/doctor/assets/doctor-bots-presentation.txt:66` | Met | - |
| AC-017 | REQ-017 | Given the contracts, When they are read, Then they hold the verb and the scope | `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` and `rg -c 'first-run' $P/contracts/records.md` each print at least `1` Observed at the close: prints `3` and `3`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md:44` and `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:727` | Met | - |
| AC-018 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: prints `1` and no `no test for` line, with 127 tests passing, `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts:142` | Met | - |
| AC-019 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: exit 0, 71 files and 1573 tests on `d3da5446e3d` | Met | - |
| AC-020 | Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 Observed at the close: exit 0 each, 10 suites and 467 tests | Met | - |
| AC-021 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `4` Observed at the close: prints `4`, `.skilled/bin/bots.cjs:1826` | Met | - |
| AC-022 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: exit 0, `PASS` with `scenarios=58` and `violations=0`, `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:20` | Met | - |
| AC-023 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: the round two row reads pass and no row reads fail, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup/evidence/review.md:27` | Met | - |
| AC-024 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and nothing, `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup/spec.md:52` | Met | - |

Every check above was run at the close, except the full runtime suite, whose last locked run is on `d3da5446e3d` with no code change after it. The regression gates, the full runtime suite, the type check, the crate gate, the playbook validator and the child bar loops passed with it.

**V-001.** The four setup shapes are refused inside a bot run, and the count must print `4`.

```bash
bash -c 'for v in setup "setup --check" "setup --remove" "setup --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S1.** Every row has a named test, the filtered vitest run passes and the crate test passes, and the count must print `1`.

```bash
rows_tested FS-01 FS-02 FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-09 FS-10 FS-11; (cd $RT && NO_COLOR=1 npx vitest run -t "^(FS-01|FS-02|FS-03|FS-04|FS-05|FS-06|FS-07|FS-08|FS-09|FS-10|FS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); ct fs_09_
```

**V-S4.** The four write verbs are refused inside a bot run, and the count must print `4`.

```bash
bash -c 'for v in "run x" drain setup "setup --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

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
