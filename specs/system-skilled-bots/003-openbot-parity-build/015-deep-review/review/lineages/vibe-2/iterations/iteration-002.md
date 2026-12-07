# Review Iteration 002

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-002` (depth 1 of 3), dimension `security`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the cross-phase half: the checker and the runner are two phases' surfaces that both decide whether a bot's `apps` declaration is honorable, and the finding below is the record they disagree on.
- Sources read: `.skilled/skills/system-skilled-bots/runtime/lib/{apps,isolation,delivery,runner,dispatch}.ts`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-216`
- `.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:256-470,615-737`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:100-475`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:652-835,1330-1350,1580-1610`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:740-830`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:110-130,240-275,300-346`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The checker passes an `apps` declaration the runner will refuse** -- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265` -- `bot-check.cjs` runs the runner's own `resolveApps` at `:262`, but reports a config that does not read as `info` at `:265` and a missing config as `info` at `:264`. `info` never sets the `failed` flag, so the check exits 0 (`bot-check.cjs:210,311`). The runner refuses the same declaration at `runner.ts:1341-1342` with `apps-refused`, and `apps.ts:6-7` states the contract the two surfaces are supposed to share: "This module is the only reader of the checkout's config and the only writer of a run's filtered copy, so the checker and the runner refuse the same declaration for the same reason." For an unparseable or missing `.utcp_config.json` they do not: the bot installs clean and every run refuses. Confirms seeded `F013` (source `A-02`).
   Finding class: cross-phase-consistency
   Scope proof: `bot-check.cjs:262-265`, `runner.ts:1341-1342` and `apps.ts:6-7` are all in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`
   Case: an operator installs a bot that declares `apps: ["github"]` in a checkout whose `.utcp_config.json` has a trailing comma. `bots check` prints one info line and exits 0, the install succeeds, and every run of that bot then refuses `apps-refused: utcp-config-invalid`.
   ```json
   {"type":"cross-phase-consistency","claim":"bot-check.cjs:264-265 reports an unreadable or missing UTCP config as info, which leaves the exit code 0, while runner.ts:1341-1342 refuses the same declaration apps-refused, contradicting apps.ts:6-7.","evidenceRefs":["scripts/bot-check.cjs:262-265","scripts/bot-check.cjs:210","scripts/bot-check.cjs:311","runtime/lib/runner.ts:1341-1342","runtime/lib/apps.ts:6-7"],"counterevidenceSought":"Read bot-check.cjs:257-266 for a comment that scopes the info line, and grepped the checker for a second apps gate. The comment at :257-259 says a checkout with no readable config is a checkout defect rather than a definition defect, so the info level is deliberate; no second gate exists.","alternativeExplanation":"The checker may deliberately leave a checkout defect to the runner, on the theory that the operator fixes the checkout rather than the definition. That explains the level but not the module header's claim that both surfaces refuse the same declaration for the same reason, and it leaves the operator with a clean install and a bot that cannot run.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if apps.ts:6-7 is amended to say the checker reports a checkout defect at info level while the runner refuses it, so the two surfaces no longer claim to agree."}
   ```

### P2 Findings

1. **A restored tree config loses the mode it had** -- `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84` -- `writeAtomic` creates its replacement with `writeFileSync(temp, text, { flag: 'wx' })` and no `mode`, so the file takes the process default (0o666 less the umask, typically 0o644). `restoreTreeUtcpConfig` at `apps.ts:200-206` puts a tree's own `.utcp_config.json` back through that same helper, so a config the child had set to 0o600 comes back 0o644. The file names the checkout's dotenv path, so the widening exposes a path rather than a value.
   Finding class: security
   Scope proof: `apps.ts:82-91` and `apps.ts:200-206` are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts`
   Case: a bot's child narrows its worktree `.utcp_config.json` to 0o600; when the run ends, `restoreTreeUtcpConfig` rewrites the file at 0o644, and another local user can read the checkout's dotenv path from it.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `apps.ts:1-20` against `runner.ts:1341-1345` and `bot-check.cjs:262-265` | The module header's stated contract is the one the runner implements; the checker is the surface that departs from it, and that departure is the P1 above. |
| `checklist_evidence` | partial | `review/seeded-findings.json` row F013 | Six of the 24 seeded rows reached and confirmed (F005, F007, F008, F009, F010, F013); 18 not yet reached. |

## Integration Evidence

- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545` reviewed again for the security dimension. The common allowlist admits `SKILLED_BOT_RUN_ID` and `AI_SESSION_CHILD`; `CALLER_DISPATCH_ENV_KEY` at `:1515` bounds a caller-named key to `UTCP_CONFIG_FILE` and `SKILLED_BOT_SECRET_[A-Z0-9_]+`; `assertDispatchEnvAllowed` at `:1520-1534` refuses any other key before the merge. No finding.
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` is the checker surface the phase 002 and phase 007 records both write; the P1 above is the record they disagree on.

## Edge Cases

- `bot-check.cjs:257-259` carries a comment that makes the info level deliberate. The finding records that counterevidence and keeps P1 because the module header at `apps.ts:6-7` states the opposite contract, and because the operator-visible outcome is a clean install followed by a refused run. The `downgradeTrigger` names the amendment that would settle it.
- `F013` recorded the symptom as "passes preflight". The evidence shows the checker does print a line, at `info` level, so the precise claim is that the line does not fail the check. The finding states the precise claim.
- The `writeAtomic` mode widening is reachable only by a child that narrowed its own tree config first, so it is filed at P2 rather than P1.

## Confirmed-Clean Surfaces

- `isolation.ts:670-700` `inspectWorktree`: an ignored file keeps the tree (`:688`), a commit beyond base keeps it (`:694`), a stash on the branch keeps it (`:698`), and any check that cannot answer keeps it (`:686,692,696`). Removal is never forced.
- `isolation.ts:414-470` `linkSharedPath`: a source outside the checkout is skipped (`:437`), an absolute workspace link is refused (`:443`), and an existing destination is skipped (`:438`).
- `delivery.ts:338-345,447-460`: the secret check runs over the text form whatever a channel draws, a hit withholds the whole prompt, and an unreadable vault withholds rather than checking against the environment alone.
- `runner.ts:700-830` post-run scan: a symlink is skipped rather than followed (`:811`), and a vault row contributes four encodings including the hex form the keychain stores (`:684-690`).
- `apps.ts:152-166` `resolveApps`: nothing declared reads nothing, so a broken config can never widen a bot that asked for no server.

## Ruled Out

- **A caller can slip a secret past the executor audit gate.** Ruled out: `executor-audit.ts:1515,1520-1534` bounds the caller namespace and refuses any other key.
- **A worktree holding only gitignored changes is removed.** Ruled out: `isolation.ts:688` returns `ignored-changes` before the removal path.
- **A shared path can link outside the checkout.** Ruled out: `isolation.ts:437` skips a source whose real path is not strictly inside the checkout.
- **A notice carrying a stored value is sent.** Ruled out: `delivery.ts:338,447-460` withholds on a literal hit, on `secret-in-output`, and on an unreadable vault.
- **The run's UTCP copy resolves a variable and so carries a credential.** Ruled out: `apps.ts:96-108` rewrites `env_file_path` to an absolute path and reads no file, so the copy holds a path and never a value.

## Next Focus

- Dimension: traceability
- Frontier node: F-1-002
- Focus area: `.skilled/skills/system-skilled-bots/runtime/lib/{runner,dispatch,apps,posture,isolation,delivery}.ts` against `specs/system-skilled-bots/003-openbot-parity-build/contracts/` and the phase specs that own each seam
- Reason: security closed the trust-boundary half of `F-1-002`; traceability is the next uncovered dimension and the one the operator focus names first.
- Rotation status: `F-1-002` correctness and security complete; traceability next.
- Blocked/productive carry-forward: productive — reading the checker against the runner found the cross-phase record the focus asks for.
- Required evidence: file:line for every finding; each contract claim read against the module that implements it.

Review verdict: CONDITIONAL
