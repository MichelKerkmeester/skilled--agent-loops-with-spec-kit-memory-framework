---
title: "Goal: Phase 1: key-map-delta"
description: "This goal states what the key-map delta of phase 20 must deliver, the decisions it freezes and the checks that decide when the operator's approval closes it."
trigger_phrases:
  - "key map delta goal"
  - "phase 20 key map approval"
  - "terminal key map delta"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-001-goal"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 1: key-map-delta

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Write the key-map delta for the 16 key-changing rows of the terminal UX research, name the approved rulings it reverses and stop at the operator's approval, so no key-changing child of phase 20 opens on a key the operator has not seen, as child 001 of phase 20.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The delta covers the 16 key-changing rows of research.md section 7 and nothing else, and the child opens only on the waits of section 5 of the design sheet, which is D2 of the phase. |
| D2 | It adds no key to the product. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|`. |
| D3 | Crate order: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order (PD-1). This child writes no crate file, so the order binds it only as a wait. |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin. |
| D5 | One Fable 5.2 medium review of the delta before the approval handoff and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported. |
| D6 | Each changed behaviour has a pty or snapshot test in `.skilled/crates/bots-tui/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. This child changes no behaviour, so it adds no test and leaves the gate it found. |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [ ] `rg -o 'TX-[0-9]{2}' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md | sort -u | tr '\n' ' '` prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 `.
- [ ] `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `| **Approved** | Met |`.
- [ ] `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` prints nothing.
- [ ] `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` prints `1`.
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta` prints `RESULT: PASSED` |
| Build | Pending | Nothing is built at `31e19203852` |

### Deviations and findings

| Item | Note |
|------|------|
| PD-1 serial crate | The coordinator's revisable choice: one crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 in number order. This child writes no crate file, so the order reaches it only as a wait. |
| PD-2 lift targets | The coordinator's revisable choice: TX-15's Codex file lands as `.skilled/crates/bots-tui/src/external_editor.rs` with the Apache-2.0 header, the Codex and Ratatui attribution lines and a line saying the file was changed, and it is named in `THIRD_PARTY_NOTICES.md` and in the licence section of the crate README. |
| PD-3 in-crate renderers | The coordinator's revisable choice: TX-19's tokenizer is a new module `.skilled/crates/bots-tui/src/view/highlight.rs` registered in `src/view/mod.rs`, with no new dependency in `Cargo.toml`. |
| PD-4 flag names | The coordinator's revisable choice: TX-17's theme flag is `--theme <system\|dark\|light\|mono>`, default `system`, and TX-26's mouse flag is `--mouse`, off by default, both passed through by the `ui` verb in `.skilled/bin/bots.cjs`. |
| PD-5 theme values | The coordinator's revisable choice: `system` is today's SYSTEM palette, `dark` is SYSTEM with `dim` and `stopped` set to `Color::Gray`, `light` is SYSTEM with `dim` and `stopped` set to `Color::Black`, `accent`, `working` and `scheduled` set to `Color::Blue`, and `stale` and `needs_you` set to `Color::Magenta`, and `mono` is today's MONO. Every theme keeps each glyph and label. |
| PD-6 detail and back keys | The coordinator's revisable choice: TX-03's detail view is a new context `detail` where `d` or `Esc` closes it, and TX-24's `Esc` in `main` and `inbox` returns to the tab and row a drill left, so `Esc` keeps one meaning per context. |
| PD-8 paste chip | The coordinator's revisable choice: a paste over ten lines draws as the chip `[pasted N lines]` in the composer and sends in full, and with the caret just after a chip `Backspace` removes the whole chip. |
| PD-9 file list | The coordinator's revisable choice: the list comes from `git ls-files --cached --others --exclude-standard` run in the directory `bots ui` was started in, with every path that has a component starting with `.` left out, sorted, at most 200 entries, and the screen reads no file content. |
| PD-12 test names | The coordinator's revisable choice: each row's crate test is named `tx_NN_<what it checks>`, so a prefix run finds it. This child adds no test. |
<!-- /ANCHOR:log -->
