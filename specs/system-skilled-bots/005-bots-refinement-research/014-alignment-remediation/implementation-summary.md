---
title: "Implementation Summary"
description: "The bots docs now describe the screen and the CLI as they are, four rejected documents pass the doc validator, and requests about grants, stopping a run, linking a channel and channel listeners reach the right bots mode."
trigger_phrases:
  - "bots alignment remediation implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/014-alignment-remediation"
    last_updated_at: "2026-12-12T02:50:00Z"
    last_updated_by: "claude"
    recent_action: "Fixed the true alignment findings and recorded a reason for the rest"
    next_safe_action: "None; the packet is closed"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/hub-router.json"
      - ".skilled/skills/system-skilled-bots/ROUTER.md"
      - ".skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/themes-and-theme-list.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "4f6a06d2-2153-4731-a807-4f2a7910af92"
      parent_session_id: null
    completion_pct: 100
    open_questions:
      - "Should the advisor's shared scorer route the exact prompt bots grants list?"
      - "Should the operator's local alignment command add a Rust owner to its surface map?"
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
| **Spec Folder** | 014-alignment-remediation |
| **Completed** | 2026-12-12 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The bots docs now match the screen and the CLI as they stand after the Claude dark theme merge. The doc validator accepts the four documents it had rejected. Requests about standing grants, approving a workflow, stopping a run, linking a chat channel and starting a channel listener now reach the bots mode that serves them.

### Docs that match the screen and the CLI

The active tab stands on a grey chip, and every doc and comment now says so. The themes scenario names the light sheet's quiet ink as colour 242 and `#6b6963`. Install docs name Linux systemd user units beside launchd. Drifted line citations across the playbook point at the lines they mean again, and counts, file rows, refusal texts and the status JSON key order match the code. The run docs list grants, workflow approve and stop.

### Requests that reach their mode

The execution mode's vocabulary gains grant, workflow approval, stop and channel link phrases, and the schedule mode gains channel listener phrases. The advisor's intent signals are regenerated from the router, five canaries pin the new routes, and the bots activation manifest carries the new policy hash.

### Findings and what happened to each

The doc run produced 54 findings and the skilled run 33, with four battery failures and two upheld probes.

| Finding | Disposition |
|---------|-------------|
| Battery S2 failures B-04 to B-08, critic C-7 to C-9 | Fixed: OVERVIEW sections added, the missing rule above a section restored |
| B-01 to B-03, L2-1, L5-1, L5-2, X-01, X-02, X-04, C-1 to C-6 | Fixed: grey chip, light quiet ink, sheet line citation, `inactive grey`, phone-grid line numbers |
| L1-1 to L1-9, L3-1 to L3-6, L4-1 to L4-4, L6-1 to L6-3, L7-1 to L7-7, L8-1 to L8-3 | Fixed in the doc each names, after a check against the code |
| C-10 to C-19, C-S5-01, C-S5-02 | Fixed: counts, key order, systemd wording, the three undocumented tui modules, sheet anchors, verb lists |
| C-S6-01 | Fixed: a Bots section in the open v4.2.2.0 release notes |
| D1 | Fixed as docs: the refusal and the execution docs name the foreground `bots channel listen` call. The refusal itself stays, because a slash-command turn cannot host a loop that runs until stopped |
| D2, D4, probes P06 and P10 | Fixed: routing vocabulary, regenerated signals, canaries, manifest |
| D3 | No change: `status-and-inbox.md` names `bots runs` as the operator's own command on purpose, so the route lands where the contract serves it |
| D5 | No change: the argument hints pass the 140-character budget, which warns and never blocks, and the router body lists the full surface |
| P2-1 | No change: the unreachable identity-mismatch branch is defensive, and removing it is a runtime change outside this scope |
| P2-2 | No change: re-answering a grant-answered item whose resume request is missing was added on purpose to re-queue the resume. The stored answer came from the grant, not from typed words |
| P2-3 | No change: a requeued request shows in both lists only until its copy finishes, which is a display detail |
| P2-4 | No change: the basename check is a second guard on paths the plan already builds from the state root |
| P2-5 | No change: a parse cost asserted without measurement, bounded by the 200-file default |
| C-S6-02, C-S13-01 | No change: the skill version gap and the three unlisted variables predate the scope |
| X-03 | No change here: the surface map lives in the operator's local alignment command, outside the repository |
| P09 | No change: the critic held it, since "run the bots workflow check" reads as a run request |
| P11 | No change: the exact prompt `bots grants list` scores below the advisor's surfacing gate, while `list the bots grants` and `bots grants revoke` route. The cause sits in the shared scorer |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| Bots docs, catalog and playbook pages under `.skilled/skills/system-skilled-bots/` | Modified | Stale claims corrected |
| Both design mockups and their spec sources, both screenshot indexes | Modified | OVERVIEW sections and corrected rows |
| `runtime/bots-tui/src/style/look.rs`, `tests/panes/dl_05.rs`, `tests/render_keys.rs` | Modified | Doc comments only |
| `ROUTER.md`, `hub-router.json`, `graph-metadata.json`, the canary fixture, both activation manifests, the advisor's `skill-graph.json` | Modified | Routing vocabulary and its generated outputs |
| `.skilled/commands/README.txt`, the bots run, schedule and status docs and assets | Modified | Verb lists, the status hint, systemd wording, the listen refusal |
| `README.md`, `.skilled/changelog/skilled/v4.2.2.0.md` | Modified | Linux wording, a Bots section |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Both runs used the OpenScale preset first. Most of its lanes timed out at the 7200-second cap, so the failed lanes ran again as native review subagents, and a native critic reviewed each run. Each finding was checked against the code before any edit. One worker re-anchored the playbook citations in four conversation pages. The routing change was scored at both stages, and the compiled-route tests were compared with a HEAD baseline. Everything was checked again after merging origin/main.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Keep the `/bots:run` listen refusal and name the foreground call beside it | A listener runs until stopped, which a command turn cannot host |
| Add only multi-word, bot-specific routing phrases | Single words would pull other requests into the bots hub |
| Commit the docs and the routing change together | The mode `SKILL.md` files are routing inputs, so the manifest hash must cover them in the same commit |
| Leave the scheduling mode's frontmatter description as it was | It is advisor-indexed text, and its body and README now name systemd |
| Fall back from OpenScale to native lanes | The operator allowed other executors, and the OpenScale lanes did not finish inside the cap |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `validate_document.py` on every changed doc | VALID on all 41, with the same warnings as at HEAD |
| `rg -n "accent chip" .skilled/skills/system-skilled-bots` | No match |
| Mockup copies against their spec sources | `cmp` exits 0 for both |
| `cargo test --locked --no-fail-fast` | 1323 passed, 0 failed. fmt and clippy exit 0 |
| `npx vitest run --no-coverage` in the runtime | 1972 passed in 104 files, after the merge |
| Skill package, feature catalog and playbook validators | Pass. The playbook reports 177 scenarios and 0 violations |
| `generate-router-intent-signals.cjs --check --hub system-skilled-bots` | RESULT: PASSED |
| `compiled-route-status.cjs --hub system-skilled-bots` | `compiled-serving` |
| `run-probes.cjs` over 13 probes | 11 pass. P06 and P10 pass. P09 and P11 are recorded above |
| Compiled-route tests against the HEAD baseline | admission 29/0, hub-registry 18/4, hyphen-parity 1/1, manifest 47/1, against 28/1, 18/4, 1/1 and 47/1 at HEAD |
| `check_changelog_shape.py` on v4.2.2.0 | PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **`bots grants list` as an exact prompt does not route.** The advisor's shared scorer leaves it under the surfacing gate. Workaround: `/bots:run grants list`, or a phrasing such as `list the bots grants`.
2. **Line citations can drift again.** They name line numbers, so a later edit to the cited file moves them. Workaround: the next alignment run reports them.
3. **The compiled-route tests carry failures that predate this change.** hub-registry, hyphen-parity and manifest fail the same cases at HEAD.
<!-- /ANCHOR:limitations -->

---
