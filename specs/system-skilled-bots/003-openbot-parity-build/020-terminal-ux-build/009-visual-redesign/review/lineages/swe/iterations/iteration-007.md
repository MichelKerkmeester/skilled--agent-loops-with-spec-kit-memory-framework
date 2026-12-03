# Review Iteration 007

Mode: review
Dimension: review-focus pass — collisions with siblings 001–008 and the 020-parent decisions (operator focus item 6)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## What was checked

- **Parent decision table**: `020/spec.md` holds PD-1..PD-22. The rows 009 touches are named in its T007/Phase-1b plan: PD-1 order (019.003 → 020.009 → 020.002–007), PD-5 light pair, PD-6 `d` panel, shared-files rows, phase-map row 9, nine-children count, 002's Waits-for line, plus 003-parent row 20 and Q075–Q078 (spec:103, 168–169). All pending Phase 1b — covered by R3-P2-007.
- **Sibling wait chains**: every crate child (002–007) repeats "019.003 first … then 020.002 to 020.007 in number order (PD-1)" in spec+goal D3; key-changing children 003/004/006/007 additionally wait on 001's delta approval. Consistent templates; 009's D3 (spec:148) states its own slot "after 019.003 … and before 020.002 (Q077)" — the Q cite is the known forward reference.
- **001 absorption capacity**: 001 is a delta-only child (D2 "adds no key to the product"), still unapproved ("No delta exists yet"), so T007's scope amendment carrying the four §11.3 items + OX-13 can land before its delta is written. §11.3's premise "`Tab` is free in the key map today" verified: no `KeyCode::Tab`/`BackTab` binding in `keys.rs`.
- **008 merge semantics**: "after 020.008 merges" in 009's Phase-1b means 008's harness/before-set merge (already landed at `5fef2225ede`), not child close — 008 stays "In Progress" until after 020.007 merges (D1/D12, REQ-008). Non-circular: the after set re-derives its inventory from the source at the after-base head, so 009 building first does not invalidate 008's REQ-008 check.
- **After-set write surfaces don't collide**: 009's VR-13/VR-17 write `$F/captures/after*/` under its own folder; 008's after set writes `008-screen-captures/captures/` — disjoint.
- **008 before-set retakes**: T016/T018 retook the sibling's before set at `5fef2225ede` then `f34615e45da`; both remain pre-any-020-crate-change, so Q071's ordering invariant holds though the literal sha moved (stale sha text already recorded as R1-P2-004).
- **VR-16 rail test**: asserts today's bindings (ESC 1–4, `[` `]`, CSI arrows, CR, ESC, 7f, CSI 5~/6~, Ctrl bytes, bracketed paste) reach every action — consistent with the no-key-change invariant (D2, REQ-009's keys.rs diff gate).

## Findings

None this iteration. The collision surface is either serialized by PD-1/PD-15 or explicitly scoped into T007's Phase-1b amendment set, which is already tracked as R3-P2-007.

## Confirmed clean (ruled out)

- Circular wait between 009 Phase 1b and 008's after set: dissolved — 008's merge gate is its before-set merge, already landed.
- `d` panel vs PD-6's detail context, `light` pair vs PD-5's theme table: both acknowledged as named amendments, not silent conflicts.
- §11.3 key-item premises: `Tab` unbound in `keys.rs`; prompt-cursor claim names `overlay_view.cursor`; drag→arrows is verified Orca behavior (iter 6).
- Mockup packet copies (003.001/010.001) are cross-track files, not sibling-owned — PD-11's same-commit rule binds whoever edits them, including 009's rows.

## Operator review focus

Direct coverage of item (6): read each sibling's scope boundary and wait clauses, the parent's PD table and shared-files table, and traced the three amendment targets (PD-1 order, PD-5 pair, PD-6 panel) plus the 001 delta absorption path.

## Verdict rationale

Zero new findings; cumulative 9 open P2s.

Review verdict: PASS
