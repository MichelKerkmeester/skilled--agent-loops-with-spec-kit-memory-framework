---
title: "Decision Record: Phase 8: other-recommendations"
description: "Why the first publish of the bots UI release is waived: the operator merged the close-out into main without dispatching the release workflow."
trigger_phrases:
  - "other recommendations decision record"
  - "bots ui release waiver"
  - "first publish waived"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/008-other-recommendations"
    last_updated_at: "2026-12-07T10:30:00Z"
    last_updated_by: "closeout-coordinator"
    recent_action: "Recorded the waiver of the first release publish"
    next_safe_action: "Dispatch Bots UI Release from main only on a new operator yes"
    blockers: []
    key_files:
      - ".github/workflows/bots-ui-release.yml"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-other-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 8: other-recommendations

<!-- SPECKIT_LEVEL: 2 -->
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The first publish of the bots UI release is waived

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-07 |
| **Deciders** | The operator (Q178 and Q183 in the parent decision record), recorded by the coordinator |

---

<!-- ANCHOR:adr-001-context -->
### Context

AC-006 closes when `Bots UI Release` runs from `main` with `publish: true` and the release `bots-ui-contract-1` lists both darwin binaries, their build attestations and the manifest. Ruling Q166 said yes to that publish. When pull request 122 was ready, the operator chose "Merge only" (Q178), and after the merge, asked to dispatch the release or waive the row, chose "Waive AC-006 (Recommended)" (Q183).

### Constraints

- D6 of the parent goal: a release publish waits for the operator's yes, and that yes was withdrawn.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: to waive AC-006 and publish nothing.

**How it works**: the workflow, the manifest script and `bots ui --download` stay as built and tested. The build job ran green on the pull request, and the publish job has never run. Until a release exists, `bots ui --download` refuses with `ui-download-failed`, and the screen installs from source with cargo as before.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Waive, per Q183** | Follows the operator's choice; nothing public to take back | A host without cargo cannot install the screen yet | 8/10 |
| Dispatch the release now | Meets the row as written | The operator declined it twice; a downloaded binary cannot be recalled | 3/10 |
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What it costs**:
- `bots ui --download` has nothing to download until someone dispatches `Bots UI Release` from `main` with `publish: true`.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The publish job fails the first time it runs, untested end to end | M | Its build job ran green on pull request 122, and the publish job can be rerun before any announcement |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `acceptance-criteria.md` AC-006 reads Waived with this record in its Waiver cell.

**How to roll back**: dispatch `Bots UI Release` from `main` with `publish: true`, check the release lists both binaries and the manifest, and set the row to Met.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->
