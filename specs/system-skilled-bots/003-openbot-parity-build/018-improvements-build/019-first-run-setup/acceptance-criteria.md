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
    last_updated_at: "2026-11-29T20:36:28Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-019-first-run-setup"
      parent_session_id: null
    completion_pct: 0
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
**Status:** Draft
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
| AC-001 | REQ-001 | Given a bot run marker, When `setup`, `setup --check`, `setup --remove` and `setup --bogus` run, Then all four are refused before any argument check | V-001 below prints `4` | Unmet | - |
| AC-002 | REQ-002 | Given no tty, When setup runs, Then every pending command prints and the exit is 4, with the repo and state root unchanged | `vt cli-setup.vitest.ts "FS-01 no tty"` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given `tsx` is unresolvable, When `setup --check` runs, Then it reports `missing deps` with both `npm ci` commands and never prints `Cannot find module` | `vt setup-bootstrap.vitest.ts FS-02` prints `1` | Unmet | - |
| AC-004 | REQ-004 | Given the dependency consent question, When the answer is yes, Then exactly the two `npm ci --prefix` calls run in order and any other answer runs none | `vt setup-bootstrap.vitest.ts "FS-02 consent"` prints `1` | Unmet | - |
| AC-005 | REQ-005 | Given a repo, When setup writes the config, Then a fresh repo gets a config that `parseRepoConfig` accepts, an existing key is kept and a linked worktree gains `skilledTree`. A repo whose origin resolves gets no `identity` key, a repo with no remote gets one, and any answer but `yes` writes no config | `vt first-run-setup.vitest.ts FS-03` prints `1` | Unmet | - |
| AC-006 | REQ-006 | Given the state root, When setup writes it, Then state folders are 0700 and `setup.json` is 0600, with a rerun after the config step writing nothing twice | `vt first-run-setup.vitest.ts "FS-03 modes"` prints `1` and `vt first-run-setup.vitest.ts "FS-03 resume"` prints `1` | Unmet | - |
| AC-007 | REQ-007 | Given a repo, When the first bot step runs, Then with no bot the chosen recipe lands and the checker passes while with a bot the step reads `done` by `found` and nothing is written. Any answer but `yes` writes no bot | `vt first-run-setup.vitest.ts FS-04` prints `1` | Unmet | - |
| AC-008 | REQ-008 | Given the drain job question, When the answer is yes, Then install then enable reach the launchd fake while a no sends nothing, and no bot run starts and no bot's schedule is enabled | `vt first-run-setup.vitest.ts FS-05` prints `1` | Unmet | - |
| AC-009 | REQ-009 | Given a bot whose trigger is `git-hook`, When the commit trigger step runs, Then the offer appears only there and no test ever sees a hook installer spawn, while a yes sets the key and prints `/doctor:git setup` | `vt first-run-setup.vitest.ts FS-06` prints `1` | Unmet | - |
| AC-010 | REQ-010 | Given the screen step, When the answer is yes, Then one cargo build spawns with `--release --locked`, a vendored tree reads `unavailable` and `bots ui` offers the build at a tty. Any answer but `yes` spawns no build. Inside a bot run `bots ui` offers nothing and exits 4 with `ui-not-built` | `vt first-run-setup.vitest.ts FS-07` prints `1`, and `vt cli-ui.vitest.ts FS-07` prints `1` | Unmet | - |
| AC-011 | REQ-011 | Given the channel questions, When telegram is answered yes, Then `setupChannel` is called once while a no records `skipped` | `vt first-run-setup.vitest.ts FS-08` prints `1` | Unmet | - |
| AC-012 | REQ-012 | Given a setup run, When `--check --json` runs, Then the document parses, lists every step and gives one `next`, while a full fake setup exits 0 with `next` null | `vt cli-setup.vitest.ts FS-09` prints `1` | Unmet | - |
| AC-013 | REQ-013 | Given the screen, When its first-run page renders, Then it names `bots setup` | `ct fs_09_` prints at least `1` | Unmet | - |
| AC-014 | REQ-014 | Given a completed setup, When `--remove` runs, Then it uninstalls the drain job, deletes unchanged files and keeps an edited `BOT.md` with a message, leaving the state root in place. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt first-run-setup.vitest.ts FS-10` prints `1` | Unmet | - |
| AC-015 | REQ-015 | Given the install checklist, When it is read, Then it has step 6 and its contract test passes | `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1` (prints nothing today), and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1` | Unmet | - |
| AC-016 | REQ-016 | Given the bots doctor route, When it runs, Then it runs the check leg and names the command | `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` (prints nothing today), and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` | Unmet | - |
| AC-017 | REQ-017 | Given the contracts, When they are read, Then they hold the verb and the scope | `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` and `rg -c 'first-run' $P/contracts/records.md` each print at least `1` | Unmet | - |
| AC-018 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line | Unmet | - |
| AC-019 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 | Unmet | - |
| AC-020 | Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Unmet | - |
| AC-021 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `4` | Unmet | - |
| AC-022 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-023 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-024 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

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

**Closeable:** No

Nothing is built yet, so every `Unmet` row waits on the build.
<!-- /ANCHOR:closure -->
