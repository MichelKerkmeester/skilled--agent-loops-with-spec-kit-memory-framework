# Review Iteration 2

## Dispatcher

- Run: `fanout-luna-1796356943641-754yyg`; iteration 2 of 2; inline executor.
- Target: the pre-bound 20-file JavaScript test/source list in `review-scope-files.txt`.
- Dimension: security.
- Operator review focus: test defects only, especially whether security-relevant public behavior can regress without a test failure.
- `steer.md` was absent when checked before this iteration.
- Status: complete.

## Files Reviewed

Focused source/test reads covered `.skilled/bin/bots.cjs`, `runtime/lib/answer.ts`, `runtime/lib/secrets.ts`, `runtime/tests/answer.vitest.ts`, `runtime/tests/cli-channel.vitest.ts`, `runtime/tests/cli-run.vitest.ts`, and `runtime/tests/secrets.vitest.ts`. A bounded keyword search used only the exact 20 pre-bound paths; it did not inspect the Rust crate or other test files.

## Review Focus

This pass checked whether tests protect the secret-storage and redaction boundaries, channel actor authorization, and the CLI's `--as` path. It paired test assertions with the in-scope implementation and looked for mutations that could survive the suite.

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Authorized channel link with `--as` is only exercised on Darwin** -- `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:146` -- The success path and the TTY refusal for an off-roster actor are inside a `process.platform === 'darwin'` branch (lines 146-165). The CLI applies the generic TTY check in `.skilled/bin/bots.cjs:350-351` and forwards the resolved actor to `startLink` at `.skilled/bin/bots.cjs:1630`. On other platforms, a regression in the TTY `--as` actor forwarding or off-roster refusal can pass this scoped test because neither assertion runs.
   Finding class: security-test-coverage
   Scope proof: Both the conditional test and the CLI actor-resolution/forwarding code are in the declared 20-file scope.
   Affected surface hints: `bots channel link --as`, TTY actor authorization, channel-link actor attribution.
   Case: On a supported non-Darwin host, a TTY invocation of `bots channel link telegram --as mallory` is accepted or attributed to the wrong actor, while this test skips its TTY checks.
   Downgrade trigger: If the supported test matrix is macOS-only, or the PTY helper cannot exercise other supported hosts, the cross-platform portion is not an active gap.

## Traceability Checks

- `spec_code`: not applicable; no spec file is in the pre-bound review target.
- `checklist_evidence`: not applicable; no acceptance checklist is in the pre-bound review target.

## Integration Evidence

- `.skilled/bin/bots.cjs:350-351` applies the TTY gate to `--as` actor values.
- `.skilled/bin/bots.cjs:1625-1630` resolves the selected actor and passes it into `startLink`; the test's successful attribution assertion is at `cli-channel.vitest.ts:159-160`.
- `.skilled/skills/sk-code/sk-code-review/SKILL.md` and its shared review doctrine supplied the severity and evidence rules for this pass.

## Edge Cases

- The reason for the Darwin-only PTY branch is outside the declared file list. The finding is kept at P2; the downgrade trigger above records what would remove the platform-specific concern.
- Three P2 findings from iteration 1 remain active: answer timing, the identity-unknown origin-remote remedy assertion, and the standing-grant post-expiry decision.
- The iteration 1 finding rows in its write-once delta omitted `findingClass`, `scopeProof`, and `affectedSurfaceHints`. Its gateway state record contains those fields, but the reducer registry currently has null/empty values for them. The delta cannot be rewritten and the registry is reducer-owned; iteration 2 carries complete metadata in its state record and delta row for its new finding. This provenance mismatch is retained for synthesis rather than edited around.
- The narrative was first created using the exact in-worktree absolute target path in a patch call; it resolved to this approved lineage file and wrote nothing outside the lineage. Subsequent tool paths use the required repository-relative form.
- Iteration 1 recorded two discarded exploratory searches that briefly traversed outside the pre-bound tests directory. This pass restricted its search to the supplied 20 paths.
- No P0/P1 candidate arose, so no Hunter/Skeptic/Referee packet was required.

## Confirmed-Clean Surfaces

- `secrets.vitest.ts:284-322` checks owner-only file modes, the maximum value boundary, keychain stdin use, and that argv contains neither the clear value nor its hex form.
- `secrets.vitest.ts:699-875` checks secret injection, run-folder redaction, encoded forms, stderr redaction, and withholding delivery when output leaks a secret.
- `answer.vitest.ts:564-620` checks off-roster refusal, unchanged pending items, and the roster-missing channel refusal.
- `cli-channel.vitest.ts:169-177` checks invalid secret names are rejected before channel interaction.

## Ruled Out

- No additional defect was confirmed in the covered secret storage, keychain argv, output-redaction, or delivery-withholding assertions above.
- No defect was confirmed in the direct off-roster refusal assertions for answer handling; the reported gap is specifically the CLI's TTY `--as` channel-link path on non-Darwin hosts.

## Next Focus

- Dimension: traceability.
- Focus area: bounded code-to-test cross-reference integrity and named integration touchpoints.
- Reason: security coverage is complete for this pass; traceability is the next configured dimension.
- Rotation status: correctness and security reviewed; traceability and maintainability remain.
- Blocked/productive carry-forward: direct source-to-test comparison was productive; keep the exact pre-bound file list.
- Required evidence: exact scoped source/test pairs and any protocol status that can be evidenced within scope.

Review verdict: PASS
