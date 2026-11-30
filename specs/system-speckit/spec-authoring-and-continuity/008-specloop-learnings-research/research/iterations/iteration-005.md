# Iteration 5: Which specloop mechanisms should Skilled NOT adopt, and why?

## Focus

Key Question 5: which specloop mechanisms should Skilled NOT adopt, and why?

This is the run's final key question and the convergence pass: consolidate the do-not-adopt evidence already accumulated across iterations 1-4 (iteration 1: single-file JSON format, proposal-state mixing, export; iteration 2: browser queue UI/server, in-file threads; iteration 3: CWD routing as authority, proposal-state mixing in diffs, single-JSON diff shape; iteration 4: proposal-time hard-block timing, read-time rendering, `--test` CLI mutation, testFolders indirection), verify each rejection against the system-spec-kit surface it would collide with, and close the sweep by checking that no specloop mechanism is left unassessed.

## Actions Taken

1. Read state files (config, state JSONL, strategy) and the full findings registry plus iteration narratives 1-4 — the accumulated do-not-adopt evidence (12 candidate items).
2. Grepped `.skilled/skills/system-spec-kit` for the "seven runtimes" claim (session-handover-loop.md, changelog v2.12.22.0) — grounds iteration-2 finding 3's maintenance-cost rationale.
3. Grepped `.skilled/skills/system-spec-kit` for "clean document" — the phrase iteration-1 finding 6 used for the collision surface; zero hits, so the actual collision rules had to be cited instead.
4. Grepped specloop `cli.py` for the full command surface (`add_parser`/`set_defaults` wiring, cli.py:882-942) — completeness check: every mechanism must land in adopt-with-boundary, reject-with-reason, or already-equivalent.
5. Read `runtime/cli/lib/validator-registry.json:344-445` — SPEC_DOC_INTEGRITY (error tier, `.md`-scoped), TEMPLATE_SOURCE, the strict-only canonical-save/continuity/metadata rules, LINKS_VALID — the concrete rules a JSON format or embedded proposal state would break.

## Findings

1. **The consolidated do-not-adopt catalog: 12 mechanisms in 4 rejection classes.** Reusing the evidence of iterations 1-4 (registry findings 1-10, 1-11, 1-12, 1-13, 2-10, 3-6, 4-5, 4-6):
   - **Class A — document-contract collisions** (the spec document must stay the applied, agreed artifact; pending work has its own documents): (1) single-file JSON as the packet document format — would forfeit markdown anchors, level contracts, HVR prose rules and per-doc frontmatter that validation and retrieval depend on; (2) proposals/decisions/threads stored inside the spec document — mixing breaks the closure gate and the separation is a strength, not a gap; (3) two-actor in-file threads — a chat substitute that would duplicate the transcript inside `decision-record.md`; (4) proposal-state mixing in a spec diff — conflates intent with reality; any adopted diff must compare applied state between committed revisions only; (5) single-JSON diff shape — a packet is a folder of documents (spec/plan/tasks/acceptance-criteria/decision-record), so the diff unit must be per-document or per-anchor.
   - **Class B — surface duplication** (chat plus seven-runtime adapters already are the owner surface): (6) the browser review queue UI and local server — duplicates chat-driven decision capture at high maintenance cost; the *concept* (a worklist) is adoptable, the React controller and server are not; (7) read-time "At <file:line>" rendering and the `--test` set/clear CLI — UX and state mutation, not validation gates; only the symbol grep behind them transfers; (8) export/read-only HTML rendering — low value, and the `published()` strip (export hides proposals/threads) is a defect of the one-file model, not a feature: it implies the raw spec is not owner-consumable, whereas system-spec-kit docs are already the shared surface.
   - **Class C — authority/timing conflicts** (the session-scoped explicit answer and document-time validation are the kit's authorities): (9) CWD-based resolution as the routing authority — deterministic CWD routing would silently misroute in a multi-track monorepo; the nearest-packet primitive is adoptable as a fallback only; (10) proposal-time hard-block timing as validate.sh rules — no proposal state machine exists, so the document-time warn tier is the fit.
   - **Class D — redundancy**: (11) `testFolders` config indirection — the existing folder-relative citation resolution (packet folder first, repo root second) already covers the case; (12) `withdraw` — has nothing to attach to without a proposal state machine; rejected by Class A item (2)'s rationale. [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (findings 1-10, 1-11, 1-12, 1-13, 2-10, 3-6, 4-5, 4-6, reused)] [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-003.md:31] [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-004.md:27-29]

2. **Correction: "clean-document expectations" is not a term of art in system-spec-kit; the grounded collision surfaces are SPEC_DOC_INTEGRITY (error tier, `.md`-scoped reference resolution), TEMPLATE_SOURCE provenance markers, the anchor grammar, and the strict-only generated-metadata rules.** A grep for "clean document" across the skill returns zero hits, so iteration-1 finding 6's phrase has to be replaced by the rules that actually enforce the document contract: SPEC_DOC_INTEGRITY is severity `error`, category `authored_template`, "Verifies inline markdown references resolve within spec docs" (validator-registry.json:344-352); TEMPLATE_SOURCE checks provenance markers (354-360); CONTINUITY_FRESHNESS, GENERATED_METADATA_INTEGRITY and GENERATED_METADATA_DRIFT are strict-only rules that re-derive folder state from the current docs (402-433); and the anchor grammar (`<!-- ANCHOR:id -->` pairs) is the field-level unit retrieval and validation work on (memory-system.md §5). A JSON spec, or embedded proposal state, breaks these because they are `.md`-anchored and metadata-derived. The rejection rationale stands — the citations are now the actual rules. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:344-433] [SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:116-149]

3. **The "seven runtimes" rationale for rejecting the browser UI is grounded.** The maintenance-cost argument (iteration-2 finding 3) rests on the kit running inside agent CLIs on seven runtimes; confirmed at session-handover-loop.md:30 (Claude Code, Pi, OpenCode, Codex, Vibe, Cursor, Devin — adapters) and changelog v2.12.22.0.md:34-35 ("claude, opencode, codex, pi, hermes, devin and cursor-agent"). The two lists show minor naming variance (vibe vs hermes) but both count seven, so the claim holds. [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/context-preservation/session-handover-loop.md:30] [SOURCE: .skilled/skills/system-spec-kit/changelog/v2.12.22.0.md:34-35]

4. **The command-surface sweep is closed: all 13 specloop commands land in adopt-with-boundary, reject-with-reason, or already-equivalent — nothing unassessed remains.** The parser wiring (cli.py:882-942) exposes `propose` (add/update/remove), `read`, `todo`, `set`, `withdraw`, `accept`, `reply`, `apply`, `diff`, `export`, `serve`, `init`, `prompt`. Mapping onto prior evidence: `propose`/`accept`/`reply`/`apply`/`withdraw` → the proposal state machine (reject, Class A); `todo` → adopt the concept (worklist command, iteration-2 finding 2); `set` (`--test` mutation) → reject (Class B); `read`'s `locate`/`test_lines` → adopt the check only (symbol grep into AC_COVERAGE, iteration-4 finding 2); `diff` → adopt with boundaries (applied state only, per-document/per-anchor, `rev-parse --verify` guard, iteration-3 findings 2, 6); `export` → reject (Class B); `serve` → reject (Class B); `init` → already equivalent to system-spec-kit packet scaffolding (create.sh); `prompt` (AGENTS.md embedding) → already the model — the kit's universal framework is embedded in AGENTS.md, and the *constraint content* (never hand-edit, propose before changing behavior, keep the agent from outrunning owner decisions) was adopted as the workflow-honesty lesson of iteration-2 finding 6, not as a command. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:882-942] [SOURCE: specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (findings 2-2, 2-6, 3-2, 3-6, 4-2, reused)]

5. **Common cause of every rejection: the kit deliberately separates agreed spec from pending work, and that separation is load-bearing.** Three properties mark all twelve rejected mechanisms: (1) they collapse state the kit separates (agreed spec vs pending work vs decisions) — the separation is exactly what SPEC_DOC_INTEGRITY's error-tier checks, the closure gate and the strict-only generated-metadata rules depend on (finding 2); (2) they assume an interactive owner-facing surface that the kit already has as chat plus seven-runtime adapters, so they would duplicate rather than add (finding 3); (3) they are timing or authority constructs tied to specloop's in-file state machine, which the kit intentionally lacks. The rule of thumb that falls out of the whole run: **adopt the check, not the state machine; adopt the concept, not the UI.** [INFERENCE: based on findings 1-4 and the four prior iterations' adoption rankings]

## Questions Answered

- "Which specloop mechanisms should Skilled NOT adopt, and why?" — answered: twelve mechanisms across four classes (document-contract collisions, surface duplication, authority/timing conflicts, redundancy), each with the system-spec-kit surface it would break (SPEC_DOC_INTEGRITY's error-tier `.md`-scoped resolution, TEMPLATE_SOURCE, anchor grammar, generated-metadata re-derivation, closure gate, folder-routing authority, seven-runtime chat capture), with two evidence corrections made this iteration (the "clean-document" phrase grounded to actual rules; the seven-runtimes claim cited) and a completeness check (all 13 specloop commands mapped; nothing unassessed).

## Questions Remaining

- None — this was the last open key question of the run (4/4 answered before this iteration, Key Question 5 answered here).

## Ruled Out

- Re-reading specloop source to re-derive each rejected mechanism's behavior: all twelve items are already evidenced in iterations 1-4 (registry findings cited in finding 1); the narrow verifications this iteration targeted the system-spec-kit collision surfaces instead, which is where the open questions were.

## Dead Ends

- None definitive. The "clean document" phrase itself is the only casualty: the term does not exist in the docs, and the corrected citations (finding 2) supersede it without changing the rejection.

## Edge Cases

- Ambiguous input: none — the focus named the consolidation and the collision surfaces explicitly.
- Contradictory evidence: minor naming variance between the two seven-runtime lists (vibe vs hermes in session-handover-loop.md:30 vs changelog v2.12.22.0.md:34-35); both count seven, so the count claim is unaffected — recorded rather than resolved.
- Missing dependencies: none — all sources readable.
- Partial success: none — all five research actions succeeded.

## Sources Consulted

- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (findings 1-10, 1-11, 1-12, 1-13, 2-2, 2-6, 2-10, 3-2, 3-6, 4-2, 4-5, 4-6)
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/iterations/iteration-001.md through iteration-004.md
- .skilled/skills/system-spec-kit/runtime/cli/lib/validator-registry.json:344-445
- .skilled/skills/system-spec-kit/references/memory/memory-system.md:116-149
- .skilled/skills/system-spec-kit/feature-catalog/context-preservation/session-handover-loop.md:30
- .skilled/skills/system-spec-kit/changelog/v2.12.22.0.md:34-35
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:882-942

## Assessment

- New information ratio: 0.90 (findings 2, 3 and 4 fully new — the collision correction, the seven-runtime grounding, the completeness sweep; findings 1 and 5 are consolidation/synthesis, partially new; +0.10 simplicity bonus for closing the run's last open question and resolving the loose "clean-document" citation)
- Questions addressed: 1 (Key Question 5)
- Questions answered: 1 (Key Question 5 — the run's final open question)

## Reflection

- What worked and why: treating the do-not-adopt question as a *verification* task instead of a re-derivation task. The twelve items were already evidenced; the open work was checking the collision surfaces they named. The two greps (seven runtimes, clean document) each paid off: one grounded the maintenance-cost claim with citations, the other exposed a loose phrase that had to be replaced with the actual rules — the kind of correction that keeps the final catalog load-bearing.
- What did not work and why: the phrase "clean-document expectations" from iteration 1 survived into the strategy as if it were a term of art; it was not, and citing it would have left the rejection unverifiable. The lesson: a rejection's *reason* must name the rule it would break, not a paraphrase of the rule.
- What I would do differently: the completeness sweep (finding 4) could have been done in iteration 1 by enumerating the parser at the same time as reading cli.py; doing it now was still cheap (one grep) and closed the run with a provable "nothing unassessed".

## Recommended Next Focus

The run's key questions are all answered; the remaining work is the reducer's synthesis and the final ranked adoption report in research.md (the adopt-with-boundary items from iterations 1-4: AC test-link symbol check, checked glossary, current-state slice, pending-decision worklist, decision status, rejected-options note, nearest-packet fallback, miss-time inventory, applied-state per-anchor diff). If a further iteration runs, the highest-value verification left is the `::test_name` parse seam inside `cited_in`/`has_file_line` (check-ac-coverage.sh:293-305), flagged in iteration 4's reflection as the exact slot the symbol check must enter.