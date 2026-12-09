---
title: "Implementation Summary"
description: "Pi and OpenCode now reach the operator's flat-price OpenScale plan, and DeepSeek V4.1 Flash on OpenScale is the default for a direct dispatch. Deep-loop lineages can name it, and their defaults stay on DevPass."
trigger_phrases:
  - "openscale deepseek provider implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/model-rosters/009-openscale-deepseek-provider"
    last_updated_at: "2026-12-09T11:30:00Z"
    last_updated_by: "implementer"
    recent_action: "Both live round-trips replied ok, packet complete"
    next_safe_action: "Commit the worktree branch and merge it to main"
    blockers: []
    key_files:
      - ".pi/models.json"
      - "opencode.json"
      - ".skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs"
      - ".pi/custom-providers.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "2026-12-09-openscale-provider"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 009-openscale-deepseek-provider |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Your OpenScale plan is now reachable from both CLIs. A direct cli-pi or cli-opencode dispatch defaults to `openscale/deepseek/deepseek-v4.1-flash`, which bills flat instead of per token through DevPass.

### OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

Neither runtime ships OpenScale, so both get it by config. Pi reads a `providers.openscale` block that fetches the key from the Keychain on each request. OpenCode reads a block in the OpenCode 2 `providers` schema, which replaced the `provider` key OpenScale's own recipe still uses. Its key comes from a one-time import out of the same Keychain item.

The deep-loop fan-out can run a cli-pi lineage on OpenScale when the lineage names the literal, at the forced `max` thinking tier. An OpenCode lineage could already pass any id. The defaults for unpinned lineages stay on DevPass, because the plan runs two requests at full speed and queues the rest.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.pi/models.json`, `.pi/settings.json` | Modified | Pi provider block and picker entry |
| `opencode.json` | Modified | OpenCode provider block. The `model` and both agents select OpenScale |
| `.pi/custom-providers.md` | Modified | §6 setup, key, limits, verify and remove |
| `executor-config.ts`, `fanout-run.cjs` | Modified | One literal in the allowlist, provider map and selector map |
| `executor-config.vitest.ts`, `fanout-run.vitest.ts` | Modified | Roster, pin and selector assertions |
| `cli-opencode/` (32 docs, roster, `SKILL.md`, test) | Modified | Default moved to OpenScale, `openscale` roster section, pre-flight checks the credential |
| `cli-pi/` (roster, `SKILL.md`, README, `pi-tools.md`, PI-017) | Modified | `openscale` row, direct-dispatch default, allowlist count eleven |
| `.skilled/commands/deep/assets/` | Modified | Executor-model note, regenerated contracts |
| Three `changelog/` entries | Created | cli-pi 1.5.23.0, cli-opencode 2.0.3.0, system-deep-loop 2.2.2.0 |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The wiring was proved before the docs moved. A placeholder key went through each runtime and came back as OpenScale's own `401 invalid_api_key`, which shows the base URL, provider id and model id all reach OpenScale. A second probe in an isolated OpenCode store separated the two credential paths: an imported placeholder drew `Invalid API key`, and no credential drew `Missing API key`.

The deep-loop suite ran whole after the change and passed. The cli-opencode default test was checked with a negative control: putting `opencode.json` back on the old id made it fail. With the plan key stored, a live call through each runtime replied `ok`. OpenCode's ran with no `OPENSCALE_API_KEY` set, so it used the imported credential.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Direct-dispatch default only | The operator chose it. Two full-speed slots would turn a wide fan-out into a queue |
| Pi uses `openai-completions`, not OpenScale's `anthropic-messages` recipe | It matches the DevPass block, and its `thinkingLevelMap` passes `max` straight through as `reasoning_effort` |
| `sendSessionAffinityHeaders: true` on the Pi block | The cache optimizer flags an OpenAI-compatible provider without it. The placeholder call with the headers still drew OpenScale's `401`, not a refusal |
| No `defaultProvider` in `.pi/settings.json` | Commit `8bc8f71d2bf` removed the private default so vendored projects stay clean. The skill names the default on the command line instead |
| The effort-level scenario and the plugin-utilization runner stay on DevPass | Each tests the DevPass route by name. The runner points a capture proxy at the `llmgateway` provider |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `npm test`, `system-deep-loop/runtime` | PASS. `Test Files  232 passed (232)`, `Tests  4103 passed, 11 skipped (4114)`. The focused baseline before the change was 357 of 357 |
| `npm run typecheck`, same package | PASS, exit 0 |
| `node --test cli-opencode/scripts/tests/` | PASS, 24 of 24. Negative control fails as expected |
| `opencode-config-shape`, `opencode-compat-layout`, `opencode-version-battery`, `overlay-engine-repin` | PASS, 5, 19, 49 and 73 tests, no failures |
| `check-frontmatter-versions.sh` | PASS, 5,953 files, exit 0 |
| Placeholder-key call, Pi and OpenCode | PASS. Both drew OpenScale's `401 invalid_api_key` |
| Live round-trip with the plan key | PASS. Pi: `pi -p --offline --model openscale/deepseek/deepseek-v4.1-flash --thinking max --mode text` printed `ok`, exit 0. OpenCode: `opencode run --standalone -m openscale/deepseek/deepseek-v4.1-flash#max` with no `OPENSCALE_API_KEY` emitted `"type":"text","text":"ok"`, exit 0 |
| Alignment pass after build (`/local-skilled-alignment`, `/local-doc-alignment`, lanes on OpenScale) | The system-deep-loop version files, both compiled route manifests and both deep-command contracts were stale. Docs made false by the new default were corrected, and cross-repo dispatch now names the catalog route. The battery then ran 112 pass and 2 fail. Both failures, `S2-skill-root-metadata` and `S9-command-references`, also fail on `main` |
| Advisor routing of an OpenScale key request | A key-rotation prompt that names OpenCode had routed to sk-code, whose bare `opencode` signal outscored the hub. The hub now declares `openscale` and `openscale api key`, and the local fallback scorer carries the same phrase. Regression suite 86 of 86 with a new case, labeled corpus unchanged at 119 of 196 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The changes take effect only after merge.** `~/.pi/agent/models.json` links to the primary checkout's `.pi/models.json`, so Pi on this machine sees the OpenScale block once the branch lands on `main`.
2. **The plain id is a moving alias.** `deepseek/deepseek-v4.1-flash` follows each new DeepSeek release. Whether a plan key accepts the pinned `-1017` id is not checked.
3. **The default works only inside this repository.** The OpenScale provider is declared in this repository's `opencode.json`, so a dispatch started in another directory names a catalog route such as `llmgateway/deepseek-v4.1-flash-1017`.
4. **Every OpenCode session here shares the plan's two full-speed slots.** The repository `model` and the build and plan agents select OpenScale, so parallel sessions and subagents queue behind each other.
<!-- /ANCHOR:limitations -->

---
