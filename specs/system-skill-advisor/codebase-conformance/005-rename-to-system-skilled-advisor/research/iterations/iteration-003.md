# Iteration 3: Runtime links and linked-project install paths

## Focus

Which runtime mirrors, symlinks, user-level copies and linked-project install paths name the skill?

## Actions Taken

- Read the config, state log, strategy, registry and existing synthesis before research. The lineage session id is 2026-11-29T07:43:30Z, iteration records 1 and 2 are present, progressive synthesis is enabled, and iteration 3's narrative and delta did not exist.
- Inspected the live symlink targets for the DSH, Vibe, Claude, OpenCode, Pi, changelog, hooks and global Claude instruction paths. Searched the named runtime roots and AGENTS.md for the old identity.
- Read the doctor symlink manifest, engine and install/symlink route contracts. The install guide is read-only and prints the link/build steps; the symlink engine works from the generic manifest entries.

## Findings

1. **The DSH, Vibe, changelog and hook aliases name the old root.** The live links .dsh/skills/system-skill-advisor and .vibe/skills/system-skill-advisor target ../../.skilled/skills/system-skill-advisor. The changelog alias .skilled/changelog/system-skill-advisor points to ../skills/system-skill-advisor/changelog, and .skilled/hooks/skill-advisor/README.md points to the old hook document. Retarget the links under the new folder while keeping the short hooks/skill-advisor path and changelog contents intact. Stale targets leave the link destinations unavailable; host-specific diagnostics were not traced. [INFERENCE: direct readlink inspection; the targets were observed in this checkout] [SOURCE: .skilled/commands/doctor/scripts/symlink-engine.cjs:317-321] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:11-12]

2. **The runtime-wide links do not key on this skill name.** .claude/skills, .opencode/skills and .pi/skills all resolve to .skilled/skills. The rename changes a child under that shared directory, so these links need no per-skill edit. The queried .cursor/skills and .codex/skills paths are absent in this checkout. The doctor manifest lists runtime roots as generic directories rather than naming individual skill roots. [INFERENCE: direct readlink inspection and .skilled/commands/doctor/assets/symlink-manifest.json:5-12]

3. **The global Claude instruction is a symlink, and its source has one stale path.** ~/.claude/CLAUDE.md resolves to the repository's AGENTS.md, so there is no second copy to update. AGENTS.md:64 points to .skilled/skills/system-skill-advisor/hooks/skill-advisor-hook.md. Update that source path while retaining the short hook filename. [SOURCE: AGENTS.md:64] [INFERENCE: direct readlink inspection of ~/.claude/CLAUDE.md]

4. **Linked-project setup uses generic directory links, but its printed build commands name the old root.** The symlink manifest links .skilled and selected runtime directories as whole entries. /doctor:install is documented as a guide that only prints commands; the presentation's two npm commands at lines 44-45 use .skilled/skills/system-skill-advisor/runtime and will fail loudly when the folder moves. The manifest itself has no old skill-id entry. The doctor overlay and update flows were not traced far enough to classify their path references. [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:3-12] [SOURCE: .skilled/commands/doctor/scripts/symlink-engine.cjs:441-472] [SOURCE: .skilled/commands/doctor/install.md:72-75] [SOURCE: .skilled/commands/doctor/symlink.md:57-60] [SOURCE: .skilled/commands/doctor/assets/doctor-install-presentation.txt:44] [SOURCE: .skilled/commands/doctor/assets/doctor-install-presentation.txt:45]

## File-by-File Inventory

Counts below are name-specific path/text occurrences from this focus, not a repository-wide total.

- .dsh/skills/system-skill-advisor — 1 old-root path in a live symlink; must-change machine-read path, likely silent runtime lookup loss if stale.
- .vibe/skills/system-skill-advisor — 1 old-root path in a live symlink; same classification and uncertainty as DSH.
- .skilled/changelog/system-skill-advisor — 2 old-root segments across the symlink name and target; must-change live alias, while preserving the changelog contents as frozen history.
- .skilled/hooks/skill-advisor/README.md — 1 old-root segment in the symlink target; retarget it, keep the short alias path.
- AGENTS.md — 1 documentation path at line 64; doc/prose should-change. ~/.claude/CLAUDE.md is a symlink to this file and adds no independent content.
- .skilled/commands/doctor/assets/doctor-install-presentation.txt — 2 printed npm commands at lines 44-45; must-change, and stale commands fail loudly.
- .skilled/commands/doctor/assets/symlink-manifest.json — 0 skill-specific hits; it links generic roots, so no skill-name entry needs changing.
- .claude/skills, .opencode/skills and .pi/skills — 0 skill-specific path hits; each links the shared skills directory.
- .cursor/skills and .codex/skills — absent in this checkout.

## Questions Answered

The live DSH and Vibe aliases, whole-skills-directory mirrors, global Claude instruction path and generic linked-project symlink route are identified. The broader strategy question remains open because the doctor overlay and update inventories still need a focused pass.

## Questions Remaining

- Do the doctor overlay and update manifests, generators or linked-project copies contain additional skill-specific source or destination paths?
- Which self-path references inside the renamed skill tree are machine-read versus prose, while keeping the short skill-advisor token unchanged?

## Edge Cases

- Ambiguous behavior: stale direct links are observably dangling after the target move, but each runtime's user-facing error or silent-skip behavior was not traced.
- Missing dependency: the doctor overlay/update path inventory was not inspected narrowly; no claim is made that those flows are clear.
- Partial success: runtime links and the install/symlink routes were identified; overlay/update classification remains open.

## Sources Consulted

- .dsh/skills/system-skill-advisor and .vibe/skills/system-skill-advisor (live symlink inspection)
- .claude/skills, .opencode/skills and .pi/skills (live symlink inspection)
- .skilled/changelog/system-skill-advisor and .skilled/hooks/skill-advisor/README.md (live symlink inspection)
- ~/.claude/CLAUDE.md (live symlink inspection)
- AGENTS.md
- .skilled/commands/doctor/assets/symlink-manifest.json
- .skilled/commands/doctor/scripts/symlink-engine.cjs
- .skilled/commands/doctor/install.md
- .skilled/commands/doctor/symlink.md
- .skilled/commands/doctor/assets/doctor-install-presentation.txt

## Assessment

- New information ratio: 0.75
- Questions addressed: runtime-specific aliases and mirrors; global instruction source; generic linked-project symlink contract and stale install build instructions
- Questions answered: no full strategy question was closed; the symlink and install sub-scope has enough evidence for continuation

## Reflection

- What worked and why: checking the live symlink targets separated direct skill-root links from whole-directory runtime links, which a text search alone does not establish.
- What did not work and why: searching broad doctor assets produced more unrelated path references than could be classified in this pass, and the overlay/update contracts remain to be followed.
- What I would do differently: trace only the overlay and update manifest readers next, then compare their source and destination inventories with the old root.

## Recommended Next Focus

Trace the doctor overlay and update manifest readers for skill-specific source/destination paths, then inspect self-path references inside the skill tree.

## SCOPE VIOLATIONS

- None. No researched target outside this packet was modified.
