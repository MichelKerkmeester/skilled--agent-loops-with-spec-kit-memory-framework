---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Terminal app and general UI/UX research for the bots screen at .skilled/skills/system-skilled-bots/runtime/bots-tui (src/, design/mockups.md, design/chat-mockups.md, tests/golden and tests/gallery). Read specs/system-skilled-bots/005-bots-refinement-research/research/research.md and 001-opus-followup/research/research.md first as prior state; do not re-derive their findings, only challenge or extend their screen-side items (R1, R7, R12, R13, O3, O9, O11). Read only. Five focus areas, one per iteration: (1) navigation and discoverability: key maps in src/keys, the help panel, the palette and footer key hints, conflicting or undiscoverable bindings, consistency of the same action across screens; (2) the chat screen: composer, sending and waiting states, errors and resend, scrolling and long messages, conversation switching, paste and external editor, and whether a user can always tell what happened to a line they sent; (3) the inbox and answer flow and the activity and routines screens: attention cues, empty states, draft keeping, what a user must remember between screens; (4) layout robustness: narrow and short terminals, resize, no-colour and ASCII fallbacks (style/ascii.rs), wide and combining characters, truncation that hides the part a user needs; (5) feedback and first run: loading, stale data, CLI failure and timeout states, first-run and health pages, and whether the screen's wording matches the CLI's and the user guide's. Every recommendation must pass the five-part no-overengineering bar: a concrete failure a user hits (not a taste preference), path:line evidence, why the existing guard or test misses it, the smallest change, and a history check against the 004 chat UX redesign and the 001, 003 and 004 decision records. Change no code.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Navigation and discoverability: across the key maps in src/keys, the help panel, the palette and footer hints, which bindings are undiscoverable, conflicting or inconsistent for the same action across screens?
- [x] Chat screen: across composer, sending and waiting states, errors and resend, scrolling, conversation switching, paste and external editor, can a user always tell what happened to a line they sent?
- [x] Inbox, answer flow, activity and routines screens: where do attention cues, empty states or draft keeping fail, and what must a user remember between screens?
- [x] Layout robustness: under narrow and short terminals, resize, no-colour and ASCII fallbacks, and wide or combining characters, where does truncation or layout hide what a user needs?
- [x] Feedback and first run: do loading, stale data, CLI failure and timeout states, and the first-run and health pages give actionable feedback, and does the screen's wording match the CLI and user guide?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Re-deriving the prior runs' findings, except to challenge or extend their screen-side items (R1, R7, R12, R13, O3, O9, O11).
- Changing any screen code, mockup or doc; this run reads only.
- Taste preferences without a concrete failure a user hits.
- Reopening decisions the 001, 003 and 004 decision records hold.

---

## 5. STOP CONDITIONS
- Five iterations complete (stopPolicy max-iterations).
- Three consecutive failed iterations, or the claude-opus-5-5 executor reported unavailable.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Navigation and discoverability: across the key maps in src/keys, the help panel, the palette and footer hints, which bindings are undiscoverable, conflicting or inconsistent for the same action across screens?
- Chat screen: across composer, sending and waiting states, errors and resend, scrolling, conversation switching, paste and external editor, can a user always tell what happened to a line they sent?
- Inbox, answer flow, activity and routines screens: where do attention cues, empty states or draft keeping fail, and what must a user remember between screens?
- Layout robustness: under narrow and short terminals, resize, no-colour and ASCII fallbacks, and wide or combining characters, where does truncation or layout hide what a user needs?
- Feedback and first run: do loading, stale data, CLI failure and timeout states, and the first-run and health pages give actionable feedback, and does the screen's wording match the CLI and user guide?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- dumping every row into one table, then reading the context-stack builder, showed that each screen state resolves against one context with no fallback. That turned "is this key bound here" into a mechanical check per context. (iteration 1)
- reading the whole send-result reducer once, then following each `here` branch to its drawer and label, showed the gap between "the text is withheld" and "the key still says resend". (iteration 2)
- listing every caller of the predicate R12 names showed two more surfaces and a third predicate. The one-line fix R12 proposed would have left the tab count disagreeing with the status line. (iteration 3)
- tracing each candidate failure to the function that decides it settled three candidates as ruled out on code alone. Resize, wide characters and the ASCII marks each have a single owner that measures live. (iteration 4)
- reading the label function rather than the frames showed which reads feed the stamp. That made the contradiction mechanical instead of a matter of reading the mockup. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the 004 decision records were not reached within the budget, because the 003 record held the hits and took the history-check calls. (iteration 1)
- the decision-record grep is too lexical for rows that use other words. It found no hit, which is weak evidence of absence. (iteration 2)
- the decision-record grep is lexical, so a ruling worded differently would be missed. (iteration 3)
- the tool budget went to tracing and left no call for the decision-record grep, so the history check is open on every recommendation here. (iteration 4)
- the decision-record grep is lexical, so the history check stays weak. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works.

### A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039]. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039].

### A resize mid-answer leaving approve gated wrongly (finding 5). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A resize mid-answer leaving approve gated wrongly (finding 5).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A resize mid-answer leaving approve gated wrongly (finding 5).

### A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761]. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761].

### Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence.

### Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4). -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4).

### First-run wording mismatch with the user guide (finding 5). -- BLOCKED (iteration 5, 1 attempts)
- What was tried: First-run wording mismatch with the user guide (finding 5).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: First-run wording mismatch with the user guide (finding 5).

### None this iteration. -- BLOCKED (iteration 4, 2 attempts)
- What was tried: None this iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None this iteration.

### None. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other.

### The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters.

### The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2). -- BLOCKED (iteration 3, 1 attempts)
- What was tried: The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2).

### The ASCII needs-you and reply marks colliding (finding 7). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The ASCII needs-you and reply marks colliding (finding 7).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The ASCII needs-you and reply marks colliding (finding 7).

### The lexical decision-record grep for the read label returned nothing, which settles nothing on its own. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The lexical decision-record grep for the read label returned nothing, which settles nothing on its own.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The lexical decision-record grep for the read label returned nothing, which settles nothing on its own.

### The stale flag misreporting (finding 6). -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The stale flag misreporting (finding 6).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The stale flag misreporting (finding 6).

### Wide and combining characters breaking the clip, the wrap or the caret (finding 6). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Wide and combining characters breaking the clip, the wrap or the caret (finding 6).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Wide and combining characters breaking the clip, the wrap or the caret (finding 6).

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- `?` opening help only from an empty draft. Q125 settled the one-line typing footer with `? every key`, and Esc then `?` works. (iteration 1)
- None this iteration. (iteration 1)
- The `t` collision (rename on Chat at rest, type in the answer panel) and `d` (detail on Chat, detail on a list without a column). They sit in different contexts with different labels drawn, so no user presses one meaning the other. (iteration 1)
- The Activity list's `Enter open` sitting on the help line. The `Enter answer` row covers the waiting row, which is the case that matters. (iteration 1)
- A queued line going out after a failed first send: it is put back, never sent out of order [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1036-1039]. (iteration 2)
- A second send racing the first: `SendText` does nothing while a send is out [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:717-719], and only one line can be queued [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:756-761]. (iteration 2)
- None. (iteration 2)
- Decision-record grep for "typed answer", "in flight", "inbox count" and "Esc close" in the 001, 003 and 004 records found no ruling on answer drafts or on which predicate the counts use. Q186 is the only hit and it only names the needs-you count on the chat status line. As in iteration 2, a lexical miss is weak evidence of absence. (iteration 3)
- Empty-state wording on Inbox, Activity and Routines: covered, including filter misses and failed reads (finding 4). (iteration 3)
- The answer error being invisible when the panel is closed: it is not, because `last_error` takes the line on every tab and the status bar appends the re-run command when it fits [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:86-98]. Only the typed text is lost (finding 2). (iteration 3)
- A resize mid-answer leaving approve gated wrongly (finding 5). (iteration 4)
- The ASCII needs-you and reply marks colliding (finding 7). (iteration 4)
- Wide and combining characters breaking the clip, the wrap or the caret (finding 6). (iteration 4)
- First-run wording mismatch with the user guide (finding 5). (iteration 5)
- The lexical decision-record grep for the read label returned nothing, which settles nothing on its own. (iteration 5)
- The stale flag misreporting (finding 6). (iteration 5)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
- Do any read verbs print a fix on a second stderr line (finding 3)? (iteration 5)
- Does a ruling in the 004 chat UX redesign cover the read label, worded differently than the grep searched? (iteration 5)

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Prior state: `specs/system-skilled-bots/005-bots-refinement-research/research/research.md` (30-iteration fan-out: R1-R13, O1-O10) and `specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup/research/research.md` (5-iteration follow-up: R14-R19, O11-O12). Screen-side items to challenge or extend: R1, R7, R12, R13, O3, O9, O11. resource-map.md not present; skipping coverage gate.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/` (keys/, screens/, components/, layout/, style/, update/, cli/), `design/mockups.md`, `design/chat-mockups.md`, `tests/golden`, `tests/gallery`.
- Reuse candidates: the prior syntheses' evidence anchors.
- Integration points: none; read only.
- Constraints and risks: line anchors in the prior syntheses may drift; re-open before citing.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 5
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-10T05:58:52Z
