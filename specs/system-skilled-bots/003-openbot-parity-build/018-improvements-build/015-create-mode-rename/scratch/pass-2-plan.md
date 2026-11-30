# Pass 2 plan: the skilled-bot names

**Outcome (2026-11-30):** the operator picked option B, "B) Folders and mode ids", and the live docs carry it. Each packet folder and its mode id take one name, so B's mode ids equal the folder names. Section 5 below was drafted for A, and its B delta in 5.7 is what landed.

Draft only. Nothing in this file is live yet. The live docs of this folder (`goal.md`, `spec.md`, `tasks.md`, `acceptance-criteria.md`, `decision-record.md` and `implementation-summary.md`) stay as pass 1 left them until the operator picks a scope.

- Worktree base: `8081b58630f` on `worktrees/607-openbot-018-015-skilled-bot-names`, cut from `system-skilled-bots`.
- Pass 1 merged at `bd3433033ee`.
- Written 2026-11-30 by the unit orchestrator, plan-only run.
- Handoff marker: HANDOFF PASS-2-SCOPE. The operator picks A, B or C before any rename runs.

---

## 1. The name map

The operator's decisions of 2026-11-30 fix these four names.

| Today's packet | New packet | Today's mode id | Today's command |
|---|---|---|---|
| `bots-create` | `skilled-bot-creation` | `create` | `/bots:create` |
| `bots-run` | `skilled-bot-execution` | `run` | `/bots:run` |
| `bots-schedule` | `skilled-bot-scheduling` | `schedule` | `/bots:schedule` |
| `bots-status` | `skilled-bot-status` | `status` | `/bots:status` |

`skilled-bot` appears nowhere in `.skilled` today outside the hub name `system-skilled-bots`, so the new names collide with nothing. No validator enforces a packet prefix: `parent-skill-check.cjs` and the `sk-create-skill` scripts hold no hub-prefix rule.

---

## 2. Inventory

### 2.1 Method

All counts were taken at `8081b58630f`, from the worktree root, over `README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe .github specs` with `--hidden` and `node_modules` excluded. `rg` does not follow symlinks, so `.claude/skills` and `.opencode/commands/bots` (both links into `.skilled`) count once.

The token classes keep packet references apart from command-derived ones. That split matters, because the advisor and the prompt mirrors key on the command and not on the packet.

| Class | What it catches |
|---|---|
| PKT | The packet name: paths, `packet` and `packetSkillName` values, SKILL `name:`, prose such as `the bots-run mode contract` |
| CMD | The slash command |
| CMDID | The advisor's command inventory ids, derived from the command |
| ASSET | The command asset file names |
| SLASH | The prompt-mirror command form, such as `/bots-create`, inside a runtime folder |
| WFM | The mode id as a machine key: `"workflowMode"` and the playbook's `` workflowMode` is `X` ``. The occurrence counts in 2.3 add `ownerMode`, `publicMode`, `expectedModes`, `routerSignals` keys and `tieBreak` |
| PROSE | The mode id in prose, only in files that name `system-skilled-bots` or `bots:`. A heuristic, so treat it as an estimate |

The regexes, runnable as written. T008 copies this block. A table cell would turn each `|` into `\|`, which PCRE reads as a literal pipe, so the regexes live here and not in the table above (pass 1 deviation 6).

```bash
R=(README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe .github specs)
E=(-P -c --hidden --glob '!**/node_modules/**' --glob '!.git/**')
# PKT as counted in 2.2. The pass-2 clean check V-014 adds (?<![\w-]) in front, which also skips the canary case-id label.
rg "${E[@]}" -e '(?<!command-)(?<!prompts/)(?<!commands/)(?<![\s`(\["]/)bots-(create|run|schedule|status)(?![-\w]|\.md)' "${R[@]}"
rg "${E[@]}" -e 'bots:(create|run|schedule|status)\b' "${R[@]}"                                  # CMD
rg "${E[@]}" -e 'command-bots-(create|run|schedule|status)\b' "${R[@]}"                           # CMDID
rg "${E[@]}" -e 'bots-(create|run|schedule|status)-(auto|confirm|presentation)' "${R[@]}"         # ASSET
rg "${E[@]}" -e '/bots-(create|run|schedule|status)\b' .codex .pi .dsh/prompts .vibe/prompts     # SLASH
rg "${E[@]}" -e '"workflowMode"\s*:\s*"(create|run|schedule|status)"|workflowMode` is `(create|run|schedule|status)`|"expectedModes"\s*:\s*\[[^\]]*"(create|run|schedule|status)"|"publicMode"\s*:\s*"(create|run|schedule|status)"|system-skilled-bots/(create|run|schedule|status)/' "${R[@]}"   # WFM
rg -l --hidden --glob '!**/node_modules/**' -e 'system-skilled-bots' -e 'bots:' "${R[@]}" | xargs rg "${E[@]}" -e '(?i)\b(the |`)?(create|run|schedule|status)`? (mode|modes|signal|packet)\b'   # PROSE
```

The counts were taken before this draft existed. Re-running the PKT line now gives 318 files and 1314 lines in place of 317 and 1281, because this file joins group 8a.

Counts are matching lines per file, as `rg -c` reports them. A minified JSON file counts one line however many hits it holds, so the occurrence counts for those files are listed separately in 2.3.

### 2.2 Counts by surface group

Files and matching lines, as `files/lines`. A dash means none.

| # | Group | PKT | CMD | CMDID | ASSET | SLASH | WFM | PROSE |
|---|---|---|---|---|---|---|---|---|
| 1 | Mode packets `bots-create/`, `bots-run/`, `bots-schedule/` and `bots-status/` (23 files in all: 5, 7, 5 and 6) | 17/37 | 16/23 | - | - | - | - | 19/64 |
| 2 | Hub registry and router: `mode-registry.json`, `hub-router.json`, `command-metadata.json`, `description.json`, `graph-metadata.json`, `leaf-manifest.json`, `SKILL.md`, `ROUTER.md` | 8/66 | 5/24 | - | 1/4 | - | 2/8 | 2/9 |
| 3 | Commands and assets: `.skilled/commands/bots/` (4 command files, 12 assets), `/doctor:bots` and its 3 assets, `.skilled/commands/README.txt` | 13/57 | 16/66 | - | 13/41 | - | - | 13/19 |
| 4 | Runtime mirrors: 16 prompt mirrors (`.codex`, `.pi`, `.dsh`, `.vibe` `prompts/bots-*.md`), 8 command links (`.claude/commands/bots/*.md`, `.cursor/commands/bots-*.md`), 8 skill links (`.dsh/skills/bots-*`, `.vibe/skills/bots-*`), 1 folder link (`.opencode/commands/bots`) | - | - | - | - | 16/24 | - | - |
| 5 | Advisor sources and bridges, canary, compiled routes, manifests, retrieval fixtures (served copies under `.skilled`) | 7/69 | 8/115 | 7/69 | - | - | 1/1 | 3/30 |
| 5b | Authored routing copies under `specs/sk-doc/z_archive/.../011-system-skilled-bots/` (canary and 5 compiled files) | 6/6 | 3/3 | - | - | - | 4/4 | - |
| 6 | Docs: hub `README.md`, guides, feature catalog, playbook, `ARCHITECTURE.md`, `assets/architecture-map.html`, changelog, root `README.md`, `.skilled/skills/README.txt`, `runtime/lib/README.md`, `scripts/README.md` | 28/56 | 12/25 | - | - | - | 7/24 | 21/43 |
| 7 | Runtime code, tests and crate docs: `runtime/tests/cli-run.vitest.ts` and three `bots-tui` READMEs | 4/4 | - | - | - | - | - | 1/1 |
| 8a | This folder, 015 itself | 10/45 | 8/37 | - | 7/14 | - | 4/8 | 9/25 |
| 8b | The 018 siblings' plans (detail in 2.5) | 14/39 | 9/25 | - | 4/7 | - | 5/7 | 6/10 |
| 8c | History: every other spec under `specs/` | 210/902 | 28/266 | 8/85 | 4/40 | - | 21/100 | 61/152 |

Group 8c is spec history. It stays as written under every option, the same rule D4 applies to changelog history, so it adds to no option's blast radius.

File and link names that carry a mode name: 4 packet folders, 4 command files, 12 command assets, 16 prompt mirrors, 8 command links, 8 skill links and 4 packet changelog entries whose frontmatter trigger phrases read `"bots-run v1.0.0.0"` and the like.

### 2.3 Occurrence counts in files that `rg -c` undercounts

| File | Packet occurrences | Mode-id occurrences |
|---|---|---|
| `hub-router.json` | 4 `resources` paths | 8 ids (4 `routerSignals` keys and 4 `tieBreak` entries) and 16 class-name references (`create-aliases`, `create-workflow` and the rest) |
| `mode-registry.json` | 12 (`packet`, `packetSkillName` and `advisorRouting.packetSkillName` per mode) | 4 |
| `command-metadata.json` | 12 | 4 `ownerMode` |
| `description.json` | 4 | 4 |
| `leaf-manifest.json` (generated) | 4 | 4 |
| `command-bridges.generated.json` (generated) | none | 4 `ownerMode` |
| `command-attach.ts`, the generated mode-command block that `derive-command-bridges.cjs` writes | none | 4 |
| Canary `canary-cases.v1.json`, served copy | 1 case-id label | 68 |
| Canary, authored copy under `specs/sk-doc/z_archive/` | 1 case-id label | 68 |
| Authored compiled routes (`policy.json`, `destination-graph.json`, `advisor-projection.json`, `route-gold.typed.json`, `PolicyCardV1.md`), all generated by `compiled-route-sync.cjs` | 135 `packetId` and `qualifiedId` occurrences | 261 |
| Playbook, 6 hub-routing scenario files and the playbook index | 12 | 42 |
| `test_skill_advisor.py` | 2, a synthetic `redirectFrom: ["bots-run"]` fixture | 2 |

### 2.4 What the counts show

- The advisor never names a packet. Its 7 files carry the command (`/bots:create`) and the command-derived id (`command-bots-create`), and `command-attach.ts` maps the mode id to the command. Renaming the packet folders leaves the advisor's sources alone.
- The prompt mirrors and the command links take their names from the command, not the packet. `.codex/prompts/bots-create.md` names `/bots-create`. They change only if the commands change.
- The DeepSeek Harness and Vibe skill links are named after each packet SKILL.md `name` (`.vibe/SYNC.md`: "named by that skill's frontmatter `name`"). They change with the packet.
- The compiled route prints the packet as well as the mode. Today `compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest"` prints `"packetId":"bots-create"` beside `"workflowMode":"create"`.
- `runtime/tests/cli-run.vitest.ts` line 43 reads a reference by its packet path (`'..', '..', 'bots-run', 'references', 'run-queue-and-answer.md'`). So a packet rename touches a runtime test.

### 2.5 The 018 siblings

| Child | Status | What it names |
|---|---|---|
| 005-recipe-gallery | Draft | `bots-create/SKILL.md`, `bots-create/references/bot-definition.md`, `bots-create-auto.yaml`, `bots-create-presentation.txt` and `/bots:create` (6 files) |
| 006-declared-workflows | Draft | `bots-create/references/bot-definition.md` (4 files) |
| 014-trigger-extensions | Draft | `bots-create/references/bot-definition.md` (4 files) |
| 016-guide-refresh | Draft | `/bots:create` only (2 files) |
| 017-architecture-map | Complete | `evidence/plan-conflicts.md` names `.dsh/skills/bots-create` and `.vibe/skills/bots-create` (history), and `spec.md` names `/bots:create` |
| 018 parent `spec.md` | - | Line 89 names `.skilled/skills/system-skilled-bots/bots-create/` in its file-ownership table |

005, 006 and 014 will write into `bots-create/references/bot-definition.md`. Under every option their plans must name the new packet path before they build, or they write a path that no longer exists.

---

## 3. How the other parent hubs name their modes

Read from each hub's `mode-registry.json` at `8081b58630f`.

| Hub | Packet prefix | `workflowMode` | Commands |
|---|---|---|---|
| `cli-external-orchestration` | `cli-` | equals the packet (`cli-codex`) | none |
| `cli-classifier` | `cli-` | equals the packet (`cli-jev`) | none |
| `mcp-tooling` | `mcp-` | equals the packet (`mcp-figma`) | none |
| `mcp-browser-use` | `mcp-` | equals the packet (`mcp-chrome-devtools`) | none |
| `sk-code` | `sk-code-` | equals the packet (`sk-code-review`) | none |
| `sk-design` | `sk-design-` | equals the packet (`sk-design-chart`) | `/design:chart`, `/design:diagram`, `/design:extract` |
| `sk-doc` | `sk-create-` | equals the packet, except `sk-create-skill-parent`, which multiplexes onto `sk-create-skill` | `/create:readme`, `/create:sk-skill` and 11 more |
| `system-deep-loop` | `deep-` | short (`research`, `review`) | `/deep:research`, `/deep:review` |
| `system-skilled-bots` | `bots-` | short (`create`, `run`, `schedule`, `status`) | `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status` |

What this shows:

- The prefix is a family stem, not always the hub name: `deep-` under `system-deep-loop` and `sk-create-` under `sk-doc`. `skilled-bot-` under `system-skilled-bots` fits that pattern.
- Seven hubs use `workflowMode` equal to the packet. `system-deep-loop` is the only other hub with short ids beside prefixed packets, and the bots hub mirrors it today.
- No hub puts a packet name in a command. All four command-owning hubs keep a short word after the namespace. `/create:sk-skill` does not read `/create:sk-create-skill`, and `/deep:research` does not read `/deep:deep-research`. So option C's `/bots:skilled-bot-creation` has no precedent.
- The doctrine in `.skilled/skills/sk-doc/sk-create-skill/references/parent-skill/parent-skills-nested-packets.md` calls `workflowMode` the "stable public hub/mode key" (section 4) and says "Workflow packet folders use the hub's naming convention. Prefix workflow packets when the hub family uses a prefix" (section 8). The packet carries the family name and the mode id is the stable key.

---

## 4. Three scope options

### Option A: rename the packet folders only

**What changes.** The four packet folders move by `git mv` to the new names. `packet`, `packetSkillName` and `advisorRouting.packetSkillName` in `mode-registry.json` follow, and so do each packet SKILL.md `name:`, its README, ROUTER and current changelog entry (trigger phrases included). Every path that names a packet folder follows too: the hub files, the command assets, `/doctor:bots`, the docs, the runtime test, the crate READMEs and the durable-directory manifest. The generators then rebuild the leaf manifest, the compiled routes (135 `packetId` occurrences), the activation manifest, the trigger index, the retrieval fixtures and the 8 DeepSeek Harness and Vibe skill links.

**What stays.** The mode ids `create run schedule status`, the commands `/bots:*`, their command files and assets, the 16 prompt mirrors, the 8 command links and every advisor source.

**Blast radius.** About 75 live files edited by content (groups 1, 2, 3, 6 and 7, plus the durable-directory manifest), 4 folder moves holding 23 files, 8 links renamed by their sync scripts and about 10 generated files rebuilt. That is about 220 hand-edited live lines (37 in the packets, 62 in the hub files, 57 in the commands, 56 in the docs, 4 in the runtime test and crate docs and 4 in the durable-directory manifest) plus the generated ones. The advisor's 7 source files are not touched, and the routing baseline is recaptured only as a regression guard.

**D-rows touched.** It amends D2 (packet folder `$SK/bots-create/`) and D4 (the packet changelog that takes the name is now each of the four). It reuses D3, D5 and D6. D7 and D8 stay as written.

**REQ rows touched.** REQ-004's packet half (`ls $SK/bots-create/SKILL.md`), REQ-009's skill-link half and REQ-010. REQ-003, REQ-006, REQ-007 and REQ-008 become regression guards that must still pass.

**Pass-1 checks that stop passing.** AC-004's `ls $SK/bots-create/SKILL.md`, AC-009's `test -L .dsh/skills/bots-create && test -L .vibe/skills/bots-create`, goal criterion 2's `ls .../bots-create/SKILL.md`, and tasks.md CHK-011, CHK-023 and CHK-026. Goal criterion 7 and AC-013 (no row reads `Unmet`) also stop holding the moment the new rows land `Unmet`, and that is true under every option. Section 5.8 lists the closure fields that reopen with them.

**Does it break what users type?** Not the slash commands. `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status` stay, and so do the alias phrases, the `bots.cjs` verbs and the `bots/<id>/BOT.md` layout. It does change the skill name a user invokes by name in DeepSeek Harness and Vibe, where `.vibe/SYNC.md` confirms each link is named from SKILL.md `name` (`bots-run` becomes `skilled-bot-execution`). `.pi/skills`, `.devin/skills`, `.claude/skills` and `.opencode/skills` link the whole skills tree, so any of those runtimes that lists nested SKILL.md files by `name` shows the new name too. That is unverified for each of the four. It also breaks any personal note or script that holds a `.skilled/skills/system-skilled-bots/bots-*/` path.

**Risks.** The compiled policy hash changes, so the activation manifest must be re-minted by `compiled-route-manifest.cjs refresh` (pass 1 deviation 8). The authored canary copy under `specs/sk-doc/z_archive/` is the source that sync copies over the served one (deviation 9), though under A only its compiled siblings change. The routing baseline must be recaptured after route sync and the manifest refresh, never before (deviation 7). Three of the four mode ids no longer echo their packet suffix (`run` and `skilled-bot-execution`). The registry allows that: `folder == packetSkillName` is the only folder rule, and `sk-doc` already pairs `/create:sk-skill` with `sk-create-skill`.

### Option B: A, and also rename the `workflowMode` ids

**What changes on top of A.** The four ids become the packet names (`skilled-bot-creation` and the rest), which matches the seven hubs whose id equals the packet. That reaches `mode-registry.json` (4), the `hub-router.json` `routerSignals` keys and `tieBreak` (8) and, by pass 1's AUTO-DECISION 1 precedent, the 16 class-name references (`create-aliases` to `skilled-bot-creation-aliases`). It also reaches `command-metadata.json` `ownerMode` (4), `description.json` (4), both canary copies (68 each), the playbook expected signals (42 in 7 files) and the `test_skill_advisor.py` fixture (2). The generators then rebuild the leaf manifest, the compiled routes (261 mode-id occurrences), `command-bridges.generated.json` (4 `ownerMode`) and the generated block of `command-attach.ts` (4).

**Prose.** Prose such as "the run mode" either becomes "the skilled-bot-execution mode" or stays descriptive. Renaming it adds about 166 live prose lines in about 60 files, which roughly triples B's hand-edited size. This is an open choice, recorded as AUTO-DECISION 9.

**Blast radius.** About 490 live mode-id occurrences on top of A's. About 150 of them are hand-edited: 68 in the authored canary, 42 in the playbook, 24 in the router, 12 across the registry, `command-metadata.json` and `description.json`, and 2 in the advisor test. The rest come from generators: 261 in the compiled routes, 68 in the served canary that sync copies, and 12 in the leaf manifest, the bridges and `command-attach.ts`. Up to 166 prose lines come on top. The advisor's scorer and command tables are still not hand-edited, because their mode keys come from generators.

**D-rows touched.** It amends D2 (mode id `create`) and D7 (the plain create prompt now routes to `skilled-bot-creation`), plus everything A amends.

**REQ rows touched.** REQ-004 in full, REQ-006 (V-006 greps `"workflowMode":"create"`), REQ-007's routing slice and REQ-008, plus everything A touches.

**Pass-1 checks that stop passing.** A's list, plus AC-004's mode half, AC-006 and V-006, goal criteria 2 and 3, and tasks.md CHK-012.

**Does it break what users type?** Not the slash commands, and nothing in typing beyond A. It does change router JSON, which any script that reads `compiled-route.cjs` output relies on, and it changes the public mode key that the doctrine calls stable.

**Trap.** A bare-word search for `run`, `status` or `schedule` hits protected text: the `bashAllowlist` entries (`node .skilled/bin/bots.cjs status` and the other verbs), the `bots.cjs` subcommands, the alias phrases users type ("run the bot", "bot status") and the `'author'`-style failure classes. B's clean check must key on JSON structure (`"workflowMode"`, `"ownerMode"`, `"publicMode"`, `expectedModes`, `routerSignals` keys, `tieBreak`), never on the bare word. D13 below protects those strings.

### Option C: B, and also rename the commands

**Command form.** `/bots:skilled-bot-creation` repeats the family stem after a namespace that already says bots, and no hub does that (section 3). The natural form moves the stem into the namespace and keeps the short verbs: `/skilled-bot:create`, `/skilled-bot:run`, `/skilled-bot:schedule` and `/skilled-bot:status`, in a new `.skilled/commands/skilled-bot/` folder. No existing namespace holds a hyphen, and whether every runtime accepts one is unverified. A live check would settle it: `/doctor:runtime-mirrors` plus one invocation in each runtime.

**What changes on top of B.** The 4 command files and 12 assets move. The 16 prompt mirrors and 8 command links are re-generated under new names. Every advisor source changes: `command-prompts.jsonl` (12 lines), `scoring-compatibility.json` (20), `skill_advisor.py` (8), `projection.ts` (12) and `command-attach.ts` (12), plus the `command-bots-*` ids (69 lines in 7 files). The bridges and baseline are regenerated. So are `/doctor:bots`, the root README's command list, the 005 plan's asset names and every guide that names a command.

**Blast radius.** On top of B: about 75 more live files edited, 16 command files and assets moved, 24 prompt mirrors and links regenerated, and about 390 more lines (256 CMD, 69 CMDID, 45 ASSET and 24 SLASH). And the advisor's routing accuracy has to be re-baselined, not just regression-checked.

**D-rows touched.** It amends D2 in full (command, command file and assets) and D7, plus everything B amends.

**REQ rows touched.** It touches every one of REQ-003 to REQ-010.

**Pass-1 checks that stop passing.** B's list, plus AC-003, AC-007 (`"expected_command":"/bots:create"` prints `3`), AC-009's prompt mirrors, AC-010 (`/bots:create` in `USER-GUIDE.md`), goal criterion 4 and CHK-009.

**Does it break what users type?** Yes. Every user's `/bots:*` muscle memory and every doc or script that types a bots command breaks, and pass 1's rename of `/bots:author` to `/bots:create`, merged one day earlier, is renamed again.

### Recommendation: option A

1. **It meets the operator's reason where users meet the name.** Users make their own bots as `bots/<id>/BOT.md` and pass them to a command as an argument (`/bots:run <id>`). A user meets a shipped mode as a named thing in three places: the skill list of a runtime (the DeepSeek Harness and Vibe skill links, named from SKILL.md `name`), the packet folder in the tree and the `packetId` in router output. Option A renames all three. The slash commands sit under the `bots` namespace and name a verb, so they never read as a user's bot.
2. **It follows the repo's hub convention.** The family stem goes on the packet folder, which is how `system-deep-loop` pairs `deep-research` with the id `research` and the command `/deep:research`. The bots hub already follows that pattern, and A keeps it. Under the doctrine the mode id is the "stable public hub/mode key", and no hub puts a packet name in a command.
3. **It keeps the blast radius to the hub's own tree.** A leaves the advisor's sources, the prompt mirrors and the command links alone, and it breaks no slash command. It needs the same three ordering lessons pass 1 learned, which are written into the task order below.

If the operator wants the router's mode key to carry the system-part name too, B is the coherent next step, and it is safe with the D13 protection and the structure-keyed check. C is not recommended: it has no precedent in the repo, a hyphenated namespace is unverified across runtimes, and it renames a command that merged a day earlier.

---

## 5. Draft reopening of 015 (written for option A)

The drafts below assume A. Section 5.7 lists the deltas for B and C.

### 5.1 `goal.md` amend

**Objective, appended sentence:**

> Then, as a second pass, give the four shipped mode packets the `skilled-bot-` family name, `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`, by a clean rename with no alias. The mode ids and the `/bots:*` commands stay, so the modes read as system parts beside the bots users write.

**New decisions rows:**

| ID | Decision |
|----|----------|
| D9 | Amends D2's packet folder. The four mode packets are renamed with no alias: `bots-create/` to `skilled-bot-creation/`, `bots-run/` to `skilled-bot-execution/`, `bots-schedule/` to `skilled-bot-scheduling/` and `bots-status/` to `skilled-bot-status/`. `packet`, `packetSkillName`, `advisorRouting.packetSkillName` and each SKILL.md `name:` match the folder. ADR-002 records it. |
| D10 | The mode ids `create`, `run`, `schedule` and `status`, the commands `/bots:create`, `/bots:run`, `/bots:schedule` and `/bots:status`, their command files and `bots-*-auto.yaml`, `bots-*-confirm.yaml` and `bots-*-presentation.txt` assets, the prompt mirrors and the command links all stay. |
| D11 | Amends D4. Each packet's `changelog/v1.0.0.0.md` is its only entry, so all four take the rename, trigger phrases included. The hub changelog names no packet and stays. |
| D12 | D3, D5 and D6 hold for pass 2. The generator order follows pass 1's evidence: route sync, then `compiled-route-manifest.cjs refresh` for the activation manifest, then the baseline recapture as a regression guard. |
| D13 | Protected strings never change: the `bashAllowlist` entries, the `bots.cjs` verbs, the alias phrases users type, `bots/<id>/BOT.md`, the `bots-tui` crate, the `bots-runtime.yml` workflow, the `command-bots-*` advisor ids, the canary case-id labels and the synthetic `redirectFrom` fixture in `test_skill_advisor.py`. |
| D14 | Spec history stays as written. The Draft children 005, 006 and 014 and the 018 parent's ownership table re-point to the new packet path in a cross-unit write that the top orchestrator gates. 017's `evidence/plan-conflicts.md` stays as written. |

**Rewritten completion criterion 2.** It is unchecked until pass 2 verifies it.

> - [ ] `node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.length,m.map(x=>x.workflowMode+'='+x.packet).join(' '))"` prints `4 create=skilled-bot-creation run=skilled-bot-execution schedule=skilled-bot-scheduling status=skilled-bot-status`, and `ls .skilled/commands/bots/create.md .skilled/commands/bots/assets/bots-create-auto.yaml .skilled/commands/bots/assets/bots-create-confirm.yaml .skilled/commands/bots/assets/bots-create-presentation.txt .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md .skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md` exits 0.

**New completion criteria 8 to 10:**

> - [ ] The pass-2 clean check prints nothing: `rg -l -P --hidden -e '(?<![\w-])(?<!prompts/)(?<!commands/)(?<![\s`(\["]/)bots-(create|run|schedule|status)(?![-\w]|\.md)' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots --glob '!**/node_modules/**' --glob '!**/changelog/**' --glob '!**/tests/python/test_skill_advisor.py'; find .skilled/skills/system-skilled-bots .dsh/skills .vibe/skills -maxdepth 1 -name 'bots-*'`
> - [ ] `node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"packetId":"skilled-bot-creation","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"create"'` prints `1`, `(cd .skilled/skills/system-skilled-bots/runtime && npm test)` passes 829 of 829 and `(cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck)` exits 0 with 0 errors, the ledger baseline.
> - [ ] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename/evidence/review.md` prints at least `2`, so pass 2's review is recorded beside pass 1's.

**Criterion 7 is unchecked on reopen.** Its text stays, but its `no row reads Unmet` clause is false once AC-014 to AC-023 land `Unmet`, so it reads `- [ ]` until pass 2 closes. Criteria 1 and 3 to 6 hold under A unchanged. They stay checked, and pass 2 re-runs them as regression guards. The durable slice is already 5897 characters, and `goal.cjs packet` reports `packet_budget=unknown` for this nested child, so the amend replaces criterion 2 rather than adding a criterion beside it. `check-goal.cjs` must still print `RESULT: PASSED (5/5 checks)`.

### 5.2 `decision-record.md`: ADR-002 draft

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| ADR-002 | 015 reopens for a second pass. The four mode packets take the `skilled-bot-` family name, `skilled-bot-creation`, `skilled-bot-execution`, `skilled-bot-scheduling` and `skilled-bot-status`, by a clean rename with no alias. The mode ids and the `/bots:*` commands stay (scope A, pending the operator's pick). | Users make their own bots, so the shipped modes should read as system parts. The operator chose the names, the run mode's name and the reopening of 015 over a new 018 child. | ADR-001's packet folder name `bots-create/`. The rest of ADR-001 stands. | D9 to D14, REQ-011 to REQ-018, AC-014 to AC-023 |

Appendix entry, copied as given:

```text
ADR-002
Question: what to call the four shipped bots modes, which name the run mode takes, and where the work lands.
Options: not passed to this record.
Answers (2026-11-30, AskUserQuestion):
Prefix but lets follow this convention:skilled-bot-creation,skilled-bot-scheduling, skilled-bot-startup, skilled-bot-status, something that can start with skilled-bot and ends with a word that fits at the end so create-skilled-bot makes sense if you use it at start so thats why i suggest skilled-bot-creation
skilled-bot-execution (Recommended)
Second pass in 015
```

The scope pick (A, B or C) joins this appendix once the operator answers HANDOFF PASS-2-SCOPE.

### 5.3 `spec.md` amend

- **Status:** `Complete` becomes `In Progress` until pass 2 closes. The Phase Context gains a "Pass 2" paragraph that restates D9 and D10.
- **Measured Behavior, pass 2 block:**

```text
$ node -e "console.log(require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes.map(m=>m.workflowMode+'='+m.packet).join(' '))"
create=bots-create run=bots-run schedule=bots-schedule status=bots-status
$ node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest"
{"hubId":"system-skilled-bots","action":"route","selectionKind":"single","targets":[{"backendKind":"template-scaffold","packetId":"bots-create","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"create"}],...}
```

- **Files to Change, pass 2 rows:** the four folder moves, then the hub files `mode-registry.json`, `hub-router.json`, `command-metadata.json`, `description.json`, `graph-metadata.json`, `SKILL.md` and `ROUTER.md`, the 8 command assets, 4 command files and `/doctor:bots` (packet paths inside, names unchanged), the docs of group 6, `runtime/tests/cli-run.vitest.ts` and the three `bots-tui` READMEs, `durable-directory-manifest.json`. From their generators come `leaf-manifest.json`, the compiled routes, the activation manifest and its authored copy, the trigger index, the three retrieval fixtures and the 8 skill links.
- **New REQ rows**, which continue the sequence:

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-011 | Rename 2 | T008 lists every live file that names a mode packet on the base, with the regex it used | `rg -c . $F/scratch/pass-2-inventory.txt` prints at least `79` |
| REQ-012 | Rename 2 | The packets carry the new names and the mode ids stay | Rewritten goal criterion 2 |
| REQ-013 | Rename 2 | No live file outside a changelog names an old packet, and no folder or link holds one | V-014 prints nothing |
| REQ-014 | Rename 2 | The DeepSeek Harness and Vibe skill links carry the new names, and the command surfaces stay | V-015 exits 0, and V-009 prints nothing |
| REQ-015 | Rename 2 | The compiled route names the new packet and the mode is unchanged | V-016 prints `1` |
| REQ-016 | Rename 2 | Nothing pass 1 built regresses: commands, advisor, hub check, runtime | AC-003's `ls` exits 0, AC-007's three checks pass, V-008 prints `1`, `npm test` passes 829 of 829 and `npm run typecheck` exits 0 with 0 errors |
| REQ-017 | Rename 2 | The playbook and both guides still pass | 58 scenarios with 0 violations, and both guide validators exit 0 |
| REQ-018 | Rename 2 | The Draft siblings name the new packet path (cross-unit, gated) | `rg -l 'bots-create/' $N/005-recipe-gallery $N/006-declared-workflows $N/014-trigger-extensions $N/spec.md` prints nothing |

### 5.4 `tasks.md`: pass 2 tasks

Pass 1's T000 to T006 and Z2 to Z4 stay `[x]`.

- [ ] T007 Record `Base2: <sha>` in `implementation-summary.md` and re-run the pass-2 Measured Behavior block. Verify: `sed -n 's/^Base2: //p' $F/implementation-summary.md` prints a sha, and the registry still prints `create=bots-create ...`.
- [ ] T008 [W1] Write `scratch/pass-2-inventory.txt` by running the fenced regex block of section 2.1 as written, never retyped from a table. Verify: REQ-011.
- [ ] T009 [W2] Orchestrator: `git mv` the four packet folders. Then one Vibe worker per hub file: `mode-registry.json`, `hub-router.json`, `command-metadata.json`, `description.json`, `graph-metadata.json`, `SKILL.md` and `ROUTER.md`. Verify: rewritten goal criterion 2.
- [ ] T010 [W2] [P] One worker per file in the packets (SKILL, README, ROUTER, current changelog, `terminal-screen.md`). Verify: V-014 lists no file under the four new folders.
- [ ] T011 [W2] [P] One worker per command file, command asset and `/doctor:bots` file, packet paths and prose only, no file renamed. Verify: V-014 lists no file under `.skilled/commands`, and AC-003's `ls` exits 0.
- [ ] T012 [W2] [P] One worker per doc file of group 6 and the three crate READMEs, a mechanical name change only. Verify: V-014 lists none of them, and REQ-017.
- [ ] T013 [W2] [P] `runtime/tests/cli-run.vitest.ts` and `durable-directory-manifest.json`. Verify: `(cd $RT && npm test)` passes 829 of 829 and `(cd $RT && npm run typecheck)` exits 0 with 0 errors, the ledger baseline (`npm 57/829, typecheck 0`).
- [ ] T014 [W3] Orchestrator, generators in this order: `generate-leaf-manifest.cjs --write $SK`, `sync-skills-dsh.cjs`, `sync-skills-vibe.cjs`, `compiled-route-sync.cjs`, then `compiled-route-manifest.cjs refresh` and the copy over its authored twin if the sync stops on a policy hash. Then `derive-command-bridges.cjs --check` (it must print no change), `capture-command-routing-baseline.mjs --write` (a regression guard, so the diff must be empty) and `generate-trigger-index.mjs`. Verify: V-009, V-014, V-015, V-016 and REQ-016.
- [ ] T015 [W2] Orchestrator: `ARCHITECTURE.md` and `assets/architecture-map.html` take the packet names, and the decision table gains a row reading "The four mode packets take the skilled-bot family name, and the mode ids and commands stay", `Accepted`. Verify: V-014 lists neither file.
- [ ] T016 [B] Cross-unit, gated on the top orchestrator: re-point the plans of 005, 006 and 014 and line 89 of the 018 parent `spec.md` to the new packet path. Verify: REQ-018.
- [ ] Z5 Fable 5.2 medium, one pass over `git diff <Base2>..HEAD`, adding rows to `evidence/review.md`. Verify: new criterion 10.
- [ ] Z6 Vibe fix workers, one commit per finding, as Z3. Verify: `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- [ ] Z7 Orchestrator: gates, acceptance rows and `implementation-summary.md` "Pass 2" section. Verify: AC-013.

| Wave | Workers | Tasks |
|---|---|---|
| W1 | 1 | T008 |
| W2 | one per file, all disjoint (about 75) | T009 to T013 and T015, after the orchestrator's `git mv` |
| W3 | orchestrator | T014 |
| W4 to W6 | as pass 1 | Z5, Z6, Z7 |

### 5.5 Acceptance rows

Pass 1's AC-001 to AC-013 keep their status (`Met`, and AC-001 `Waived`). One line is added under their evidence block:

> AC-002 to AC-013 were observed at `bd3433033ee`, the pass 1 merge. Pass 2 renames the packet folders and the skill links, so AC-004's `ls $SK/bots-create/SKILL.md` and AC-009's `.dsh/skills/bots-create` and `.vibe/skills/bots-create` links name pass 1 paths. AC-016 and AC-017 check those surfaces now.

New rows:

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-014 | REQ-011 | Given the base, When T008 runs, Then it lists every live file that names a mode packet | `rg -c . $F/scratch/pass-2-inventory.txt` prints at least `79` | Unmet | - |
| AC-015 | REQ-012 | Given the registry and the skill root, When both are read, Then the packets carry the new names and the ids stay | V-017 below prints the mapped line, the four `ls` exit 0, and V-018 below prints `4` | Unmet | - |
| AC-016 | REQ-013 | Given the repository, When it is searched outside the changelogs and history, Then no file, folder or link names an old packet | V-014 below prints nothing | Unmet | - |
| AC-017 | REQ-014 | Given the runtime folders, When their links are tested, Then the skill links carry the new names and the command surfaces stay | V-015 below exits 0, and V-009 prints nothing | Unmet | - |
| AC-018 | REQ-015 | Given a plain create request, When it is routed, Then the route names `skilled-bot-creation` with mode `create` | V-016 below prints `1` | Unmet | - |
| AC-019 | REQ-016 | Given pass 1's surfaces, When their checks re-run, Then none regresses | AC-003's `ls` exits 0, AC-007's checks pass, V-008 prints `1`, `npm test` passes 829 of 829 and `npm run typecheck` exits 0 with 0 errors | Unmet | - |
| AC-020 | REQ-017 | Given the playbook and guides, When validated, Then they pass | `PASS` with `scenarios=58` and `violations=0`, and both guide validators exit 0 | Unmet | - |
| AC-021 | REQ-018 | Given the Draft siblings, When searched, Then none names the old packet path | The REQ-018 check prints nothing | Unmet | - |
| AC-022 | Gate | Given the pass 2 diff, When Fable medium reads it, Then it records a pass | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-023 | Gate | Given the goal, When `check-goal.cjs` runs, Then it passes | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs $F` prints `RESULT: PASSED (5/5 checks)` | Unmet | - |

AC-021 may close `Waived` against ADR-002 only if the top orchestrator assigns T016 to the sibling units themselves. AC-013 stays the strict-validation gate for the whole folder.

**V-014.** The pass-2 clean check. At `8081b58630f` it prints 87 lines: 75 files from `rg` and 12 folders and links from `find` (the 4 packet folders and the 8 DeepSeek Harness and Vibe skill links). The 75 files are the 79 live files of the inventory minus the four that D13 protects: the canary case-id label `schedule-remove-bots-schedule` in both canary copies, the generated `route-gold.typed.json` that carries the label, and the advisor test fixture.

```bash
rg -l -P --hidden -e '(?<![\w-])(?<!prompts/)(?<!commands/)(?<![\s`(\["]/)bots-(create|run|schedule|status)(?![-\w]|\.md)' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots --glob '!**/node_modules/**' --glob '!**/changelog/**' --glob '!**/tests/python/test_skill_advisor.py'; find .skilled/skills/system-skilled-bots .dsh/skills .vibe/skills -maxdepth 1 -name 'bots-*'
```

The `(?<![\w-])` lookbehind already skips the canary label, so V-014 does not glob the canary or `route-gold.typed.json` out. A real `packetId` that lands in either file later still shows.

**V-018.** D11's changelog entries. It prints `4` when each packet's current entry names its new packet.

```bash
for n in creation execution scheduling status; do rg -l "skilled-bot-$n" .skilled/skills/system-skilled-bots/skilled-bot-$n/changelog/v1.0.0.0.md; done | rg -c .
```

**V-015.** The skill links moved and the command surfaces stayed.

```bash
for n in skilled-bot-creation skilled-bot-execution skilled-bot-scheduling skilled-bot-status; do test -L .dsh/skills/$n && test -L .vibe/skills/$n || exit 1; done; for n in create run schedule status; do test -L .claude/commands/bots/$n.md && test -L .cursor/commands/bots-$n.md && ls .codex/prompts/bots-$n.md .pi/prompts/bots-$n.md .dsh/prompts/bots-$n.md .vibe/prompts/bots-$n.md >/dev/null || exit 1; done
```

**V-016.** The routed packet.

```bash
node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "create a bot that posts a daily digest" | rg -c '"packetId":"skilled-bot-creation","packetKind":"workflow","skillId":"system-skilled-bots","workflowMode":"create"'
```

**V-017.** The registry map.

```bash
node -e "const m=require('./.skilled/skills/system-skilled-bots/mode-registry.json').modes;console.log(m.map(x=>[x.workflowMode,x.packet,x.packetSkillName].join('=')).join(' '))"
```

It prints `create=skilled-bot-creation=skilled-bot-creation run=skilled-bot-execution=skilled-bot-execution schedule=skilled-bot-scheduling=skilled-bot-scheduling status=skilled-bot-status=skilled-bot-status`.

### 5.6 `implementation-summary.md`

A new "Pass 2" section holds `Base2:`, its files table, deviations and AUTO-DECISIONS. Pass 1's sections stay as written. Status returns to `Complete` only when AC-014 to AC-023 read `Met` or `Waived`.

### 5.7 Deltas if the operator picks B or C

**B adds:**

- **D15:** amends D2 and D7. The mode ids become the packet names, and so do the `hub-router.json` keys, `tieBreak` and class names. The check keys on JSON structure only, and D13 protects every bare verb.
- **Rewritten goal criterion 3 and V-006:** the route prints `"workflowMode":"skilled-bot-creation"`.
- **REQ-019 and AC-024:** a structure-keyed mode-id check in two parts. Both were run at `8081b58630f`. The `rg` part needs `-U`, because the canary spreads `expectedModes` arrays over several lines and a single-line search misses all 68 ids. It lists 18 files today: both canary copies, the 4 authored compiled files, the 7 playbook files, `mode-registry.json`, `command-metadata.json`, `leaf-manifest.json`, `command-bridges.generated.json` and `test_skill_advisor.py`. The `node` part covers what `rg` cannot key on, the `hub-router.json` keys and `tieBreak` (today `create run schedule status | status create schedule run`), the `description.json` keyword list and the generated `command-attach.ts` block. After B, both parts print nothing.

```bash
rg -l -U -P --hidden --glob '!**/node_modules/**' -e '"(workflowMode|ownerMode|publicMode)"\s*:\s*"(create|run|schedule|status)"|"expectedModes"\s*:\s*\[[^\]]*"(create|run|schedule|status)"|workflowMode` is `(create|run|schedule|status)`|/(create|run|schedule|status)/(bots|skilled-bot)-' README.md .skilled .claude .opencode .codex .cursor .pi .devin .dsh .vibe specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots
node -e "const r=require('./.skilled/skills/system-skilled-bots/hub-router.json'),d=JSON.stringify(require('./.skilled/skills/system-skilled-bots/description.json')),ids=['create','run','schedule','status'];const bad=[...Object.keys(r.routerSignals),...r.routerPolicy.tieBreak].filter(k=>ids.includes(k));for(const i of ids)if(d.includes('\"'+i+'\"'))bad.push('description:'+i);if(bad.length)console.log(bad.join(' '))"
rg -c -U -P "'system-skilled-bots': \{\s*'(create|run|schedule|status)'" .skilled/skills/system-skill-advisor/runtime/lib/command-attach.ts
```

- **The C check was also run at `8081b58630f`.** `rg -l -P --hidden --glob '!**/node_modules/**' -e 'bots:(create|run|schedule|status)\b|command-bots-(create|run|schedule|status)\b|bots-(create|run|schedule|status)-(auto|confirm|presentation)|(?<![\w.-])/bots-(create|run|schedule|status)\b' <the same live roots>` lists 81 files today, and C must bring it to none. That would be REQ-020 and AC-025.
- **Tasks:** both canary copies, the 7 playbook files and the `test_skill_advisor.py` fixture. The generator step adds `derive-command-bridges.cjs` (writing, no longer `--check`) and a real baseline recapture.

**C adds:**

- **D16:** the commands move to `/skilled-bot:create`, `/skilled-bot:run`, `/skilled-bot:schedule` and `/skilled-bot:status`, under `.skilled/commands/skilled-bot/`.
- **Rewritten goal criteria 2 and 4, and AC-003, AC-007, AC-009 and AC-010 pinned to `bd3433033ee`.**
- **REQ-020 and AC-025:** the C check above prints nothing.
- **Tasks:** every advisor source, the mirrors and the 005 plan's asset names, plus a live per-runtime check of the hyphenated namespace before W2.

### 5.8 Closure fields that reopen

Pass 1 set these to closed. The first live edit of pass 2 flips them together, so no doc in this folder claims a different completion state from the others, and pass 2's Z7 flips them back.

| File | Field | Pass 1 value | On reopen |
|---|---|---|---|
| `spec.md` | Metadata Status | `Complete` | `In Progress` |
| `acceptance-criteria.md` | Metadata Status | `Complete` | `In Progress` |
| `acceptance-criteria.md` | Closure Statement | `Closeable: Yes` | `Closeable: No`, naming AC-014 to AC-023 as open |
| `implementation-summary.md` | Metadata Status, `completion_pct` | `Complete`, `100` | `In Progress`, a pass-2 figure |
| `goal.md` | Criteria 2 and 7 | `[x]` | `[ ]` (5.1) |
| `goal.md` | Progress rows "Build" and "Acceptance criteria" | `Done` | `In progress`, naming pass 2 |
| `tasks.md` | Verification Summary | 10 of 10, 13 rows | Totals that include T007 to T016, Z5 to Z7 and AC-014 to AC-023 |
| 018 parent map | Status of 015 | set by pass 1's Z4 | `In Progress`. That is a write outside this folder, so the top orchestrator makes it or approves it, like T016 |

---

## 6. AUTO-DECISIONS

1. **The inventory splits packet references from command-derived ones.** That split is what shows the advisor, the prompt mirrors and the command links depend on the command, not the packet. `command-bots-*` ids, `/bots-*` mirror commands and `bots-*-{auto,confirm,presentation}` asset names are counted as command surfaces.
2. **Group 8c, spec history, counts in no option.** It is listed for completeness and stays as written, like changelog history under D4.
3. **The recommendation is A.** The reasons are in section 4.
4. **C's proposed form is `/skilled-bot:<verb>`, not `/bots:skilled-bot-creation`.** No hub repeats a packet stem in a command. The hyphenated namespace is marked unverified.
5. **Pass 1's AC rows keep their status, pinned to `bd3433033ee` by one evidence line.** Their stale commands are not rewritten, so the operator's "keep pass 1's rows Met" holds and the live checks sit in new rows.
6. **Goal criterion 2 is rewritten in place and unchecked, not duplicated.** The durable slice is already 5897 characters with budget `unknown`, and a duplicate criterion would keep a stale check open forever.
7. **The canary case-id label `schedule-remove-bots-schedule` and the `redirectFrom: ["bots-run"]` advisor test fixture stay.** This follows pass 1's AUTO-DECISION 2, which kept canary ids as labels. The fixture is free text that tests translation and names no packet. V-014 globs both out.
8. **The sibling re-point (T016) is a cross-unit write marked `[B]`, gated on the top orchestrator.** 015's unit owns no file in 005, 006, 014 or the 018 parent.
9. **Under B, prose such as "the run mode" stays descriptive by default.** Only machine keys change. Renaming prose would add about 166 lines, and the operator can ask for it.
10. **Under B, the vocabulary classes follow the ids (`skilled-bot-creation-aliases`).** This follows pass 1's AUTO-DECISION 1.
11. **ARCHITECTURE.md gains one decision-table row and no `[planned: ...]` tag.** 017 is Complete, and pass 2 adds no connection, only names.
12. **The pass 2 review counts as a second `| fable | medium | pass |` row in the same `evidence/review.md`.** So the pass-2 gate checks for at least `2`.
13. **Deviation: the orchestrator wrote this draft and the inventory itself, not a Vibe worker.** The unit brief says doing a task yourself instead of dispatching it is a deviation to report. The run is plan-only, and its only write is this one scratch file.
14. **V-014 globs out only the advisor test fixture.** The `(?<![\w-])` lookbehind already skips the canary label, so the canary and `route-gold.typed.json` stay inside the check, where a future real `packetId` would still show.
15. **The runtime gate adds `npm run typecheck`, at the ledger baseline of 0 errors, beside the 829 tests.** A runtime test file changes under every option.

---

## 7. Appendix: live files by group

Groups 1 to 7 and 8b at `8081b58630f`, as `PKT/CMD/ASSET/WFM` matching lines. Group 8c is left out (section 2.2).

```text
G1 .skilled/skills/system-skilled-bots/bots-create/{SKILL.md 1/2,README.md 2/2,ROUTER.md 3/1,changelog/v1.0.0.0.md 3/1}
G1 .skilled/skills/system-skilled-bots/bots-run/{SKILL.md 1/2,README.md 2/1,ROUTER.md 3/1,changelog/v1.0.0.0.md 3/1}
G1 .skilled/skills/system-skilled-bots/bots-schedule/{SKILL.md 1/2,README.md 2/2,ROUTER.md 3/1,changelog/v1.0.0.0.md 3/1}
G1 .skilled/skills/system-skilled-bots/bots-status/{SKILL.md 1/2,README.md 2/2,ROUTER.md 3/1,changelog/v1.0.0.0.md 3/1,references/terminal-screen.md 1/0}
G2 .skilled/skills/system-skilled-bots/{mode-registry.json 12/4/0/4,hub-router.json 4/4,command-metadata.json 12/8/4,description.json 4,graph-metadata.json 16,leaf-manifest.json 4/0/0/4,SKILL.md 10/4,ROUTER.md 4/4}
G3 .skilled/commands/bots/{create,run,schedule,status}.md 3/3/8 each
G3 .skilled/commands/bots/assets/bots-{create,run,schedule,status}-{auto,confirm}.yaml 5 or 6 PKT each, -presentation.txt 10 CMD each
G3 .skilled/commands/doctor/bots.md 1, doctor-bots-{auto,confirm}.yaml 0/1, doctor-bots-presentation.txt 0/2, .skilled/commands/README.txt 0/5/1
G4 .{codex,pi,dsh,vibe}/prompts/bots-{create,run,schedule,status}.md (SLASH only), .claude/commands/bots/*.md and .cursor/commands/bots-*.md (links to the command), .dsh/skills/bots-* and .vibe/skills/bots-* (links to the packet)
G5 system-skill-advisor: runtime/lib/command-attach.ts 0/12, runtime/lib/scorer/projection.ts 0/12, scripts/command-bridges/command-bridges.generated.json 0/28, scripts/command-bridges/scoring-compatibility.json 0/20, scripts/routing-accuracy/command-prompts.jsonl 0/12, scripts/routing-accuracy/command-routing-baseline.json 0/21, scripts/skill_advisor.py 0/8, tests/python/test_skill_advisor.py 2/0
G5 system-spec-kit: runtime/data/trigger-index.json 15, runtime/cli/retrieval/fixtures/{corpus-manifest.json 23,generation-diagnostics.json 8,phrase-variants.json 16/2}
G5 .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json 4
G5 .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/fixtures/canary-cases.v1.json 1 (label), and 013-live-activation/activation/system-skilled-bots/manifest.json (policy hash, re-minted)
G5b specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/009-parent-hub-rollout/011-system-skilled-bots/{fixtures/canary-cases.v1.json,compiled/policy.json,compiled/destination-graph.json,compiled/advisor-projection.json,compiled/route-gold.typed.json,compiled/PolicyCardV1.md}
G6 .skilled/skills/system-skilled-bots/{README.md 5/1,INSTALL-GUIDE.md 4,USER-GUIDE.md 4/1,ARCHITECTURE.md 15/8,assets/architecture-map.html 4/2,changelog/v1.0.0.0.md 0/1,runtime/lib/README.md 1,scripts/README.md 1}
G6 feature-catalog/{feature-catalog.md 0/1,definition/bot-definition-contract.md 2/3,hub-routing/four-mode-hub-routing.md 0/1,conversations/bot-conversations.md 1,runs/bot-runner.md 1/2,scheduling/launchd-installer.md 1/2,status/status-and-inbox-report.md 0/2,status/status-index.md 1}
G6 manual-testing-playbook/{manual-testing-playbook.md WFM 6,hub-routing/{author-new-bot,run-answer-question,run-named-bot,schedule-weekday-bot,status-bot-inbox,status-last-run}.md 1 PKT and 3 WFM each,bot-authoring/author-and-check-bot.md 1,manual-run/{answer-resumes-parked-run,manual-run-completes,needs-you-park-and-hold}.md 1 each,schedule-lifecycle/{pause-and-disable-switches,schedule-install-held-and-removed}.md 1 each,status-and-inbox/{status-json-open-item,status-stale-and-rebuild}.md 1 each}
G6 README.md 1/1, .skilled/skills/README.txt 1
G7 .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts 1, .skilled/crates/bots-tui/{README.md,design/README.md,tests/fixtures/payloads/README.md} 1 each
G8b 018/005-recipe-gallery/{spec,plan,tasks,goal,acceptance-criteria,implementation-summary}.md, 018/006-declared-workflows/{spec,plan,tasks,implementation-summary}.md, 018/014-trigger-extensions/{spec,plan,tasks,implementation-summary}.md, 018/016-guide-refresh/{spec,implementation-summary}.md, 018/017-architecture-map/{spec.md,evidence/plan-conflicts.md}, 018/spec.md
```
