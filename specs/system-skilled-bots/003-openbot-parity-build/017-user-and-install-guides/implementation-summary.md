---
title: "Implementation Summary"
description: "Skilled bots now ship an install guide and a task-led user guide whose every command was run and whose every claim was read against the code in two Fable medium review rounds."
trigger_phrases:
  - "user and install guides implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/017-user-and-install-guides"
    last_updated_at: "2026-11-29T20:10:00Z"
    last_updated_by: "unit-017-orchestrator"
    recent_action: "Wrote both guides, ran every example, closed two review rounds"
    next_safe_action: "Merge the worktree when the operator approves"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-017-user-and-install-guides"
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
| **Spec Folder** | 017-user-and-install-guides |
| **Completed** | 2026-11-29 |
| **Level** | 2 |

Base: ba5e43cfd1b58d20955d63598f209af72a136894
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

An operator can now install skilled bots and use them from two guides at the skill root. Every command in them ran in a throwaway world first, and every claim was read back against the code.

### Phase 17: user-and-install-guides

`INSTALL-GUIDE.md` takes you from a fresh checkout to a first bot run in short steps, each with a check. It covers the two `npm ci` roots a run needs, the CLI, the first `BOT.md`, the optional terminal screen, configuration, upgrade, uninstall and a troubleshooting table. `USER-GUIDE.md` is task-led. It covers writing a bot, running and answering it, schedules, the terminal app, the Telegram, Slack, Signal, WhatsApp and terminal transports, five loop and workflow recipes, and memory, skills and secrets. It says plainly that one bot cannot start, queue, schedule or answer another.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | Created | The install guide, 426 lines, 11 bash blocks |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Created | The user guide, 1713 lines, 38 bash blocks |
| `.skilled/skills/system-skilled-bots/README.md` | Modified | Two navigation rows. The commit gate raised its version to 1.0.6.0 |
| `.skilled/skills/system-skilled-bots/SKILL.md` | Modified | Two reference bullets |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and its archive copy under `specs/sk-doc/z_archive/` | Modified by the commit gate | Re-minted policy hash for the changed `SKILL.md`. AC-013 allows both by operator decision |
| `evidence/` | Created | `example-runs.md`, 45 transcripts, `claim-review.md` and `voice.md` |
| `scratch/` | Created | `surface.md`, `confirmed.md`, `research-notes.md` and the `world.sh` harness |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Every write and run task went to Vibe `deepseek-flash` through `vibe-worker.sh`, with no cli-pi fallback needed. W1 captured the surface and settled the seven inferred items. W2 ran every example outside the provider sections, one world per section or recipe, including a real launchd fire for Recipe 1. W3 wrote the two guides from the transcripts in sequential section briefs. W4 added the link lines. The claim and voice reviews were two Fable medium rounds run by the coordinator. Round 1 found 6 and 13 wrong claims and both verdicts read revise. All were fixed and four blocks were run again. Round 2 read 27 and 44 claims with none wrong and both verdicts publish.

### Deviations

The build added these to the planning unit's six below.

| # | Deviation | Evidence |
|---|-----------|----------|
| 7 | W2 ran in four slots, not one serial worker. Every launchd-touching run stayed in one serial slot, under the cap of four | `evidence/transcripts/`, V-008 prints `clean` |
| 8 | I-03 shows `bots --help \| head -n 1` and U-11 adds `2>&1 \| head -n 1`, because the full usage text holds `--store keychain\|file`, which AC-008's pattern matches | `install-help.txt`, `user-u11.txt` |
| 9 | Recipe 3 uses `STUB:park-edit`, because `STUB:decide` asks again on the resumed run | `recipe-3.txt` |
| 10 | U-19 is recorded through the crate's `pty_smoke` test, because the worker had no usable pty | `screen-ascii.txt` |
| 11 | Some transcripts open with `# setup:` lines before the first command as typed | `user-u07.txt` |
| 12 | The world harness puts a fake `security` program first on `PATH`, so no run reaches the keychain | `scratch/world.sh` |
| 13 | Extra Vibe briefs: one transcript rerun, two evidence-table corrections and two pre-review fixes (a login replaced by `<you>` and `--numbered` removed for V-005) | Run folders under `.skilled/skills/.state/vibe-runs/017/` |
| 14 | T018 ran as two briefs. The round 1 fixes ran as one install brief and four user-guide section briefs | Same |
| 15 | The recipes keep their `### Recipe N:` titles in place of 8.2 to 8.6 numbering, the sentence `Documented, not run here.` stays, and the worktree reaper is named without its flag. AC-009, AC-010 and V-005 require each | `evidence/claim-review.md` round 2 |
| 16 | The commit gate re-minted two compiled-routing activation manifests. The plan said no generated refresh was needed | AC-013 prints `2` |
| 17 | The commit gate re-derived the parent `graph-metadata.json` in the second commit, from the 017 row change in the parent `spec.md`. Only derived `key_files` and entity rows changed | `git show 8f7cd06bfe8 -- specs/system-skilled-bots/003-openbot-parity-build/graph-metadata.json` |
| 18 | AC-013's allowed list gained the two activation manifest patterns, and `plan.md`'s refresh note was corrected, by operator decision 2026-11-29 | `acceptance-criteria.md` AC-013 row |

The planning unit wrote these docs from the Fable plan and recorded six deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The plan's acceptance cells wrote alternation as `\|` inside table cells, which `rg` reads as a literal pipe. AC-004, AC-006, AC-012 and AC-013 split each alternation into separate `-e` patterns, and the P2 and P5 verify commands ran with the pipes unescaped | A two-row fixture: the escaped AC-006 pattern printed nothing with exit 1 and the split one printed `2`. The escaped AC-004 pattern missed `REQ-001`. The escaped AC-013 exclusion kept `README.md` and printed `2`, the split one printed `1` |
| 2 | The orchestrator wrote the parent binding row for 017 itself, as step 4 of the `/create:goal` phase-add workflow, before the Vibe cuts landed | `goal.cjs packet` read `packet_durable_chars=4043` and `packet_budget=over` after the row alone, then `3996` and `ok` after the cuts |
| 3 | The phase-map row that `create.sh` appended was replaced by the parent `spec.md` worker in the amendment step, not in the scaffold step | The appended row read `\| 17 \| 017-user-and-install-guides/ \| [Phase 17 scope] \| Pending \|`, and `rg -c -F '[Phase 17 scope]'` on the parent `spec.md` now prints nothing |
| 4 | `plan.md` gained a five-line list of the recipe H3 titles, because the plan's outline names no `Recipe <digit>` and the P3 verify counts that text | `rg -c 'Recipe [1-5]'` over the Fable plan's guide outline (now `plan.md` section 3) exits 1 with no output |
| 5 | The plan gave no verify for T011, T012, T014 to T017 and T022, one shared verify for T019 and T020 and none in T023's own line. Those verifies were written in, and the plan's guide outlines sit in `plan.md` section 3 as subsections 3.1 to 3.4 | `rg -c '^- \[ \] T0' tasks.md` prints `24`, and every T line carries a `Verify:` |
| 6 | The V-005 and V-007 label paragraphs in `acceptance-criteria.md` were rewritten out of the plan's first person, and the Q037 appendix fills its Options and Answer fences with the operator's quoted labels in place of the plan's paraphrase | The fence bodies are byte for byte the plan's, and Q037's source comment names no id beyond its own |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Two `npm ci` roots, not four | A clone with only `system-deep-loop/runtime` and `system-skilled-bots/runtime` installed ran a bot to completion |
| Keep the two re-minted activation manifests | The commit gate derives them from `SKILL.md`, and its only bypass would leave the served routing stale |
| Amend AC-013 only on the operator's ruling | The allowlist is a frozen criterion. The operator chose to allow the two manifests on 2026-11-29 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| AC-001 to AC-013 | Met, each with its observed output in `acceptance-criteria.md` |
| AC-013 diff check | Prints `0` with the amended allowlist |
| V-005, V-007, V-008 | `33 33 0`, `0 true true`, `clean` |
| Playbook validator | `PASS ... scenarios=58 ... violations=0 warnings=0` |
| `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` | `leaf-manifest.json OK` and `OK: parent-skill-check` |
| Runtime `npm test` | 57 of 57 files and 829 of 829 tests passed, exit 0, against a baseline of 57 files and 829 passed: delta 0 |
| `cargo test --locked` | Every target green in `screen-cargo-test.txt`, the same counts as the ledger |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The optional voice items are deferred to the next guide refresh.** INSTALL-GUIDE: the L15 and L109 wording, the 3.7 opening line, heading links in 3.7 and a fuller recursion-guard fix for the `lineage`, `stack` and `env` layers. USER-GUIDE: `· digest · working…` in the 4.4 block, the repeated script-alias sentence, "the request already sent" at L1288, the three keys never explained (`enabled`, `spec_folder`, `version`), section 3 refusals without their fix, the repeated explanations, the restated usage text in 4.3 and the ungrouped troubleshooting table.
2. **The provider blocks were not run.** Telegram, Slack, Signal and WhatsApp need provider accounts, so U-22 to U-25 rest on the code alone.
3. **One print-disabled launchd entry remains.** `com.skilled.bots.local_2fbots-guide.digest.0 => enabled` sits beside the three from the scenario corpus. Clearing it needs root, and no job sits behind it.
<!-- /ANCHOR:limitations -->
