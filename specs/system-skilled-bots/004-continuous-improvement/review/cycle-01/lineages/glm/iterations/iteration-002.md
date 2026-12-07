# Review Iteration 002 — Security

## Dispatcher

- Lineage: fanout-glm-1796339596530-y6lz3k (generation 1, lineageMode new), iteration 2 of 3, stopPolicy max-iterations
- Dimension: security
- Operator review focus (addressed this iteration): the setup surface named by the focus — the first-run setup steps with their undo records — plus the queue record as an untrusted-input boundary and the child-write guard coverage in the CLI front door. Findings are tied to file:line; none met the P0/P1/P2 bar this pass, and every candidate was chased to a verdict below.
- Execution: performed in-process by this lineage's own executor (cli-pi, glm-5.3-flash); no nested dispatch.

## Files Reviewed

- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:191] readSetupRecord shape validation, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:236] updateSetupScope locked writes, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:359] runSteps, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:494] removalPlan
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:234] checkoutFile path allowlist, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:552] configStep write, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:606] botStep write, [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1202] removal plan build, and the remove executor (delete/trim only after sha256 match)
- [SOURCE: .skilled/bin/bots.cjs:525] parseSecret, secretVerb (secret value read from prompt/pipe, never argv), [SOURCE: .skilled/bin/bots.cjs:1888] setupBarRefusal, [SOURCE: .skilled/bin/bots.cjs:1974] workflowBarRefusal, [SOURCE: .skilled/bin/bots.cjs:3303] the child-write refusal block in main()
- Context evidence for the grants call site: [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:517] revokeStandingGrant validates the id with grantIdParts before unlink
- [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:259] validateRequest as the queue-file input contract

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

None. Every candidate raised this pass was disproven against the code and is recorded under Ruled Out.

## Confirmed-Clean Surfaces

- **Setup record integrity (focus: undo records).** The record is read with strict closed-shape validation that refuses a damaged file rather than reading it as empty or replacing it ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:181] doc and [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:210]); every write re-reads inside `setup.lock` so two setups never lose progress ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:244]), a busy lock is refused as `setup-busy` naming the lock file ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:258]), and the record holds secret names, never values ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:9]).
- **Undo-record removal safety (focus: undo records).** `--remove` walks only steps `by: 'setup'` with a recorded undo ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:498]); every delete or trim re-verifies the file's sha256 against the digest recorded at write time and keeps the file otherwise ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:234] contract, applied in the remove executor); a step run never starts unless the record was readable first, so undo state cannot be lost by a mid-run write ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:368]).
- **Path traversal defense in setup writes/removals.** `checkoutFile` allowlists exactly two file shapes — `bots/config.json` and `bots/<botId>/BOT.md` with `BOT_ID_PATTERN` — and lstats every path segment for symlinks, refusing `path-outside` otherwise ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:247]). A tampered `FileUndo.path` cannot carry a delete outside the checkout.
- **Child-write guard coverage (CLI front door).** Setup itself is refused for bot children before parsing ([SOURCE: .skilled/bin/bots.cjs:1889]), as are `workflow approve` ([SOURCE: .skilled/bin/bots.cjs:1975]) and the write forms of remember, chat, status, and secret ([SOURCE: .skilled/bin/bots.cjs:3303] block), with the blanket refusal for the every-form-writes verbs ([SOURCE: .skilled/bin/bots.cjs:3334]).
- **Secret value handling.** `secret set` reads the value from a prompt or pipe (`readSecretValue`), never from argv; the CLI rejects a missing keychain program before prompting ([SOURCE: .skilled/bin/bots.cjs — secretVerb set branch]); the record stores names only.
- **Grant revocation input.** The CLI passes the raw grant id, but the state layer pattern-checks it before any unlink ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518]) — traversal refused as `grant-id-invalid`.
- **Queue-file input contract.** `validateRequest` binds the record's id to its workflow and key ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:293]), constrains target.identity to `IDENTITY_PATTERN` and target.path to absolute ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:275]), and the drain quarantines any request whose target identity is not the draining identity ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:388]); the drain dispatches runs in its own checkoutRoot, never the record's `target.path`, so a forged path cannot redirect execution. Event fields reach prompts only through the allow-list renderer that flattens control characters ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:316]).

## Traceability Checks

None run this iteration; the core protocols (`spec_code`, `checklist_evidence`) are scheduled for the final iteration under the cap, which also covers the maintainability dimension.

## Integration Evidence

- `bots setup` CLI → runSetupVerb → first-run-setup steps → setup-steps record engine: the child bar, the locked record writes, the step engine and the remove path were reviewed as one surface across bots.cjs, setup-steps.ts and first-run-setup.ts.
- `bots grants revoke` CLI → state-root revokeStandingGrant: the call site's unvalidated-id handoff was checked against the state layer's own validation (context evidence, state-root.ts:517).

## Edge Cases

- **Ambiguity — bar-word leniency:** the setup bar reads argv "leniently" with its own option skipping ([SOURCE: .skilled/bin/bots.cjs:1895]); a divergence between barWords and parseArgs could in principle let a differently-shaped setup invocation slip past the child bar while still parsing as setup. Checked the documented shapes (`--` ends options, value-taking known options skip their values) against parseArgs behavior; no diverging input was found, so this stays an observation, not a finding.
- **Partial success:** none; all planned surfaces were read.

## Ruled Out

- **`bots setup` write forms running inside a bot run (candidate P1)** — disproven: `setupBarRefusal` refuses any bot child's setup before the parser runs ([SOURCE: .skilled/bin/bots.cjs:1888]); the guard the candidate expected exists at the bar layer.
- **Grant-id path traversal via `bots grants revoke`** — disproven: grantIdParts validation precedes unlink ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518]).
- **Traversal or symlink escape via setup.json FileUndo paths** — disproven: checkoutFile's two-shape allowlist plus per-segment symlink lstat ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:247]), and removal deletes only after a sha256 match.
- **Secret values on the process table** — disproven: values enter only via prompt/pipe; argv carries names.

## Next Focus

- Dimension: traceability + maintainability (final iteration under the cap)
- Focus area: the core protocols `spec_code` and `checklist_evidence` against the packet docs in specs/system-skilled-bots/004-continuous-improvement; remaining unreviewed bots.cjs verbs (status/activity/runs/routines/intake/channel surfaces) for missed error paths; the `channel-busy` message-prefix coupling in setup-steps.ts:258 as a maintainability candidate; undo-record lifecycle across configStep/botStep rewrites (files-undo trimming at first-run-setup.ts:1185).
- Reason: the cap allows one more pass; the core traceability protocols must run at least once in the run, and the unfinished-protocol list the registry carries is exactly [spec_code, checklist_evidence].
- Rotation status: correctness and security covered; traceability+maintainability close the run.
- Blocked/productive carry-forward: none blocked.
- Required evidence: protocol results with file:line evidenceRefs; a raised partial-to-pass needs the reference or stays partial.

Review verdict: PASS
