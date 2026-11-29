---
title: "Implementation Summary"
description: "The two alignment runs this phase made over the bots docs, the fix passes between them, what the last run of each command still reports and what passes to 015."
trigger_phrases:
  - "skilled and doc alignment implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment"
    last_updated_at: "2026-11-29T07:00:00Z"
    last_updated_by: "unit-014-orchestrator"
    recent_action: "Closed the clean criterion by waiver Q033"
    next_safe_action: "Hand evidence and rebuttals to 015"
    blockers: []
    key_files:
      - "scratch/rebuttals.md"
      - "scratch/review-intake.md"
      - "evidence/skilled-alignment/report.md"
      - "evidence/doc-alignment/report.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "unit-014-skilled-and-doc-alignment"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 014-skilled-and-doc-alignment |
| **Completed** | 2026-11-29, by waiver. The clean criterion is waived per Q033 in the parent `decision-record.md`, after five pairs of runs and the Fable medium verify B-014 |
| **Level** | 2 |
| **Base commit** | `2500a887047609ce88afd215f8043aaf16637e56`, the worktree cut after 013 merged |
| **Skilled scope base** | `b04f9f9718e`, the commit before the parity build's first phase |
| **Interpreters** | `node` v26.13.0, `python3` 3.9.6 and `cargo` 1.92.0, all on PATH |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

This phase ran `/local-skilled-alignment` and `/local-doc-alignment` over the bots docs four times each, fixed the docs between the runs and settled the last run of each command. The docs now say what the runtime does far more often than they did, and the last run of each command still lists findings, so the packet is held on its clean criterion.

### The two report roots

- Skilled runs: `~/.local/state/local-skilled-alignment/system-skilled-bots/<UTC timestamp>/`
- Doc runs: `~/.local/state/local-doc-alignment/system-skilled-bots/<UTC timestamp>/`

The clean criterion is the report line `- Open findings: 0 (0 handed off, 0 rebutted)`, read by the prefix `^- Open findings: 0`. A fix made after a run does not lower that run's open count. Only a `handed_off` or `rebutted` disposition does.

### The runs

| Command | Folder | Findings | Report line |
|---------|--------|----------|-------------|
| local-skilled-alignment | `20261128T204228Z` | 52 | `- Open findings: 52 (0 handed off, 0 rebutted)` |
| local-skilled-alignment | `20261128T213228Z` | 35 | `- Open findings: 35 (0 handed off, 0 rebutted)` |
| local-skilled-alignment | `20261128T230344Z` | 28 | `- Open findings: 28 (0 handed off, 0 rebutted)` |
| local-skilled-alignment | `20261128T234011Z` | 28 | `- Open findings: 18 (7 handed off, 3 rebutted)` |
| local-skilled-alignment recheck | `20261129T004316Z` | - | resolved 5, still_open 0, new 0, needs_review 13, disposed 10 |
| local-skilled-alignment | `20261129T020827Z` | 37 | `- Open findings: 12 (18 handed off, 7 rebutted)` |
| local-skilled-alignment recheck | `20261129T064759Z` | - | resolved 2, still_open 0, new 0, needs_review 10, disposed 25 |
| local-doc-alignment | `20261128T204202Z` | 42 | `- Open findings: 42 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T213228Z` | 26 | `- Open findings: 26 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T230344Z` | 9 | `- Open findings: 9 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T234011Z` | 14 | `- Open findings: 7 (6 handed off, 1 rebutted)` |
| local-doc-alignment | `20261129T020827Z` | 9 | `- Open findings: 5 (4 handed off, 0 rebutted)` |

Every run used the `vibe-deepseek` lanes. The skilled scope is `.skilled --kind path --base b04f9f9718e --full-diff` and the doc scope is the `system-skilled-bots` topic. The first run of each command is the one before any fix, and the fifth is the last. The fifth pair was made because a `new` bucket above 0 reopens the fix pass.

Of the 18 findings the fifth runs left open, 17 were fixed in the docs after those runs and D-02 is handed to 015, because a bot id between the keyword words needs advisor scorer code. The recheck reads the 2 literal fixes as resolved and the 10 judgment ones as needing a reviewer, and the package checks below pass on the fixed tree. Four of the run 5 probes that failed now route to their mode. The three show and list probes that still route nowhere are handed to 015, because the advisor scorer floors a prompt that opens with `show` or `list` unless it names the skill.

### The re-measured help and verb counts

| Measure | Command | Value |
|---------|---------|-------|
| Help lines | `node .skilled/bin/bots.cjs --help \| wc -l` | 105 at setup |
| VERB_SPECS line | `rg -n '^const VERB_SPECS' .skilled/bin/bots.cjs` | 158 at setup |
| Distinct help verbs | `node .skilled/bin/bots.cjs --help \| rg -o '^  [a-z]+' \| sort -u \| wc -l` | 19 at setup and 19 now |
| VERB_SPECS keys | the VERB_SPECS key count one-liner | 19 at setup and 19 now |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/assets/local-doc-alignment/topics.json` | Modified | The `system-skilled-bots` topic with three code roots and three checks. The file is an ignored operator-local asset, so the entry lives outside the commit |
| `.skilled/skills/system-skilled-bots/` docs | Modified | The hub and mode docs, references, feature catalog, playbook, routing vocabulary and derived routing files, fixed against the runtime |
| `.skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md` | Created | The product-voice reference that replaces the five crate design docs |
| `.skilled/skills/system-skilled-bots/feature-catalog/` | Modified | Nine new entries for the parity features plus fixes to the existing ones |
| `.skilled/crates/bots-tui/design/` | Modified | Five design docs removed, a README added, the two frame fixtures kept |
| `.skilled/crates/bots-tui/src/`, `src/view/`, `tests/` and its `answer_flow/`, `chat/`, `common/`, `fixtures/`, `fixtures/payloads/` and `panes/` folders | Created | A code-folder `README.md` in each, and link lines in `.skilled/crates/bots-tui/README.md` and `.skilled/crates/README.md` |
| `.skilled/skills/system-skilled-bots/runtime/lib/*.ts`, `runtime/tests/**/*.ts` and `runtime/vitest.config.ts` | Modified | 73 files: the header box on line 1, numbered dividers in `secret-matcher.ts`, TSDoc on every export and comments under the Skilled commenting rules, with no code change |
| `.skilled/bin/bots.cjs` | Modified | The header box after the shebang and `'use strict'`, fourteen numbered section dividers and JSDoc on `parseArgs` and `runChannelVerb`, with no code change |
| `runtime/tests/fixtures/osascript-stub.sh` and `runtime/tests/fixtures/naming-stub/record-calls.sh` | Modified | The canonical bash shebang and `set -euo pipefail` |
| `.github/workflows/bots-runtime.yml` | Modified | The design guard diffs only the two frame fixtures |
| `.skilled/commands/bots/` and `.skilled/commands/README.txt` | Modified | The four bots commands name every verb their mode runs |
| `.skilled/bin/bots.cjs` | Modified | Two USAGE help lines, no code |
| `.env.example` and `system-spec-kit/runtime/ENV-REFERENCE.md` | Modified | `NO_COLOR` and `BOTS_UI_BIN` are listed |
| `contracts/refusals.md`, `contracts/records.md` and two contract goldens | Modified | The review-store rows routed here that a later phase reads |
| `scratch/rebuttals.md` | Created | One heading per finding the last runs settled by disposition |
| `scratch/review-intake.md` | Created | One line per review-store row routed to this phase |
| `evidence/` | Modified | The last run of each command, copied |

### Follow-up: a code README in every crate folder

The operator found that the crate's code folders had no README: only the crates root, `bots-tui/` and `bots-tui/design/` carried one. Nine folders now carry a code-folder README written through `/create:readme` from the code they describe, one Vibe `deepseek-flash` worker per README (REQ-012, T032, CHK-058, AC-012). `bots-tui/README.md` links all nine and `.skilled/crates/README.md` links the `src/` and `tests/` ones. The payloads README says that CI diffs `status.json`, `activity.json`, `inbox.json` and `routines.json` against the screen's payload contract samples and that the other nine samples are owned in the crate, because only those four have a source. Every reader opens a payload by name, so the README beside the JSON files changes no test.

### Follow-up: the runtime TypeScript and the CLI follow the Skilled code style

The operator found that the code did not follow sk-code's Skilled comment style and structure, and chose to give the runtime TypeScript and `bots.cjs` the same pass as the crate before the deep review (REQ-013, T033, CHK-059, AC-013). One Vibe `deepseek-flash` worker took each file, 117 at once after one pilot, and six briefs ran one after another on `bots.cjs`. Every write went to a worker.

- **Header box.** 35 of the 115 runtime `.ts` files did not open on the `MODULE:` box: 30 had none and 5 carried a lead line above it. All 115 now open on the box at line 1, with the file's own lead comment under it. `bots.cjs` keeps its shebang and `'use strict'` first and then takes the box, as this follow-up's task directs. The JavaScript style guide puts `'use strict'` after the box, so this order is a recorded deviation from the guide.
- **Sections.** `secret-matcher.ts` takes four numbered dividers, and its change note now says the dividers were added. `bots.cjs` takes fourteen 77-character dividers from the JavaScript guide, placed above existing code and never moving it. The domain section names in the other library files stay, because the checker accepts any numbered capitals name and the local model file uses them. Test files carry the box only, because the checker exempts them from sections.
- **Comments.** Comments keep their reason, a restating comment goes, end-of-line comments moved above their code and 135 TSDoc or JSDoc blocks were added or converted on exported items. The two `in this phase` sentences in `approval-ladder.ts` and the one in `cli-run.vitest.ts` now state the durable reason.
- **Order.** Three import statements moved, and nothing else: a type-only import in `lib/dispatch.ts` and `tests/channel-transports.vitest.ts`, and the second import block of `tests/secrets.vitest.ts` joined the top block in its own order, so module evaluation order is unchanged.
- **Proof.** A token check built on the TypeScript parser strips comments and whitespace at the base and at the head. It read 71 files `identical stripped` and the three above `same statements, order moved`. The 48 captured help and usage-error outputs of `bots.cjs` are byte-identical.

<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Every committed write went to a Vibe `deepseek-flash` worker through `vibe-worker.sh`, one finding cluster per file, as many at once as the files allowed. The orchestrator ran every verify, every gate and both commands' scripts.

The loop ran five times. Each fix pass closed most of the last run's findings, and each fresh run read the fixed docs with new lanes and found new items at the margin. The skilled counts went 52, 35, 28, 28 and 37 and the doc counts went 42, 26, 9, 14 and 9, so the fifth run of each command was settled by disposition and then fixed.

Twenty-nine findings of the two fifth runs are settled in `scratch/rebuttals.md`: 22 `handed_off` to 015 and 7 `rebutted`. The handed-off ones are code, the gated `runtime/lib/README.md`, the crate frame fixture that must stay equal to its spec-folder source, the advisor scorer, four playbook coverage gaps that 015 records as follow-ups because the corpus is fixed at 58 scenarios, and the trigger-index rebuild the top orchestrator runs after the merge. Of the 46 findings, 17 are fixed, 22 are handed off and 7 are rebutted.

These findings from earlier runs were handed to 015 and not raised again by the last runs:

| Finding | File | Why it is 015's |
|---------|------|-----------------|
| Skilled run 1 A2 | `.skilled/bin/bots.cjs:1` | 19 scope code files carry no module header |
| Skilled run 1 A5 | `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:644` | A Slack label limit restates a channel-queue constant |
| Skilled run 1 A6 | `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:46` | An import from runner.js of a helper state-root.ts owns |
| Skilled run 1 A7 | `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:200` | A budget key check walks the prototype chain |
| Skilled run 1 D-10 and run 2 D-07 | `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json:1` | The gold corpus has no case for a parity verb |
| Skilled run 2 C-2 and run 3 C-4 | `.skilled/skills/system-skilled-bots/runtime/lib/README.md:80` | Two code spans name state paths |
| Doc run 2 L4-9 | `.skilled/skills/system-skilled-bots/runtime/lib/README.md:108` | The side-effects row says only installer.ts calls launchctl |
| Skilled run 3 A-1 | `.skilled/skills/system-skilled-bots/runtime/lib/contract.ts:15` | Three read verbs print the literal 1 instead of the contract constant |
| Skilled run 3 A-2 | `.skilled/skills/system-skilled-bots/runtime/tests/approval-ladder.vitest.ts:1` | Seven test files carry no module header |
| Skilled run 3 X-1 | `.skilled/crates/bots-tui/src/lib.rs:1` | No crate file opens with the Rust module header |
| Skilled run 3 X-2 | `.github/workflows/bots-runtime.yml:74` | The design path filters sit only under push |
| Skilled run 4 F1 and F2 | `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:9` and `:32` | Phase labels in code comments |
| Skilled run 4 F3 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts:759` | A phase label in a test comment |
| Skilled run 4 F4 | `.skilled/bin/bots.cjs:253` | The grant-scope refusal message carries a phase label that three tests pin |
| Skilled run 4 F5 | `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:720` | The REPLIES doc comment omits YES |
| Skilled run 4 F6 | `.skilled/bin/bots.cjs:1627` | The echo-off prompt stores a Ctrl-C or Ctrl-D byte typed after other characters |
| Doc run 4 L1-3 | `.skilled/crates/bots-tui/design/chat-mockups.md:15` | The fixture must stay byte-equal to its spec-folder source |

The gate is `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment --strict`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The clean criterion matches a prefix and not the whole line | The report line ends in two parenthesised counts, so a `$`-anchored pattern never matches it |
| The skilled scope is a path scope over `.skilled` from `b04f9f9718e` | The default first-parent scope gave 6 files because the phases landed as merges, and the path scope gives the whole parity change set |
| The critic runs on the `vibe-deepseek` preset through a scratch copy of `executors.json` | The shared config names a native critic, which this orchestrator cannot dispatch. The doc command has no `--config` flag, so its critic used the same scratch copy through `run-lanes.cjs` |
| The loop stopped at the fifth pair of runs | The coordinator reopened the loop once, because a `new` bucket above 0 reopens the fix pass, and ruled out a sixth pair |
| A finding fixed after the last run is not dispositioned | `handed_off` and `rebutted` are the only two statuses, and calling a fixed finding rebutted would be false in the record 015 trusts |
| The approval ladder gets no notice entry | The approval phase decided that rung names written from OpenBot's docs lift no file, so the section a worker added was removed |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `node -e "...topics['system-skilled-bots']..."` | `3 3` |
| Distinct help verbs against VERB_SPECS keys | `19` and `19` |
| `validate_skill_package.py .skilled/skills/system-skilled-bots` | exit 0 |
| `validate_catalog_package.py` | exit 0 |
| `validate-playbook-package.cjs --package system-skilled-bots` | `PASS` with `scenarios=58` and `violations=0 warnings=0` |
| `rg -n '^- Open findings' evidence/*/report.md` | `12 (18 handed off, 7 rebutted)` and `5 (4 handed off, 0 rebutted)`, so neither reads zero and the criterion is waived per Q033 |
| Newest skilled `recheck.md` | `still_open 0` and `new 0` |
| `cd .skilled/skills/system-skilled-bots/runtime && npm test` | 57 files, 800 passed |
| `npm run typecheck` | exit 0 |
| `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` | 148, 24, 41, 8, 2, 51 with 1 ignored, 1 and 17 passed |
| `post-commit-leg.test.sh` | 30 passed |
| The two design guard diffs run by hand | both exit 0 |
| Follow-up: every crate folder holds a README, and the nine new ones validate | the folder loop printed nothing, `validate_document.py --no-exclude` printed `VALID` on all nine, `check_readme_references.py` and `check_derived_readme_counts.py` each printed `SUMMARY files=9 pass=9 fail=0`, the product-voice `rg` exited 1 on all nine and `extract_structure.py` scored them 83 to 87 |
| Follow-up: `cargo test --locked` for the bots-tui crate | exit 0, with 148, 24, 41, 8, 2, 51 with 1 ignored, 1 and 17 passed, equal to the baseline |
| Follow-up: `verify_alignment_drift.py --check-exact-headers --check-sections` over the runtime | `PASS`, 0 errors and 0 warnings, where the base read 1 error and 3 warnings |
| Follow-up: the header loop over `runtime/{lib,tests}/*.ts` | prints nothing, where the base listed 30 files |
| Follow-up: the per-file token check | 71 `identical stripped` and 3 `same statements, order moved` |
| Follow-up: `bots.cjs` help and usage errors | the 48 captures are byte-identical |
| Follow-up: `npm test`, `npm run typecheck`, `post-commit-leg.test.sh`, cargo and the playbook | 57 files and 800 passed with the same test names, exit 0, 30 passed, 148, 24, 41, 8, 2, 51 with 1 ignored, 1 and 17, and `PASS` with `scenarios=58` and `violations=0 warnings=0` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The clean criterion is waived.** The fifth skilled report reads `- Open findings: 12 (18 handed off, 7 rebutted)` and the fifth doc report reads `- Open findings: 5 (4 handed off, 0 rebutted)`, and the 17 open ones were fixed after the runs. The operator answered "Use fable medium", the Fable medium verify B-014 found no P0 and held only on record items this phase then made, and Q033 in the parent `decision-record.md` records the waiver of AC-005 and AC-009.
2. **Three show and list probes still route nowhere.** `list the installed bots with their last run and delivery`, `show me what every bot is doing right now grouped by state` and `list the routine bots with their start, outcome and failure streak` hit the scorer's read-only floor in `system-skill-advisor/runtime/lib/scorer/fusion.ts:408`, and are handed to 015.
3. **The topic entry is not in the commit.** `topics.json` is an ignored operator-local asset linked from the primary checkout, so the entry lives there.
4. **Verify amendments.** T023 and CHK-031 add `014-`, `contracts/`, `.env.example`, `README.md`, `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` and the compiled routing copy under `specs/sk-doc/z_archive/` to their filter. AC-002, T010, T017 and CHK-021 read the newest folder that holds a `report.md`, because the recheck folder is the newest and holds none. CHK-051 keeps `review-intake.md` beside `rebuttals.md`. T016 ran after the last runs, because its ids come from them. Goal criterion 3 reads only the skilled root and prints `17 7`, because seven headings name doc-run ids. Over both roots it prints `17 0`.
5. **A code finding for 015.** `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:705` reads the signature header by the literal `'x-hub-signature-256'`, while `WHATSAPP_SIGNATURE_HEADER` at line 63 exports the same name. Using the constant is a code change, so the style pass left it.
6. **Docs that cite `bots.cjs` by line go stale.** The box and the fourteen dividers shift the file's lines. 677 citations of the form `bots.cjs:<line>` in 138 files under `specs/` now point at old lines, and no test or skill doc reads one. They are left for 015 to read as history.
7. **Kept by rule, not changed.** The four channel transports (`channel-telegram.ts:98`, `channel-slack.ts:97`, `channel-signal.ts:81` and `channel-whatsapp.ts:111`) keep CONSTANTS before TYPES, because each TYPES section holds a value declaration that cannot move above its constants safely. Comment lines over 100 columns keep their words, and the `readline` and `launchd` sentence starts in `bots.cjs` keep the programs' own spelling.
<!-- /ANCHOR:limitations -->

---
