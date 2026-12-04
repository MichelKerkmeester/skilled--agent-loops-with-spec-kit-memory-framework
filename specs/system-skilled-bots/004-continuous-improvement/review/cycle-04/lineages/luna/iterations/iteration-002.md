# Review Iteration 2

## Dispatcher
- Run/session: `fanout-luna-1796352779668-mi7o2a`; generation 1; lineage mode `new`.
- Status: `complete` for the assigned security pass.
- Focus: security across the five pre-bound CLI UX files, including the operator focus on refusals, recovery guidance, setup output, and secret handling.
- The iteration cap of two is reached after this pass.

## Files Reviewed
- `.skilled/bin/bots.cjs`: secret list/set/forget output, invalid-name error, and secret input path (`:144-150`, `:2471-2547`).
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`: first-run config output (`:548-579`) and secret/channel setup boundaries.
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`: persisted step record shape and secret-name-only setup metadata (`:48-78`).
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`: invalid-name refusals, set/list behavior, and value storage (`:153-185`, `:813-904`).
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`: one-time WhatsApp token handoff and handshake error sanitization (`:283-325`, `:620-650`).

## Findings - New

### Findings by Severity

#### P0 Findings
None.

#### P1 Findings
None.

#### P2 Findings
1. **First-run setup prints preserved config values before validation** -- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:570` -- `readConfigObject` accepts the current config as a raw object, `proposeConfig` copies all of its keys into `next`, and `configStep.apply` prints the complete JSON before calling `parseRepoConfig`. If an existing config contains a credential or other sensitive custom value, setup writes it to stdout and any captured setup log before validation can refuse the config.
Finding class: security-disclosure
Scope proof: `first-run-setup.ts` is listed in the pre-bound `review-scope-files.txt`; the finding concerns only its first-run config preview.
Affected surface hints: `bots setup` when an existing `bots/config.json` contains a sensitive or unmodeled value.
Case: An existing config carries a credential under a custom key; setup copies and prints that value before validating the proposal.
[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:269]
[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:407]
[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:570]
[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:574]

2. **Invalid secret-name errors echo the rejected operand without naming a recovery step** -- `.skilled/bin/bots.cjs:2474` -- The parser accepts one operand for `secret set`, then the verb rejects an invalid name by printing the full operand and exiting 2. The line gives neither the accepted name format nor a next action. Reproduction with the harmless input `invalid/name`: `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID node .skilled/bin/bots.cjs secret set invalid/name` prints `bots: secret-name-invalid: invalid/name` and exits 2. The CLI usage says secret values must come from a prompt or piped line, never an argument; if an operator mistakenly puts credential text in the name position, the refusal adds that text to stderr and any captured logs.
Finding class: operator-guidance
Scope proof: `.skilled/bin/bots.cjs` is listed in the pre-bound `review-scope-files.txt`; this finding concerns its secret-command refusal behavior.
Affected surface hints: `bots secret set <name>` with a name rejected by `SECRET_NAME_PATTERN` or `SECRET_NAME_MAX`.
Case: An operator mistypes the secret name or pastes credential text in the name position; the CLI repeats the rejected text but does not explain how to choose a valid name or retry safely.
[SOURCE: .skilled/bin/bots.cjs:144]
[SOURCE: .skilled/bin/bots.cjs:2473]
[SOURCE: .skilled/bin/bots.cjs:2474]
[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:153]

## Traceability Checks
- `spec_code`: partial. The packet allows CLI UX findings and this file is in its declared scope; no packet requirement specifies the invalid-secret-name wording. Cycle-level behavior-fix requirements remain outside this read-only review.
- `checklist_evidence`: partial. The packet’s acceptance rows remain `Unmet`; this review did not run the cycle’s suite, typecheck, playbook validator, diff gate, or strict validator. The iteration cap is reached.

## Integration Evidence
- A side-effect-free invocation with the dummy name `invalid/name` confirmed the error line and exit code 2. Name validation returns before reading repository configuration, prompting for a value, or reaching a secret backend.
- Direct reads confirmed first-run setup prints the raw proposed config before validation; no real config file or credential was read for this review.
- No real keychain, network, or external integration was invoked.

## Edge Cases
- The normal secret-value path reads from an echo-off prompt or one piped line; the CLI does not accept a secret value as an argument. `secret list` emits names, backend, and timestamps, not values.
- The WhatsApp verification token is printed once for the operator to enter in Meta’s panel; the source documents that as the only stored-value output. Handshake failures remove the URL query and replace token copies with `<verify token>`.
- The user-listed keychain and UI-build issues remain excluded.
- At the two-iteration cap, convergence returned `STOP_BLOCKED` for uncovered dimensions (50% graph coverage); terminal gates passed evidence and scope but failed coverage. The configured cap requires synthesis now, so the lineage records this conflict and proceeds with release readiness incomplete.
- Iteration 1 passed `verify-iteration.cjs`; its executor provenance is present on the `iteration_start` row. The YAML post-dispatch audit helper was not run before iteration 1 graph convergence, so it could not be replayed against that already-appended graph event. Iteration 2 will run that helper immediately after its artifact validation.
- The later workflow `phase_save` calls `generate-context.js`, which the dispatch explicitly prohibits. Skip that phase after synthesis and report the deviation.

## Confirmed-Clean Surfaces
- Secret values are read without terminal echo or from a piped line; the set confirmation contains only the name and backend.
- Secret listing carries no value, and the secret index records backend and timestamps rather than stored values.
- The setup record holds step state, reason, undo metadata, and file hashes; the inspected shape does not store a secret value.
- The only sampled value-bearing setup output is the deliberate one-time WhatsApp verification-token handoff; network handshake error text strips its query and token.

## Ruled Out
- No secret value is printed by `secret list` or the normal `secret set` confirmation (`.skilled/bin/bots.cjs:2492-2528`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:886-904`).
- No stored WhatsApp token appears in handshake failure output; the URL query is omitted and token copies are redacted (`.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:620-650`).

## Next Focus
- Dimension: traceability
- Focus area: Reconcile the five-file CLI UX review with the packet’s spec and checklist evidence.
- Reason: The iteration cap is reached with traceability protocols partial and two configured dimensions still uncovered.
- Rotation status: correctness and security reviewed; traceability next if extended.
- Blocked/productive carry-forward: source-level secret-path review was productive; no live backend probe was needed.
- Required evidence: packet spec, acceptance rows, checklist records, and exact file/line links.
- Recovery note: this lineage is capped at two iterations; a later extension or parent review must carry the traceability work forward.

Review verdict: PASS
