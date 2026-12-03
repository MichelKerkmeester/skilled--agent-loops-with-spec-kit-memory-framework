---
title: "Decision Record: Phase 8: screen-captures"
description: "The decisions of the screen-capture child taken after its plan was written: the split of the skill folder's app screenshots into desktop and mobile subfolders."
trigger_phrases:
  - "screen captures decisions"
  - "screenshots desktop mobile split"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures"
    last_updated_at: "2026-12-03T12:00:00Z"
    last_updated_by: "020-008-split"
    recent_action: "Recorded ADR-001, the desktop and mobile split"
    next_safe_action: "Take the after set once 020.007 has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-008-split-adr"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 8: screen-captures

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: The skill folder's screenshots split into desktop and mobile

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-03 |
| **Deciders** | The operator (Q090 in `../../decision-record.md`) |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator asked on 2026-12-03, verbatim: "Screenshots should be split into mobile vs desktop subfolders". The skill folder's capture set at `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` held `emulated/` and `window/` directly, all at desktop grids. 020.009 adds a phone after set at the Orca phone grids and 020.010 adds a component gallery, so phone and desktop captures would share one folder.

### Constraints

- The earlier operator rule of 2026-12-02 keeps app screenshots in the skill folder and not in a spec folder.
- Research and review logs record history, so they keep the old paths.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: Every set under `assets/screenshots/` gets `desktop/` and `mobile/` subfolders. A capture goes in `mobile/` when its grid is a phone grid, otherwise in `desktop/`.

**How it works**: The 94 current captures move to `terminal-screen/desktop/`. The emulated shots sit at its root, and the epic's Q107 ungrouped the `emulated` subfolder of `desktop/` that this record first named. A real-window shot goes in `terminal-screen/desktop/` too, with a `window-` filename prefix. `index.md` and `contact-sheet.html` stay at the set root and link the new paths. `terminal-screen/mobile/` holds a short README until 020.009's phone after set fills it. 020.010's gallery writes `components/desktop/` and `components/mobile/`. This child's after set is all desktop, so T014 copies it into `desktop/`.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **`desktop/` and `mobile/` inside each set** | One rule for every set, and each set keeps one index | Every live path gains one folder | 8/10 |
| Two top-level folders, `screenshots/desktop/` and `screenshots/mobile/` | Fewer folders | Each set's index and contact sheet split in two | 4/10 |

**Why this one**: The operator approved this reading in the workspace question. A set keeps its one index and contact sheet.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- A phone capture and a desktop capture never share a folder.
- The rule is one line in each set's `index.md`.

**What it costs**:
- The live docs of 008, 009, 010 and the 020 parent name the new paths. Mitigation: one `rg` over those folders prints no old path.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A later copy of an index from the harness links `emulated/` at the set root | M | T014 copies the PNGs into `desktop/` and puts every image path under `desktop/` |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The operator asked for the split on 2026-12-03 |
| 2 | **Beyond Local Maxima?** | PASS | Two top-level folders were considered and rejected |
| 3 | **Sufficient?** | PASS | Each set gains two subfolders and one rule line, nothing else |
| 4 | **Fits Goal?** | PASS | D2 still limits this child's `.skilled/` writes to the capture set |
| 5 | **Open Horizons?** | PASS | A new set follows the same rule |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `git mv` of the set's `emulated` and `window` folders into `terminal-screen/desktop/`, with the links of `index.md` and `contact-sheet.html` rewritten.
- `terminal-screen/mobile/README.md` and the rule line in `index.md`.
- D2, T014, the plan row and goal criterion 6 of this child, the folder rows of 020.009 and 020.010 and the 020 parent `spec.md`.

**How to roll back**: Revert the two commits of this amendment.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->
