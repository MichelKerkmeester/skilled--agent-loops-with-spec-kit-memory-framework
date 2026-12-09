---
title: "Decision Record: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out"
description: "Why OpenScale defaults only for direct dispatch, why Pi uses the Chat Completions API, and how the OpenCode credential stays out of the environment."
trigger_phrases:
  - "openscale deepseek provider decision record"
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
      - ".pi/custom-providers.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "2026-12-09-openscale-provider"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Feed OpenCode the Keychain key through its credential import

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-09 |
| **Deciders** | Operator (key storage), implementer (OpenCode mechanism) |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator chose the Keychain for the OpenScale key. Pi reads a key through a `!command`, so Pi takes the Keychain item directly. OpenCode 2 has no command form for a key. It reads either an environment variable the provider block names or a credential in its own store. OpenScale is not an `opencode auth login` provider, because it is absent from models.dev.

### Constraints

- An exported key sits in every child process's environment, and `ps eww` prints it. `.pi/custom-providers.md` §3 records a key that reached a transcript that way.
- `opencode auth import` reads JSON from stdin, and a record needs an `id`. A first import without one failed with `Missing key at [0]["id"]`.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: a one-time pipeline from `security find-generic-password` through a short Python formatter into `opencode auth import`.

**How it works**: The Keychain prints the key to a pipe. Python wraps it in one credential record with a generated `cred_` id and integration `openscale`. OpenCode stores the record, and every later dispatch sends it as a Bearer token.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Keychain piped into `opencode auth import`** | No environment exposure. One command | A long one-liner. Rotation needs a logout first | 8/10 |
| Export `OPENSCALE_API_KEY` from the Keychain in `~/.zshenv` | Short | Puts the key in every process environment | 4/10 |
| Paste the key into an interactive OpenCode prompt | Familiar | No such prompt exists for a provider outside models.dev | 2/10 |

**Why this one**: It is the only option that keeps the operator's Keychain choice and keeps the key out of every environment.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- OpenCode dispatches carry the key with nothing exported.
- One Keychain item serves both runtimes.

**What it costs**:
- Two stores hold the key once imported. Mitigation: §6 spells out rotation, which updates the Keychain, logs the old credential out and imports again.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A future OpenCode changes the import record shape | M | The import fails loudly with a field error, and §6 names `OPENSCALE_API_KEY` as the fallback |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | OpenCode cannot read the Keychain itself |
| 2 | **Beyond Local Maxima?** | PASS | Three options compared above |
| 3 | **Sufficient?** | PASS | One command, no new file or script |
| 4 | **Fits Goal?** | PASS | The default route cannot run without a credential |
| 5 | **Open Horizons?** | PASS | Uses OpenCode's own export and import format |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `.pi/custom-providers.md` §6 carries the pipeline and the rotation steps.
- `cli-opencode/references/cli-reference.md` points its login guidance and pre-flight at it.

**How to roll back**: Run `opencode auth logout` for the OpenScale credential and remove the §6 pipeline text.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| OD-001 | OpenScale is the default for a direct cli-pi and cli-opencode dispatch, and allowlisted but not the default in the deep-loop fan-out | The plan runs two requests at full speed, so a wide fan-out would queue behind it | The DevPass direct-dispatch default | `cli-opencode/references/providers-and-models.md`, `cli-pi/references/providers-and-models.md`, `opencode.json` |
| OD-002 | The OpenScale key lives in the macOS Keychain as `openscale-api-key` | Same handling as the DevPass key, with no environment exposure | - | `.pi/models.json` `apiKey`, ADR-001 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

**OD-001.** Question: "Should OpenScale become the DEFAULT DeepSeek V4.1 Flash route?" Options offered: "Default for direct, not fan-out (Recommended)", "Default everywhere", "Explicit route only". Answer: "Default for direct, not fan-out (Recommended)".

**OD-002.** Question: "How should the setup handle the OpenScale API key?" Options offered: "Keychain (Recommended)", "Env var only". Answer: "Keychain (Recommended)".
<!-- /ANCHOR:operator-answers-verbatim -->

---
