---
title: "Decision Record: Fresh review fixes: seven overlay engine findings"
description: "Why a duplicated JSON key on an edited path is refused rather than edited at its last copy, and why a link the engine cannot prove it wrote stops apply rather than being deleted."
trigger_phrases:
  - "fresh review fixes decision record"
  - "duplicated json key refused"
  - "directory overlay foreign link"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/006-fresh-review-fixes"
    last_updated_at: "2026-12-09T07:07:24Z"
    last_updated_by: "template-author"
    recent_action: "Initialized decision record template"
    next_safe_action: "Replace continuity placeholders"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-fresh-review-fixes"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Fresh review fixes: seven overlay engine findings

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Refuse a duplicated JSON key on an edited path

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-09 |
| **Deciders** | The implementing agent, choosing between the two options the operator's brief allowed |

---

<!-- ANCHOR:adr-001-context -->
### Context

`planOperation` finds an object member with `Array.prototype.find`, so a `set` edits the first copy of a key the live document holds twice. `JSON.parse`, and the other readers a project runs, keep the last copy. The measured probe shows `apply` writing `"mode": "ours"` into the first copy, `JSON.parse` still reading `b`, and `status` printing `RESULT: PASSED`. The brief allowed either editing the last copy or refusing with a clear message.

### Constraints

- A json-entry plan that throws is already turned into a refused destination with a `Next:` line, so a refusal needs no new path.
- The engine already refuses the same kind of ambiguity for an anchor that matches more than one array item (`anchor "<x>" appears N times`).
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: refuse any entry-set operation whose path, or the key it writes, crosses an object that holds that key more than once.

**How it works**: the operation's walk and its final-key lookups use one helper that counts the members with the key and throws `key "<path>" appears N times` when there is more than one. The json-entry planner records that reason as a problem, `status` reports the destination as `cannot-apply`, and `jsonEntryRemedy` adds a `Next:` line that says to remove the extra copies by hand.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Refuse the operation** | Never guesses which copy a reader uses; matches the anchor rule; the person sees the defect in the live file | The overlay waits until a person removes the extra copy | 8/10 |
| Edit the last copy | The overlay takes effect for `JSON.parse` readers at once | A strict reader rejects the file anyway; a dropped key later exposes the first copy, which apply never wrote; the duplicate stays hidden | 5/10 |

**Why this one**: a duplicated key is a defect in the live file that no edit can make unambiguous, and the engine already refuses ambiguity of the same kind for anchors.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- `status` stops reporting a duplicated-key document as in sync while the overlay has no effect.
- The refusal names the key and the fix.

**What it costs**:
- A project whose upstream file carries a duplicated key on an overlaid path cannot apply that entry set until someone removes the extra copy. Mitigation: the `Next:` line says so.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| An upstream file that ships a duplicated key blocks an apply that used to exit 0 | M | The block was a silent no-op before; the new line names the key and the remedy |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The probe in `spec.md` shows the overlay without effect while `status` passes |
| 2 | **Beyond Local Maxima?** | PASS | Both options of the brief were weighed above |
| 3 | **Sufficient?** | PASS | One lookup helper and one remedy branch |
| 4 | **Fits Goal?** | PASS | It is finding 5 of this packet |
| 5 | **Open Horizons?** | PASS | No state or manifest format changes |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `planOperation` and its remove-items path use the counting lookup for every key they walk or write.
- `jsonEntryRemedy` gets a branch for the `appears N times` key reason.

**How to roll back**: revert the commit that holds this packet. No data written by the new engine depends on the change.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: A link the engine cannot prove it wrote stops apply

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-09 |
| **Deciders** | The implementing agent, following the brief's rule that apply removes only its own output |

---

<!-- ANCHOR:adr-002-context -->
### Context

Inside a directory overlay, a live file the source does not ship is deleted only when the state records the engine's hash for it, or it holds upstream's bytes; any other file is `live-edited` and stops apply. A live link gets no output at all, so apply deletes it without a word. The engine records no hash for the links a directory source ships, so it cannot tell a link it wrote and the source later dropped from a link a person added.

### Constraints

- Recording link hashes would need an output, and a state record, for every link a directory source ships, which changes the status counts and the state file every consumer reads.
- The engine's rule is that apply removes only its own output.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: give a live link the source does not ship the same removal output a file gets, compared by its link target, so the classifier calls it `live-edited` unless the state or upstream at the pin proves it the engine's.

**How it works**: the directory planner pushes an output with no desired bytes for the link. `analyze` reads such an output's live value as the link target, so a dangling link still counts. A link upstream ships at the pin with the same target is the overlay's to delete. `apply --capture` on the link copies it into the source as a link.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Removal output, judged like a file** | Small; reuses the classifier; keeps the removal rule | A link a source stops shipping also stops apply once, until a person removes it | 8/10 |
| Record every directory link in the state | Tells the two cases apart | Adds outputs for every shipped link, changing status counts, the state file and the upstream-loss check | 4/10 |
| Refuse the whole entry as a shape problem | Names a move-aside remedy | Turns the entry's other pending files into `both-changed`, and status no longer says `live-edited` | 5/10 |

**Why this one**: it closes the silent delete with the smallest change and keeps the verdict a person already knows from files.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- Apply no longer deletes a link it did not write.
- `status` names the link as `live-edited`, and its capture keeps it a link.

**What it costs**:
- When a directory source stops shipping a link, the live link stops apply until a person deletes it by hand. Mitigation: the status line names the path.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A project that removes a link from a directory source sees one stopped apply | L | The fix is one `rm` of the named path; the case is named in `implementation-summary.md` |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The probe in `spec.md` shows the link gone after apply |
| 2 | **Beyond Local Maxima?** | PASS | Three options weighed above |
| 3 | **Sufficient?** | PASS | One output shape and one live reader branch |
| 4 | **Fits Goal?** | PASS | It is finding 3 of this packet |
| 5 | **Open Horizons?** | PASS | Recording link hashes stays possible later without undoing this |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- `planDirectoryOverlay` gives an undesired live link a removal output.
- `analyze` reads a link output's live value as its target, and `captureUnderLock` writes a link into the source for a link.

**How to roll back**: revert the commit that holds this packet.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Fix all 14 review findings across both repositories now, the P1s and the P2s alike. | Relayed by the parent session as already decided by the operator. | None | REQ-001 |
| Q002 | This packet holds the seven overlay engine findings; the other seven live in the other repository's packet. | Relayed by the parent session as already decided by the operator. | None | spec.md |
| Q003 | The remediation lives in a new phase child, 006-fresh-review-fixes, under 009-flat-consumer-layout. | Relayed by the parent session as already decided by the operator. | None | specs/system-skilled-doctor/009-flat-consumer-layout/006-fresh-review-fixes |
| Q004 | Both /speckit:plan and /speckit:implement run in :auto mode. | Relayed by the parent session as already decided by the operator. | None | plan.md |
| Q005 | Skilled's v4.3.0.0 release notes describe both overlay engine review rounds, the Dec 8 remediation and these fixes. | Not stated. | None | .skilled/changelog/skilled/v4.3.0.0.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: operator-brief:fix-all-findings -->

Question:
```text
Which of the 14 review findings across both repositories are fixed now?
```

Options: none

Answer:
```text
fix all 14 review findings across both repositories now, P1s and P2s
```

### Q002
<!-- source: operator-brief:packet-holds-engine-findings -->

Question:
```text
Which findings does this packet hold?
```

Options: none

Answer:
```text
this packet holds the 7 engine ones
```

### Q003
<!-- source: operator-brief:new-child-packets -->

Question:
```text
Where do the remediation packets live?
```

Options: none

Answer:
```text
packets live in new children
```

### Q004
<!-- source: operator-brief:workflows-auto -->

Question:
```text
In which mode do /speckit:plan and /speckit:implement run?
```

Options: none

Answer:
```text
both workflows run :auto
```

### Q005
<!-- source: claude:2c68a594-358c-4faa-8f6d-9d779e248ea9:toolu_01VF8R2T5FKYYe9thf8dPZSK:1 -->

Question:
```text
Skilled's v4.3.0.0 System Skilled Doctor section covers only the re-pin stage. Which overlay engine fixes should it add?
```

Options:
```text
Both review rounds (Recommended)
Today's fixes only
```

Answer:
```text
Both review rounds (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->

---
