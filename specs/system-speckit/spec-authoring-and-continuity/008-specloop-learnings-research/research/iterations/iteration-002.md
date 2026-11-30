# Iteration 2: The review loop — agent-proposes / owner-decides / agent-applies

## Focus

Key Question 2: how does specloop's agent-proposes, owner-accepts-rejects-comments, agent-applies review loop (CLI plus local browser review queue) compare with system-spec-kit's operator decision capture, decision-record and acceptance-criteria flow, and which parts are worth adopting?

The question is explicit, so no ambiguity needed resolution. I compared the loop's state machine (proposal -> decision -> apply), its worklist rendering (`todo`), its two-actor threads, its rejection semantics, and the browser queue against the system-spec-kit side: the decision-capture queue, the `operator-decisions` / `operator-answers-verbatim` anchors, the pending-answer nudge, and the acceptance-criteria closure gate (the latter reused from iteration-1 registry evidence rather than re-read).

## Actions Taken

- Read `specloop_cli/cli.py:340-599`: `todo_sections`/`todo` (three worklist buckets), `undecided` guard, `propose_*` ops, `withdraw`, `accept`, `reply`, `apply_node`/`apply`, `is_decided`.
- Read `specloop_cli/cli.py:40-84`: CLI help and the embedded `AGENT_PROMPT` role constraints.
- Read `ui/src/lib/controller.ts:1-629`: queue tab auto-selection, `acceptProposal`/`rejectProposal`/`comment`, version-checked optimistic writes with undo, draft comments.
- Grepped `specloop_cli/cli.py` for the decision vocabulary (`accepted`, `rejected`, `decision`, `"op"`).
- Grepped `ui/src/lib/model.ts` for `queueNodes` (queue computation, waiting-first ordering).
- Read `.skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md` (capture queue, sweeps, save-time writer, nudge) and `templates/addons/decision-record.md.tmpl:100-149` (the two operator anchors).
- Reused iteration-1 registry findings (finding-1-6, finding-1-12) for the acceptance-criteria comparison surface instead of re-reading the template.

## Findings

1. **specloop's loop is a machine-enforced state machine; system-spec-kit's decision capture is one-directional.** In specloop, a proposal lives on the node as `{"op": add|update|remove, "reason": ...}`, the owner's decision flips it to `decision: "accepted"|"rejected"` (UI `decide()` or CLI `accept`), and `apply` executes it: an accepted add copies fields in, a rejected add removes the item, a rejected update/remove drops the proposal and keeps the item. `undecided()` hard-blocks a new proposal on a node whose decided proposal has not been applied. In system-spec-kit, an operator answer is captured, queued, and on `/speckit:save` written as a row in `decision-record.md`; there is no pending/decided/applied state and no step that marks a decision as carried out. The acceptance-criteria closure gate verifies work, but nothing ties a recorded decision to its application. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:537-587] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:546-581] [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:19-43] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-147]

2. **`todo` is a categorized worklist; system-spec-kit's closest analog is a bare count.** specloop's `todo` renders three buckets from file state: "Apply: the owner decided", "Answer: the owner commented", "Waiting for the owner". system-spec-kit's pending-answers nudge reports a count of answers still waiting for a record and stops there; it never lists decided-but-unapplied decisions or answers needing a response, and it never surfaces work after the record is written. A read-only worklist command reading the existing capture queue plus `decision-record.md` plus open tasks would replicate the triage value at near-zero cost: no schema change, no UI. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:376-390] [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:47]

3. **The browser review queue is a UI over the same file state, and its concept — not its implementation — is the adoptable part.** The queue is computed from the spec (`queueNodes`: every node with a proposal, waiting rows first), the UI opens on the queue tab when anything is pending, and accept/reject/comment are write-through edits with version-checked optimistic writes and undo ("The file kept changing."). The queue adds no new state; it is a presentation of the state machine in finding 1. Adopting the queue concept means a worklist (finding 2); adopting the UI means a 739-line React controller plus a local server, on a kit that must run inside agent CLIs on seven runtimes. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:97-103] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/model.ts:177-180] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:370-391] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:860-863]

4. **Rejection is first-class in specloop and invisible in system-spec-kit.** The UI distinguishes `accepted` from `rejected` with different apply outcomes, and the owner's comment rides alongside the decision. system-spec-kit records only what the operator chose; a rejected option leaves no trace in `decision-record.md`, so "considered and rejected" history is lost when the same question resurfaces. The `Supersedes` column and the verbatim-answers appendix are partial covers; an explicit rejected-options note on the appendix item would preserve negative decisions cheaply. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:546-581] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:556-569] [SOURCE: .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-147]

5. **The two-actor in-file thread is a chat substitute, not a record feature — do not import it.** Agent `reply` and owner `comment` append `{from: "agent"|"owner"}` entries to the node's thread, and `todo` routes on `last_from` ("Answer: the owner commented" vs "Waiting for the owner"). The thread exists because agent and owner converse *through* the spec file. system-spec-kit's conversation lives in the agent chat, and the verbatim-answers appendix already preserves the question, the offered options, and the answer. Importing thread routing would duplicate the transcript inside `decision-record.md`; the durable WHY belongs in the `Why` column, not in the exchange. (Partially new: iteration-1 finding-1-12 already noted specloop mixes pending change state into the agreed spec and that system-spec-kit's separation is a strength; this finding extends that to the thread mechanism specifically.) [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:548-553] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:376-382] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:597-613] [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:19]

6. **The real lesson is workflow honesty: the loop exists to keep the agent from outrunning owner decisions.** specloop's `AGENT_PROMPT` constrains the agent — never hand-edit the spec, propose before changing behavior, run `todo` to check owner decisions and comments, `reply` then `apply` and make the code match, and `accept` only when the owner explicitly asks. `undecided()` enforces it mechanically. system-spec-kit's honesty devices (memory-save rule, final-state verification, acceptance-criteria closure) verify the agent's own work but nothing stops new work while an operator decision is unrecorded or unapplied. A soft pending-decision check on save — warning, not blocking — would mirror `undecided()` at the right weight for a per-change packet model, and it is the cheapest way to get the "agent-applies" half of the loop. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:63-72] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:408-412]

**Ranked adoption candidates for this question:**

- **A (adopt, cheapest):** read-only pending-decision worklist command — lists (a) captured-but-unrecorded operator answers, (b) operator-decisions rows whose carrier tasks are open. Reuses the existing queue and record; no schema change (finding 2 + finding 6).
- **B (adopt, moderate):** a decision status (decided/applied) on operator-decisions rows, with a validate.sh warning for decisions unapplied at closure (finding 1).
- **C (adopt, small):** rejected-options note in the verbatim-answers appendix so negative decisions survive (finding 4).
- **D (do NOT adopt):** the browser review queue UI and local server (finding 3); two-actor in-file threads (finding 5).

## Questions Answered

- How does specloop's agent-proposes, owner-accepts-rejects-comments, agent-applies review loop (CLI plus local browser review queue) compare with system-spec-kit's operator decision capture, decision-record and acceptance-criteria flow, and which parts are worth adopting?

## Questions Remaining

- What do specloop's nearest-spec resolution in monorepos and git-revision spec diff offer that system-spec-kit's folder routing, trigger index, continuity and handover lack?
- Which specloop mechanisms could become new or stronger validate.sh rules (for example checked definitions or verified behavior-to-test links), and at what cost?
- Which specloop mechanisms should Skilled NOT adopt, and why?

## Ruled Out

- **Full browser review queue adoption**: rejected with evidence (finding 3) — the queue concept is adoptable, the React controller and local server are not. Reason: duplicates chat-driven decision capture across seven runtimes at high maintenance cost.
- **Reading `ui/src/lib/controller.ts:629-739`**: the remaining ~110 lines cover `deleteComment`/`closeThread` continuation and helpers; the decision/comment/queue machinery is fully captured by lines 97-103, 370-391, 546-629. Not load-bearing for this question.

## Edge Cases

- Ambiguous input: none — the focus named the mechanism and the comparison surface explicitly.
- Contradictory evidence: none — CLI and UI agree on the state machine (CLI `accept` writes the same `decision: "accepted"` the UI writes).
- Missing dependencies: none — the only partial read (controller.ts ends at 629/739) does not affect any cited claim.
- Partial success: none.

## Sources Consulted

- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:40-84, 340-599
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/controller.ts:1-629
- /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/ui/src/lib/model.ts:172-180
- .skilled/skills/system-spec-kit/feature-catalog/ux-hooks/operator-decision-capture.md:19-47
- .skilled/skills/system-spec-kit/templates/addons/decision-record.md.tmpl:133-147
- specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/research/findings-registry.json (iteration-1 findings, reused)

## Assessment

- New information ratio: 0.92 (5 of 6 findings fully new; finding 5 partially new — extends iteration-1 finding-1-12's separation point to the thread mechanism)
- Questions addressed: 1
- Questions answered: 1 (Key Question 2)

## Reflection

- What worked and why: reading the CLI loop and the UI controller side by side made the state machine concrete — the CLI's `todo`/`apply` and the UI's accept/reject buttons are two views of one file state, which is exactly what makes the queue concept portable. The feature-catalog doc gave the system-spec-kit comparison surface in one read.
- What did not work and why: nothing failed; the only deliberate skip (re-reading the acceptance-criteria template) was covered by iteration-1 registry evidence, which kept the budget for the two new sources.
- What I would do differently: for Key Question 3, read the `locate()`/`top_of`/`revision_text` implementations (cli.py:590-660 and 250-320) directly before comparing with the routing and continuity docs, since iteration 1's registry notes the direct-read lesson twice.

## Recommended Next Focus

Key Question 3: nearest-spec resolution in monorepos and git-revision spec diff. Evidence to reuse: cli.py:590-620 (`relative_spec`, `revision_text`), cli.py:257-268 (`locate`), cli.py:860-965 (`serve`; check `diff` command location), and the `top_of`/`ROOT` resolution around cli.py:74-160. Compare against .skilled/skills/system-spec-kit/references/structure/folder-structure.md routing, the trigger-index lookup, and the continuity/handover writer (`runtime/lib/continuity/`).

## SCOPE VIOLATIONS

None — all writes stayed inside the resolved research packet.