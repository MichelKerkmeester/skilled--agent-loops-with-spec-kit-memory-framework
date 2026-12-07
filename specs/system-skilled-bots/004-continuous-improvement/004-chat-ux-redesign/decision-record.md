---
title: "Decision Record: Chat UX redesign closer to Claude Code and Warp"
description: "The operator's rulings on the chat redesign's scope, its default font, its workspace and its references."
trigger_phrases:
  - "chat ux redesign decision record"
  - "chat ux redesign operator decisions"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign"
    last_updated_at: "2026-12-07T11:10:00Z"
    last_updated_by: "coordinator"
    recent_action: "Recorded Q184 and Q185 and carried Q182"
    next_safe_action: "Record the operator's mockup pick when child 001 asks for it"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-chat-ux-redesign"
      parent_session_id: null
    completion_pct: 10
    open_questions: []
    answered_questions:
      - "Q184 and Q185"
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Chat UX redesign closer to Claude Code and Warp

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

This record holds the operator's rulings for the redesign as a whole. Each child records its own design decisions as ADRs in its own folder. Ids continue the numbering of `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/decision-record.md`, which holds Q182, the ruling that opened this packet.

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q182 | The chat screen gets a redesign closer to Claude Code and Warp in both its look and its logic: the input box, the transcript, the working indicator and the typing behaviour, as its own packet after the close-out merged, starting from mockups. Orca is not a reference. | Recorded in full in the close-out's decision record; carried here because this packet executes it. | None | `spec.md` |
| Q184 | The terminal app uses JetBrains Mono Nerd Font by default: `bots ui` opens in its own terminal window started with that font, Nerd Font icons are on with today's Unicode and ASCII marks as the fallback, `/doctor:bots` and the install guide check the font and offer its install, and the published pictures are re-rendered in it. The work lives in this packet. | A terminal UI cannot choose its own font; the terminal emulator draws every cell. The operator wrote "Make sure our app terminal use jet brains mono mf font. By default", chose this packet, "Into the chat redesign (Recommended)", over "Own new packet now" and "Skip docs", and chose all four meanings offered. | None | `002-chat-and-font-build/spec.md` |
| Q185 | The redesign is built in its own sk-git worktree cut from `main`, and Claude Code's look is captured by the coordinator running `claude` in a tmux pane with one short prompt. | The close-out branch was fully merged. The operator chose "Create a git worktree (Recommended)" over "Work on current branch", and "I capture it myself (Recommended)" over "You send screenshots" and "From my knowledge only". | None | `001-references-and-mockups/spec.md` |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

**Q184.** Asked 2026-12-07 about 10:50 UTC, after the operator wrote "Make sure our app terminal use jet brains mono mf font" and "By default". "Where should the JetBrains Mono Nerd Font default be documented?" Options: "Into the chat redesign (Recommended)", "Own new packet now", "Skip docs". Answer: "Into the chat redesign (Recommended)". "A terminal app can't force a font; the terminal emulator owns it. Which of these should 'JetBrains Mono NF by default' mean? Pick all that apply." Options: "Own window with the font", "Nerd Font icons on", "Setup installs/checks it", "Pictures in that font". Answer: all four.

**Q185.** Asked 2026-12-07 about 11:00 UTC. "Where should the chat redesign work happen?" Options: "Create a git worktree (Recommended)", "Work on current branch". Answer: "Create a git worktree (Recommended)". "For Claude Code's look, what should I use?" Options: "I capture it myself (Recommended)", "You send screenshots", "From my knowledge only". Answer: "I capture it myself (Recommended)".

<!-- /ANCHOR:operator-answers-verbatim -->
