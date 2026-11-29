# Iteration 10: Runtime Link Census and Re-pin Availability

## Focus

Continue the remaining root-level consumer inventory. If a post-rename upstream commit becomes available, derive its exact re-pin path set from `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff without running the re-pin.

## Actions Taken

- Read the config, state log, strategy, registry, dashboard, iteration 009 and progressive synthesis before selecting the focus. The log contained nine iteration records plus the iteration 10 start row. Both iteration 010 output paths were absent, and `progressiveSynthesis` is enabled.
- A tracked literal-name scan with `git grep -l -F`, excluding `specs/`, the target skill folder and paths containing `changelog` or `benchmark`, returned 248 paths. This is a search envelope, not a change count: it includes prose, tests and fixtures. [INFERENCE: derived from the current tracked-file scan and its stated exclusions]
- Enumerated tracked index entries with mode `120000` and inspected their stored targets with `git cat-file --batch`. Out of 675 tracked symlinks, 11 target payloads contain `system-skill-advisor`; the full list is in Findings. This found two direct links missing from the prior synthesis.
- Read the doctor symlink manifest and engine. The manifest names eight runtime roots, and the engine selects configured roots based on whether the first entry exists. The symlink check reports broken links as drift. [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:5] [SOURCE: .skilled/commands/doctor/scripts/symlink-engine.cjs:318] [SOURCE: .skilled/commands/doctor/scripts/symlink-engine.cjs:445] [SOURCE: .skilled/commands/doctor/assets/doctor-symlink-check.yaml:58]
- Direct `readlink` checks showed `.claude/skills`, `.devin/skills`, `.opencode/skills` and `.pi/skills` target the shared `../.skilled/skills` directory. The `.codex` and `.cursor` roots exist, but neither currently has a `skills` child; the doctor manifest supports both runtimes. [INFERENCE: based on the current readlink and path-existence output] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:7] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:8] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:9]
- Rechecked the Barter pin and current `HEAD`: both contain the old `SKILL.md` path and lack the renamed path. No exact re-pin path set can be derived yet. The re-pin was not run. [INFERENCE: based on the current `git cat-file -e` results and the local-ref result documented in iteration 009]

## Findings

1. **The tracked symlink census has 11 required path updates.** The full set is:
   - `.dsh/plugins/repo-guards/adapters/prompt-advisor.mjs`
   - `.dsh/skills/system-skill-advisor`
   - `.skilled/changelog/system-skill-advisor`
   - `.skilled/hooks/directive-lifecycle/claude/directive-lifecycle-boundary.ts`
   - `.skilled/hooks/skill-advisor/README.md`
   - `.skilled/hooks/skill-advisor/claude/user-prompt-submit.ts`
   - `.skilled/hooks/skill-advisor/dsh/prompt-advisor.mjs`
   - `.skilled/hooks/skill-advisor/opencode/system-skill-advisor.js`
   - `.skilled/hooks/skill-advisor/pi/prompt-advisor.ts`
   - `.skilled/hooks/skill-advisor/vibe/prompt-advisor.mjs`
   - `.vibe/skills/system-skill-advisor`

   Retarget these symlinks alongside the source rename, then run the doctor symlink check. That check explicitly reports broken links as drift, while whether each live runtime fails when its adapter is loaded still needs post-cutover verification. The short `skill-advisor` hook directory and `skill-advisor-hook.md` basename remain unchanged. Four whole-skills-directory aliases (`.claude`, `.devin`, `.opencode` and `.pi`) follow the renamed child without per-skill link edits. [INFERENCE: a complete scan of 675 tracked symlink entries found 11 target payloads containing the old root or plugin; direct readlink checks distinguish shared-directory aliases from leaf aliases] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:5] [SOURCE: .skilled/commands/doctor/assets/symlink-manifest.json:9] [SOURCE: .skilled/commands/doctor/scripts/symlink-engine.cjs:318] [SOURCE: .skilled/commands/doctor/assets/doctor-symlink-check.yaml:58]

## Questions Answered

None of the five strategy questions is fully answered by this iteration.

## Questions Remaining

- The exact rename re-pin additions and deletions remain unknown until a post-rename target commit is available.
- The 248 tracked text matches are a search envelope; the live machine-read, prose and frozen-fixture categories still require the existing file-by-file inventory to distinguish them.
- The packet-level runtime-mirror question remains open for user-level and linked-project install behavior beyond the tracked links checked here.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: none.
- Missing dependency: no post-rename commit is present at the checked Barter pin or current `HEAD`, so the exact re-pin path set cannot be derived.
- Partial success: the tracked symlink targets were enumerated; runtime behavior after a rename and the broader packet questions remain unverified.

## Sources Consulted

- `.skilled/commands/doctor/assets/symlink-manifest.json`
- `.skilled/commands/doctor/scripts/symlink-engine.cjs`
- `.skilled/commands/doctor/assets/doctor-symlink-check.yaml`
- The 11 tracked symlink targets listed in Findings, enumerated from `git ls-files -s -z` and `git cat-file --batch`
- The tracked-file `git grep -l -F` output with the exclusions listed in Actions Taken
- Current `readlink` and path-existence outputs for the runtime aliases
- `git rev-parse HEAD`, the Barter pin and `git cat-file -e` checks
- `specs/system-skill-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/research/iterations/iteration-009.md`

## Assessment

- New information ratio: 0.50 (0 fully new, 1 partially new, 0 redundant).
- Questions addressed: tracked runtime symlink targets and their cutover behavior.
- Questions answered: none of the five strategy questions in full.

## Reflection

- What worked and why: scanning tracked symlink blobs exposed references that a literal text search misses because Git stores the symlink target separately from the link path.
- What did not work and why: the re-pin target check found no commit with the renamed skill root, so no changed-path set could be calculated.
- What I would do differently: when the target commit appears, derive the path set from the pin-to-target diff, apply the manifest runtime-folder selectors and subtract explicit exclusions, without running the re-pin.

## Recommended Next Focus

When a post-rename upstream commit becomes available, derive the exact re-pin additions and deletions from the Barter pin, `repin.runtimeFolders`, `repin.exclude` and the `.skilled` diff. Then validate every retained symlink with the doctor symlink check on the renamed tree.

## SCOPE VIOLATIONS

None. The gateway input will be supplied through a process-substitution file descriptor rather than a persistent temporary artifact because the dispatch write allowlist excludes additional files. The gateway was confirmed to read its `--event-json` path with `fs.readFileSync` and parse the complete payload.

## Status

complete
