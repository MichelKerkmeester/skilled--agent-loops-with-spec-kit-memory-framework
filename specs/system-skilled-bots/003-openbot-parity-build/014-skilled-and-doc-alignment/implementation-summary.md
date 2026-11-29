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
    last_updated_at: "2026-11-29T01:00:00Z"
    last_updated_by: "unit-014-orchestrator"
    recent_action: "Ran four alignment runs per command and settled the last ones"
    next_safe_action: "Waive or reopen the clean criterion"
    blockers:
      - "The last skilled report reads Open findings 18 and the last doc report reads 7, so the clean criterion is unmet"
    key_files:
      - "scratch/rebuttals.md"
      - "scratch/review-intake.md"
      - "evidence/skilled-alignment/report.md"
      - "evidence/doc-alignment/report.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "unit-014-skilled-and-doc-alignment"
      parent_session_id: null
    completion_pct: 85
    open_questions:
      - "Is the clean criterion waived by a decision record, or does the fix loop reopen for a fifth pair of runs?"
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
| **Completed** | Held. Every task ran, and the clean criterion is unmet because the last report of each command still lists findings fixed after it |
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
| local-doc-alignment | `20261128T204202Z` | 42 | `- Open findings: 42 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T213228Z` | 26 | `- Open findings: 26 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T230344Z` | 9 | `- Open findings: 9 (0 handed off, 0 rebutted)` |
| local-doc-alignment | `20261128T234011Z` | 14 | `- Open findings: 7 (6 handed off, 1 rebutted)` |

Every run used the `vibe-deepseek` lanes. The skilled scope is `.skilled --kind path --base b04f9f9718e --full-diff` and the doc scope is the `system-skilled-bots` topic. The first run of each command is the one before any fix, and the fourth is the last.

The 25 open findings of the two last runs were all fixed in the docs after those runs, except three routing probes. The recheck reads the 5 literal ones as resolved and the 13 judgment ones as needing a reviewer, and the package checks below pass on the fixed tree. The three probes that still route nowhere are `show me what every bot is doing right now`, `list the routine bots with their failure streak` and `show me where the bot ran and on which branch`.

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
| `.github/workflows/bots-runtime.yml` | Modified | The design guard diffs only the two frame fixtures |
| `.skilled/commands/bots/` and `.skilled/commands/README.txt` | Modified | The four bots commands name every verb their mode runs |
| `.skilled/bin/bots.cjs` | Modified | Two USAGE help lines, no code |
| `.env.example` and `system-spec-kit/runtime/ENV-REFERENCE.md` | Modified | `NO_COLOR` and `BOTS_UI_BIN` are listed |
| `contracts/refusals.md`, `contracts/records.md` and two contract goldens | Modified | The review-store rows routed here that a later phase reads |
| `scratch/rebuttals.md` | Created | One heading per finding the last runs settled by disposition |
| `scratch/review-intake.md` | Created | One line per review-store row routed to this phase |
| `evidence/` | Modified | The last run of each command, copied |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Every committed write went to a Vibe `deepseek-flash` worker through `vibe-worker.sh`, one finding cluster per file, as many at once as the files allowed. The orchestrator ran every verify, every gate and both commands' scripts.

The loop ran four times. Each fix pass closed most of the last run's findings, and each fresh run read the fixed docs with new lanes and found new items at the margin. The skilled counts went 52, 35, 28 and 28 and the doc counts went 42, 26, 9 and 14, so the loop stopped at the fourth pair and the last run of each command was settled by disposition and then fixed.

Seventeen findings of the two last runs are settled in `scratch/rebuttals.md`: 13 `handed_off` to 015 and 4 `rebutted`. The handed-off ones are code or the gated `runtime/lib/README.md` or the two crate frame fixtures that must stay equal to their spec-folder source.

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
| The loop stopped at the fourth pair of runs | Each fresh run found new items at the margin, so a fifth run would not have read zero either |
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
| `rg -n '^- Open findings' evidence/*/report.md` | `18 (7 handed off, 3 rebutted)` and `7 (6 handed off, 1 rebutted)`, so neither reads zero |
| Newest skilled `recheck.md` | `still_open 0` and `new 0` |
| `cd .skilled/skills/system-skilled-bots/runtime && npm test` | 57 files, 800 passed |
| `npm run typecheck` | exit 0 |
| `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` | 148, 24, 41, 8, 2, 51 with 1 ignored, 1 and 17 passed |
| `post-commit-leg.test.sh` | 30 passed |
| The two design guard diffs run by hand | both exit 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The clean criterion is unmet.** The last skilled report reads `- Open findings: 18 (7 handed off, 3 rebutted)` and the last doc report reads `- Open findings: 7 (6 handed off, 1 rebutted)`. Those 25 were fixed after the runs, except three routing probes, and a fifth pair of runs would read the fixed docs with fresh lanes and report new items. Closing needs a waiver in `decision-record.md` or a reopened loop.
2. **Three routing probes still route nowhere.** The hub vocabulary gained the phrases and the router reach check passes, and the three prompts above still get no recommendation.
3. **The topic entry is not in the commit.** `topics.json` is an ignored operator-local asset linked from the primary checkout, so the entry lives there.
4. **Verify amendments.** T023 and CHK-031 add `014-`, `contracts/`, `.env.example`, `README.md`, `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md` and the compiled routing copy under `specs/sk-doc/z_archive/` to their filter. AC-002, T010, T017 and CHK-021 read the newest folder that holds a `report.md`, because the recheck folder is the newest and holds none. CHK-051 keeps `review-intake.md` beside `rebuttals.md`. T016 ran after the last runs, because its ids come from them. Goal criterion 3 reads only the skilled root and prints `17 7`, because seven headings name doc-run ids. Over both roots it prints `17 0`.
<!-- /ANCHOR:limitations -->

---
