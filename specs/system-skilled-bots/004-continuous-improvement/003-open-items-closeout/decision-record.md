---
title: "Decision Record: Open items close-out for the skilled-bots OpenBot parity work"
description: "The operator's rulings on the close-out's scope, its spec folder, the main merge, the channel history system, the four items that needed a yes, the pub(crate) narrowing and the two design calls."
trigger_phrases:
  - "open items closeout decision record"
  - "open items closeout operator decisions"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout"
    last_updated_at: "2026-12-05T14:40:00Z"
    last_updated_by: "coordinator"
    recent_action: "Recorded Q138 to Q144 by hand"
    next_safe_action: "Record Q144's answer once child 007 has shown the reference screenshots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: "1922316a-1307-40a9-b74e-e9cb0dc98a67"
    completion_pct: 85
    open_questions: []
    answered_questions:
      - "Q138 to Q143"
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Open items close-out for the skilled-bots OpenBot parity work

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

This record holds the operator's rulings for the close-out as a whole. Each child records its own design decisions as ADRs in its own folder. Ids continue the numbering of `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, which ends at Q137, so one id names one ruling across both packets.

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q138 | The close-out covers every deferred review finding, every coverage gap and the reference repo recommendations, built, with Fable's four faults first. | The operator's standing words on 2026-12-05 were "leave nothing open or untested or unverified or undocumented", and the operator chose "Findings + gaps + recs (Recommended)". | The epic's note that the recommendations were unscheduled | `spec.md` scope, children 001 to 008 |
| Q139 | The close-out lives in a new child of 004, `004-continuous-improvement/003-open-items-closeout/`, phased. | The 003 epic's child count is frozen at 20. The operator chose "C) New 004 child (Recommended)". | None | This folder |
| Q140 | After everything passes, `system-skilled-bots` merges into `main` with the push asked again, then worktrees 640 to 654 are archived and removed with sk-git, confirming untracked content first. | The operator chose "Yes, at the end (Recommended)". | None | `010-final-gate-and-merge` |
| Q141 | The four network chat transports get a proper conversation history system, designed from the history systems of OpenBot, "grokbot", "codex dots" and Hermes, not the minimal append Fable proposed. | Fable found the stateless chat (item 1.3) and no record says it was deliberate. The operator answered "yes we need a proper history system similar to openbots, grokbot, codex dots, hermes, etc". | Fable's item 1.3 as a size M append | `004-channel-history-system` |
| Q142 | All four items that needed a yes are built: the property test with `fast-check` as a test-only dependency (4.2), the until-continuation (1.12), prebuilt `bots-ui` release binaries with a checksum manifest (4.3) and systemd user timers for Linux (4.8). | The operator ticked all four, including the three not recommended. The install and the first release publish still stop for a yes at the step itself under the blast-radius rule. | Fable's advice to wait on 1.12 and 4.8 | `003-runtime-faults` (4.2), `005-logic-recommendations` (1.12), `008-other-recommendations` (4.3, 4.8) |
| Q143 | The 104 folder-local items of the 133 that 020.010 cut 2 widened to `pub(crate)` are narrowed back. The 29 used across folders stay. | The operator chose "Narrow the 104 (Recommended)". The compiler checks every narrowing. | 020.010 design section 11's known-limit record | `001-deferred-review-findings` |
| Q144 | Deferred to Q147: whether to build the compact bots column (3.4) and the Activity fold (3.5). | The operator answered "i need more context or reference screenshots", so child 007 produces captures of today's screen at those sizes, mockups of both items and the reference screens, then asks again. | None | `007-terminal-visual-recommendations` |
| Q145 | Each lane builds in its own sk-git worktree cut from `system-skilled-bots` and merges back into worktree 549 through `merge-gate.sh`. | Parallel lanes must not share a checkout or an index. The operator chose "A) Worktree per lane (Recommended)". | None | `spec.md` phase transition rules |
| Q146 | Every behaviour the close-out builds or fixes gets a playbook scenario, and every chat-facing behaviour also gets a scripted test conversation. Each one runs for real with an external executor CLI as the bot's executor (DeepSeek or GLM through `pi`, never a native kind), driven by an external agent and never by a Claude sub-agent. Child 010 runs the whole playbook that way and records one row per scenario in `010-final-gate-and-merge/evidence/scenario-runs.md`. | The operator's words, given while the lanes ran. The playbook already runs each scenario with the stub executor, and only BOT-087 and BOT-088 called a real model, so this adds a real external-executor run to every scenario. | None | Parent goal D8 and its playbook criterion, every child's tasks, `010-final-gate-and-merge` |
| Q147 | Both visual design calls are built. 3.5 folds Scheduled, Done, Stopped and Recurring to a heading and count when the Activity list outgrows the body. 3.4 draws a one-line bots column (tile and state glyph, attention order shared with UX item 2.5) from 107 columns, so the detail band never disappears, and 100 to 106 columns keep today's layout. | The operator saw the Q144 reference pack (`007-terminal-visual-recommendations/scratch/q144/`) and chose "Build both (Recommended)". | Q144's pending state | `007-terminal-visual-recommendations` |
| Q148 | A Herdr-level polish pass joins child 007, design-first: mockups on real frames (muted tile column, bordered panes with a focused accent, stronger spaced group headings, a one-line footer, lighter state marks, no repeated facts) go to the operator for approval, then 007 builds the approved look after items 3.1 to 3.6. Herdr is Apache-2.0, so the pattern is taken and no code. | The operator said "Our ui is not as polished as herdr yet" and asked why. The coordinator compared Herdr's screenshot with the Q144 captures and found the gap in colour weight, pane structure, list hierarchy, mark weight, repetition and footer density. The operator chose "Yes, mockups first (Recommended)". | None | `007-terminal-visual-recommendations` |
| Q149 | All six Q148 polish changes are built as mocked in `007-terminal-visual-recommendations/scratch/q148/mockups/P7-all-main-132x30.png`. The operator also judged the screen still far from desktop-app polish (Warp, Herdr), which Q150 answers. | The operator chose "All six (Recommended)" and added that the terminal still looks "like 1995 basic undesigned slop". | None | `007-terminal-visual-recommendations` |
| Q150 | The terminal screen gets a design-led redesign at the ceiling of a terminal UI, not a desktop app: tinted card surfaces with padding, status pills, half-block rounded corners, Nerd Font icons with an ASCII fallback and Kitty graphics where the terminal supports it. A design pass mocks it up on real frames against Warp and Herdr for the operator's approval before child 007 builds it. Sources are the operator's clones `warp-master` and `herdr-master` under `specs/system-skilled-bots/context/` in the primary checkout. Herdr is Apache-2.0. Warp's `warpui_core` and `warpui` crates are MIT and the rest is AGPL-3.0, so only those two crates and Herdr may be lifted, with notices, and the rest of Warp is a reference for patterns only. | A terminal UI is a cell grid in one font, so Warp's pixel polish cannot be copied, but modern TUIs reach app-like polish with grid techniques. The parity epic's D6 kept a desktop app out of scope. The operator chose "TUI at its ceiling" and added the two repositories "we can steal ui ux from". | Q148's scope as a restyle of today's layout | `007-terminal-visual-recommendations` |
| Q151 | Child 007 builds direction B, crisp panes like Herdr, from the Q150 pack (`007-terminal-visual-recommendations/scratch/q150/`, commit `8dd90a287d7`): panes on the page background in thin rules with a one-column gap, tinted tab and status strips, a solid accent chip for the active tab, coloured state words and a plain chat transcript, on top of the Q147 fold and compact column and the six Q149 changes. Direction A, calm cards, is declined. | The operator saw the Herdr, baseline, A and B comparisons and chose "B, crisp panes" over the coordinator's recommended A. | Q150's open choice of direction | `007-terminal-visual-recommendations` |
| Q152 | Channel conversation logs never expire on their own. They go only through explicit verbs: `/reset` and `bots chat <id> --reset` clear one log, `bots chat --delete` removes one and `bots chat --prune --older-than <days>` removes old ones, which a scheduled routine may run. Memory is kept apart and untouched. | Child 004's design (ADR-007) offered no expiry, an opt-in `retention.conversationDays` setting or a fixed expiry. Nothing should disappear unless someone asks. The operator chose "No auto-expiry (Recommended)". | ADR-007's Proposed state | `004-channel-history-system` |
| Q153 | The coordinator corrects the `enabledModels` entry `opencode-go/hy4-flash-free` to `opencode/hy4-flash-free`, the provider pi's model store files it under. The file turned out to be the tracked `.pi/settings.json` (the host's `~/.pi/agent/settings.json` links to the primary checkout's copy), so the fix is a commit on `system-skilled-bots` and reaches the host with the merge into `main`. | Every external pi run printed `No models match pattern "opencode-go/hy4-flash-free"`. Runs still answered, so the warning was ungraded noise in scenario evidence. The operator chose "I edit that line" when the question still called the file host config outside the repository. | None | `.pi/settings.json` |
| Q154 | The terminal bots column lists every bot the checkout defines, including bots that have never run: a never-run bot sorts last in attention order with an idle mark. Child 007 builds it with the compact column, reading the checkout's bot list beside the run-status rows. | Child 006 found the column reads only run-status rows, so a never-run bot was missing and scenarios had to run a bot once to make it show. The operator chose "Yes, list them (Recommended)". | None | `007-terminal-visual-recommendations` |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

**Q138.** Asked 2026-12-05 about 14:01: "'Leave nothing open': which open items should the next session close?" Options: "Findings + gaps + recs (Recommended)": all deferred review findings, the coverage gaps and build the reference-repo recommendations, Fable's four faults first. "Findings + gaps only": fix every deferred finding and coverage gap, the recommendations stay a written backlog. Answer: "Findings + gaps + recs (Recommended)".

**Q139.** Asked 2026-12-05 about 14:01: "Where should this close-out work be documented? (spec folder, required for file changes)" Options: "C) New 004 child (Recommended)": `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/`, phased if the recommendations are built. "B) New top-level packet": `specs/system-skilled-bots/005-open-items-closeout/`. Answer: "C) New 004 child (Recommended)".

**Q140.** Asked 2026-12-05 about 14:01: "The integration branch system-skilled-bots is not merged to main, and worktrees 640-654 still exist (some with untracked files, e.g. a 3.2 GB build cache). Include those in the close-out?" Options: "Yes, at the end (Recommended)": merge into main after everything passes, asked again for the push, then archive and remove the worktrees with sk-git, confirming untracked content first. "Not yet": keep the branch unmerged and the worktrees in place. Answer: "Yes, at the end (Recommended)".

**Q141.** Asked 2026-12-05 about 14:35: "Fable found that a bot reached from Telegram, Slack, Signal or WhatsApp answers every message with no memory of the previous one (only the terminal chat keeps history). No decision record says this was deliberate. Should the close-out give those chats a thread with history, built at dispatch time?" Options: "Add history (Recommended)": a conversation id from channel and chat id, appended like the terminal chat, rendered just before the run, same 40-message and 8,000-character cut. "Keep stateless": record it as a deliberate trust choice and fix `ARCHITECTURE.md`. Answer: "yes we need a proper history system similar to openbots, grokbot, codex dots, hermes, etc".

**Q142.** Asked 2026-12-05 about 14:35, several could be chosen: "Four recommendations cross a line that needs your yes (an install, a publish, or a large optional platform). Which should the close-out build? Unchecked ones get recorded as declined with the reason." Options: "Property test (+fast-check)" (recommended), "Until-continuation" (not recommended now), "Prebuilt bots-ui release" (not recommended now), "Linux systemd timers" (not recommended now). Answer: "Property test (+fast-check), Until-continuation, Prebuilt bots-ui release, Linux systemd timers".

**Q143.** Asked 2026-12-05 about 14:35: "The 020.010 cut 2 review left 133 crate items widened to pub(crate), 104 of them used only inside their own folder. Narrow them or keep them as the recorded known limit?" Options: "Narrow the 104 (Recommended)", "Keep as recorded". Answer: "Narrow the 104 (Recommended)".

**Q144.** Asked 2026-12-05 about 14:35: "Two visual recommendations are design judgements with no usage data: 3.4 a compact one-line bots column between 100 and 131 columns, and 3.5 folding the quiet Activity groups (Scheduled, Done, Stopped, Recurring) when the list outgrows the screen. Build them?" Options: "Build both (Recommended)", "Only 3.5 folding", "Only 3.4 compact column", "Neither". Answer: "i need more context or reference screenshots".

**Q145.** Asked 2026-12-05 about 14:55: "The close-out runs in three parallel lanes (runtime, crate, shots/records). Where should the lanes build?" Options: "A) Worktree per lane (Recommended)": sk-git cuts one numbered worktree per lane off system-skilled-bots, each lane merges back into worktree 549 through merge-gate.sh. "B) Current branch": every lane works in worktree 549 directly, one after another. Answer: "A) Worktree per lane (Recommended)".

**Q146.** Given 2026-12-05 about 15:15, unprompted, while the lanes ran: "Also make syre we have testing conversation and normal testing scenarios for everything and they are all run with external non native agents". No options were offered. The coordinator read "non native" in the playbook's sense, where a `native` executor kind is refused, and "external agents" as the external CLI executors.

**Q147.** Asked 2026-12-05 about 15:50, after the pictures of the Q144 pack were sent: "With the pictures just sent: 3.5 folds Scheduled, Done, Stopped and Recurring to one heading line each when the Activity list is taller than the screen, so Failed and Recurring become visible at 80x24 (select a folded heading to open it). 3.4 adds a one-line bots column (tile + state glyph, attention order) from 100 to 131 columns; at 100-106 columns it would squeeze out the detail band unless the band's threshold counts the column. Build which?" Options: "Build both (Recommended)": 3.5 as mocked, 3.4 from 107 columns so the detail band never disappears. "Only 3.5 fold". "Only 3.4 column". "Neither". Answer: "Build both (Recommended)".

**Q148.** The operator wrote on 2026-12-05 about 16:05: "Our ui is not as polished as herdr yet" and "Why". After the coordinator's answer it was asked: "Add a Herdr-level polish pass to the close-out? It would be design-first: mockups on our real frames for your approval, then built in child 007 with goldens and pictures updated." Options: "Yes, mockups first (Recommended)", "Yes, build directly", "Not now". Answer: "Yes, mockups first (Recommended)".

**Q149.** Asked 2026-12-05 about 17:10, after the Q148 mockups were sent: "Which of the six Q148 polish changes in the pictures just sent should child 007 build? (Spaced headings and pane rules cost body rows; the Q147 fold gives them back at small sizes.)" Options, several allowed: "All six (Recommended)", "1+5 marks and tiles", "2+3 structure", "4+6 trim". Answer: "All six (Recommended), But still the terminal looks like 1995 basic undesigned slop still. Where is that desktop app style polish that for example Warp CLI has or Herdr".

**Q150.** Asked 2026-12-05 about 17:15: "For a Warp/Herdr-level look, which direction? (All six Q148 changes are approved and will be built either way.)" Options: "TUI at its ceiling (Recommended)": a design-led redesign of the terminal screen mocked up on real frames for approval. "Desktop app": a native window app, reopening the epic's D6, its own packet. "Both, TUI first". Answer: "TUI at its ceiling, btw i aded the warp-master and herdr-master repos here we can steal ui ux from /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-skilled-bots/context/herdr-master /Users/michelkerkmeester/MEGA/Development/Skilled/specs/system-skilled-bots/context/warp-master".

**Q151.** Asked 2026-12-05 about 18:05, after five Q150 pictures were sent: "Which design direction should child 007 build (on top of the approved Q148 polish, Q147 fold and compact column)?" with A described as calm cards like Warp and B as crisp panes like Herdr. Options: "A, calm cards (Recommended)", "B, crisp panes", "A with changes". Answer: "B, crisp panes".

**Q152.** Asked 2026-12-05 about 19:10: "Channel history (child 004): how should old conversation logs expire? The design keeps memory separate and lets /reset clear a chat's log; this is only about logs nobody deletes." Options: "No auto-expiry (Recommended)": explicit delete and prune verbs, a scheduled routine can run prune. "Opt-in setting": the same verbs plus `retention.conversationDays`, null by default. "Fixed expiry": a hardcoded age. Answer: "No auto-expiry (Recommended)".

**Q153.** Asked 2026-12-05 about 19:10: "Every external pi run prints `No models match pattern \"opencode-go/hy4-flash-free\"`. Cause: ~/.pi/agent/settings.json line 20 names it under provider `opencode-go`, but pi's model store has it under `opencode`. Runs still work (GLM 5.3 Flash answers). What should I do?" Options: "You fix it yourself (Recommended)", "I edit that line", "Leave it". Answer: "I edit that line".

**Q154.** Asked 2026-12-05 about 21:50: "Terminal bots column (child 006 built attention sorting; child 007 builds the compact column): the column reads only run-status rows, so a bot that has never run doesn't appear at all. Should it list never-run bots too?" Options: "Yes, list them (Recommended)": child 007 reads the checkout's bot list so every defined bot shows, never-run ones last with an idle mark. "No, keep as is": only bots with at least one run appear. Answer: "Yes, list them (Recommended)".

<!-- /ANCHOR:operator-answers-verbatim -->
