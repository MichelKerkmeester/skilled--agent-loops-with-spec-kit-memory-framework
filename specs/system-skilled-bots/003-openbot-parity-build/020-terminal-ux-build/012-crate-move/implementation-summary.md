---
title: "Implementation Summary: Phase 12: crate-move"
description: "The bots-tui crate now lives in the bots skill at runtime/bots-tui, every live path follows it and the skill packager no longer chokes on cargo's target folder."
trigger_phrases:
  - "crate move implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/012-crate-move"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-012-crate-move"
    recent_action: "Moved the crate, rewrote the paths and ran every gate"
    next_safe_action: "Coordinator merges and amends epic criterion 6"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-012-crate-move"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 012-crate-move |
| **Status** | Complete |
| **Completed** | 2026-12-05 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The terminal app's crate now sits inside the bots skill at `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, beside the TypeScript runtime it talks to. Every command you ran against `.skilled/crates/bots-tui` now runs against the new path, and the skill checks stay green with the 2.4 GB build folder inside the skill.

### Phase 12: crate-move

The crate moved in one rename commit, so `git log --follow` on any crate file still reaches the commit that added it. A link-aware rewrite then recomputed every relative link into and out of the crate from its new depth and replaced the path text in CI, the CLI, setup, the skill's docs and the crate's own docs and code. The frame writer and the notices test, the two code paths that leave the crate, were fixed by hand. The skill packager now treats a folder holding `Cargo.toml` as a crate root it does not walk into, which is what let `sk-skill-check.cjs` run again.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/` to `.skilled/skills/system-skilled-bots/runtime/bots-tui/` | Moved | The crate, 210 files, all `R100` |
| `.skilled/crates/README.md` | Deleted | Described a folder that would be empty |
| `.github/workflows/bots-runtime.yml`, `.gitignore`, `.skilled/bin/bots.cjs` | Modified | CI paths and filters, the `target/` ignore, the `ui` verb's crate folder |
| `runtime/lib/first-run-setup.ts` and three runtime test files | Modified | Setup's crate manifest and the fixtures that mirror it |
| The skill's docs, feature catalog, playbook, references and screenshot index | Modified | Paths and links |
| The crate's READMEs, `src/style/sheet.rs`, `tests/notices.rs`, `design/write-frames.sh` | Modified | Links and paths from the new depth |
| `sk-doc/scripts/tests/code-folder/durable-directory-manifest.json` | Modified | Regenerated with `--write` |
| `sk-doc/sk-create-skill/scripts/package_skill.py`, `sk-doc/scripts/tests/test_package_skill_regressions.py` | Modified | The crate ignore and two regression tests |
| `008-screen-captures/` and `010-ui-architecture/` command lines | Modified | Open commands re-pointed |
| `020-terminal-ux-build/spec.md`, `goal.md` and the epic `spec.md` | Modified | The child recorded |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The worktree fast-forwarded to `316e2cb3fdc`. The rename landed as `75c52a860a7`. The rewrites landed as `9f18a27505c` (the README removal alone) and `5404ab20ac7`, the packager ignore as `8802254caa5` and the open-unit commands as `1086712f04e`. The gates ran after that from the final tree: the crate gate and the runtime gate through `suite-lock.sh`, then the skill tools with `target/` present.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Remove `.skilled/crates/README.md` (ADR-001) | The folder would hold only that README, and a pointer README is a second home to keep true |
| A `Cargo.toml` folder is a crate root the packager does not descend (ADR-002) | Cargo and rustc own every name inside a crate, and `target/` held 95,750 files that overflowed the doctor check's buffer |
| Drop the CI crate filter and its `.opencode` twin | `.skilled/skills/system-skilled-bots/**` and its twin already cover the crate |
| Leave the advisor graph walker alone | `target/` holds 465 folders and no `graph-metadata.json`, and `skill_graph_scan` completed in 0.83 s |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo fmt --check`, clippy `-D warnings` | PASS, exit 0 |
| Crate suite through `suite-lock.sh` | PASS, exit 0, 1,090 passed, 0 failed, 1 ignored |
| Runtime `npm test` and `npm run typecheck` through `suite-lock.sh` | PASS, exit 0, 1,654 tests in 74 files |
| `write-frames.sh` and 011's `build.py --check` | PASS, tree unchanged, `checked=18 stale=0` |
| Route sync, intent signals, `parent-skill-check.cjs`, bridges | PASS, each exit 0 |
| Playbook validator | PASS, `scenarios=88`, `violations=0` |
| README manifest, packager tests, skill check | PASS, `manifest=reproducible`, 48 passed, the skill check reaches `Result:` |
| `check-goal.cjs` on 020 and the epic counts | PASS, `RESULT: PASSED (5/5 checks)`, `20 20 20 19` |
| Old path outside `specs/` | PASS, `rg -l 'crates/bots-tui'` prints nothing |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The epic goal was amended after the merge.** `2a9388c5ad0` points criterion 6 at the new manifest path, and the state-folder scripts follow it.
2. **`9f18a27505c`'s message overstates its content.** It holds only the README removal. `5404ab20ac7` holds the rewrites and says so in its body.
3. **Each checkout removes the old build folder.** `.gitignore` names only the new `target/`, so a checkout that built the crate before the move keeps an untracked `.skilled/crates/bots-tui/target/` until `.skilled/crates/` is removed by hand.
4. **The packager skips every name under a crate root.** A misnamed doc inside the crate is not flagged by `package_skill.py`.
5. **One sk-doc redirect still names `.skilled/crates/`.** `cite-drift-redirects.json` is outside this unit and is left for its owner.
<!-- /ANCHOR:limitations -->

---
