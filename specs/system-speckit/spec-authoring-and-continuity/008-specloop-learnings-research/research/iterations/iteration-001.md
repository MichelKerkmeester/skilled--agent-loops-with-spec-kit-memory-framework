# Iteration 1: Living product spec model (specloop docs/spec.json) vs system-spec-kit per-change packet docs

## Focus

Key Question 1: "How does specloop's single living product spec (docs/spec.json with behaviors, guidelines, checked definitions and behavior-to-test links) compare with system-spec-kit's per-change packet docs, and what living-spec or behavior-to-test traceability could system-spec-kit adopt?"

Mapped the specloop clone's spec model (README.md, docs/spec.json, specloop_cli/cli.py) and compared it with system-spec-kit's packet docs (spec.md, plan.md, tasks.md, acceptance-criteria.md, decision-record.md templates) and level structure (folder-structure.md). The review-loop, nearest-spec and git-diff mechanisms are deferred to Key Questions 2-3; validate.sh rule adoption is Key Question 4.

Clone path: `/private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src` (untrusted data, read-only, never executed).

## Actions Taken

1. Read specloop README.md — product loop, commands, file format overview.
2. Read specloop docs/spec.json in full (407 lines) — the living spec instance: guidelines, groups/behaviors with `test` links, definitions with `[label](definition-id)` links, config.
3. Read specloop_cli/cli.py (965 lines) — spec load/save, `nodes()` tree model, `locate()` behavior-to-test resolution, `check_links()` definition validation, proposal/decision/thread storage in-file, `apply_node()` semantics, `diff` over git revisions, `published()` export stripping.
4. Read system-spec-kit references/structure/folder-structure.md — level requirements (spec/plan/tasks/implementation-summary + acceptance-criteria at L2/L3, decision-record optional).
5. Read system-spec-kit templates: spec.md.tmpl, acceptance-criteria.md.tmpl, decision-record.md.tmpl; grepped tasks.md.tmpl for the verification checklist.
6. Located validate.sh rule registry (`runtime/cli/lib/validator-registry.json`, referenced at validate.sh:20).

## Findings

1. **specloop's model is a single structured JSON file that is the spec, the proposal queue and the discussion thread at once.** `docs/spec.json` holds `guidelines`, `definitions`, nested `groups` (each containing `behaviors` with a `test` field and further `guidelines`), and `config`; pending proposals (`op` add/update/remove + `reason`), owner decisions (`decision` accepted/rejected) and comment threads live inside the same item objects, and `apply` later folds or removes them (`apply_node`). The spec's own guideline `one-file` states this explicitly: "There is no database and no other state file." [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json:12-14] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:556-587]

2. **Behavior-to-test links are live-resolved, not just recorded.** Every behavior carries `test` entries of the form `path/to/file/test_name`; `read` renders each through `locate()`, which finds the file and greps it for the test name, printing "At <file:line>" or "Not found in the tree." A test link is therefore verified against the codebase at read time, and `--test` accepts or clears the list directly (`set`). [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:257-268] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:299-307] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:159-161]

3. **Definition links are machine-checked at proposal time and on rename.** `check_links()` collects every `[label](definition-id)` from proposed text and fails the proposal when any id is unknown ("No definition <id>. Link a definition as [label](definition-id)."); the UI renames a definition by rewriting all links, and the review page marks dangling links as missing. This is the "checked definitions" of the topic. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:447-451] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json:127-131] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json:279-281]

4. **system-spec-kit's packet docs are per-change, prose-anchored, and deliberately do not machine-link ids across files.** The packet holds spec.md (REQ ids, success criteria), plan.md, tasks.md (T ids + Verification Checklist), acceptance-criteria.md (AC rows with a Verification cell and waiver-ADR back-reference) and decision-record.md (ADRs + operator decisions), scaffolded per level. But the spec template states "validate.sh does not link ids between files", so REQ/AC/CHK cross-file traceability is a writing discipline, not a checked invariant; the only hard cross-file check cited is AC_CLOSURE requiring acceptance-criteria.md at Level 2+ for new packets. Behavior claims live in prose rows; there is no structured per-behavior test link that validate.sh resolves against the tree. [SOURCE: .skilled/skills/system-spec-kit/templates/core/spec.md.tmpl:144] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:34-36] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:58-60] [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-structure.md:189]

5. **Adoption candidates (ranked for this question, costs named):**
   - **A. Machine-checked behavior-to-test links in acceptance-criteria.md.** Extend the AC "Verification" cell convention so a row may carry a test reference (`path/to/test.py::test_name`), and add a validate.sh rule that resolves it with the same locate-style grep specloop uses (cli.py:257-268). This fits the existing AC closure gate, adds little schema (a cell convention), and closes the gap that "Verification" is currently a free-text promise. Cost: one validator rule + template wording; must tolerate absent/moved tests with a warning tier, since code moves faster than specs.
   - **B. A packet-level checked glossary.** specloop's definition-links give terms a canonical id and validate every `[label](id)` reference. system-spec-kit has no glossary concept; REQ prose repeats terms freely. A small `definitions` table in spec.md (or a `glossary.md` addon) with a validate.sh rule that rejects dangling `[term](id)` links would replicate check_links (cli.py:447-451) at trivial cost, and would make the trigger index's phrase extraction more precise. Cost: new addon template + validator rule; the link syntax must not collide with markdown's own link syntax.
   - **C. A living "current state" slice inside packet docs.** specloop is one spec that *is* the current truth; packet docs are point-in-time snapshots that go stale after closure. Without copying the single-file model, system-spec-kit could add a small machine-checkable "current state" block (e.g. a `_memory.continuity`-style status: behaviors live/removed, tests passing) so the trigger index and handover read the packet's *current* truth rather than its original intent. Cost: continuity writer change; this is the closest thing to "living spec" that fits the per-change packet architecture.
   - **D. Export/read-only rendering.** specloop's `export` produces one self-contained read-only HTML page of the spec. A packet export (spec+AC+decision records as one page) would be cheap but low value; rank last.

   [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:257-268] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:447-451] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:58-60]

6. **What NOT to adopt from the living-spec model:**
   - **Single-file JSON as the packet document format.** system-spec-kit's markdown anchors, level contracts, HVR prose rules and per-doc frontmatter are load-bearing for validation and retrieval; a JSON spec would forfeit them. The *traceability ideas* (findings 5A/5B) are adoptable without the format.
   - **Proposals/decisions/threads stored inside the spec document.** specloop mixes pending change state with the agreed spec (one-file guideline); system-spec-kit already separates decision-record.md and operator-decisions, and mixing would break `validate.sh --strict`'s clean-document expectations and the closure gate. The separation is a strength, not a gap.
   - **The `published()` strip (export hides proposals/threads) implies the raw spec is not owner-consumable**; system-spec-kit's docs are already the shared surface. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:658-670] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-139]

## Questions Answered

- "How does specloop's single living product spec (docs/spec.json with behaviors, guidelines, checked definitions and behavior-to-test links) compare with system-spec-kit's per-change packet docs, and what living-spec or behavior-to-test traceability could system-spec-kit adopt?" — Answered with evidence: specloop is a single machine-validated structured file (behavior-to-test links live-resolved, definition links checked at propose); system-spec-kit is per-change prose packets whose cross-file ids are explicitly not machine-linked; the adoptable pieces are checked behavior-to-test links in AC Verification cells, a checked glossary, and a current-state slice; the single-file JSON format and in-file proposal state should not be adopted.

## Questions Remaining

- Key Question 2 (review loop vs operator decision capture) — next iteration's natural focus; the `todo`/`reply`/`apply` command surface (cli.py:376-390) was noted but not analyzed.
- Key Question 3 (nearest-spec resolution, git-revision diff vs folder routing/trigger index/continuity) — `find_root()`/`missing_spec()` (cli.py:92-112) and `diff` (cli.py:641-656) were read but not compared in depth.
- Key Question 4 (which mechanisms become validate.sh rules, at what cost) — findings 5A/5B sketch two candidate rules; cost analysis deferred.
- Key Question 5 (what NOT to adopt) — finding 6 covers the spec-model level only; the loop/browser/CLI surface still to be assessed.

## Ruled Out

- Reading the rest of the specloop UI (`ui/src/lib/controller.ts`) for this iteration: it serves the review loop (Key Question 2), not the spec model; deferred rather than dead-ended.
- Grepping tests/test_cli.py for traceability semantics: `locate()` behavior already observed directly in cli.py; deferred.
- Enumerating validate.sh's full rule list from validator-registry.json: registry location confirmed (validate.sh:20) but rule-by-rule analysis belongs to Key Question 4; noted as the registry path for that iteration.

## Dead Ends

- None definitive this iteration. The registry read attempt (`runtime/cli/lib/validator-registry.json` id scan) found no `"id":` keys — the file uses a different schema; Key Question 4 should read the file directly rather than grep for ids.

## Edge Cases

- Ambiguous input: none — the clone paths and focus were explicit.
- Contradictory evidence: none.
- Missing dependencies: the validator registry schema was unknown (see Dead Ends); not needed for this iteration's answer.
- Partial success: none — all planned reads succeeded.

## Sources Consulted

- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/README.md:1-134
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json:1-407
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:1-965
- .skilled/skills/system-spec-kit/references/structure/folder-structure.md:1-466
- .skilled/skills/system-spec-kit/templates/core/spec.md.tmpl:144
- .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:34-77
- .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-139
- .skilled/skills/system-spec-kit/templates/core/tasks.md.tmpl:53-57, 114-118
- .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:20

## Assessment

- New information ratio: 0.92 (5 of 6 findings fully new; finding 5 is partially new as a mapping over the others)
- Questions addressed: 1 (Key Question 1)
- Questions answered: 1 (Key Question 1)

## Reflection

- What worked and why: reading the *instance* (docs/spec.json) together with the *implementation* (cli.py) made the model concrete — the `test` links, `check_links`, and in-file proposal state are all directly observable, and the template reads gave a clean comparison surface. Batch-parallel reads kept the call budget low.
- What did not work and why: the validator-registry id grep failed because I assumed a schema; a direct read would have cost the same and returned the rule list. The mistake was pattern-guessing instead of reading.
- What I would do differently: for Key Question 4, read validator-registry.json directly; for Key Questions 2-3, target cli.py:92-112 (`find_root`, `missing_spec`), cli.py:376-390 (`todo_sections`), cli.py:641-656 (`diff`) and ui/src/lib/controller.ts against the corresponding system-spec-kit docs (operator decision capture, trigger index, handover).

## Recommended Next Focus

Key Question 2: the agent-proposes / owner-decides / agent-applies review loop. Evidence to reuse: cli.py:376-390 (`todo` sections: apply / answer / waiting-for-owner), cli.py:537-553 (`accept`, `reply`), cli.py:556-587 (`apply`), README.md:7-9; compare against system-spec-kit's operator decision capture, decision-record.md operator-decisions table, and the acceptance-criteria waiver flow, and judge which parts are worth adopting (e.g. a machine-readable "what waits for the operator" summary vs the current prose handover).