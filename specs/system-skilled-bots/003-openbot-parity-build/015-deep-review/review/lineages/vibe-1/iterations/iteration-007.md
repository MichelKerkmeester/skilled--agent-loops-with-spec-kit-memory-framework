# Review Iteration 007

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-001 (depth 1 of 3), dimension maintainability
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus on the record contract both phases write: `contracts/records.md` is the one document every record section of this build points at, so its own structure is the maintainability surface the focus names.

## Files Reviewed

- `.skilled/skills/sk-code/sk-code-skilled/assets/checklists/typescript-checklist.md:40-115`
- `.skilled/skills/sk-code/sk-code-skilled/assets/checklists/js-css-style/overview-header-and-comments.md:40-80`
- `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/action-kind.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/secret-matcher.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:1-12`
- `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:1-12`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:1-34`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Three `records.md` section headers name a backticked lowercase filename instead of an ALL-CAPS section name** -- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:316` -- The document's other fourteen sections follow `## N. SECTION NAME` (`records.md:34`, `:94`, `:117`, `:140`, `:192`, `:230`, `:252`, `:283`, `:374`, `:437`, `:456`, `:476`, `:524`, `:561`). Three do not: `## 9. \`proposal.json\`` (`:316`), `## 11. \`channels/config.json\`` (`:405`) and `## 16. \`operators.json\`` (`:541`). The SKILLED TypeScript checklist's section rule is stated for code, and the same numbered ALL-CAPS form is what the document's own other fourteen sections use, so the three are a local inconsistency rather than a deliberate second style.
   Finding class: style-inconsistency
   Scope proof: `contracts/records.md` is named in frontier node F-1-001's scope as the record contract the scoped modules write against.
   Affected surface hints: `contracts/records.md` sections 9, 11 and 16, the phase documents that cross-reference those sections by name
   Case: a reader scanning the section list for the operators roster sees a lowercase filename where every neighbouring entry is an ALL-CAPS name, and a cross-reference that says "see section 16" is harder to match than one that says "see OPERATORS ROSTER".

2. **Two module headers carry a parenthetical description inside the module name** -- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:2` -- The checklist's required header form is `// MODULE: [Module Name]` (`typescript-checklist.md:53-57`). Twelve of the fourteen scoped modules give a plain name. Two append a description: `// MODULE: Vault Store (named secrets for one bot)` (`secrets.ts:2`) and `// MODULE: State Layout (user-level state root and in-tree run root)` (`state-root.ts:2`). The description belongs in the header's prose block, which both files already have., `typescript-checklist.md` header rule
   Case: a tool that reads the module name from the header line gets `Vault Store (named secrets for one bot)` rather than `Vault Store`, so a name-keyed index or a grep for the module name misses it.
   Finding class: style-inconsistency
   Scope proof: both files are named in frontier node F-1-001's scope.
   Affected surface hints: `runtime/lib/secrets.ts:2`, `runtime/lib/state-root.ts:2`

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | pass | The SKILLED TypeScript checklist's header, section, `any` and commented-out-code rules checked against all fourteen scoped modules: every module has the divider header, contiguous numbered ALL-CAPS sections, no `any` in an exported signature and no commented-out code. |
| `checklist_evidence` | notApplicable | This iteration reviewed the modules against the style checklist, not a phase checklist. |

## Integration Evidence

- Checklist source: `.skilled/skills/sk-code/sk-code-skilled/assets/checklists/typescript-checklist.md:40-115` holds the header form, the `any` rule, the commented-out-code rule and the numbered ALL-CAPS section rule.
- All fourteen scoped modules carry the three-line divider header at lines 1 to 3 and a `// MODULE:` name at line 2.
- Section numbering is contiguous in all fourteen: `actor.ts` 1-3, `routine.ts` 1-4, `routine-state.ts` 1-5, `memory.ts` 1-6, `action-kind.ts` 1-3, `approval-ladder.ts` 1-4, `secrets.ts` 1-6, `secret-matcher.ts` 1-4, `skills.ts` 1-6, `definition.ts` 1-5, `state-root.ts` 1-4, `run-record.ts` 1-4, `needs-you.ts` 1-4, `label.ts` 1-4.

## Edge Cases

- Comment density was measured and then discarded as a finding: `approval-ladder.ts` reads 3.2 comments per 10 non-blank lines against the checklist's 3, but the three-line divider header and the prose block account for ten of its twenty-four comment lines, and the body measures 2.1. Reporting the raw ratio would have been a phantom finding.
- The section-header rule is written for code files. Applying it to `contracts/records.md` is an inference from the document's own fourteen consistent sections rather than a rule the checklist states for Markdown, which is why finding 1 is P2 and not P1.

## Confirmed-Clean Surfaces

- Every scoped module has the required divider header and a `// MODULE:` line at line 2.
- No scoped module exports a signature containing `any`.
- No scoped module holds a commented-out code line.
- Section numbering has no gap in any of the fourteen modules, so no section was deleted without renumbering.
- `contracts/records.md` frontmatter carries `title`, `description`, `trigger_phrases`, `importance_tier`, `contextType` and `version`, matching the other nine contract documents.

## Ruled Out

- "A scoped module is missing its `// MODULE:` header": ruled out, all fourteen carry one at line 2.
- "A scoped module has a gap in its section numbering": ruled out, all fourteen run contiguously from 1.
- "`approval-ladder.ts` breaks the comment-density rule": ruled out once the header block is excluded; the body measures 2.1 comments per 10 lines.

## Next Focus

- Dimension: maintainability
- Focus area: frontier node F-1-006's maintainability dimension — the CLI front door `bots.cjs`, the definition checker `bot-check.cjs` and the four `cli-*.vitest.ts` suites, checked against the same header, section and comment rules
- Reason: F-1-001 has all four canonical dimensions covered; F-1-006 has three and needs maintainability before the node is done
- Rotation status: F-1-001 correctness, security, traceability and maintainability covered; F-1-006 correctness, security and traceability covered, maintainability next
- Blocked/productive carry-forward: productive — running the checklist as a scan over all fourteen modules cleared four rules at once and left two format deviations
- Required evidence: the header and section lines of `bots.cjs`, `bot-check.cjs` and the four CLI suites

Review verdict: CONDITIONAL
