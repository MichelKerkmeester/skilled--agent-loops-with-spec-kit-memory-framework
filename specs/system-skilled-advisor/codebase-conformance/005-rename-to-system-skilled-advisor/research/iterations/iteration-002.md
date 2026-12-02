# Iteration 2: Routing and identity rebuild surfaces

## Focus

Which routing and identity surfaces key on the old skill_id, and what exact rebuild regenerates each?

## Actions Taken

- Read the config, state log, strategy and registry before choosing this focus. The config enables progressive synthesis.
- Searched graph-metadata and mode-registry files, then traced the advisor graph and trigger-index rebuild owners.
- Counted literal system-skill-advisor matches in the focused identity and generated-data files. Counts below are occurrences, not distinct dependencies.
- Confirmed the iteration-002 narrative, delta and research.md did not exist before writing.

## Findings

1. **The advisor's source identity is held by two graph-metadata files.** The advisor metadata sets skill_id to system-skill-advisor and contains 14 literal old-name matches, including key_files and entity paths. The sk-code metadata has one incoming prerequisite edge targeting that id. These are must-change machine inputs. If the skill root moves while either source record stays stale, the graph can retain the old id or paths. [SOURCE: .skilled/skills/system-skill-advisor/graph-metadata.json:3] [SOURCE: .skilled/skills/system-skill-advisor/graph-metadata.json:154] [SOURCE: .skilled/skills/sk-code/graph-metadata.json:36]

2. **The mode-registry matches are path references, not a second skill_id.** system-deep-loop/mode-registry.json contains two old-root paths under driftGuard. They should move with the test path. cli-external-orchestration/mode-registry.json contains one old-root path only inside its descriptive text about the advisor scorer. Update the first as a stale machine-readable pointer and the second as prose. The direct consumer of the driftGuard field was not traced here, so whether a stale value fails loudly or silently remains UNKNOWN. [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:17] [SOURCE: .skilled/skills/system-deep-loop/mode-registry.json:26] [SOURCE: .skilled/skills/cli-external-orchestration/mode-registry.json:5]

3. **The SQLite advisor graph must be rebuilt from graph metadata.** The documented order backs up skill-graph.sqlite, runs advisor_rebuild and skill_graph_scan through node .skilled/bin/skill-advisor.cjs, then runs skill_graph_validate and advisor_status. This keeps the short skill-advisor CLI unchanged. The separate compiled scripts/skill-graph.json is regenerated with python3 .skilled/skills/system-skill-advisor/runtime/scripts/skill_graph_compiler.py --export-json. [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:23] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:94] [SOURCE: .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml:104] [SOURCE: .skilled/commands/doctor/scripts/skill-graph-freshness.cjs:193]

4. **The trigger index and three sidecars are one generated set.** One run of node .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs rebuilds trigger-index.json, corpus-manifest.json, generation-diagnostics.json and phrase-variants.json from trigger_phrases across specs and live skill, hook and changelog roots. The focused literal counts are 1,114 in trigger-index.json, 1,759 in corpus-manifest.json, 650 in generation-diagnostics.json and 186 in phrase-variants.json. These generated outputs can still contain old names from frozen specs. Five acceptance fixtures are historical snapshots with no runtime readers, so do not treat those as generated sidecars. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:20] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:81] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:95] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs:93] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs:468]

5. **Retrieval guards and sk-doc snapshots need separate handling.** sweep-lane-residue.mjs has an old runtime path-segment constant and service-name constant. Its exact-path lane allowlist has 5 old-name occurrences, and residue-allowlist.json has 8. The trigger-index outputs are checked structurally, not exempted by those rows. The sk-doc durable-directory-manifest has 48 old-name matches and baseline-readme-verdicts has 60. Those are test inventory data; their refresh owner was not established in this iteration. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs:193] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs:233] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md:99] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/lane-residue-allowlist.json:117] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/residue-allowlist.json:137] [SOURCE: .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json:691] [SOURCE: .skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json:7788]

6. **Existing citation redirects need a targeted review, and frozen source records stay put.** cite-drift-redirects.json has 83 literal old-name matches. One entry maps .opencode/skills/system-skill-advisor/mcp-server/ to .opencode/skills/system-skill-advisor/runtime/. If that historical citation should follow the root rename, update the redirect destination to the new runtime path, not the frozen source docs. This corrects iteration 1's broader statement that the redirect matches were only old specs paths. relocation-ledger.json has one old-name match in a specs path relocation and remains frozen. The full set of historical citations covered by redirects was not enumerated. [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:432] [SOURCE: .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:433] [SOURCE: .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json:160] [SOURCE: .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json:161]

## Questions Answered

- Partially resolved the routing and identity question: source graph identity and the database and trigger-index rebuilds are verified.
- No full strategy key question is closed in this iteration. The exact driftGuard consumer, sk-doc snapshot refresh command, complete frozen-history redirect coverage and runtime dist build command remain open.

## Questions Remaining

- Which runtime mirrors, symlinks, user-level copies and linked-project install paths name the skill?
- Which old-name hits inside the skill tree are live self-paths versus prose, while preserving the short skill-advisor token?
- Which sk-doc inventory and consumer-matrix generator owns the root snapshots, and how much frozen history is covered by redirect rules?
- What exact runtime package command rebuilds dist after the root rename?

## Ruled Out

- A global replacement remains unsafe because frozen specs, changelogs, benchmark reports and historical fixtures must keep their captured text.

## Dead Ends

- None.

## Edge Cases

- Ambiguity: the driftGuard field is a machine-readable path, but its direct consumer and miss behavior were not verified.
- Contradictory prior evidence: iteration 1 described cite-drift redirects as only spec-path mappings. The current file also contains an OpenCode runtime-path redirect, so the earlier description was too broad.
- Missing dependencies: the sk-doc snapshot refresh owner and full redirect coverage were not established.
- Partial success: graph source and rebuild ownership were established; secondary test and history surfaces remain for follow-up.

## Sources Consulted

- .skilled/skills/system-skill-advisor/graph-metadata.json
- .skilled/skills/sk-code/graph-metadata.json
- .skilled/skills/system-deep-loop/mode-registry.json
- .skilled/skills/cli-external-orchestration/mode-registry.json
- .skilled/commands/doctor/assets/doctor-skill-advisor-rebuild.yaml
- .skilled/commands/doctor/scripts/skill-graph-freshness.cjs
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/README.md
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/generate-trigger-index.mjs
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/sweep-lane-residue.mjs
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/lane-residue-allowlist.json
- .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/residue-allowlist.json
- .skilled/skills/sk-doc/scripts/tests/code-folder/durable-directory-manifest.json
- .skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json
- .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json
- .skilled/skills/sk-doc/shared/scripts/relocation-ledger.json

## Assessment

- New information ratio: 0.875
- Questions addressed: routing identity sources; advisor graph, compiled JSON graph and trigger-index rebuild ownership
- Questions answered: no full strategy question; the current identity and rebuild sub-scope is documented
- Findings: four (three new, one partially new)

## Reflection

- What worked and why: following the metadata source to the documented rebuild workflow separated source edits from derived database and index outputs.
- What did not work and why: literal search alone cannot establish whether path-valued metadata is consumed or whether historical citations are covered; those need the corresponding readers and path-resolution tests.
- What I would do differently: trace the driftGuard and sk-doc snapshot consumers before classifying their failure mode.

## Recommended Next Focus

Which runtime mirrors, symlinks, user-level copies and linked-project install paths name the skill?

## SCOPE VIOLATIONS

- None. No researched target outside this packet was modified.
