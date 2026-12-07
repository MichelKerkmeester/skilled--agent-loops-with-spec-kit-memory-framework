# Review Iteration 004

Mode: review
Dimension: maintainability
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## What was checked

Frame grammar operability and palette discipline, packet-copy drift (REQ-011), row-count claims, and the REQ → task → CHK → AC coverage chain.

- `diff` of `.skilled/crates/bots-tui/design/mockups.md` vs `003-terminal-screen/001-ux-and-component-map/design/mockups.md`: identical. Same for `design/chat-mockups.md` vs `010-conversations/001-chat-ux-and-pane-map/design/mockups.md`. REQ-011 is currently Met.
- Dry-ran `build.py`'s own `parse_frames` + `frame_rows` + `split_row` over `frames.md` in a read-only sandbox: all 58 frames parse, zero errors, zero unknown roles, sizes exactly the named set {24x8, 46x16, 46x36, 80x24, 92x12, 100x30, 120x40, 132x40, 140x40} — 46x16 is the keyboard-open portrait of section 11.2.
- Palette discipline: outside the DECLINED M29 record frame, only four literal `#hex/#hex` role pairs occur — `#e6e6e6/#3a3a3a` (band text, ×19), `#a8a8a8/#3a3a3a` (band mark, ×19), `#1e1e1e/#dedede` and `#636363/#dedede` (light band, ×3 each) — exactly the pairs visual-spec.md:77 names. The ~130 distinct pairs inside M29 are the A1 mascot's pixel art; M29 carries `Note: DECLINED … nothing builds it`, so they are not live design surface.
- `tasks.md:156`'s "28 rows the redesign leaves as they are" verified exactly: 016-improvement-research/006-terminal-ux-research/research/research.md holds exactly 28 distinct `TX-` ids. The packet's own research.md "20 rows" claim verified: exactly 20 distinct `OX-` ids.
- REQ coverage audit: spec.md defines REQ-001..REQ-021; acceptance-criteria.md binds AC-001..AC-021 to them 1:1; tasks.md cites every REQ except **REQ-016** in at least one task `Verify:` line or CHK row. CHK-001..CHK-014 all exist.

## Findings

### R4-P2-008 — REQ-016 has no owning task or check row

- **Severity**: P2
- **Location**: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:78` (T101), absence across CHK rows
- **Description**: T101 implements the Orca notices section ("writes the Orca section (MIT, Copyright (c) 2026 Lovecast Inc. …)") but its Verify line cites only `ct vr_01_` (REQ-008). No task and none of CHK-001..CHK-014 runs REQ-016's check (`rg -c '^## Orca$' THIRD_PARTY_NOTICES.md`). The W4 wave row's range "REQ-008 to REQ-019" covers it nominally, but nothing instructs a maintainer to run the actual check before closeout — 20 of 21 requirements carry a task-layer verification, REQ-016 is the sole gap. The AC-016 row backstops it at the acceptance sweep, so this is a coverage/hygiene gap rather than a correctness hole.
- **Evidence**: `rg -n 'REQ-016' tasks.md` returns no rows; `rg -o 'REQ-0[0-9]+' tasks.md | sort -u` shows REQ-016 as the only missing id; CHK list enumerates 001–014 with bindings to REQ-006/007/008/009/010/011/012/013/014/015 only.
- **Suggested fix**: add REQ-016's two `rg` checks to T101's Verify line (or a CHK row), matching the per-REQ convention every other requirement follows.

## Confirmed clean (ruled out)

- REQ-011 packet copies: byte-identical diffs for both mockups.md and chat-mockups.md — currently Met, no drift.
- Frame grammar: all 58 frames parse through the packet's own builder with zero errors; no unknown roles; every frame size is one of the named grids.
- Palette discipline in live frames: only the four spec'd band pairs are drawn outside the declined M29 record frame; the tile `#b3dbf4` token is used only where the spec names it.
- Row-count claims: 28 TX- ids in the referenced 016.006 research, 20 OX- ids in the packet's own research — both exact.
- REQ/AC/CHK structure: 21 REQ ↔ 21 AC 1:1, CHK-001..014 contiguous, every other REQ has task-layer coverage.
- Operator-focus items touched this pass: (2) frame/mockup consistency machinery verified end-to-end by the builder's own parse; (4) Orca lift attribution tracked via REQ-016 — which produced the finding above; (7) the REQ→AC chain is complete, with the noted single gap at the task layer.

## Operator review focus

Addressed (2) by executing the frame grammar against its own parser rather than spot-reading: zero parse failures, disciplined palette. Addressed (4) by auditing which verification step owns the Orca-notices requirement — found the REQ-016 gap. Addressed (7) by the REQ↔AC↔task binding audit: complete except REQ-016 at the task layer.

## Verdict rationale

One P2. The design package is operable by a maintainer: the frame grammar is machine-checked consistent, doc copies are in sync, and the requirement lattice is complete with one task-layer coverage gap. CONDITIONAL under the convention that open P2s prevent PASS without advisories is not warranted — the prior iterations treated all-P2 tails as PASS-with-advisories; this iteration stands as PASS with advisories.

Review verdict: PASS
