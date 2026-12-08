---
title: "Decision Record: Phase 4: alignment-remediation"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "004-alignment-remediation operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/004-alignment-remediation"
    last_updated_at: "2026-12-08T17:30:49.325Z"
    last_updated_by: "decision-record-writer"
    recent_action: "Recorded operator decisions"
    next_safe_action: "Review the recorded operator decisions"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "decision-record-writer"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 4: alignment-remediation

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Approve the `/local-doc-alignment overlay-layout` scope: 38 docs in two lanes plus the engine test check | The scope covered every doc naming the overlay engine, and the split kept each lane reviewable | None | T007 |
| Q002 | Approve the paid doc-alignment lanes and critic after the check passed | The check passed 1 of 1, so only the lanes could find doc drift | None | T007 |
| Q003 | Run a 10-iteration deep review of `overlay-engine.cjs` on DeepSeek V4.1 Flash at max thinking, with this packet owning the writes | The operator asked for 10 iterations on that model, and the earlier engine work lives in this packet | None | `review/review-report.md` |
| Q004 | Bill the deep review through `opencode-go/deepseek-v4.1-flash` instead of the DevPass route | DevPass returned 402 credit limit reached before iteration 1 ran, and opencode-go serves the same model | None | `review/deep-review-config.json` |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01Qt1HvsUiH65ka68PdxTaam:0 -->

Question:
```text
Doc alignment scope checkpoint for /local-doc-alignment overlay-layout (confirm mode, native preset). Topic: overlay-layout (the overlay folder, its manifest and README files, and the /doctor:overlay engine). Code root: .skilled/commands/doctor/scripts/overlay-engine.cjs. Docs: 38. Lanes: L1 18 docs (.skilled/commands/doctor/_routes.yaml .. manual-testing-playbook.md), L2 20 docs (playbook overlays/adopt-an-unowned-file.md .. README.md). Checks: overlay-engine-tests. No .skilled-overlays.json at the Skilled root, so no overlay READMEs are added. Approve this scope?
```

Options:
```text
Approve (Recommended)
lane-count=4
Cancel
```

Answer:
```text
Approve (Recommended)
```

### Q002
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01AQBbVcQHmbrbqYM2mLnYXD:0 -->

Question:
```text
Doc alignment lane checkpoint (overlay-layout). Checks finished: pass 1, fail 0, cannot run 0. Lane preset: native (default). Lane executor: native review subagents on this session's model at high effort. Critic: native review at high effort. The 2 lanes and the critic are paid model calls. Run them?
```

Options:
```text
Approve (Recommended)
checks-only
Cancel
```

Answer:
```text
Approve (Recommended)
```

### Q003
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01MwBbprSEWN2bZZRfyuH573:0 -->

Question:
```text
Run a deep review loop on the overlay engine source (.skilled/commands/doctor/scripts/overlay-engine.cjs, 9,487 lines)? Option A runs: /deep:review:auto ".skilled/commands/doctor/scripts/overlay-engine.cjs" --max-iterations=10 --stop-policy=max-iterations --executor=cli-pi --model=deepseek-v4.1-flash-1017 --reasoning-effort=max. That is exactly 10 iterations across all four review dimensions, each on DeepSeek V4.1 Flash at max thinking through pi on llmgateway, with convergence kept as telemetry only.
```

Options:
```text
Run it (Recommended)
Step through setup
No loop
```

Answer:
```text
Run it (Recommended)
```

### Q004
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01NfCZhXFGNURr31Gkz17cBo:0 -->

Question:
```text
The 10-iteration deep review of overlay-engine.cjs is blocked: DeepSeek V4.1 Flash on llmgateway (DevPass) returned 402 'Dev Plan credit limit reached', renewal on 12/10/2026. Iteration 1 never ran and nothing was written. How should the run reach DeepSeek V4.1 Flash at max thinking?
```

Options:
```text
opencode-go route (Recommended)
I'll enable overflow
Wait for renewal
```

Answer:
```text
opencode-go route (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
