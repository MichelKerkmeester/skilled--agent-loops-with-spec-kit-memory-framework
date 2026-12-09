---
title: "Feature Specification: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out"
description: "The operator bought an OpenScale Unlimited plan with flat-price DeepSeek V4.1 Flash, but neither Pi nor OpenCode ships OpenScale, so no dispatch could reach it. This packet wires it into both runtimes, makes it the direct-dispatch default and lets deep-loop lineages name it."
trigger_phrases:
  - "openscale deepseek provider"
  - "openscale deepseek v4 1 flash provider for cli"
  - "openscale unlimited plan pi opencode"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/665-openscale-provider` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator pays for an OpenScale Unlimited plan that gives two agents unlimited DeepSeek V4.1 Flash tokens at a flat price. Neither Pi nor OpenCode ships an OpenScale provider, and the deep-loop fan-out refuses any cli-pi model outside its allowlist, so no dispatch in this repository can use the plan. Every DeepSeek dispatch meanwhile bills per token through DevPass.

### Purpose
A direct cli-pi or cli-opencode dispatch reaches DeepSeek V4.1 Flash on the OpenScale plan by default, and a deep-loop lineage can opt into it by name.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run on the primary checkout, `main` at `47cd0a41981`, before any change:

```text
$ pi --list-models | grep -ci openscale
0
$ opencode models --standalone | grep -c "^openscale/"
0
$ grep -c openscale .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs
0
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Declare an `openscale` provider in `.pi/models.json` and `opencode.json`, keyed from the Keychain item `openscale-api-key`.
- Make `openscale/deepseek/deepseek-v4.1-flash` the default for a direct cli-pi and cli-opencode dispatch, including the repository's own OpenCode `model` and agents.
- Admit the same literal to the cli-pi fan-out allowlist, provider map and selector map, with the DevPass fan-out defaults unchanged.
- Document setup, key handling, plan limits, verification and removal, and name the id in the `/deep` executor-model notes.

### Out of Scope
- Making OpenScale the deep-loop fan-out default. The plan runs two requests at full speed, so a wide fan-out would mostly queue. The operator chose this split.
- Other OpenScale models (GLM, Qwen, Kimi, MiniMax) and `:fast` ids. A plan key answers `400 model_not_in_plan` for them.
- cli-claude-code, cli-codex and the DeepSeek harness. OpenScale publishes recipes for them, but the request named Pi, OpenCode and the deep-loop modes.
- Storing the key. The key is the operator's secret, and only the operator puts it in the Keychain.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.pi/models.json` | Modify | `providers.openscale` block |
| `.pi/settings.json` | Modify | Picker entry |
| `.pi/custom-providers.md` | Modify | New §6 OpenScale setup |
| `opencode.json` | Modify | `providers.openscale` block, default `model` and agent models |
| `system-deep-loop/runtime/lib/deep-loop/executor-config.ts` | Modify | `PI_SUPPORTED_MODELS` entry |
| `system-deep-loop/runtime/scripts/fanout-run.cjs` | Modify | Allowlist, provider map and selector map entries |
| `system-deep-loop/runtime/tests/unit/*.vitest.ts` | Modify | Roster, pin and selector assertions |
| `cli-pi` and `cli-opencode` `SKILL.md`, references, playbooks, README | Modify | Roster rows and the moved default |
| `cli-opencode/scripts/tests/default-model-id.test.cjs` | Modify | Default id and roster section |
| `.skilled/commands/deep/assets/*-presentation.txt` and `compiled/` | Modify | Executor-model note, regenerated contracts |
| Three `changelog/` entries | Create | cli-pi 1.5.23.0, cli-opencode 2.0.3.0, system-deep-loop 2.2.2.0 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `pi --list-models` lists `openscale  deepseek/deepseek-v4.1-flash` and a Pi dispatch to `openscale/deepseek/deepseek-v4.1-flash` reaches `api.openscale.so` |
| REQ-002 | `opencode models --standalone` lists `openscale/deepseek/deepseek-v4.1-flash` on OpenCode 2.5 and an `opencode run` to it reaches `api.openscale.so` |
| REQ-003 | The deep-loop fan-out builds `pi -p --offline --model openscale/deepseek/deepseek-v4.1-flash --thinking max` for a cli-pi lineage that names the literal, and its default stays `deepseek-v4.1-flash-1017` |
| REQ-004 | No key value appears in any tracked file, environment export or command line the setup asks for |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | The cli-opencode roster, `SKILL.md` Default Invocation and `opencode.json` agree on `openscale/deepseek/deepseek-v4.1-flash`, as `default-model-id.test.cjs` checks |
| REQ-006 | The cli-pi roster and `SKILL.md` name OpenScale as the direct-dispatch default, and the fan-out default stays DevPass |
| REQ-007 | A live round-trip through each runtime returns a model reply once the plan key is stored |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: With the plan key stored, `pi -p "Reply with the single word: ok" --model openscale/deepseek/deepseek-v4.1-flash --thinking max --mode text --offline </dev/null` prints a model reply.
- **SC-002**: With the key imported, `opencode run --standalone -m openscale/deepseek/deepseek-v4.1-flash#max --format json "Reply with the single word: ok" </dev/null` emits a text event.
- **SC-003**: `npm test` in `system-deep-loop/runtime` passes with no failures.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The operator's OpenScale plan key | Without it every OpenScale dispatch answers `401 missing_api_key` | The setup is wired and checked with a placeholder key. The live round-trip waits on the key and is tracked as its own criterion |
| Risk | Two full-speed slots. A third request waits for a slot with no error | Med | The fan-out default stays on DevPass, and the docs name the queueing so a wide run picks another route |
| Risk | Moving the cli-opencode default moves the repository's interactive OpenCode model too | Med | The test holds the roster, `SKILL.md` and `opencode.json` together. Reverting is one line per file |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A. The change adds config and allowlist entries and no request path of its own.

### Security
- **NFR-S01**: The key reaches Pi through `!security find-generic-password` at request time and OpenCode through `opencode auth import` over a pipe, so it sits in no process environment and no argument list.

### Reliability
- **NFR-R01**: An unpinned lineage keeps its DevPass default, so no existing fan-out changes route.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no key stored. Pi and OpenCode both answer OpenScale's `401 missing_api_key` and stop.
- Maximum input: more than two concurrent requests. OpenScale queues the extras by default rather than failing.
- Failure path: a pay-as-you-go key or a non-plan id answers `400 model_not_in_plan`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | 54 tracked files across two runtimes, the fan-out and the `/deep` commands. Most edits are a default id |
| Risk | 10/25 | A shared default moves. No auth code changes, and the fan-out default stays put |
| Research | 10/20 | OpenScale's API, OpenCode 2's new `providers` schema and its credential import |
| **Total** | **34/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. Both live round-trips replied on 2026-12-09.
<!-- /ANCHOR:questions -->

---
