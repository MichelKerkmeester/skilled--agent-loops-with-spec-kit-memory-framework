---
title: "Decision Record: Phase 5: barter-overlay-and-cite-redirect"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "005-barter-overlay-and-cite-redirect operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/005-barter-overlay-and-cite-redirect"
    last_updated_at: "2026-11-30T05:18:32.073Z"
    last_updated_by: "decision-record-writer"
    recent_action: "Recorded operator decisions"
    next_safe_action: "Review the recorded operator decisions"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "decision-record-writer"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 5: barter-overlay-and-cite-redirect

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | The two playbook conflicts keep Barter's text with the advisor's new path | Barter's rows are project content, and only the path moved upstream. | None | Not linked to a requirement yet. |
| Q002 | The sk-code json-entry keeps its summary text and moves only its pin | The summary was reviewed and still describes the skill. | None | Not linked to a requirement yet. |
| Q003 | Five archived READMEs on the moved track get frontmatter before PR #110 merges | The spec check reported them as failing once their path moved, though they failed on main already. | None | Not linked to a requirement yet. |
| Q004 | The live Barter re-pin runs onto `4e9db2e0a1b` | The staged run ended `RESULT: STAGED` with nothing blocked. | None | Not linked to a requirement yet. |
| Q005 | Barter's advisor is reinstalled and rebuilt under the new folder | The re-pin left the new folder with no `node_modules` or `dist`, so the advisor was down. | None | Not linked to a requirement yet. |
| Q006 | The eight overlay READMEs move to `framework/skills/system-skilled-advisor/` | They document overlay folders that moved with the advisor. | None | Not linked to a requirement yet. |
| Q007 | The gitignored research files left on the old track move to the new track path | They belong to packets that now live under the new path. | None | Not linked to a requirement yet. |
| Q008 | Barter's old advisor runtime folder is deleted with no archive | Its graph DB and `node_modules` are rebuildable, and nothing reads the old path. | None | Not linked to a requirement yet. |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01X1PkSHSTWh8KcDjCxncFXB:0 -->

Question:
```text
Barter re-pin: the two sk-code playbook overlays conflict with upstream 4e9db2e0a1b. In both files, upstream only renamed the advisor path to system-skilled-advisor and bumped the version. Barter only changed its own text (the SD-003 row with Swift/Go/React Native, the fallback description, and the awk prompt command). How should I resolve them?
```

Options:
```text
Barter text + new path (Recommended)
Take upstream wholesale
Show me the hunks first
```

Answer:
```text
Barter text + new path (Recommended)
```

### Q002
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01X1PkSHSTWh8KcDjCxncFXB:1 -->

Question:
```text
Barter re-pin: the sk-code-graph-metadata-summary json-entry overlay only sets derived.causal_summary. Upstream changed one other line in that file (an edge target renamed to system-skilled-advisor) and left causal_summary alone. What should I do with it?
```

Options:
```text
Keep, re-pin hash (Recommended)
Review summary text too
```

Answer:
```text
Review summary text too
```

### Q003
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01P5fPaW1ZjAuAqcJvLYFbrm:0 -->

Question:
```text
PR #110 (advisor spec track rename): 37 checks pass and the template check now passes. One check still fails: five archived packets (z_archive/004-008) fail GREP_CONVENTION because their README has no frontmatter. They fail identically at the old path on main, so this is pre-existing. The check calls them 'new' only because their path moved. Merge with --admin, as PR #109 was?
```

Options:
```text
Merge with --admin (Recommended)
Fix the READMEs first
Hold the merge
```

Answer:
```text
Fix the READMEs first
```

### Q004
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01P5fPaW1ZjAuAqcJvLYFbrm:1 -->

Question:
```text
Barter live re-pin onto 4e9db2e0a1b: the staged run is clean (RESULT: STAGED, 174/174 ok, no BLOCKED). The live run rewrites barter/ai-speckit/skilled (copy 1955 paths, delete 713) and runs 17 regenerate and 21 verify steps, then apply --relayout and /doctor:update record-base. Undo: `overlay-engine.cjs repin --rollback <run-id> --root barter/ai-speckit/skilled` (the engine backs up every path first). A tarball of the overlays folder is in my scratchpad. Go ahead?
```

Options:
```text
Run live re-pin (Recommended)
Not yet
```

Answer:
```text
Run live re-pin (Recommended)
```

### Q005
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01QUFus2E2S4zwPPbrnvACEg:0 -->

Question:
```text
Barter's advisor is down after the re-pin. `skill-advisor.cjs` exits 69 because `.skilled/skills/system-skilled-advisor/runtime` has no node_modules or dist, and 2 spec-kit dist files still point at the old folder. Fixing it means phase 004's sequence in Barter's tree: `npm ci && npm run build` in the advisor runtime, rebuild the spec-kit dist, back up skill-graph.sqlite, then advisor_rebuild/scan/validate/status. Undo: delete the new runtime's node_modules and dist, and restore the spec-kit dist from a copy I take first. The old folder's untracked runtime (4,610 files: DB, backups, node_modules) is left as is. Go ahead?
```

Options:
```text
Rebuild now (Recommended)
Leave it to me
```

Answer:
```text
Rebuild now (Recommended)
```

### Q006
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01QUFus2E2S4zwPPbrnvACEg:1 -->

Question:
```text
Barter's overlay tree still has 8 tracked README.md files under overlays/framework/skills/system-skill-advisor/ that describe the overlay folders. relayout moved only manifest sources, so the new folder has none. Move them to system-skilled-advisor/ and update their path text?
```

Options:
```text
Move them (Recommended)
Leave them
```

Answer:
```text
Move them (Recommended)
```

### Q007
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01DbD6WzsD23Tos1ukXVqL5S:1 -->

Question:
```text
The track rename left 3,723 gitignored files (138 MB: deep-loop research, review lineages and context data) at the old specs/system-skill-advisor/ path in the primary checkout. Git sees none of them, and none collide with the new path. What should happen to them?
```

Options:
```text
Move to new path (Recommended)
Leave them
```

Answer:
```text
Move to new path (Recommended)
```

### Q008
<!-- source: claude:e3296234-54dc-4c25-9de9-b889180d1a51:toolu_01J3f3GkEkrzCbsvBHCDq4EC:2 -->

Question:
```text
Barter's old advisor folder skilled/.skilled/skills/system-skill-advisor/ holds 441 MB of untracked runtime output (graph DB, its backups, node_modules) and nothing reads it now. Delete it? Deleting untracked files has no git undo; the tar option keeps a copy in the scratchpad, which a reboot can clear.
```

Options:
```text
Tar, then delete (Recommended)
Delete outright
Keep it
```

Answer:
```text
Delete outright
```

<!-- /ANCHOR:operator-answers-verbatim -->
