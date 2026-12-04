---
title: "Decision Record: Continuous improvement loop for system-skilled-bots"
description: "The AUTO-DECISIONs the overnight loop took under the standing order Q110: where the packet lives, which executors run, where each cycle's review state goes."
trigger_phrases:
  - "continuous improvement decision record"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement"
    last_updated_at: "2026-12-04T00:00:00Z"
    last_updated_by: "cycle-01"
    recent_action: "Recorded the cycle 01 AUTO-DECISIONs"
    next_safe_action: "Add an ADR when a later cycle takes a new decision"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "ci-loop-cycle-01"
      parent_session_id: null
    completion_pct: 10
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Continuous improvement loop for system-skilled-bots

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: A new top-level packet for the loop, outside the 003 epic

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The overnight coordinator, under the operator's standing order Q110 |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator ordered a loop that runs until 07:00 (Q111) and asked nothing be asked overnight (Q110). The loop needs a packet that owns its writes, and the 003 epic counts its children toward its goal.

### Constraints

- A child under 003 would move the epic goal's counts for work the epic never planned.
- The crate units build under 003 at the same time, so the loop must stay out of that tree.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: `specs/system-skilled-bots/004-continuous-improvement/`, a new top-level packet in the track.

**How it works**: cycle 01 scaffolds it at the level `recommend-level.sh` gives (Level 2) and every later cycle adds its row to `cycles.md` and its state under `review/cycle-NN/` or `research/cycle-NN/`.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **New top-level packet** | Epic counts stay true; clear ownership | One more packet in the track | 8/10 |
| A child under the 003 epic | Sits beside the parity work | Moves the epic's counts; shares a tree with the crate units | 4/10 |

**Why this one**: the epic's goal counts stay true and the loop never writes inside the crate units' tree.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The epic goal's counts stay true.
- The loop's writes stay out of the 003 tree.

**What it costs**:
- The operator reads two places for the night's bots work. Mitigation: the last cycle's summary in `implementation-summary.md` links the epic.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wanted the cycles folded into the epic | L | Saved as question 13 for 07:00; the folder can move with `relocate.mjs` |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Every write needs a packet |
| 2 | **Beyond Local Maxima?** | PASS | The epic child was weighed |
| 3 | **Sufficient?** | PASS | One Level 2 packet with a cycle log |
| 4 | **Fits Goal?** | PASS | The order is the loop itself |
| 5 | **Open Horizons?** | PASS | The folder can be relocated later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- A new packet folder with `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `decision-record.md`, `implementation-summary.md` and `cycles.md`.

**How to roll back**: `git revert` the scaffold commit, or move the folder with `relocate.mjs` if the operator picks the epic.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The executor lanes and how each is reached

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110, amended by the operator at 01:00 and 01:05) |
| **Date** | 2026-12-04 |
| **Deciders** | The operator (lanes), the overnight coordinator (routes) |

---

<!-- ANCHOR:adr-002-context -->
### Context

Q111 names DeepSeek Flash max, GLM 5.3 and Luna xhigh fast. At 01:00 the operator narrowed GLM to "Glm 5.3 flash max btw not normal one", and at 01:05 added "Also swe 2 max cli devin".

### Constraints

- `vibe-worker.sh` reads the keychain, so the Vibe route is not used.
- GPT models run only on the GPT provider through cli-codex.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: four lanes. cli-pi `llmgateway/deepseek-v4.1-flash-1017` at max, cli-pi `llmgateway/glm-5.3-flash` at max (alternate cli-opencode `opencode-go/glm-5.3-flash` at max), cli-codex `gpt-6-luna` at xhigh on the fast tier, and cli-devin `swe-2-max`.

**How it works**: review lineages run through `fanout-run.cjs`; fix briefs run through the worker scripts in the overnight state folder (`pi-worker.sh`, `pi-glm-worker.sh`, `codex-worker.sh`, `devin-swe-worker.sh`, and `opencode-worker.sh` for the alternate), each tested on one small brief first.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **cli-pi for GLM Flash** | Smoke-tested; in the fan-out allowlist | None found | 9/10 |
| cli-opencode full `opencode-go/glm-5.3` | The first route named | The operator ruled it out; it answered `Model unavailable` in the cycle 01 smoke test | 1/10 |

**Why this one**: it is the operator's named model on a route that answered.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- Four independent model families read each area.

**What it costs**:
- More load on the machine. Mitigation: at most 6 live CLI workers, none started above a load of 9.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| Luna runs out of quota | M | Drop Luna for the night and save it as a 07:00 question |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The order names the models |
| 2 | **Beyond Local Maxima?** | PASS | The opencode routes were weighed |
| 3 | **Sufficient?** | PASS | Each lane passed a smoke test |
| 4 | **Fits Goal?** | PASS | Matches Q111 and its two amendments |
| 5 | **Open Horizons?** | PASS | Lanes can drop per cycle without changing the loop |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- Two new worker scripts in the overnight state folder, `opencode-worker.sh` and `codex-worker.sh`, outside the repository.

**How to roll back**: delete the two scripts; nothing in the repository depends on them.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Each cycle's review state in its own `review/cycle-NN/` folder

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The overnight coordinator |

---

<!-- ANCHOR:adr-003-context -->
### Context

The `/deep:review` workflow resolves a root packet's artifacts to `review/`, and a second run in the same folder needs `--restart`, which archives the first. The order asks for `review/cycle-NN/` so every cycle keeps its own state.

### Constraints

- A cycle must not archive or overwrite an earlier cycle's findings.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: pass `--base-artifact-dir review/cycle-NN` to `fanout-run.cjs`, and write that folder's root config and inputs as the workflow's fan-out steps describe.

**How it works**: each cycle's lineages, merged registry and report live in their own folder, and no `--restart` is needed between cycles.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **`review/cycle-NN/` per cycle** | Every cycle's state stays readable | Departs from the resolver's default path | 8/10 |
| One `review/` with `--restart` each cycle | The resolver's default | Archives the previous cycle each time | 5/10 |

**Why this one**: the order names it and it keeps each cycle's evidence in place.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- A later cycle can read an earlier cycle's findings directly.

**What it costs**:
- The workflow's own artifact resolver is bypassed. Mitigation: the runner validates the folder and the inputs, and the preview ran clean.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A tool expects `review/` at the root | L | Each cycle folder carries the same files `review/` would |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Cycles would overwrite each other |
| 2 | **Beyond Local Maxima?** | PASS | `--restart` was weighed |
| 3 | **Sufficient?** | PASS | One flag |
| 4 | **Fits Goal?** | PASS | The order names the layout |
| 5 | **Open Horizons?** | PASS | Works for research cycles the same way |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `review/cycle-01/` holds the cycle 01 fan-out inputs, config, lineages and merged report.

**How to roll back**: move a cycle folder's contents to `review/` if a tool needs the default path.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.
<!-- /ANCHOR:operator-answers-verbatim -->

---
