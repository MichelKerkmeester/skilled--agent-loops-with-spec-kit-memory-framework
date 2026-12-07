---
title: "Decision Record: Phase 9: docs-refresh"
description: "Why every Do not adopt row of the second reference review stays unbuilt, checked against the code as the close-out leaves it, and how the doc refresh treats line pointers and the orphan banner picture."
trigger_phrases:
  - "docs refresh decision record"
  - "do not adopt record"
  - "fable review declined patterns"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/009-docs-refresh"
    last_updated_at: "2026-12-06T13:00:00Z"
    last_updated_by: "docs-refresh-lane"
    recent_action: "Recorded the Do not adopt rows with their reasons"
    next_safe_action: "Keep the rows unbuilt unless the operator reopens one"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/fable-review.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "docs-refresh-009"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 9: docs-refresh

<!-- SPECKIT_LEVEL: 2 -->
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

Paths below are relative to `.skilled/skills/system-skilled-bots/` unless they start with `specs/` or `.skilled/`. Every `file:line` was read on 2026-12-06 on the branch head `744bb64dcea` plus this child's changes.

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Every Do not adopt row of the second reference review stays unbuilt

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Operator scope ruling Q138 and parent goal decision D4, recorded by the docs refresh lane |

---

<!-- ANCHOR:adr-001-context -->
### Context

The second reference review, `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/fable-review.md`, ends each of its four sections with a "Do not adopt" table: 25 patterns from the reference repos that it advised against. The parent goal's D4 keeps them unbuilt with reasons, and the parent spec names this child as the place that records each one. Children 003 to 008 and 011 have since built the ranked items, so some reasons the review gave rest on code that has changed. Each row below was checked again against the code as it stands, and its reason is the one that holds today.

### Constraints

- A row is declined, not deferred: building one later is an operator ruling and an amendment to D4.
- Lifts come only from MIT or Apache-2.0 sources, so a row whose only source is AGPL, GPL, BUSL or unlicensed could not be lifted even if it were wanted.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: to build none of the 25 patterns and to record each with the reason that holds against today's code.

**How it works**: the four tables below copy each row's pattern and source from the review and give the reason. Where a later child changed the ground under the review's reason, the reason says what changed and why the row still stays out.

#### Section 1, logic

| Pattern | Source | Why it stays out |
|---|---|---|
| Blanket re-run of an orphaned claim with a recovery notice | Omnigent, as ranked first in the prior review | Our resumed child starts cold, with no live session holding its context. Child 005 built the safe split instead: an orphaned request that never started dispatching is re-queued, and one that did start re-runs only when its bot opts in with `recovery: true`, at most twice a day, with a recovery preamble (Q156, `runtime/lib/definition.ts:96`) |
| A model auditor after every round | LongHorizon-Harness | It doubles the cost of every run. The `postcheck` shell command gives the same gate at no model cost (`runtime/lib/definition.ts:105`) |
| Conversation compaction by a summary call | TrueForge, Pi, OpenHands SDK | It needs a second model call per chat run. Child 004 built the channel history, and the cut stays at the last 40 messages and 8,000 characters with a note naming how many earlier lines the bot cannot see (`runtime/lib/conversation.ts:39`, `runtime/lib/conversation.ts:42`). No measurement since shows the cut hurting a run |
| The five in-conversation stuck patterns | OpenHands SDK | They read tool events inside one harness loop, which the runtime never sees. The fatigue stop still names the most common reason a routine stalls (`runtime/lib/routine-state.ts:41`) |
| A freshness check before a reply lands | OpenMatter, as ranked fifth in the prior review | The cause it guards against is gone: child 004 renders the conversation from its file just before the run, so a queued line sees every reply before it. A second check at delivery would compare a file with itself |
| Durable engines, Postgres locks, Durable Objects, fenced leases in a database | Pydantic AI, Restate, UseAgent, Open Inspect, OpenMA | Each needs a server. The seen marker, the rename claim and the lease nonce cover the same ground on one machine, and child 003 made liveness check the process start time as well as the pid (`runtime/lib/request-queue.ts:138`) |
| Mid-turn steering, truncated tool-call guards, large tool-result trimming | Pi, Codex, TrueForge | The executor CLI owns the turn. Our levers are the prompt, the `bots stop` verb and the next run |

#### Section 2, terminal app UX

| Pattern | Source | Why it stays out |
|---|---|---|
| A hold window before an attention notice | Pane and the prior review's fourth UI item | Pane damps a prompt a screen scraper sees appear and vanish. Our needs-you item is a file that only an answer or an expiry removes, so there is no flicker to damp |
| Status detection by reading an agent's screen, with per-agent manifests | Herdr | The screen hosts no agent terminal. Every state comes from a run record, the stronger source |
| Jump hints on a home-row alphabet | Agent Deck | The lists hold a handful of rows, the bots column takes a click or `Alt+J` and `Alt+K`, and the command menu filters by name |
| A fuzzy session finder with regex and sort modes | Pi | The bot picker lists a few bots and their titled conversations, and `bots chat --search` reads every conversation literally |
| Panes, attach, a multiplexer and terminal hosting | cmux, Paneflow, Herdr, Agent Deck | Out of scope for a status and answer screen. The panes child 007 drew are views of records, not hosted terminals |
| Dismiss tombstones stored on disk | cmux | The crate reads no state file and writes none, a rule its architecture test holds. In-memory ids are enough for the seen marks |
| A blinking terminal title while action is required | Codex | The title already carries the waiting count, `! <n> waiting - bots`, and a blink adds motion with no new fact |

#### Section 3, terminal app visual UI

| Pattern | Source | Why it stays out |
|---|---|---|
| One dot for every state, told apart by colour alone | Herdr's default indicator style | It fails in Mono and for a colour-blind reader. Our state glyphs differ by shape, `●`, `◑`, `◌`, `✓`, `⊘`, `✗` and `↻` (`runtime/bots-tui/src/style/sheet.rs:105`) |
| Emoji as state marks | Agent Deck | Their cell width varies by terminal, and the sheet's tests hold every glyph to one cell |
| Shimmer on status text, a starfield and welcome animation | Codex | Each costs redraws and says nothing the spinner does not, and `--no-motion` exists for readers who want even the spinner still |
| A fixed blend for secondary text | Codex | The sheet picks a muted ink per colour tier and checks its contrast against the fill |
| Desktop surfaces, cards and GPU drawing | Paradev, Emdash, Pane, cmux, Paneflow | Not a terminal screen. The operator chose the terminal at its ceiling over a desktop app (Q150) |

#### Section 4, other

| Pattern | Source | Why it stays out |
|---|---|---|
| An unattended self-updater on a daily timer | Agent Deck, Herdr | It is a supply chain surface on a machine that holds chat tokens. `bots ui --download` stays explicit: a typed yes, the contract check, the checksum and the build attestation (Q167) |
| A Homebrew tap and a release toolchain of its own | Agent Deck | The crate ships inside the Skilled tree. Child 008's release workflow publishes the two macOS binaries to a GitHub release, which is all `bots ui --download` reads |
| An approval that lasts a whole session with no expiry | Codex | A standing answer always expires within 24 hours (`runtime/lib/state-root.ts:361`) |
| A WASM or OS-level sandbox of our own | IronClaw, Codex | The executor CLI owns its sandbox. Our posture check decides what we ask it for |
| A rollout trace with an offline reducer | Codex | The run record, the receipts and the result ledger already answer what happened, and `bots runs show` prints one run's story |
| Any code from the AGPL, GPL, BUSL or unlicensed trees | UseAgent, Pane, cmux, Paneflow, Restate examples, the wiki | Lift only from MIT and Apache-2.0, with a row in `THIRD-PARTY-NOTICES.md` and a header like the one on `runtime/bots-tui/src/notify_osc.rs` |
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Record all 25 as declined with today's reasons** | Closes the parent's "Do not adopt" scope with a reason a reader can check | None beyond the writing | 9/10 |
| Copy the review's reasons unchanged | No new reading | Five reasons point at faults children 003, 004 and 005 have since fixed, so the record would mislead | 4/10 |

**Why this one**: a declined row is only useful while its reason is true, and several of the review's reasons were about code that no longer exists.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- Every pattern the review declined has one place that says why, against the code the merge will carry.

**What it costs**:
- A later change can make a reason stale again. Mitigation: each reason names the code or ruling it rests on, so a reader can check it.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A reader takes a declined row as deferred | L | The Constraints say a row reopens only by operator ruling |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The parent spec's out-of-scope list names this record |
| 2 | **Beyond Local Maxima?** | PASS | Each row's reason was checked again rather than copied |
| 3 | **Sufficient?** | PASS | One table row per pattern |
| 4 | **Fits Goal?** | PASS | Parent decision D4 |
| 5 | **Open Horizons?** | PASS | A row can be reopened by a ruling |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- This record only. No code changes for these rows.

**How to roll back**: delete this ADR. Nothing else reads it.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: A stale CLI line pointer is re-pointed at the line that now holds the statement it names

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Docs refresh lane |

---

<!-- ANCHOR:adr-002-context -->
### Context

`ARCHITECTURE.md` cites `.skilled/bin/bots.cjs` 131 times by line number. Later children grew the CLI from about 3,500 lines to 3,965, and most pointers landed on an unrelated line: `main` was cited at `:3378`, which is now a closing brace.

### Constraints

- The skill's citation rule says a line number points at the line holding the named function, constant or sentence.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: to re-point every pointer to the line that holds what its sentence names, a verb's handler at its `function` line and a refusal or bar at the statement that makes it, and to open each new line before keeping it.

**How it works**: a script traced each pointer to the commit that introduced it and read the line it named then, and each sentence was then read beside its new target line. The pointers into `main` name the bar call or the refusal statement, the table rows name the verb's handler.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Re-point to the current line** | Keeps the skill's citation form that every other module citation uses | Drifts again when the CLI grows | 8/10 |
| Reword to function names with no line | Survives later edits | Breaks the citation form the document states in its overview, and the citation gate can no longer check them | 6/10 |

**Why this one**: the document promises `path:line` citations, and the citation gate catches a pointer that runs past the end of the file.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- Every CLI pointer in `ARCHITECTURE.md` lands on the line its sentence names.

**What it costs**:
- The next CLI change shifts them again. Mitigation: the doc alignment topic for the skill covers the CLI as a code root.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A pointer names the right function but not the exact statement | L | The verify view printed each sentence beside its line, and each was read |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `ARCHITECTURE.md` pointers into `.skilled/bin/bots.cjs`.

**How to roll back**: revert the doc hunk.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: The orphan banner picture is removed with its index row

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-06 |
| **Deciders** | Docs refresh lane, per the coordinator's brief |

---

<!-- ANCHOR:adr-003-context -->
### Context

The component index says every picture is a gallery render, and `assets/screenshots/components/desktop/banner.png` had no gallery entry: commit `462051ae830` of child 007 retired the needs-you banner and deleted `runtime/bots-tui/src/components/banner.rs`. The gallery's `STATES` table holds 34 components and none is the banner.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: to remove the picture and its index row, and to repair the three playbook scenarios that still cited the deleted file.

**How it works**: `git rm` removes the picture. BOT-070's triage now reads the status bar's right end, BOT-064's anchors name `inbox_key` in the key module, and BOT-076's anchors drop the banner row.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Remove the picture and its row** | The index statement becomes true | None | 9/10 |
| Keep it as a historical picture | Shows the retired look | The index would claim a gallery render that no test can reproduce | 2/10 |

**Why this one**: a picture the gallery cannot draw is a claim no one can check.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `assets/screenshots/components/desktop/banner.png` removed, `assets/screenshots/components/index.md` rewritten for the 34 components.

**How to roll back**: `git checkout <base> -- .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/banner.png` and restore the row.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: AC-001 closes by waiver after eleven alignment runs, under operator ruling Q180

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-07 |
| **Deciders** | The operator (Q180 in the parent decision record), recorded by the coordinator |

---

<!-- ANCHOR:adr-004-context -->
### Context

AC-001 asks for a rerun of `/local-doc-alignment system-skilled-bots` whose report lists no open finding. The topic covers 354 docs, and each run splits them into three lanes afresh, so each run reads a different sample closely. Eleven runs found 33, 24, 13, 9, none read, 33, 18, 9, 9, 99 and 36 findings. Run 5 hit the provider's daily cap and read no doc. Run 10's 99 came mostly from one wrong sentence copied into 82 scenarios, which its critic swept as one class. Every finding of every run was fixed after its cited code was read.

### Constraints

- Q180: "Two more rounds, then waive": runs 10 and 11 were those rounds, so the row closes on a clean run or by waiver.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: to waive AC-001 after run 11, which found 36 findings, all fixed.

**How it works**: the row reads Waived and names this record. The fixes of runs 10 and 11 are committed (`6196ab64be3`, `7f740f39556`), the playbook validator prints `violations=0 warnings=0` after each, and every variant of each scenario file the fixes touched was rerun on an external executor.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Waive after run 11, per Q180** | Follows the ruling; every finding found is fixed | A later run will likely find more drift in docs no lane read closely | 8/10 |
| Iterate until a clean run | Meets the row as written | The operator declined it in Q180; counts do not fall to zero with a fresh sample each run | 3/10 |
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What it costs**:
- Run 11's critic listed 77 docs no lane read, mostly fixture `BOT.md` files and crate subfolder READMEs, and about 30 screen scenario skip lines it did not judge. They may still drift from the code.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A doc still states something the code does not do | L | The topic stays in `topics.json`, so any later run of the command reads it again |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- `acceptance-criteria.md` AC-001 reads Waived with this record in its Waiver cell.

**How to roll back**: set the row back to Unmet and run the command again.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->
