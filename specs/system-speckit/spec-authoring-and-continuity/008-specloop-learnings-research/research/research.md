# Deep Research Synthesis: what system-spec-kit can learn from specloop

Run session `2026-11-30T06:48:20.616Z`, generation 1, executor `cli-devin` (`deepseek-v4-flash-max`), 10 of 10 iterations, stop reason `maxIterationsReached` under stop policy `max-iterations`. Packet: `specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research`. This file is the canonical synthesis; `spec.md` carries an abridged copy only.

---

## 1. Answer

Adopt specloop's **checks**, not its **state machine**, and its **concepts**, not its **UI**. specloop keeps agreed spec and pending work in one JSON file and wraps it in a browser review queue; system-spec-kit's separation of the agreed packet docs from pending work is load-bearing for its validator, anchors and closure gate, so every mechanism that imports pending state or a second owner surface is rejected. What transfers is a small set of checks and read-only surfaces:

1. A decision worklist over the operator-decision record plus the kit's first decision-record rule, checking that each decision's `carriedBy` referent exists.
2. Symbol-level behavior-to-test links in acceptance-criteria Verification cells, resolved inside the existing AC_COVERAGE resolver, with a derived current-state render folded in.
3. A packet-level checked glossary with a dangling-link rule.

Lower-value items follow (nearest-packet fallback, spec-aware revision diff, a rejected-options label, an explicit packet-listing command). Two early candidates were dropped and twelve specloop mechanisms are rejected with reasons (Section "Eliminated Alternatives").

---

## 2. Research Question and Scope

**Question:** what can Skilled's system-spec-kit learn from specloop to improve itself, ranked, evidence-cited, including what not to adopt?

**specloop mechanisms in scope:** one living product spec per project (`docs/spec.json`: behaviors, guidelines, checked definitions, behavior-to-test links); the agent-proposes, owner-accepts/rejects/comments, agent-applies loop driven by a CLI and a local browser review queue; nearest-spec resolution in monorepos; a git-revision spec diff.

**system-spec-kit surfaces in scope:** packet levels; spec, plan, tasks, acceptance-criteria and decision-record docs; validate.sh rules; continuity and handover; operator decision capture; the trigger index.

**Non-goals:** implementing any change; running specloop code (the clone was read-only untrusted data); a product review of specloop beyond what maps onto the kit.

---

## 3. Method and Sources

Ten fresh-context iterations, each one focus, each citing `file:line`. Iterations 1-5 answered the five charter questions. Because the stop policy ran all ten iterations and the charter was exhausted after iteration 5, the orchestrator added four analyst-strategy questions through `research/inbox.jsonl` (landing spots, the strongest counter-case, the two unread specloop files, a final ranking with evidence tiers). Iterations 6-10 audited and corrected the early catalog against those questions.

- specloop clone (outside the repo, read-only): `specloop_cli/cli.py`, `docs/spec.json`, `README.md`, `skills/specloop/SKILL.md`, `ui/src/lib/controller.ts`, `tests/test_cli.py`.
- system-spec-kit: templates (`templates/core/spec.md.tmpl`, `templates/addons/acceptance-criteria.md.tmpl`, `templates/addons/decision-record.md.tmpl`), `runtime/cli/lib/validator-registry.json`, `runtime/cli/rules/check-ac-coverage.sh`, `runtime/cli/rules/check-spec-doc-integrity.sh`, `runtime/cli/utils/input-normalizer.ts`, the continuity writer `runtime/cli/continuity/generate-context.ts`, `references/memory/memory-system.md`, `references/structure/folder-routing.md`, `references/structure/folder-structure.md`.
- Orchestrator spot checks after the run (all resolved and said what the findings claim): `cli.py:445-449` (`check_links`), `spec.md.tmpl:144` ("validate.sh does not link ids between files"), `input-normalizer.ts:220` and `:255-261` (`carriedBy` required and non-empty), `memory-system.md:229` (no-hit contract), `check-ac-coverage.sh:336` (`waived|superseded` status), and zero `decision` or `operator` matches in `validator-registry.json`.

---

## 4. specloop Mechanisms Observed

- **One file is the spec, the proposal queue and the discussion.** `docs/spec.json` holds guidelines, definitions, nested groups of behaviors with `test` links, and config; pending proposals, owner decisions and comment threads live inside the same items until `apply` folds or removes them. Its own guideline states "There is no database and no other state file." [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/docs/spec.json:12-14] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:556-587]
- **Behavior-to-test links are resolved at read time.** `locate()` finds the file and greps it for the test name, printing "At <file:line>" or "Not found in the tree." [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:251-268]
- **Definition links are checked at proposal time.** `check_links()` fails a proposal that links an unknown definition id. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:445-449]
- **The review loop is a machine-enforced state machine.** proposal, then accepted or rejected, then apply; `undecided()` blocks re-proposal while an owner decision is pending. `todo` is a categorized worklist ("Waiting for the owner", "Answer: the owner commented", "Nothing waits."). [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:212] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:228] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:238]
- **Nearest-spec resolution** is a CWD walk-up bounded by the git toplevel, with a repo-wide `git ls-files` inventory of spec files on a miss. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:92-112]
- **The revision diff is semantic and keyed by node**: added, changed (field-level was/now) and removed, over working tree, directory, file or revision, with `rev-parse --verify` before `git show`. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:595-656]
- **Concurrency is version-based optimistic locking on the shared file**: SHA-1 content version, stale PUT rejected with 409 plus the fresh version, atomic tmp plus `os.replace`, UI retries, SSE change events, Host/Origin checks keeping the API local. It exists because the browser UI and the CLI share one file. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:717-734] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:826-833] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:381-389]
- **specloop removed status from the agreed record itself**: `set --status` and `--needs` are refused and the legacy converter strips them; pending state lives only in the proposal object. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:230-232] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/tests/test_cli.py:268-304]

---

## 5. system-spec-kit Baseline

- Packet docs are per-change, prose-anchored and scaffolded per level; cross-file REQ/AC/task ids are a writing discipline, not a checked invariant. [SOURCE: .skilled/skills/system-spec-kit/templates/core/spec.md.tmpl:144]
- AC_COVERAGE already resolves Verification evidence to `file:line` existence and counts `waived|superseded` rows as covered; it does not check that a cited test symbol exists. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/rules/check-ac-coverage.sh:336]
- Operator decision capture is one-directional: answer, then queue, then a decision-record row. `match-decision-table --scan-orphans` already lists sessions with pending answers, and the writer copies the exact question, options and answer into the verbatim appendix.
- Each operator decision carries a required, non-empty `carriedBy` field whose referent is never checked; no validator rule touches decision-record rows. [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/utils/input-normalizer.ts:220] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/utils/input-normalizer.ts:255-261]
- `_memory.continuity` is already a machine-checkable current-state slice of work state (recent action, next safe action, blockers, key files, completion, questions) under a 2048-byte budget, checked by strict-only CONTINUITY_FRESHNESS. The trigger index reads corpus docs, not the continuity record.
- The trigger-index lookup contract says a no-hit must be reported as a no-hit. [SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:229]
- Packet routing is explicit argument, then prompt, then alignment scoring; the only CWD walk-up (`resolveSpecsRoot`) stops at the specs root, not a packet. Explicit and Gate 3 targets are authoritative. [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:55]

---

## 6. Living Spec vs Per-Change Packets (charter question 1)

specloop is one machine-validated structured file; the kit is a folder of prose docs per change. The adoptable ideas are the checks, not the format: symbol-level test links in AC Verification cells (Recommendation 2), a checked glossary (Recommendation 3), and a "current state" view. Iteration 7 corrected the current-state idea's cost: half already exists as `_memory.continuity` (work state), and the missing half (behaviors live or removed, tests passing) cannot come from a writer change because the trigger index never reads the record. Its smallest true form is a strict-only rule that derives a current-state block from the AC table, reusing the AC_COVERAGE resolver and its `waived|superseded` vocabulary; it is folded into Recommendation 2.

---

## 7. Review Loop vs Decision Capture (charter question 2)

The real lesson of specloop's loop is workflow honesty: it stops the agent from outrunning owner decisions. Nothing in the kit stops new work while an operator decision is unrecorded or unapplied. The queue concept ports to a read-only CLI worklist; the 739-line React controller and local server do not. Iteration 8's counter-case corrected two early claims: a join key between decisions and carrier tasks does exist (`carriedBy`, required by the payload contract), so the residual gap is the reliability of a model-written referent, and "rejection is invisible" is partly stale because the offered choice set is already mandated and copied verbatim.

---

## 8. Nearest-Spec Resolution and Revision Diff (charter question 3)

The kit has no packet-granularity resolution primitive and no semantic diff of packet state across git revisions. A nearest-packet walk-up is useful only as a fallback for miss-time candidate listing; making CWD the routing authority would re-introduce ambiguity in a multi-track repository. A spec-aware diff would use the anchor grammar as its field unit and show applied state only, never plan or proposal state. Inventory-on-miss was proposed in iteration 3 and rejected in iteration 8 because it changes the no-hit signal the lookup contract protects.

---

## 9. validate.sh Rule Candidates (charter question 4)

Rule registration is cheap: one registry entry plus one `rules/*.sh` or strict-only `validation/*.ts` script, and strict-only is the low-risk landing zone. The behavior-to-test gap is symbol-level verification inside AC_COVERAGE, not a new rule, and the symbol check must be warn-tier and kept out of the coverage denominator so a moved test cannot flip the `SPECKIT_AC_COVERAGE_FLOOR` math. A glossary rule cannot collide with SPEC_DOC_INTEGRITY, whose extractor follows `[label](target)` only when the target contains `.md`. Not adoptable as rules: proposal-time hard blocks (there is no proposal state machine), read-time rendering and `--test` mutation (UX, not gates), and `testFolders` indirection (packet-folder-first resolution already covers it).

---

## 10. Counter-Case Results (analyst questions, iterations 8-9)

- **Worklist plus carriedBy rule (A):** survives, reduced. Half (a) already ships as `--scan-orphans` plus the pending-answer nudge; half (b) has a key, so the work is a referent-reliability rule.
- **Decision status column (B):** does not survive. It creates the two-source drift the GENERATED_METADATA_DRIFT family exists to prevent, and specloop itself refused status on its agreed record. Its closure-warning idea folds into A.
- **Rejected-options note (C):** reduces to FILL wording in the decision-record template.
- **Nearest-packet fallback (E):** survives exactly as scoped in iteration 3.
- **Inventory on miss (F):** does not survive as a miss-behavior change; re-formed as an explicit command, conditional on a real machine-caller need.
- **Concurrency (iteration 9):** no gap. The kit already uses tmp plus rename writes and mkdir locks, and runs single-actor sessions, so optimistic versioning, 409 and SSE have nothing to attach to.
- **Not counter-tested:** the spec-aware revision diff (G). It is the largest inference in the catalog.

---

## 11. Recommendations (ranked)

| # | Improvement | Value | Cost | Landing spot | Evidence tier |
|---|-------------|-------|------|--------------|---------------|
| 1 | Decision worklist over the operator-decision record, plus the first decision-record rule: each `carriedBy` referent must resolve to a real task or doc | High: the only place the kit can outrun owner decisions | Small to moderate | new `runtime/cli/rules/` script and `validator-registry.json` entry; optional FILL wording on the "Carried by" column | Observed (key exists, required, unchecked); inferred (how often referents are wrong) |
| 2 | Symbol-level behavior-to-test links in AC Verification cells (`path/to/test.py::test_name`), warn-tier, outside the coverage floor; derived current-state render folded in | Medium-high: free-text "Verification" becomes symbol-level evidence at the closure gate | Small (link check), plus one strict-only rule for the derived block | `check-ac-coverage.sh` resolver, acceptance-criteria template wording, registry entries | Observed (resolver surface); inferred (adoption value) |
| 3 | Packet-level checked glossary (`[term](definition-id)`), firing only when a definitions block exists | Medium: canonical term ids, dangling-link detection, sharper index phrases | Medium: addon template plus a rule of roughly 150-200 lines (estimate) | new glossary addon, rule script, registry entry | Observed (no SPEC_DOC_INTEGRITY collision); inferred (size) |
| 4 | Nearest-packet resolution as a fallback only, git-toplevel-bounded | Medium-low | Low: one more walk level than `resolveSpecsRoot` | `track-roots.mjs` | Observed (gap); inferred (machine-caller need) |
| 5 | Spec-aware revision diff over packet docs, per document or per anchor, applied state only, revisions verified | Medium | Medium: new CLI surface | new CLI command | Inference-dominant; run the counter-case before building |
| 6 | Explicit rejection label in decision-record FILL wording | Low | Trivial | `decision-record.md.tmpl` | Observed (data exists); inferred (label value) |
| 7 | Explicit `--list-packets` lookup command, never a miss-behavior change | Low, conditional | Low: corpus enumeration exists | new lookup subcommand | Inferred (need unmeasured) |

Suggested build order for a follow-up packet: 1, then 2, then 3, then 4, 5, 6, 7 in cost order. Run the counter-case on 5 before building it.

---

## Eliminated Alternatives

| Approach | Reason Eliminated | Evidence | Iteration(s) |
|----------|-------------------|----------|--------------|
| Single-file JSON as the packet document format | Forfeits markdown anchors, level contracts, prose rules and per-doc frontmatter the validator and retrieval depend on | SPEC_DOC_INTEGRITY (error tier) and TEMPLATE_SOURCE in `validator-registry.json`; anchor grammar in `memory-system.md` | 1, 5 |
| Proposals, decisions and threads stored inside the spec document | Mixes pending and agreed state; the kit's separation into decision-record and operator decisions is a strength | `cli.py:556-587`; `decision-record.md.tmpl` | 1, 2, 5 |
| Two-actor in-file comment threads | A chat substitute, not a record feature; the verbatim-answers appendix already keeps question, options and answer | operator-decision capture flow | 2, 5 |
| Proposal-state mixing in an adopted diff, and the single-JSON diff shape | Plan state lives in tasks.md; a packet is a folder, so diff per document or anchor | `cli.py:637` | 3, 5 |
| Browser review queue UI and local server | Duplicates chat-driven decision capture, which already reaches seven runtimes | `controller.ts`; session-handover runtime list | 2, 5 |
| Read-time "At file:line" rendering and `--test` CLI mutation | UX and state, not gates; only the symbol grep transfers | `cli.py:251-268`, `cli.py:299-307` | 4, 5 |
| Export to read-only HTML | Low value; specloop's `published()` strip implies its raw file is not owner-readable, while the kit's docs already are | `cli.py:658-670` | 1, 5, 6 |
| CWD-based resolution as the routing authority | Ambiguous in a multi-track repository; explicit and Gate 3 targets stay authoritative | `folder-routing.md:55` | 3, 5, 8 |
| Proposal-time hard blocks as validate.sh rules | No proposal state machine exists to time them against; document-time warning is the analog | `cli.py:445-449` | 4, 5 |
| `testFolders` config indirection | Packet-folder-first citation resolution already covers it | AC_COVERAGE resolver | 4, 5 |
| `withdraw` | Nothing to attach it to without the state machine | specloop command surface | 5 |
| Decision status column (decided or applied) on operator-decision rows | Two-source drift; specloop itself refused status on its agreed record | `test_cli.py:230-232`, `:268-304` | 8, 9 |
| Repo-wide spec inventory rendered on a lookup miss | Degrades the no-hit signal the lookup contract protects | `memory-system.md:229` | 3, 8 |
| Optimistic versioning, 409 and SSE change events | The kit runs single-actor sessions and already uses tmp plus rename writes and mkdir locks | `cli.py:717-833`; spec-gate atomic writes | 9 |

Dead ends recorded by the iterations: reading the UI controller for the spec-model question (it serves the review loop; read later in iterations 2 and 9), and enumerating every validate.sh rule (only the registry location and the rules each candidate touches were needed).

---

## Divergence Map

Convergence mode was `default`, so no divergent pivot ran. Completed pivots: 0. Failed pivots: 0. Audited overrides: 0. Saturated directions: none recorded. Remaining frontier: none recorded. Breadth came from the four analyst-strategy questions injected through `research/inbox.jsonl` at iteration 6, not from a pivot, and this map does not claim the topic converged.

---

## 12. Open Questions

- **Exact landing designs for the top three recommendations** (inbox question injected at iteration 6) are only partly answered: Section 11 names the landing surface for each, but no line-level rule design or maintenance cost was produced. This is the one strategy question left open.
- How often a model-written `carriedBy` referent is wrong is unmeasured; it decides how much Recommendation 1 is worth.
- Recommendation 5 (revision diff) was never adversarially tested.
- Whether any machine caller needs Recommendation 7 is unmeasured.

---

## 13. Risks and Evidence Tiers

Observed: every cost-correction surface (writer contract, AC_COVERAGE resolver, registry zero hits, trigger-index read surface, no-hit contract, `carriedBy` requiredness, specloop's status removal, the `.md`-only extractor). Inferred: the value and cost of the revision diff, the error rate of `carriedBy` referents, the need behind the packet-listing command, the glossary rule's size, and the judgment to fold the current-state render into Recommendation 2. One executor family ran all ten iterations, so the ranking is one model's judgment checked against the repository, not a cross-model agreement.

---

## 14. Corrections Made During the Run

- Export moved from "rank last" to rejected (iteration 6), leaving nine candidates before the counter-case.
- The worklist's "no schema change" claim needed a join key; iteration 6 said none existed, iteration 8 found `carriedBy`, and iteration 10 confirmed it is required and non-empty but unchecked.
- The current-state slice's "continuity writer change" cost was wrong; the smallest true change is a derived strict-only rule (iteration 7).
- "Clean-document expectations" was not a real term; the grounded collision surfaces are SPEC_DOC_INTEGRITY, TEMPLATE_SOURCE, the anchor grammar and the strict-only generated-metadata rules (iteration 5).

---

## 15. Next Steps

Open a follow-up implementation packet with `/speckit:plan`, starting with Recommendation 1 (the `carriedBy` referent rule), then Recommendation 2. Settle the open landing-design question there, not in this research packet.

---

## 16. References

- Iteration narratives: `research/iterations/iteration-001.md` through `iteration-010.md`.
- Per-iteration deltas: `research/deltas/iter-001.jsonl` through `iter-010.jsonl`.
- Resource map of every cited path: `research/resource-map.md`.
- State: `research/deep-research-state.jsonl`, `research/findings-registry.json`, `research/deep-research-strategy.md`, `research/deep-research-dashboard.md`.
- specloop clone (read-only, outside the repo; paths above are relative to it): `/private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src`. The clone sits in a session scratchpad and may not survive; the upstream is https://github.com/finallyclearsky/specloop.

---

## 17. Appendix: Convergence Report

- Stop reason: maxIterationsReached
- Total iterations: 10
- Questions answered: 8 / 9
- Remaining questions: 1
- Last 3 iteration summaries: run 8: strongest case against each top adopt recommendation (0.81); run 9: tests/test_cli.py and controller.ts stale, queue and concurrency handling (0.8); run 10: final ranked list with cost corrections and evidence tiers (0.6)
- Convergence threshold: 0.05
- Divergence summary: no divergent pivots recorded
- Segment transitions, wave scores, and checkpoint metrics are experimental and omitted from the live report.
- Telemetry: newInfoRatio per run 0.92, 0.92, 0.83, 0.83, 0.9, 0.67, 0.9, 0.81, 0.8, 0.6. The final pass recorded graph decision `STOP_BLOCKED` with blocker `sourceDiversity`; under the max-iterations stop policy that is telemetry only, and the terminal cap stopped the run. Every iteration had status `complete`; stuck count and consecutive failures stayed at 0.
