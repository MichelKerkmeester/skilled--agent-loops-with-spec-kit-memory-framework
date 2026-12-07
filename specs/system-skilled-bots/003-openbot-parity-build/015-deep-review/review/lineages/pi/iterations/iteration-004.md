# Iteration 4 - Frontier node F-1-008: security

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-008, depth 1, skill docs, mode references, feature catalog, bot template, manual testing playbook
- Dimension this iteration: security
- Operator review focus: a doc that tells an author or an operator a protection holds must be checked against the code that has to enforce it, so this pass took the bot template's posture comments, the vault catalog's storage claim and the playbook's secret scenario and checked each against the module it describes. Addressed by reading every posture comment in `assets/bot-template.txt` against `definition.ts`, `posture.ts`, `skills.ts`, `secrets.ts` and the secret verb's option table.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/assets/bot-template.txt:1-45` (every posture and limits comment)
- `.skilled/skills/system-skilled-bots/SKILL.md` (grep sweep for sandbox, secret and token)
- `.skilled/skills/system-skilled-bots/feature-catalog/vault/secret-vault.md:12-24`
- `.skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md:34`
- `.skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md:54-56`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/vault/secret-set-and-list.md:55-80`
- Context read for traceability: `runtime/lib/definition.ts:29-39,101`, `runtime/lib/posture.ts:56-105`, `runtime/lib/skills.ts:25-45,130-145`, `runtime/lib/secrets.ts:50-53,811-841`, `.skilled/bin/bots.cjs:112,182,1626`

## Findings - New

### P0 Findings

None.

### P1 Findings

None. Five template claims and two catalog claims were checked; all seven hold against the code, so no doc asks an author to rely on a protection the code does not enforce.

### P2 Findings

None this iteration.

## Traceability Checks

- `spec_code` -- status: pass, gateClass: hard, applicable: true -- every posture comment in `bot-template.txt` matches the module that enforces it: native is refused with `executor-kind-native` (`posture.ts:94-96`), the isolation rule refuses an undeclared answer (`posture.ts:88-91`), the skills bounds are 16,384 and 20,480 bytes (`skills.ts:29,32`), and the secret env prefix is `SKILLED_BOT_SECRET_` (`secrets.ts:56`).
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row covers the bot template's posture comments.
- `feature_catalog_code` -- status: pass, gateClass: soft, applicable: true -- the vault catalog's storage claim holds: `setSecret` picks the keychain when the host offers one and the 0600 file otherwise, and `--store` overrides either way (`secrets.ts:819-829` against `feature-catalog/vault/secret-vault.md:24`).
- `playbook_capability` -- status: pass, gateClass: soft, applicable: true -- the playbook's secret scenario is not stale: its fourth turn expects `--value` to be an unknown option, and the `secret` verb accepts only `store` (`bots.cjs:182` against `manual-testing-playbook/vault/secret-set-and-list.md:69-70`).

## Integration Evidence

- The template's runtime comment versus the posture validator: `assets/bot-template.txt:12-13` says a `cli-*` kind is required because native is refused, and `posture.ts:94-96` refuses it with `executor-kind-native` and the detail "a native child inherits the full environment".
- The template's secret comment versus the vault: `assets/bot-template.txt:24-25` says a name the vault does not hold refuses the run, and the catalog states the same refusal as `secret-unknown` (`feature-catalog/definition/bot-definition-contract.md:34`); the CLI stores through `setSecret` at `bots.cjs:1626`.
- The playbook's secret scenario runs `pbots secret set pb-token --value ...` explicitly as "an unknown option" (`secret-set-and-list.md:69-70`), which matches the option table at `bots.cjs:182`.

## Edge Cases

- The link-actor model carried from iteration 3 stays a product risk, not a doc defect: `channel-link.ts:97-104` and the adapters that read `link.value.actor` state the rule the docs describe, so a doc change would not be a fix.
- The hub `SKILL.md` mentions neither sandbox nor secrets at all (grep returns no line). Recorded rather than raised: the hub routes, and the posture is documented where an author writes it (`bot-template.txt`, `bots-author/references/bot-definition.md`), so the split is a layering choice, not a protection an author is told exists.

## Confirmed-Clean Surfaces

- `--full-access` is documented as the only way a `danger-full-access` class survives an install (`bots-schedule/SKILL.md:50,60`), and the install is the surface where a silent cap could occur; the manual run path is the operator's own consent (`runner.ts:8-9`).
- The vault refuses an empty value, an over-long value and a name outside the grammar before any backend is asked (`secrets.ts:811-817`), which is what the catalog promises.
- The redaction claim in the feature catalog names the child's two streams, every file of the run and receipt folders, and the decoded answer (`feature-catalog/feature-catalog.md:546`); the run record keeps the secret's name and never its value (`secrets.ts:35-38`).

## Ruled Out

- "The bot template tells an author a `native` runtime is refused while the code defaults to it": refuted, the default exists in `definition.ts:101` but `posture.ts:94-96` refuses it before any dispatch, which is exactly what the template warns.
- "The vault defaults to a file store, weaker than the documented keychain": refuted, `secrets.ts:827-829` prefers the keychain and falls back only when the host offers no program.
- "The playbook's `--value` turn asserts a flag the CLI accepts": refuted, the turn exists to prove the flag is an unknown option and the verb's table holds only `store` (`bots.cjs:182`).

## Next Focus

- Dimension: traceability
- Focus area: frontier node F-1-008, third pass (docs naming verbs, flags, fields and files the code lacks; feature catalog versus code; the manual playbook's claimed coverage)
- Reason: security is covered for this node and found nothing active
- Rotation status: correctness and security complete for F-1-008
- Blocked/productive carry-forward: what worked -- reading a template comment as a testable claim and finding the enforcing line for each; what failed -- no install was executed, so the full-access cap itself is still verified only by the docs that describe it
- Required evidence: `bot-template.txt` remaining comments (budget, delivery, isolation), `bots-run`/`bots-status`/`bots-schedule` references, `feature-catalog/*` entries whose verbs changed in 011
- Recovery note: none

Review verdict: PASS
