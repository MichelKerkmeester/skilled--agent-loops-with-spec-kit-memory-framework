---
title: "Implementation Summary"
description: "Phase 15 renamed the bots author mode to create with no alias, closed WF-06 waived and passed one Fable medium review."
trigger_phrases:
  - "create mode rename implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-30T21:43:03Z"
    last_updated_by: "generate-context"
    recent_action: "Merged 018.006 as 34b46ecb852 and pushed"
    next_safe_action: "Run the 018.004 Z3 brief in unit-018-004-z3.md"
    packet_purpose: "Purpose: Rename the hub's author mode to `create` cleanly, so `/bots:create`, the `bots-create/` packet and every reference carry the new name with no alias left, and close WF-06 `Waived` because no fifth hub mode is built."
    blockers: []
    key_files:
      - "specs/system-skilled-bots/003-openbot-parity-build/spec.md"
      - "specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md"
      - "specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/goal.md"
      - "specs/system-skilled-bots/003-openbot-parity-build/decision-record.md"
    session_dedup:
      fingerprint: "sha256:2f9d063f457398c9c9086e36c1ac138d500a8ba09947fc8ce604024420557acf"
      session_id: "scaffold-015-create-mode-rename"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "1ed3ca5d-6d97-42c8-b3c2-e789672b340c"
      workspace: "/Users/michelkerkmeester/worktrees/public/549-system-skilled-bots-integration"
      savedAt: "2026-11-30T21:43:03Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 90
    open_questions: []
    answered_questions:
      - "Q46"
      - "Q47"
      - "Q48"
      - "Q49"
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
| **Spec Folder** | 015-create-mode-rename |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The rename landed in `be2f1dea184`, and the four review P2 fixes land in the commit on top of it.

Base: aa8a3bbb01632a351542679ab3e8eaecd16d610b

Base2: 8081b58630fb40a2a1c88b118eab93c8a596249b

### Phase 15: create-mode-rename

The hub's authoring mode now has the name an operator reaches for: `/bots:create`. The rename is clean with no alias left, so the command, the `bots-create/` packet and every reference carry the new name, and no fifth hub mode is built.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/commands/bots/author.md` to `create.md`, `.skilled/commands/bots/assets/bots-author-auto.yaml`, `bots-author-confirm.yaml` and `bots-author-presentation.txt` to `bots-create-auto.yaml`, `bots-create-confirm.yaml` and `bots-create-presentation.txt`, and `.skilled/skills/system-skilled-bots/bots-author/` to `bots-create/` with its `SKILL.md`, `README.md`, `ROUTER.md`, `references/bot-definition.md` and `changelog/v1.0.0.0.md` | Done | The command, its three assets and the packet folder take the new name |
| `.skilled/skills/system-skilled-bots/mode-registry.json`, `hub-router.json`, `command-metadata.json`, `SKILL.md`, `README.md`, `ROUTER.md`, `description.json`, `graph-metadata.json` and `leaf-manifest.json` | Done | The mode id, the router and the hub's own metadata |
| `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md`, `feature-catalog/definition/bot-definition-contract.md`, `feature-catalog/hub-routing/four-mode-hub-routing.md`, `manual-testing-playbook/bot-authoring/author-and-check-bot.md`, `manual-testing-playbook/hub-routing/author-new-bot.md`, the current entries of `.skilled/skills/system-skilled-bots/changelog/v1.0.0.0.md` and `.skilled/skills/system-skilled-bots/bots-create/changelog/v1.0.0.0.md`, `.skilled/commands/doctor/bots.md` with `doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml` and `doctor-bots-presentation.txt`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/scripts/README.md`, `.skilled/commands/README.txt`, `.skilled/skills/README.txt`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` and `USER-GUIDE.md` | Done | Every page that names the mode, its command or its packet |
| `.skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl`, `command-routing-baseline.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/command-bridges/command-bridges.generated.json`, `scoring-compatibility.json`, `.skilled/skills/system-skill-advisor/runtime/scripts/skill_advisor.py`, `.skilled/skills/system-skill-advisor/runtime/lib/command-attach.ts` and `.skilled/skills/system-skill-advisor/runtime/lib/scorer/projection.ts` | Done | The advisor corpus, the bridges and the scorer |
| `.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json`, the compiled routes, `.skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json`, `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json`, `generation-diagnostics.json` and `phrase-variants.json` | Done | The canary fixture, the compiled routes and the retrieval fixtures |
| `.codex/prompts/bots-author.md`, `.pi/prompts/bots-author.md`, `.dsh/prompts/bots-author.md` and `.vibe/prompts/bots-author.md` | Done | The four prompt mirrors become `bots-create.md` through their sync scripts |
| `.claude/commands/bots/author.md`, `.cursor/commands/bots-author.md`, `.dsh/skills/bots-author` and `.vibe/skills/bots-author` | Done | The four symlink mirrors take the `bots-create` name through `sync-runtime-mirrors.cjs`, `sync-skills-dsh.cjs` and `sync-skills-vibe.cjs` |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/decision-record.md` and `scratch/rename-inventory.txt` | Done | The ADR-001 record and the rename inventory T001 writes |
| `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json` | Done | The authored source of the served canary. `compiled-route-sync.cjs` copies it over the served file, so the six mode values change here too |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and its authored copy under `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/` | Done | Re-minted, and only `selectedPolicy.effectivePolicyHash` changed |
| `evidence/review.md` | Done | The Fable medium review rows |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

T000 recorded the base and confirmed the gap on the merged code. T001 wrote the 102-line inventory. The orchestrator ran the five `git mv` moves, and 46 Vibe `deepseek-flash` workers edited one file each in one parallel wave, all `finished`. One more worker edited the authored canary copy. The orchestrator ran the generators in W3. One Fable medium review passed the rename with 0 P0 and 0 P1. Five more Vibe workers fixed its four P2 findings, one file each. No worker fell back to cli-pi.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The child is written fresh as `015-create-mode-rename` | Operator answers of 2026-11-29: "Author is a bad name maybe rename it", "/bots:create (Recommended)" and "Clean rename (Recommended)" (Q040) |
| 2 | The WF-12 prompt check stays in 005, and 015 routes the plain create prompt only | `compiled-route.cjs` prints `"action":"defer"` for the WF-12 prompt today, and 015 builds before 005 adds the aliases |
| 3 | The clean-rename check drops `package.json` and `spec-kit-docs.json` and adds a file-name check | On `ba5e43cfd1b` the task's pattern also matched npm `author` fields and a spec-kit `owner` value, and four prompt mirrors hold the old name in their file names only |
| 4 | Mirrors and bridges are checked by their `--check` scripts as well as `/doctor:runtime-mirrors` | The doctor command runs interactively, and `derive-command-bridges.cjs` reads only `--check` (`usage: derive-command-bridges.cjs [--check]`) |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 7 | The routing baseline was recaptured after `compiled-route-sync.cjs` and the manifest refresh, not before them as T005 orders | Captured first, the plain bots tune row lost its attached `/bots:create` (attached 16 to 15), because the compiled route still served `author`. Captured after, the row attaches and the counts are back to 16 and 32 |
| 8 | The hub's activation manifest was re-minted by hand with `compiled-route-manifest.cjs refresh` and copied over its authored copy | The first `compiled-route-sync.cjs` failed with `promoted closure failed to resolve hubs: system-skilled-bots` because the policy hash changed. The refresh is the same step the commit hook runs |
| 9 | The authored canary copy under `specs/sk-doc/z_archive/` changed, which the Files list did not name | The sync overwrote the served canary from it, and the clean-rename check listed the served file again until the authored copy changed |
| 10 | The orchestrator staged with `git add -A` | The brief says to add the named files. The 74-path set was checked against the Files list first, and `.state` is gitignored |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| No fifth hub mode, and WF-06 closes `Waived` | Q040 answered the rename instead, and this folder's `decision-record.md` mirrors it as ADR-001 |
| A clean rename to `create` with no alias | The mode id, the command `/bots:create`, its three assets and the `bots-create/` packet folder all take the new name, with no alias left behind |
| Folders and files move by `git mv` | Their history follows them |
| Changelog history stays as written and the current entry takes the name | `v1.0.0.0.md` is the only entry in `.skilled/skills/system-skilled-bots/changelog/` and in `bots-create/changelog/`, so both take it, frontmatter trigger phrases included, because the retrieval fixtures derive phrases from them |
| Generated files come from their own generators | The leaf manifest, the command bridges, the routing baseline, the compiled routes, the runtime mirrors, the trigger index and the retrieval fixtures each have a generator, so a hand edit is never the source |
| The guides get a mechanical name change only | No playbook scenario is added or removed, so the playbook stays at 58 |
| The WF-12 prompt check stays in 005 | The hub router answers `"action":"defer"` for it until 005 adds the workflow aliases, so 015 routes the plain create prompt only |
| `bots.cjs` is never written, and the `'author'` failure class stays | `bots.cjs` names no mode, only `runtime/lib/README.md` names the packet path, and the `'author'` failure class in `runner.ts`, `dispatch.ts` and `run-record.ts` means the bot's author |
| The playbook file `hub-routing/author-new-bot.md` keeps its name | Its scenario prompt is "author a bot that summarizes open pull requests every morning", a request phrase a user types. D2 renames the mode id, the command, its files and the packet folder, and does not cover request phrases. The scenario title and its expected mode read `create` |
| The user phrase "author a bot" stays a request phrase that routes to the create mode | D2 covers names, not what a user types. The phrase still routes to `create`, as the compiled route shows for the BOT-001 prompt, and the clean-rename check never matches it |
| AUTO-DECISION 1: the router classes `author-aliases` and `author-workflow` became `create-aliases` and `create-workflow` | Only `hub-router.json` names them |
| AUTO-DECISION 2: the canary case ids and prompts stay, and only the expected mode values changed | The ids are labels, and the gold is the mode |
| AUTO-DECISION 3: the `command-prompts.jsonl` row ids became `cmd-bots-create-*` | The clean-rename check matches `bots-author` inside the ids |
| AUTO-DECISION 4: row 16 of the ARCHITECTURE.md decision table reads `Accepted` | That table uses `Accepted` for every row in the code |
| AUTO-DECISION 5: the user phrase "author a bot" stays a request phrase that routes to the create mode | See the request phrase row above |
| AUTO-DECISION 6: the manifest was re-minted by hand | Deviation 8 |
| AUTO-DECISION 7: the baseline was recaptured after the compiled routes | Deviation 7 |
| AUTO-DECISION 8: the rename was committed before the review | The review reads `git diff <Base>..HEAD`, and the whole rename lands in one commit |
| AUTO-DECISION 9: staging used `git add -A` after checking the path set | Deviation 10 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Clean-rename check (V-005) | Prints nothing |
| Review leftovers `rg -n -i 'author (workflow\|verbs\|step)'` over the hub and the commands | Prints nothing |
| Seven mirror `--check`s and `compiled-route-sync.cjs --check` (V-009) | Print nothing |
| Registry, create route and hub check | `4 create run schedule status`, V-006 `1`, V-008 `1` |
| Advisor | `/bots:create` rows `3`, bridges `--check` exit 0, routing slice 12 of 12. The full suite run alone gives 3566 passed and 1 failed, the known `doctor-b-advisor-05`, which the ledger also records on Base |
| Leaf manifest `--check` | OK, exit 0 |
| Playbook and guides | `PASS scenarios=58 violations=0`, and both guides exit 0 with 0 issues |
| Bots runtime `npm test` | 829 of 829, the ledger baseline |
| Canary replay | 67 of 69, and the same two cases fail on Base and on HEAD |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 2 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W20 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
3. **The rename inventory on the merged code holds 102 lines.** That is above the floor of 46 that REQ-002 asks for.
4. **`compiled-route-hyphen-parity.test.cjs` fails on `system-skilled-bots: "~answer needs-you"`.** That keyword belongs to the run mode, which the rename does not touch. Whether it fails on Base too is inferred, not observed, because the partial Base extract could not run it. A run on a checkout of `aa8a3bbb016` would confirm it.
<!-- /ANCHOR:limitations -->

---

<!-- ANCHOR:pass-2 -->
## Pass 2: the skilled-bot names

The operator reopened this child on 2026-11-30 and chose scope B, "B) Folders and mode ids". Each mode packet folder and its mode id now share one name: `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`. The `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status` commands, their files and assets, the prompt mirrors and the `command-bots-*` advisor ids did not change. ADR-002 records the decision, and `scratch/pass-2-plan.md` holds the inventory and the three scope options.

### How it was delivered

T007 recorded `Base2` and confirmed the gap. T008 wrote the 137-line inventory. The orchestrator ran the `git mv` of the four packet folders and the eight DeepSeek Harness and Vibe skill links. 93 Vibe `deepseek-flash` workers then edited one file each, every one `finished`: 86 from the first brief set, one for the hub `README.md` and six frontmatter fixes for the routing scenarios. No worker fell back to cli-pi. The orchestrator ran the generators in D12's order: the leaf manifest, the bridges (which also rewrote the generated mode-command blocks of `command-attach.ts` and `skill_advisor.py`), the activation manifest refresh and its copy over the authored twin, `compiled-route-sync.cjs` and its finalize, the routing baseline, the seven mirror syncs and the trigger index.

### Deviations

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The orchestrator wrote the inventory, the pass 2 plan and this folder's docs itself | They are the orchestrator's record and command output, not build edits, so no Vibe worker wrote them |
| 2 | The first wave stopped after 42 workers | macOS `xargs -I` caps the assembled command at 255 bytes, so the longer tags failed with "command line cannot be assembled, too long". A loop runner started the other 44 |
| 3 | The hub `README.md` got its worker late | The brief generator gave it and the root `README.md` the same tag, so one brief overwrote the other. The verify caught the unchanged file, and a worker with its own tag edited it |
| 4 | Six routing scenarios needed a second worker | Their YAML frontmatter carries `expected_intent`, `expected_workflow_mode` and `workflow_mode`, which the first rules missed. Each fix started only after that file's first worker had finished, and V-019 now checks those keys |
| 5 | The advisor `dist` was rebuilt before the baseline capture | `capture-command-routing-baseline.mjs` refused a stale dist once `command-attach.ts` changed. `dist` is gitignored |
| 6 | The 018 parent's `graph-metadata.json` changed | Its `spec.md` took the new packet path, so its derived fingerprint was re-derived |
| 7 | The `graph-metadata.json` files of 005, 006 and 014 changed | Their plans took the new packet paths, so their derived file lists and fingerprints were re-derived |
| 8 | The pre-commit hook raised the versions of 14 docs and re-minted both activation manifests | `gate:doc-version-bump` and `gate:route-remint`. The leaf manifest, route sync, playbook and route checks were rerun on the committed state and still pass |

### Key decisions

| Decision | Why |
|----------|-----|
| AUTO-DECISION 10: the `ROUTER.md` intent keys `CREATE`, `RUN`, `SCHEDULE` and `STATUS` stay | `sk-design` pairs the key `FLOWCHART` with the mode `sk-design-diagram`, so the keys are names, not mode ids |
| AUTO-DECISION 11: the vocabulary classes follow the ids, such as `skilled-bot-creation-aliases` | Pass 1's AUTO-DECISION 1 is the precedent, and only `hub-router.json` names them |
| AUTO-DECISION 12: plain-English mode words stay, and so do the scenario titles | D13. Only machine values and backticked ids in a mode context change |
| AUTO-DECISION 13: `description.json` keeps each new name once | Each packet name now equals its mode id, so the two keyword groups collapsed into one |
| AUTO-DECISION 14: the stale authored `compiled/*.json` under `specs/sk-doc/z_archive/` stay | They still name `bots-author` from before pass 1, and the router compiles from the registry and never serves them |
| AUTO-DECISION 15: the benchmark report of 2026-11-28 stays | It is a dated record that still names `author` |
| AUTO-DECISION 16: the `redirectFrom: ["bots-run"]` advisor test fixture stays | It is free text that tests id translation, and names no packet |
| AUTO-DECISION 17: the canary case-id labels stay, such as `schedule-remove-bots-schedule` | Pass 1's AUTO-DECISION 2: the ids are labels and the gold is the mode |

### Verification

| Check | Result |
|-------|--------|
| V-014 packet clean check and V-019 mode-id clean check | Both print nothing |
| Pass 1's V-005 clean-rename check | Prints nothing |
| V-016 route for "create a new bot that summarizes my inbox" | `1`: packet and mode `skilled-bot-creation` |
| V-017 registry map, V-018 changelogs, V-015 links, V-020 siblings | The mapped line, `4`, exit 0 and nothing |
| Seven mirror `--check`s and `compiled-route-sync.cjs --check` | Print nothing |
| Parent-skill check, leaf manifest `--check`, bridges `--check` | `OK`, `OK` and exit 0 |
| Advisor | `/bots:create` rows `3`, routing slice 12 of 12, Python suite 133 passed and 1 failed on its first run (`T243-SA-022`, the native bridge reported its index stale), then 135 passed and 0 failed after `advisor_status` refreshed the local index, and the full vitest suite 3566 passed and 1 failed, the known `doctor-b-advisor-05` that the ledger records |
| Routing baseline | Only `capturedAtSha` changed, so routing accuracy is unchanged |
| Bots runtime | `npm test` 829 of 829 in 57 files, and `npm run typecheck` exits 0, the ledger baseline |
| Playbook and guides | `PASS scenarios=58 violations=0`, and both guides exit 0 |
| Child-write bar | Prints `2` |
| Canary replay through `compiled-route.cjs` | 66 of 69 on HEAD, and 66 of 69 with the same three misses on a full `git archive` of `8081b58630f`: `schedule-and-status-names-no-bot-phrase` and `out-of-domain-in-word-drain-bottleneck` route where they expect a defer, and `forbidden-reject` needs a `constraints` input the CLI replay cannot pass. The rename moved no case |
| `compiled-route-hyphen-parity.test.cjs` | 1 pass and 1 fail on `"~answer needs-you"`, the same failure pass 1 recorded |
| Strict validation | This folder and the 018 parent recursively print `RESULT: PASSED` |

### Review and close

The Fable medium review (Z5) returned `revise` with 1 P1 and 1 P2. Z6 fixed each in its own commit: `2b656d78758` renames the map's `/BOTS:AUTHOR` label and tie-break sentence and adds `-i` to goal criterion 1, and `18c9964c540` completes the 018 file-map row. A second Fable round confirmed both and found one more P1, "Author owns that." in `skilled-bot-execution/SKILL.md`, fixed in `a7d70d6c04d` with `\bAuthor owns\b` added to criterion 1. Each fix's check fails on the commit before it. A case-insensitive sweep of the word `author` found no other old-mode noun: the rest are the user phrase "author a bot", the failure class `'author'`, the playbook file names, the verb and the person. The third round passed with 0 findings. Z7 closed the unit: every acceptance row reads `Met` or `Waived`, and every goal criterion is ticked.
<!-- /ANCHOR:pass-2 -->

---

