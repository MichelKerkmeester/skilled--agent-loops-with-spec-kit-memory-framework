# Skill advisor tune proposal (dry run)

Scope: all lanes. Skill filter: system-skilled-doctor (pre_phase_2 answer B). Mode: dry run, nothing written to a live file.

## Discovery

- Skill folders: 17. Tracked skills: 16. Edges: 57. Graph health: healthy (changedSourceFiles=0, staleSkillIds=[]).
- CLI: available (skill_graph_status --warm-only exit 0).

## Analysis: system-skilled-doctor

- Explicit lane: PHRASE_BOOSTS holds two doctor entries (`.skilled-overlays.json`, `overlay status`). The skill's intent_signals hold re-pin phrases (`re-pin my vendored skilled`, `stage an overlay re-pin`, `staged overlay re-pin`) that none of the five failing probe wordings contain, so the doctor's explicit lane reads 0 on P02, P04, P05, P06 and P07 while sk-git reads 1.0 from `commit`.
- Lexical lane: the doctor already leads sk-git on P05 (0.78 vs 0.56) and P06 (1.00 vs 0.44). No CATEGORY_HINTS gap.
- Derived lane: weight 0.12, and the doctor already reads 0.78 on P06 and P07. No trigger gap that moves top-1.
- Gap: explicit-lane phrases that pair a re-pin with a stage or a repository root.

## Proposed changes

### explicit (PHRASE_BOOSTS in .skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts)

```diff
   'overlay status': [['system-skilled-doctor', 1]],
+  're-pin my repository root': [['system-skilled-doctor', 1]],
+  're-pin the vendored skilled': [['system-skilled-doctor', 1]],
+  'stage the re-pin': [['system-skilled-doctor', 1]],
+  'repin stage': [['system-skilled-doctor', 1]],
+  'vendored skilled at my repository root': [['system-skilled-doctor', 1]],
 };
```

### derived

None.

### lexical

None.

## Stats

- Skills with proposed changes: 1. Tokens: 0. Phrases: 5. Triggers: 0. Category hints: 0.
- collision_warnings: none (no existing PHRASE_BOOSTS key, no other skill's intent_signals or trigger_phrases overlap).
- schema_violations: none (each key at most 128 characters, no control characters, boosts 1 within [-1.0, 2.0], skill id in the graph inventory).
- confidence_by_skill: system-skilled-doctor 0.80 (SKILL.md and metadata complete, collision risk limited to the `commit` vocabulary sk-git owns, probe and control files give a baseline).
