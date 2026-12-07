# Iteration 8 - Frontier node F-1-008: maintainability

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-008, depth 1, skill docs, mode references, feature catalog, bot template, playbook
- Dimension this iteration: maintainability
- Operator review focus: a doc set this size rots at its seams, so this pass asked whether the indexes still count what the folders hold and whether the upgrade note an operator follows says the thing the fields mean. Addressed by counting headings against files in the playbook and the catalog, and by reading the vault upgrade note against the definition's `secrets` field.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:855-870` and the 58 scenario files
- `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md` and the 32 entry files
- `.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md:54-56`
- `.skilled/crates/bots-tui/src/theme.rs:200-291` (thirteen-colour claim)

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The vault upgrade note tells an operator to rename the secret's value where it means the vault entry's name** -- .skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md:56 -- The note reads "rename the value to lowercase letters, digits and hyphens if it is not already (`GITHUB_TOKEN` becomes `github-token`), run `bots secret set <name>` once". The `secrets` field names a vault entry, not a value (`bot-definition.md:54`: "names one entry in the vault"), and `GITHUB_TOKEN` was the old environment-variable name, so the token an operator must rename is the name and the secret value must not change at all. An operator following the sentence literally either lower-cases the token (breaking the credential) or reads the step as optional.
   Finding class: maintainability
   Scope proof: the field contract is `bot-definition.md:54`; the upgrade instruction is `:56`; the vault's own name grammar and the `secret-name-invalid` refusal are stated at `feature-catalog/definition/bot-definition-contract.md:34`.
   Affected surface hints: the vault upgrade path, every `BOT.md` written before the vault landed
   Case: an operator with `secrets: GITHUB_TOKEN` follows the note, lower-cases the token value, stores it under `github-token`, and the child reads a credential the provider rejects; the run itself starts cleanly, so nothing points at the note.
   Fix recommendation: say "rename the entry (`secrets: GITHUB_TOKEN` becomes `github-token`) and store the value unchanged under that name".

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- the definition contract's `secrets` paragraph matches the code: one entry, the 64-character name bound, the `SKILLED_BOT_SECRET_<NAME>` mapping and the `secret-unknown` refusal (`bot-definition.md:54` against `secrets.ts:50-53,56`). Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md:54]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the docs' own quality.
- `playbook_capability` -- status: pass, gateClass: soft, applicable: true -- the playbook's index and its files agree: 58 `### BOT-` headings against 58 scenario files, the highest id `BOT-058`, and the vault section's "Three scenarios" against the three files in `vault/`.

## Integration Evidence

- Catalog index and entries agree: 32 `### ` entries in `feature-catalog.md` against 32 entry files.
- The terminal-screen reference's "thirteen colours" matches the crate's `Color::all` array of 13 and the Mono reset sweep (`crates/bots-tui/src/theme.rs:200-201,291`).

## Edge Cases

- Several reference files restate catalog entries almost verbatim (the vault paragraph in `feature-catalog.md:546` repeats `vault/secret-vault.md:24`). Recorded, not raised: the catalog is the index and the entry files are the detail, so the restatement is the layering the doc set describes. The vault upgrade note is raised because it says something the field contract does not, not because it repeats it.
- The playbook keeps 58 scenarios inline and one file each. Recorded as the same index-and-detail layering, and the counts agree today.

## Confirmed-Clean Surfaces

- Playbook headings, files and ids all agree (58 / 58 / BOT-058).
- Catalog index entries and files agree (32 / 32).
- The vault entry's name grammar, value bound and storage default are documented once and match the code (`secret-vault.md:24` against `secrets.ts:50-53,811-829`).

## Ruled Out

- "The catalog restating entry text is drift": refuted as a defect, it is the index the set describes, and the counts and the key claims still agree.
- "The playbook's inline scenarios duplicate the scenario files and will drift": today they agree at 58/58 with matching ids; recorded as a maintenance risk rather than a finding because no drift exists to act on.

## Next Focus

- Dimension: correctness
- Focus area: frontier node F-2-009, first pass (does every chat adapter pass the sender's own name as the answer actor, so the roster check refuses a non-approver on every channel)
- Reason: F-1-008 now has all four dimensions covered; F-2-009 is the only node still open
- Rotation status: all four dimensions covered for F-1-008
- Required evidence: the five adapters' answer call sites, `channel-link.ts` link record and roster, `answer.ts` roster gate
- Recovery note: none

Review verdict: PASS
