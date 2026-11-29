---
title: "Tasks: Phase 17: user-and-install-guides"
description: "Task Format: T### [P?] Description (file path). Verify: the command prints the expected output"
trigger_phrases:
  - "user and install guides tasks"
  - "skilled bots guides tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 17: user-and-install-guides

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: the command prints the expected output`

Every command runs from the repository root. Export the four variables once: `P=specs/system-skilled-bots/003-openbot-parity-build; F=$P/017-user-and-install-guides; E=$F/evidence; SK=.skilled/skills/system-skilled-bots`. `P` is the parent packet, `F` this phase, `E` its evidence folder and `SK` the skill root.

Every bots command in a task runs as `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY`, and `bots` means `node .skilled/bin/bots.cjs`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Confirm 015 and 016 have merged, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. Verify: `node -e "const s=require('./$P/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`, and `ls $P/016-improvement-research/003-synthesis-and-peer-review/research/research.md` exits 0. If either fails, stop.
- [ ] T002 [P] Capture the surface as merged (`$F/scratch/surface.md`): the full `bots --help` text, every refusal name in `bots.cjs` and `runtime/lib/*.ts`, the key table of the crate `README.md`, and `git diff --stat a332282c0c5 HEAD -- .skilled/bin/bots.cjs $SK/runtime/lib .skilled/crates/bots-tui/src`. Verify: `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1`.
- [ ] T003 [P] Settle the plan's inferred items (`$F/scratch/confirmed.md`), one row each with a `file:line`: the smallest set of `npm ci` roots, schedules being macOS only, the Slack suffix, who drains a chat-started request on each of the four transports (one row covers who drains on all four transports), no multi-bot workflow key, no HTTP trigger, and where the post-commit hook is installed. Verify: `rg -c '^\| [^|]+ \| (confirmed|changed) \| [^|]+:[0-9]+' $F/scratch/confirmed.md` prints `7`.
- [ ] T004 [P] Read 016's `research.md` and list each opportunity that names operator friction in the CLI, the screen, a channel or routines (`$F/scratch/research-notes.md`), with the guide section that should explain it. Verify: `rg -c '^\| (IO|WF)-[0-9]{2} \|' $F/scratch/research-notes.md` prints at least `1`, or the file holds the line `No opportunity touches the guides.`
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T005 Write the harness (`$F/scratch/world.sh`), copied from the playbook's cron scenario: `W="$(cd "$(mktemp -d)" && pwd -P)"`, a `bots/config.json` with `{"identity": "local/bots-guide", "stateRoot": "$W/state"}`, and the `pbots`, `sbots` and `records` helpers with `HOME="$W/acct"` and the stub executor first on `PATH`. Verify: `bash -n $F/scratch/world.sh` exits 0, and `rg -c 'mktemp -d' $F/scratch/world.sh` prints at least `1`.
- [ ] T006 Run the install examples in a scratch clone (`git clone --branch system-skilled-bots . "$W/clone"`), one transcript per example under `$E/transcripts/`. Verify: `ls $E/transcripts/install-*.txt` lists at least 9 files.
- [ ] T007 Run the sections 2 to 5 and 9 examples (`$E/transcripts/user-*.txt`). Verify: `rg -l 'exit=' $E/transcripts/user-*.txt` lists at least 17 files.
- [ ] T008 Run the five recipes, including the real install in recipe 1 and its uninstall (`$E/transcripts/recipe-*.txt`). Verify: `rg -c 'bots: removed ' $E/transcripts/recipe-1.txt` prints at least `1`.
- [ ] T009 Run the screen examples and `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` (`$E/transcripts/screen-*.txt`). Verify: `rg -c 'ui-not-built' $E/transcripts/screen-refusal.txt` prints `1`, and the cargo transcript ends with `test result: ok`.
- [ ] T010 Run the channel host-side verbs, the terminal transport and the failed send (`$E/transcripts/channel-*.txt`). Verify: `rg -c 'recorded for item' $E/transcripts/channel-terminal.txt` prints `1`, and `rg -c 'is unknown: the send may have landed' $E/transcripts/channel-failed-send.txt` prints `1`.

Each transcript starts with the command as typed and ends with `exit=<n>`.

Every guide brief names its section rows from `plan.md` section 3, the source files to read, the transcripts to paste from and `$F/scratch/surface.md`.

- [ ] T011 [P] Write `INSTALL-GUIDE.md` brief 1: frontmatter, intro, sections 0 to 2 (`$SK/INSTALL-GUIDE.md`). Verify: `rg -c '^## [0-2]\. ' $SK/INSTALL-GUIDE.md` prints `3`.
- [ ] T012 Write `INSTALL-GUIDE.md` brief 2: sections 3 and 4 (`$SK/INSTALL-GUIDE.md`). Verify: `rg -c '^## [3-4]\. ' $SK/INSTALL-GUIDE.md` prints `2`.
- [ ] T013 Write `INSTALL-GUIDE.md` brief 3: sections 5 to 9 (`$SK/INSTALL-GUIDE.md`). Verify: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/INSTALL-GUIDE.md --type install_guide` exits 0, and `rg -c '^## [0-9]\. ' $SK/INSTALL-GUIDE.md` prints `10`.
- [ ] T014 [P] Write `USER-GUIDE.md` brief 1: frontmatter, sections 1 to 3 (`$SK/USER-GUIDE.md`). Verify: `rg -c '^## [1-3]\. ' $SK/USER-GUIDE.md` prints `3`.
- [ ] T015 Write `USER-GUIDE.md` brief 2: sections 4 and 5 (`$SK/USER-GUIDE.md`). If the merged code's detail text for U-11 still says `this phase`, the guide names the refusal `grant-scope-unsupported` and prints no detail text. Otherwise it copies the line. Verify: `rg -c '^## [4-5]\. ' $SK/USER-GUIDE.md` prints `2`.
- [ ] T016 Write `USER-GUIDE.md` brief 3: section 6 (`$SK/USER-GUIDE.md`). Verify: `rg -c '^## 6\. THE TERMINAL APP$' $SK/USER-GUIDE.md` prints `1`.
- [ ] T017 Write `USER-GUIDE.md` brief 4: section 7 (`$SK/USER-GUIDE.md`). Verify: `rg -c '^## 7\. MESSAGING CLIENTS$' $SK/USER-GUIDE.md` prints `1`.
- [ ] T018 Write `USER-GUIDE.md` brief 5: sections 8 to 12 (`$SK/USER-GUIDE.md`). Verify: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/USER-GUIDE.md --type readme` exits 0, and `rg -c '^## [0-9]+\. ' $SK/USER-GUIDE.md` prints `12`.
- [ ] T019 `$SK/README.md`: add two rows to the section 3 NAVIGATION table, after the `assets/bot-template.txt` row:

  ```markdown
  | [`INSTALL-GUIDE.md`](./INSTALL-GUIDE.md) | The install steps, each with its check | Set the runtime up on a new machine |
  | [`USER-GUIDE.md`](./USER-GUIDE.md) | Task-led help for the CLI, the terminal app, the messaging clients and bot workflows | Learn how to use the bots day to day |
  ```

  Verify: `rg -c -e 'INSTALL-GUIDE\.md' -e 'USER-GUIDE\.md' $SK/README.md` prints `2`.
- [ ] T020 `$SK/SKILL.md`: add two bullets to section 5 REFERENCES, after the `README.md` bullet:

  ```markdown
  - [`INSTALL-GUIDE.md`](INSTALL-GUIDE.md): the install steps and their checks.
  - [`USER-GUIDE.md`](USER-GUIDE.md): how to use the CLI, the terminal app, the messaging clients and bot workflows.
  ```

  Verify: `rg -c -e 'INSTALL-GUIDE\.md' -e 'USER-GUIDE\.md' $SK/SKILL.md` prints `2`.

The commit gate raises the `README.md` version itself. `SKILL.md` keeps `1.0.0.0`, because its version is the changelog anchor and the gate never touches it.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T021 Write `$E/example-runs.md` with one table. Block ids are assigned in order of appearance: `I-01` is the first `bash` fence of the install guide and `U-01` the first of the user guide. A block whose text differs from its transcript's command is run again first. Verify: V-007 in `acceptance-criteria.md` prints `0 true true`.

  ```markdown
  | Block | Section | State | Exit | Transcript | First line printed, or the reason it was not run |
  |-------|---------|-------|------|------------|--------------------------------------------------|
  | I-03 | INSTALLATION | ran | 0 | transcripts/install-help.txt | usage: bots <verb> [id] [--repo <path>] [--skilled-tree <path>] |
  | U-22 | MESSAGING CLIENTS | not-run | - | - | needs a provider account |
  ```
- [ ] T022 Fable medium, one pass per guide. Read every claim against the code and run the judgment pass of the Human Voice Rules. Write `$E/claim-review.md` (`| Guide | Claims checked | Wrong | Model | Effort |`) and `$E/voice.md` (`| Guide | Lines | Hard blockers | Deductions | Verdict |`), plus one finding line per wrong claim with its `file:line`. Verify: `ls $E/claim-review.md $E/voice.md` exits 0.
- [ ] T023 Fix every finding, one worker per guide (`$SK/INSTALL-GUIDE.md`, `$SK/USER-GUIDE.md`). Run a changed block again. Then repeat T021's table and T022's pass, until `Wrong` reads `0` and the verdict reads `publish`. Verify: AC-006's and AC-012's checks in `acceptance-criteria.md`.
- [ ] T024 Commit the unit's work in the worktree first, so `git ls-files --error-unmatch $SK/INSTALL-GUIDE.md` exits 0 and AC-013's `git diff --name-only "$B" HEAD` sees the change. Run the gates, mark each acceptance row, write `implementation-summary.md` and keep the `Base:` line T001 wrote, set the parent map's 017 status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

A wave is one dispatch round. No two workers in a wave write the same file, so a wave's worker count is the number of disjoint files its tasks write.

| Wave | Tasks | Executor | Workers | What sets the count |
|------|-------|----------|---------|---------------------|
| W1 | T001 to T004 | T001 the orchestrator, the rest `cli-mistral-vibe` | 3 | Three scratch notes, three files |
| W2 | T005 to T010 | `cli-mistral-vibe` | 1 | Runs share launchd and one stub receipt folder, so they are serial |
| W3 | T011 to T013, T014 to T018 | `cli-mistral-vibe` | 2 | Two files: one worker per guide, each with sequential section briefs |
| W4 | T019, T020 | `cli-mistral-vibe` | 2 | `README.md` and `SKILL.md` |
| W5 | T021, T022 | T021 `cli-mistral-vibe`, T022 Fable medium, native single pass | 1 | One evidence table, then the read-only review |
| W6 | T023 | `cli-mistral-vibe` | 2 | One fix worker per guide |
| W7 | T024 | The orchestrator | 1 | Gates and the close |

The primary executor is `cli-mistral-vibe` on `deepseek-flash`, and a wave that runs out of usage falls back down the parent spec's ladder with its task ids, files and verify unchanged. T022 is the one native pass: Fable medium, read-only, by the standing order in decision Q034.

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] Both guides exist at the skill root and every acceptance row reads `Met` or `Waived`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
- **Parent decision**: Q037 in `../decision-record.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] T001 printed `0 0` and its `ls` exited 0 before any build wave started
- [ ] CHK-002 [P0] T003 settled all seven inferred items, each with a `file:line`
- [ ] CHK-003 [P1] T002's `scratch/surface.md` holds the full `bots --help` text
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] The phase changes no runtime, CLI, crate, playbook, catalog, router or registry file: AC-013's diff check prints `0`
- [ ] CHK-011 [P0] Every refusal name and `--flag` in the guides exists in the code: V-005's third number is `0`
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] Every row in `acceptance-criteria.md` reads `Met` or `Waived`
- [ ] CHK-021 [P0] V-007 prints `0 true true`
- [ ] CHK-022 [P0] V-008 prints `clean` and no `loaded` or `file` line
- [ ] CHK-023 [P1] `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` ends with `test result: ok`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this phase fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No transcript names the real state root or `--store keychain`: AC-008's `rg` prints `0` for every file
- [ ] CHK-031 [P1] No guide or evidence file holds a key or a token: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md $E` prints nothing
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P0] Neither guide holds a spec id, a `specs/` path or phase talk: AC-004 prints `0` for each file
- [ ] CHK-041 [P1] `evidence/claim-review.md` reads `0` wrong and `evidence/voice.md` reads `publish` for both guides
- [ ] CHK-042 [P1] `README.md` and `SKILL.md` each link both guides
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] The guides sit at the skill root, outside every mode's `references/`, and `leaf-manifest.json` is unchanged
- [ ] CHK-051 [P1] `scratch/` holds only working notes and the harness, and no guide links into it
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 9 | [ ]/9 |
| P1 Items | 7 | [ ]/7 |
| P2 Items | 0 | [ ]/0 |

**Verification Date**: 2026-11-29
<!-- /ANCHOR:summary -->

---
