# Deep review report: the OpenBot parity build

- Target: `specs/system-skilled-bots/003-openbot-parity-build`
- Run: `rvw-2026-11-29T09-00-08Z`, five lineages, expansive depth
- Dimensions: correctness, security, traceability, maintainability
- Scope: `review/fanout-review-scope.txt`, 380 files

## Executive Summary

Five lineages reviewed the code and docs phases 001 to 014 built. Four stopped on convergence and the codex lineage stopped blocked on its coverage gate after six iterations. The merge kept no P0 and returned 72 lineage findings: 29 P1 and 43 P2. Folding them into the 24 seeded findings and deduplicating across lineages left 49 findings in the registry, F001 to F049: P0 0, P1 26, P2 23. The Q027 bridge at triage added the build review store rows as F050 to F151, so the registry held 151 findings before the Fable verify: P0 0, P1 43, P2 108.

The Fable medium verifier read 44 rows over two passes. It confirmed 23 P1, downgraded 19 P1 to P2, refuted 1 P1 (F012, moved to `resolvedFindings`) and raised 1 P2 to P1 (F058). After that pass the registry read P0 0, P1 24, P2 126. F152 entered in fix round 3 from the 017 plan review, so the P2 column below counts 127.

The fix pass fixed all 24 P1 and 4 P2 (F025, F099, F130, F152). The other 123 P2 advisories stay deferred under goal D6. The final registry reads P0 0, P1 0, P2 0.

| Severity | Synthesis registry | After the Fable verify | Fixed | Deferred | Active |
|---|---|---|---|---|---|
| P0 | 0 | 0 | 0 | 0 | 0 |
| P1 | 26 | 24 | 24 | 0 | 0 |
| P2 | 23 | 127 | 4 | 123 | 0 |

The verdict is CONDITIONAL. No P0 or P1 is active, and Fable read every fix clean. The cap is the codex `blockedStop`: all six of its `graph_convergence` rows read `dimensionCoverage 0`, and operator option B accepted that stop as recorded.

Operator review focus: Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it. The review target is read-only: never edit a file outside your own lineage folder. Report every finding with path:line.

hasAdvisories: true

Review verdict: CONDITIONAL

## Planning Trigger

The verdict no longer routes to a remediation pass. The fix pass is closed and the packet closes on the counts above.

```json
{
  "label": "Planning Packet",
  "triggered": false,
  "verdict": "CONDITIONAL",
  "hasAdvisories": true,
  "activeFindings": [],
  "remediationWorkstreams": [
    "runtime and checker fixes",
    "runtime README rows",
    "crate design and docs",
    "routing vocabulary",
    "playbook coverage gaps"
  ],
  "specSeed": "UNKNOWN",
  "planSeed": "UNKNOWN",
  "findingClasses": "UNKNOWN until triage at T009",
  "affectedSurfacesSeed": [
    ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md",
    ".skilled/crates/bots-tui/design/mockups.md",
    ".skilled/skills/system-skilled-bots/runtime/tests/runner.vitest.ts",
    ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs",
    ".skilled/crates/bots-tui/src/lib.rs",
    ".skilled/skills/system-skilled-bots/graph-metadata.json",
    "none",
    ".skilled/skills/system-skilled-bots/hub-router.json",
    ".skilled/skills/system-spec-kit/runtime/data/trigger-index.json",
    ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md",
    ".skilled/skills/system-skilled-bots/runtime/lib/runner.ts",
    "specs/system-skilled-bots/003-openbot-parity-build/011-messaging-channels/goal.md",
    ".skilled/crates/bots-tui/src/cli.rs",
    ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/channel.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/answer.ts",
    "specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/secrets.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/status-index.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/channel-telegram.ts",
    ".skilled/crates/bots-tui/README.md",
    "specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md",
    ".skilled/skills/system-skilled-bots/bots-author/references/bot-definition.md",
    ".skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts",
    ".skilled/skills/system-skilled-bots/runtime/lib/run-record.ts"
  ],
  "fixCompletenessRequired": true
}
```

## Active Finding Registry

No finding is active. The registry reads P0 0, P1 0 and P2 0, and the 123 P2 advisories that stay open are deferred rather than active. `review/fix-ledger.md` carries one row per finding, where 28 rows read `pass` and 123 read `deferred`, and `review/deep-review-findings-registry.json` holds each finding's evidence, scope proof and recommendation.

## Remediation Workstreams

Round 1 started at 2026-11-29T11:25:22Z and ended at 12:17:57Z. It carried F001, F002, F005, F010, F025, F058, F059, F060, F064, F065, F079, F085, F086, F092, F093, F099, F104, F115, F119, F120 and F130, in commits affad5e0ee7, b313b7a564c, 6d14c45149c, 36ea0a6696e, b0718954e83, 2692526d0b4, 3abe89a8a11, 719b744e7ef, 6399926eb06, 3489c825045, d3a7a220c6b, de1b03806f1, 81294ec46a3, b2ec3c5c8c8, d0f21a7feff, 8d865b295a9, 4a7586bf706, 89a88fea2fe and ba56957a7dc. Fable raised P1 on F001, F002, F079 and F120 and raised P2 notes on F025, F058, F064 and F092, and read the rest clean.

Round 2 started at 12:47:11Z and ended at 13:38:14Z. It carried F001, F002, F013, F015, F016, F017, F018, F019, F058, F064, F079 and F120, in commits cfad8e5081d, 0676e1a8c51, 1c8304a2133, 63ca779515f, a2fe0afdee1, c9111f83e05, 3db14710b27 and 5302bfbd13f. Fable raised P1 on F001, F002, F015 to F019 and F079, and read the rest clean.

Round 3 started at 14:12:49Z and ended at 14:29:09Z. It carried F001, F002, F015, F016, F017, F018, F019, F079 and F152, in commits c0f64590e7d, ee89bf39e03, b77f52c8bee, 2104eda012d and 9a42ae18d3e. Fable read F001, F002, F015 to F019 and F079 clean in this round, and raised a P2 note on F152 that stays deferred.

## Spec Seed

- No new requirement. Each finding names a shipped surface against a requirement that already exists.
- F152 entered from the 017 plan review, and the coordinator routed it to this packet. It is the unsupported scope refusal wording, and it names no new requirement either.

## Plan Seed

- The 123 deferred P2 advisories are the starter for a later packet. The `deferred` rows of `review/fix-ledger.md` name each finding, its class and the reason it stayed open.
- The deferred notes on fixed rows are the same starter. F025, F092 and F152 each carry a Fable P2 note that no fix in this pass settled.

## Traceability Status

- Core protocols: `spec_code` covered in all five lineages. `checklist_evidence` partial in the codex lineage, whose coverage gate failed `traceability-incomplete`.
- Overlay protocols: the playbook scenarios the fixes touched were re-run, 23 PASS and 0 FAIL (`review/scenario-rerun.json`).
- AC_COVERAGE: all fourteen acceptance rows read `Met` at the close.

## Deferred Items

- 122 P2 advisories: goal D6 leaves a P2 open in the report and the fix pass fixes P0 and P1 only. Each fix-ledger row names its class.
- F023 (P2 test gap): F023 is a P2 test gap. The coordinator allowed it only inside a P1 file group. No P1 fix touched tests/cli-chat.vitest.ts, and the F120 follow-up 1c8304a2133 touched lib/conversation.ts after triage without reopening the gap, so it stays open as an advisory under goal D6.
- F013 missing-config half: deferred by operator decision Fail on unreadable only, citing 007-per-bot-apps/spec.md:280. The unreadable half is fixed in 63ca779515f.
- Fable P2 notes on fixed rows, left open: F025 (the guard compares against the CLI EXIT_CODES.recursionGuard rather than the audit RECURSION_GUARD_EXIT_CODE), F092 (a claim with no sidecar is judged by its enqueue mtime, takeover sidecar removal, request-vanished for the loser), F152 (the old text remains in 006-approval-grants/design/refusals.md:26 and 003-terminal-screen/001-ux-and-component-map/design/key-map.md:119, earlier phases design history the unit rules say not to edit).
- Codex blockedStop: all six graph_convergence rows read dimensionCoverage 0. Operator option B accepted it and caps the verdict at CONDITIONAL.

## Audit Appendix

| Lineage | Executor | Model | Iterations | Stop |
|---|---|---|---|---|
| vibe-1 | cli-mistral-vibe | deepseek-flash | 10 | converged |
| vibe-2 | cli-mistral-vibe | deepseek-flash | 13 | converged |
| pi | cli-pi | deepseek-v4.1-flash-1017 (thinking max) | 12 | converged |
| devin | cli-devin | deepseek-v4-1-flash-max | 6 | converged |
| codex | cli-codex | gpt-6-luna (xhigh, fast) | 6 | blockedStop on the coverage gate (traceability-incomplete) |

- Fallback: cli-opencode dropped before spawn for quota. Its share went to vibe with --count=2, the first executor in fallbackOrder still up, by the operator's choice A on 2026-11-29. Lineages: vibe-1, vibe-2, pi, devin, codex.
- Coverage: all four canonical dimensions are covered in every lineage registry.
- Read-only proof: after the fan-out, `git status --porcelain` listed no path outside `review/`.
- Three lineage findings were already resolved in their lineage and are folded into seeded findings with their reasons kept under mergedLineageFindings: R6-P1-003 (devin, withdrawn as outside the target) into F020, V2-R9-P2-002 (vibe-2, resolved on scope) into F020, and V2-R9-P1-001 (vibe-2, superseded by V2-R12-P1-001) into F021. So resolvedFindings reads 0 at synthesis.
- The merged registry before triage is kept as `review/merged-registry-pre-triage.json`, and `review/fanout-attribution.md` holds the per-lineage verdicts.
- Fable verify: two passes read 44 rows in total, recorded in `review/fable-verification.json`. 23 P1 confirmed, 19 P1 downgraded to P2, 1 P1 refuted (F012) and 1 P2 raised to P1 (F058).
- Scenario re-run: 23 scenarios over the touched phases 001, 002, 003, 006, 007, 010 and 011, 23 PASS and 0 FAIL, recorded in `review/scenario-rerun.json`. Every bots call ran under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY`, detached from the AI session. BOT-036 and BOT-038 ran serially after the other 21. Launchd afterwards: `launchctl list` shows only `com.skilled.deem-update` and `com.skilled.orphan-sweep`, print-disabled unchanged from before the run, no plist and no stub-receipts folder left.

Reviewed commit: e1aecb9f6be4fe6580fcb338ad73c9214b30f8e4
Stop reason: converged in vibe-1, vibe-2, pi and devin, blockedStop in codex
