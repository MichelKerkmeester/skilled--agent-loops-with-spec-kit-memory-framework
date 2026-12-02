---
title: "Implementation Summary"
description: "Both guides describe the 018 build, with every block run again and every claim read against the code."
trigger_phrases:
  - "guide refresh implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
    last_updated_at: "2026-12-02T20:30:00Z"
    last_updated_by: "018-016-orchestrator"
    recent_action: "Closed the unit after the re-checks returned zero wrong"
    next_safe_action: "Merge the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-016-guide-refresh"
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
| **Spec Folder** | 016-guide-refresh |
| **Status** | Complete |
| **Completed** | 2026-12-02 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The install guide and the user guide now describe every surface 018 built. Every `bash` block ran again on the merged code in a throwaway world, apart from the four provider blocks, and the claims went through three Fable 5.2 medium passes per guide. The scenario inventory's Verdict column is copied from `results.csv`.

### Phase 16: guide-refresh

Both guides describe what 018 built. The install guide and the user guide name every built surface.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` | Modified | Install guide refresh |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modified | User guide refresh |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md` | Modified | Verdict column from `results.csv` |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh/evidence/`, `scratch/` | Created | Block transcripts, example runs, claim review and surface notes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

DeepSeek workers wrote the guides, the block runs and the records on Vibe and cli-pi. The orchestrator verified each result. Fable 5.2 medium read each guide against the code three times: install guide 230, 110 and 21 claims with 9, 1 and 0 wrong, user guide 235, 95 and 50 claims with 14, 0 and 0 wrong. The last pass of each gave `publish`. Over the architecture map it read about 760 claims with 26 wrong groups and about 520 claims with 4 wrong, then 9 claims with 0 wrong.

Base: 201b418b7207e6fc807fd2ce27f30332fb8563b5

T000 ran on that base: every unit in Depends on reads `Complete` in the 018 phase map and the 018 and 017 units have merged. The Measured Behavior checks still show the gap: all 12 named surfaces print `missing` and the inventory one-liner prints `33`.

### Deviations

The plan unit wrote these docs from the 018 plan, and the build recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | 016 depends on 018.001 to 018.015 and 018.017 to 018.019 each merged, with no `Waived` child | 015 closes only WF-06 `Waived` and still merges its rename |
| 2 | The section map names `/bots:create` and a standing grant with its expiry | Q040: the rename, and IO-31 built in full |
| 3 | REQ-005 also requires `bots grants list` in a guide | IO-31 is built, so its verb is a built surface |
| 4 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 5 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 6 | V-006 reads two more code files and excludes no extra flag | The coordinator ruled on 2026-12-02 that the lookup reads `scripts/recipe-instantiate.cjs`, which parses `--param`, and `.skilled/commands/bots/create.md`, which declares `--recipe`. REQ-006 is amended in `spec.md`, `plan.md`, `tasks.md` and `acceptance-criteria.md`. `goal.md` does not state it |
| 7 | `scratch/delta.md` is an index over seven delta notes, one per guide range | The notes were written by one worker per range so no two workers shared a file |
| 8 | Two blocks have a transcript of their own in `scratch/runs/pairs.sh` | `setup-pair.txt` and `remove-pair.txt` hold both commands of one block, because a row cites one transcript |
| 9 | The npm blocks ran offline with npm's audit and fund lines switched off | `transcripts/install-npm.txt` names `npm_config_offline`, `npm_config_audit` and `npm_config_fund`. The guide keeps the online output the 017 run printed |
| 10 | Hand edits by the orchestrator | Two section numbers and flags in the guide pieces (3.4 to 3.5, `--locked` dropped from the 3.7 build block, `--numbered` dropped from one troubleshooting row, the enable line's placeholder in Recipe 6, the Recipe 7 enqueue flag), the status row's duration field in install section 4, the V-006 list, two lines of `evidence/flag-exclusions.md` and the first words of `evidence/example-runs.md` |
| 11 | Two W3 briefs and one more ended on a provider 502 | The edits of w3-i02, w3-u8b and w3-u9 had landed and were kept. w3-u8c had written nothing, so Recipe 6 ran on cli-pi and Recipe 7 on Vibe, one piece each |
| 12 | The coordinator changed two files outside D1 on this branch | `ARCHITECTURE.md` and `assets/architecture-map.html` in `a1994ed2cc4`, `0a65d361b25`, `77b1332d982` and `1f1a2061c45`. CHK-060 names the carve-out |
| 13 | Recipe 4 moved from `scratch/runs/user-8.sh` to `scratch/runs/fixes-user.sh` | The block gained `bots enable writer` as its first command, so its approval is a command and no setup line |
| 14 | The install guide's check and config examples come from new transcripts | `install-setup-check.txt`, `install-setup-run.txt` and `install-setup-verify.txt` run over a fresh source checkout. The earlier world held a config and no crate |
| 15 | Neither round 1 review gave a voice verdict | `evidence/voice.md` records `not given` for both guides |
| 16 | A worker run of the install scripts ended on a provider 502 with nothing written | It was split into two briefs, which ran on cli-pi |
| 17 | One phrase of the install guide's schedules row was edited by hand | `with two conditions` was dropped, because an install has more refusals than the two the row names |
| 18 | Two more hand edits | A stray line of the brief was taken out of `evidence/voice.md`, and the commit gate required the guides' frontmatter versions to rise to 1.1.1.0 and 1.2.1.0 |
| 19 | The round 2 fixes removed more commas than the passes named | The task asked for a script scan of both guides. 8 commas went from the install guide and 36 from the user guide, and `evidence/voice.md` states the rule used. User guide L2651 was narrowed with install guide L482, because both said setup never overwrites a key |
| 20 | `evidence/claim-review.md` carries the round 1 and round 2 counts under a leading Round column | CHK-032 counts rows that start with the guide name, so only the final rows may start with it |
| 21 | Final claim rows carry the re-check's own counts, 21, 50 and 9 | The re-check was the pass that returned zero wrong. The wider counts of the earlier passes stay in the same file |
| 22 | The 018 map status row is not set by this unit | The coordinator sets it at merge |

### Carried items

| Item | Outcome |
|------|---------|
| `--scope always` lines of the user guide | Section 4.2, the Recipe 3 text, the section 8.1 row and the section 10 rows describe the standing grant, `--expires` 1 to 24 and the literal refusals. Section 4.5 holds the grants verbs |
| Stale grant and approval detail the 013 review named | Read against the merged code in `scratch/delta-user-4-5.md`, `scratch/delta-user-7.md` and `scratch/delta-user-9-11.md` and corrected in sections 4.2, 4.3, 7.9 and 9.3 |
| "More than one cron start is refused" | Section 3.1 now says several cron starts merge into one job, that the install record carries `schedule.expressions` and that the floor reads the merged slots |
| 012 Known Limitation 4 | Not guide text. It describes a resumed run's outcome in a chat thread, a runtime behavior |
| 012 Known Limitation 6, "no transport edits a prompt" | Section 7 says Telegram and Slack rewrite an answered prompt, and Signal, WhatsApp and the terminal do not |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Builds last, and writes only the two guides, the inventory file and its own folder | Every earlier child is merged by then and no runtime file changes, so the guides describe the merged code |
| The install guide keeps its ten H2 sections and the user guide its twelve, and new material lands as H3 under an existing H2 | REQ-002 counts ten install sections and REQ-003 counts twelve user sections, so a new H2 breaks the count |
| Product voice, with no spec id, no `specs/` path and no phase talk | Every literal is copied from the merged code, so a claim the code does not hold cannot appear |
| Every `bash` block of both guides is run again on the merged code in a `mktemp -d` world, using a copy of 017's `scratch/world.sh` | `evidence/example-runs.md` holds one row per block as the guides now stand, so a block that no longer runs is caught |
| A provider-bound step reads `Documented, not run here` | The intake is run for real against loopback with signed fixture posts, so the intake is proven and a provider-bound step is not |
| A feature appears only if its verb or key is in the merged code, and a `Waived` row is not documented | A verb or key that is not in the merged code is not a built surface |
| The tunnel subsection sits under `## 8. LOOPS AND WORKFLOWS`, with the D7 precheck in `spec.md` | REQ-009 reads the precheck's exit code both ways, and the user guide must name `/healthz` |
| Recipes 6 and 7 are added as `### Recipe 6: A review that starts when a task changes status` and `### Recipe 7: A chain the drain follows` | REQ-010 counts seven `### Recipe N: ` headings in the user guide |
| One Fable medium pass per guide checks every claim against the code and the voice | REQ-008 reads one `fable \| medium` row per guide with zero wrong claims |
| The inventory's Verdict column is copied from `results.csv` | REQ-011 compares every `BOT-NNN` row's verdict against its results row and prints `0` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `validate_document.py --type install_guide` | exit 0, `Total issues: 0` |
| `install-guide-contract.test.cjs` | 4 pass, 0 fail |
| `validate_document.py --type readme` on `USER-GUIDE.md` | exit 0, `Total issues: 0` |
| H2 counts | 10 and 12 |
| `hvr_scan.py` on both guides | exit 0, 0 hard blockers each |
| REQ-005 loop | prints nothing |
| V-006 | 76 46 0 |
| V-007 | 0 true true, over 16 install blocks and 52 user blocks, 64 ran and 4 not-run |
| V-010 | clean, and the recipe count prints 7 |
| V-011 | 0 |
| Transcript count | 72 files |
| Claim review passes | Install guide 230 (9 wrong), 110 (1 wrong), 21 (0 wrong). User guide 235 (14 wrong), 95 (0 wrong), 50 (0 wrong). Every finding is fixed |
| Voice verdict | `publish` for both guides, `evidence/voice.md` |
| V-001 | 0 |
| V-012 | prints nothing |
| Tunnel precheck | `exit=0` in `tunnel-up.txt` and `exit=1` in `tunnel-down.txt`, `/healthz` named 4 times |
| Architecture map passes | Round 1 about 760 claims, 26 wrong groups. Round 2 about 520 claims, 4 wrong, 0 visual defects. All four fixed in `77b1332d982`, which the coordinator checked against `bots.cjs:283`, `:1896`, `:1912` and `answer.ts:372`. A Fable re-check of the fixes checked 9 claims, 0 wrong. The coordinator then fixed one uncounted wording nit in `1f1a2061c45`, which no pass read |
| Full npm and cargo suites | Not run in this unit. No runtime or crate file changed. The coordinator's merge gate runs them |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The plan estimated about 390 lines. The two guides and the inventory measure 1,698 changed lines from the base, so the estimate was low.
2. **The grant verbs and the 24-hour cap.** The user guide documents `bots grants list`, `bots grants revoke` and the `--expires` cap of 24 hours, which are the orchestrator's defaults and revisable. 013's T001 records them as such, and a change there changes the guide.
3. **The steps that are not run.** D5 has a provider-bound step read `Documented, not run here`, and REQ-007 lets a MESSAGING CLIENTS row read `not-run`. Neither is proven by a transcript. A run against a real provider confirms the first, and a run of the messaging-client blocks confirms the second.
4. **017's world script.** D4 runs every block in a `mktemp -d` world built from a copy of 017's `scratch/world.sh`, which is 017's file and not this phase's. The block runs on the merged code confirmed the copy builds a world the merged code accepts.
5. **A stale help line.** The `bots --help` text at `.skilled/bin/bots.cjs:114` still says `bots channel roster` is the only way to write `operators.json`. `channel-setup.ts:416` writes it too. The fix is a code change outside this unit.
6. **What the passes did not settle.** The unverifiable lists in `evidence/claim-review.md` stand, among them npm's own output, the macOS-only lint line, terminal app geometry and provider-side behavior.
<!-- /ANCHOR:limitations -->

---
