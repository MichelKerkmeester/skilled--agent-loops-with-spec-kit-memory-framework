# Iteration 4: Which specloop mechanisms could become new or stronger validate.sh rules, and at what cost?

## Focus

Key Question 4: which specloop mechanisms could become new or stronger validate.sh rules (checked definitions, verified behavior-to-test links), and at what cost? Read `runtime/cli/lib/validator-registry.json` directly (schema differs from id-based expectations, per iteration-1 exhausted-approaches) and map specloop's `check_links`/`locate`/`test` verification (cli.py:257-268, 447-451) onto validate.sh's existing rule families; running adoption candidates A (AC test links) and B (checked glossary) from iteration 1.

The iteration-1 registry grep found no `"id":` keys and deferred rule-by-rule analysis here; this iteration reads the registry and the two closest rule scripts directly, plus the specloop verification machinery, to ground the cost answer in the actual rule architecture.

## Actions Taken

1. Read the full validator registry (`runtime/cli/lib/validator-registry.json`, 44 rules) — rule schema is `rule_id`/`aliases`/`script_path`/`severity`/`category`/optional `flags`/`strict_only`; no test-resolution rule exists; `SPEC_DOC_INTEGRITY`, `AC_COVERAGE`, `MEASURED_BEHAVIOR`, `SOURCE_TAGS`, `LINKS_VALID` are the closest families.
2. Read validate.sh head (lines 1-120) — it is a registry-driven front-end that auto-lists rules from the registry and delegates every decision to the orchestrator; it implements no rules of its own.
3. Read specloop `cli.py:240-474` — verified `search()` (grep for symbol), `locate()` (path-split walk-up + testFolders fallback), `test_lines()` (live "At <file:line>" / "Not found in the tree." rendering), `check_links()` (proposal-time hard block on unknown definition ids), `undecided()` (blocks re-proposal on unapplied decisions), `set_fields()` (`--test` state mutation).
4. Read `rules/check-ac-coverage.sh` (603 lines) — the existing evidence-resolution machinery: `has_file_line` regex, `_ac_analyze_canonical`/`_ac_analyze_traceability` (Verification cell and tasks.md Verification Checklist parsing), `_ac_file_has_line` + `_ac_citation_resolves` (file:line existence verification).
5. Read `rules/check-spec-doc-integrity.sh` (202 lines) — inline markdown reference extraction requires a `.md` target; no glossary-id syntax can collide with it.

## Findings

1. **AC_COVERAGE already resolves Verification evidence to file:line existence — the delta to specloop's `locate()` is symbol-level verification, not a new rule.** `_ac_analyze_canonical` counts an acceptance-criteria row covered when its Verification cell carries a `path:line` citation (`has_file_line`, check-ac-coverage.sh:293, 341-342), and `_ac_citation_resolves`/`_ac_file_has_line` verify the file exists and has that line number (check-ac-coverage.sh:438-457, 416-436). The tasks.md Verification Checklist traceability path uses the same pattern (`class` tested/partial + `has_file_line`, check-ac-coverage.sh:397-403). specloop's `locate()` goes one step further: it greps the target file for the test symbol, so `path/to/file/test_name` proves the *symbol*, not just a line (cli.py:257-268, `search()` at cli.py:251-254). [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:293,341-342,397-403,416-436,438-457] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:251-268]

2. **Costed upgrade path for iteration-1 candidate A (behavior-to-test links): small, not a new rule.** The Verification cell convention `path/to/test.py::test_name` plus a symbol grep in the existing resolver covers the gap: parse the `::`-suffix in `has_file_line`/`cited_in`, add a `search()`-style helper next to `_ac_file_has_line` (check-ac-coverage.sh:416-436 is a ~20-line template for it), and add template wording to the acceptance-criteria.md Verification cell (the cell already accepts free text with path:line, so no schema change; acceptance-criteria.md.tmpl:34-36). Severity must be warn-tier and **decoupled from the coverage denominator**: if symbol verification fed the covered count, a moved test would silently drop coverage and flip the floor math (`SPECKIT_AC_COVERAGE_FLOOR`, check-ac-coverage.sh:38-47). Warn-tier precedent exists (SOURCE_TAGS, MEASURED_BEHAVIOR, LINKS_VALID in validator-registry.json:225-247, 435-444), and the advisory/enforce flag pattern (validator-registry.json:77-82) gives the opt-out. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:38-47,416-436] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:257-268]

3. **Checked definitions (iteration-1 candidate B) is a new concept plus a rule — medium cost — and provably does not collide with SPEC_DOC_INTEGRITY's link extraction.** specloop's `check_links()` fails a proposal whose text links an unknown definition id (`sys.exit("No definition <id>. Link a definition as [label](definition-id).")`, cli.py:447-451, invoked at propose time cli.py:462,469). system-spec-kit has no definitions concept (finding 1-7). The adoption: a `definitions` table (spec.md addon or glossary.md) + a rule validating `[label](id)` targets against it. Collision check: SPEC_DOC_INTEGRITY's extractor only treats `[label](target)` as a reference when the target contains `.md` (check-spec-doc-integrity.sh:93 reference-definition format, :104 inline format), so a `[term](definition-id)` target passes through untouched and a glossary rule can claim that syntax. Cost: glossary addon template + registry entry + rule script (~150-200 lines by the check-spec-doc-integrity.sh:1-202 analogy) + template wording. Backward compatibility: fire only when a definitions block exists, so existing packets (which have none) are unaffected. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:447-451,462,469] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh:93,104] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:344-352]

4. **Rule-registration cost is structural and small: one registry entry + one script; the front-end needs no change.** A rule is a registry row (`rule_id`, `aliases`, `script_path`, `severity`, `category`, optional `flags`, optional `strict_only`; validator-registry.json:1-445) plus a `rules/*.sh` bash script or a `validation/*.ts` strict-only TS rule (CONTINUITY_FRESHNESS, GENERATED_METADATA_INTEGRITY at validator-registry.json:402-433). validate.sh auto-lists registry rules in its help (validate.sh:41-58) and delegates all rule decisions to the orchestrator (validate.sh:7-10, 20-22), deliberately implementing no rules of its own. The strict-only tier is the low-risk landing zone for new rules: they run under `--strict` only, so normal validation is unaffected. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:1-445] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:7-10,20-22,41-58]

5. **Specloop's proposal-time hard-block timing is not adoptable as a validate.sh rule; document-time warn is the fit.** `check_links` and `undecided()` fire at proposal time inside the CLI state machine (`undecided()` sys.exits when a decided proposal waits to be applied, cli.py:408-412; check_links sys.exits on unknown ids, cli.py:447-451). validate.sh validates documents on disk, and system-spec-kit has no pending-proposal state — mixing it in would break clean-document expectations (finding 1-12) and the loop's state machine was already ruled out (finding 2-1). The document-time analog of a proposal-time block is a warn-tier dangling-link rule. Likewise the read-time rendering (`test_lines` printing "At <file:line>" / "Not found in the tree.", cli.py:299-307) and the `--test` set/clear CLI (`set_fields`, cli.py:400-405) are UX and state mutation, not validation gates — the *check* behind them (symbol grep) is what transfers, per finding 2. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:299-307,400-412,447-451] [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (findings 1-12, 2-1, reused)]

6. **specloop's `testFolders` config indirection is not worth adopting; packet-relative citations already resolve.** `locate()` falls back to a `config.testFolders` map keyed by the first path segment when the direct path does not exist (cli.py:263-268). AC_COVERAGE already resolves folder-relative citations against the packet folder first and the repo root second (`_ac_citation_resolves`, check-ac-coverage.sh:450-456). A global folder map adds an indirection layer and a second source of truth for a case the existing resolution order already handles; skip it. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:263-268] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:450-456]

## Questions Answered

- Which specloop mechanisms could become new or stronger validate.sh rules (for example checked definitions or verified behavior-to-test links), and at what cost?

Answer: (a) behavior-to-test link verification — upgrade the existing AC_COVERAGE evidence resolution with symbol-level grep (small cost: `::test_name` convention + one resolver helper + template wording, warn-tier, decoupled from the coverage floor); (b) checked definitions — new glossary concept + rule (medium cost: addon template + registry entry + ~150-200-line rule script, backward-compatible by firing only when a definitions block exists, provably no collision with SPEC_DOC_INTEGRITY's `.md`-only extraction); (c) proposal-time hard-block timing, read-time rendering, `--test` CLI mutation and `testFolders` indirection are NOT adoptable as rules, with reasons. Registration cost structure is one registry entry + one script, no front-end change; strict-only TS tier is the low-risk landing zone.

## Questions Remaining

- Which specloop mechanisms should Skilled NOT adopt, and why? (Key Question 5 — next focus)

## Ruled Out

- Enumerating validate.sh's rule list by grep for `"id":` keys — the registry uses `rule_id`; direct read was the correct approach and returned the full list (per iteration-1 exhausted-approaches note).
- Reading the remaining check-ac-coverage.sh tail (lines 543-603, remediation/exit plumbing) — the run_check structure and coverage math are fully captured by lines 1-542 read here.
- Proposal-time checking as a validate.sh mechanism — no proposal state machine exists (finding 5).

## Dead Ends

- None definitive. Finding 6 (testFolders indirection) is a candidate for reducer promotion to "Exhausted Approaches": the fallback exists in specloop but the existing folder-relative resolution order already covers the case.

## Edge Cases

- Ambiguous input: none — the focus named both mechanisms and the cost question; the registry schema surprise (no `"id":` keys) was resolved by direct read.
- Contradictory evidence: none.
- Missing dependencies: none — the clone paths and all rule scripts were readable.
- Partial success: none — all five research actions succeeded.

## Sources Consulted

- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:240-474
- .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:1-445
- .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh:1-120
- .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:1-542
- .skilled/skills/system-spec-kit/runtime/cli/rules/check-spec-doc-integrity.sh:1-202
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (iterations 1-2 findings, reused)
- .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl:34-36 (anchor reused from finding 1-4)

## Assessment

- New information ratio: 0.83 (4 of 6 findings fully new, 2 partially new)
- Questions addressed: 1 (Key Question 4)
- Questions answered: 1 (Key Question 4)
- Adoption ranking contribution: candidates A' (test links) and B' (glossary) from research.md are now costed against the actual rule architecture; A' drops from "one validator rule" to "one resolver extension"; B' gains a concrete no-collision proof and a backward-compatible firing condition.

## Reflection

- What worked and why: reading the *rule scripts* rather than the registry alone — check-ac-coverage.sh is where the evidence-resolution machinery actually lives, and it turned candidate A from "new rule" into "strengthen existing rule", a materially cheaper and lower-risk adoption. The registry's `script_path` values made the script discovery one hop, and batch-parallel reads kept the budget flat.
- What did not work and why: nothing failed; the only deliberate skip (check-ac-coverage.sh tail) is covered by the structure captured in lines 1-542.
- What I would do differently: verify the `::test_name` parse point inside `cited_in`/`has_file_line` (check-ac-coverage.sh:293-305) before finalizing the resolver extension design; the citation tokenizer is the exact seam the symbol check must slot into.

## Recommended Next Focus

Key Question 5: which specloop mechanisms should Skilled NOT adopt, and why? Consolidate the do-not-adopt evidence already accumulated (iteration 1: single-file JSON format, proposal-state mixing, export; iteration 2: browser queue UI/server, in-file threads; iteration 3: CWD routing as authority, proposal-state mixing in diffs, single-JSON diff shape; iteration 4: proposal-time hard-block timing, read-time rendering, `--test` CLI mutation, testFolders indirection) and verify each against the system-spec-kit surface it would collide with (validate.sh clean-document expectations, seven-runtime chat capture, folder-routing authority, markdown anchor grammar).