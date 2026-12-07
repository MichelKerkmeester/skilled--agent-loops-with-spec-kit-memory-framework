# Review Iteration 009

Mode: review — RECOVERY ITERATION (escalate_severity_review, recovery-started event seq 27)
Dimension: severity re-derivation across all dimensions + Claude-Code-shape/mark pass (operator focus item 3)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## Recovery context

Convergence at iteration 9 returned STUCK_RECOVERY (stuckCount 2 ≥ threshold 2: iterations 7–8 produced zero new findings; rolling average 0, MAD floor reached, dimension coverage 4/4). Per the recovery contract the orchestrator strategy is `escalate_severity_review`: re-examine P2 findings for P1 upgrades and hunt P0/P1 patterns with a different approach — git-object verification, code-path assertions and role-decoding rather than doc reading.

## Severity re-derivation of the 9 open P2s — no upgrades

- **R1-P2-002** (suite-lock machine-local): the cargo checks themselves run anywhere; only the serialization lock is machine-local. Builds run on the coordinator checkout by design. Stays P2.
- **R1-P2-003** (task-id order vs mandated order): tasks.md:122's W4 wave row binds "T101 to T117 and T119 **in the order of visual-spec.md section 16** in one crate slot" — execution order is pinned to the spec's mandated sequence regardless of T-numbering. The divergence is cosmetic, not build-breaking. Stays P2.
- **R1-P2-001/004/005** (stale shas/count): all 10 cited shas verified as real git objects (`git cat-file`); the stale *text* is doc drift. Stays P2.
- **R2-P2-006** (build.py path fields): coordinator-run tooling on packet-authored frames; traversal requires malicious packet input. Stays P2.
- **R3-P2-007** (forward refs): deliberate Phase-1b design, named in spec:103. Stays P2.
- **R4-P2-008** (REQ-016 coverage): AC-016 backstops. Stays P2.
- **R6-P2-009** (OSC claim): doc precision. Stays P2.

## P0/P1 hunt — all premises verified true

- **fs_09 merge claim** (spec:118): `git show 5fef2225ede:.skilled/crates/bots-tui/tests/panes/first_run.rs` contains `fs_09_the_first_run_page_names_bots_setup` at line 49; absent at base `ce58a78e8d9`. VR-08's Breaks lists `tests/panes/first_run.rs`. Verified.
- **Activity-read gating** (spec:156): `refresh()` fetches `Surface::Activity` only under `match state.active_tab { Tab::Activity => ... }` (state.rs:974-976). Sidebar staleness limit is real.
- **Enter-no-cursor premise** (§11.3): `Action::PickRow` branches on `if let Some(index) = state.overlay_view.cursor` (state.rs:3023-3024) — Enter with `None` does nothing. Verified.
- **Tab-free premise** (§11.3 item 1): no `KeyCode::Tab`/`BackTab` binding in keys.rs. Verified (iter 7).
- **All 10 cited shas** resolve to git objects.
- **Frame role decoding**: build.py's ROLES map to spec's semantic roles exactly — `t5` = `38;5;16;48;5;153` is precisely "16 on 153 in the indexed tier" (visual-spec:76); `w` = `#be8104` the working hue v2-6 names.
- **Anthropic marks**: `rg -in 'anthropic|claude\.ai|claude-|sonnet|opus|haiku'` over frames.md, all .txt, visual-spec.md → only `Claude:` annotation lines citing claude-code-shapes.md CC-ids; zero hits in any `.txt` or `.ans` output — annotations never render (D7 holds).
- **CC-shape fidelity** (sampled): numbered replies with `❯` on the chosen one (M41, CC-11/12); no centred card on empty/first-run (M28, CC-15); metadata one muted weight (CC-05/08); operator-turn band (CC-01..05) — all match claude-code-shapes.md.

## Findings

None. The recovery pass confirms the open set is correctly all-P2.

## Recovery evaluation

Per the recovery contract: recovery found only P2 or nothing, and all four dimensions are covered → **exit to synthesis** with `stopReason: stuckRecovery`.

## Operator review focus

Direct coverage of item (3): conversation/approval/composer/status/footer shapes verified against claude-code-shapes.md CC-ids in sampled frames; Orca's sidebar confirmed; nothing copies an Anthropic mark.

## Verdict rationale

Zero new findings; 9 open P2s, each re-derived at the correct severity.

Review verdict: PASS
