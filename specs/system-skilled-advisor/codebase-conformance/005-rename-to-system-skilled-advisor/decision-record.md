---
title: "Decision Record: Rename system-skill-advisor to system-skilled-advisor"
description: "Operator decisions and their verbatim answers for this packet, plus the decisions that are still open before the rename build starts."
trigger_phrases:
  - "005-rename-to-system-skilled-advisor operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor"
    last_updated_at: "2026-11-29T08:59:10.932Z"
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
# Decision Record: Rename system-skill-advisor to system-skilled-advisor

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Recorded automatically: :auto (Recommended) | The operator asked for a 10-iteration run and chose :auto, so the loop runs every iteration without per-iteration approval. | None | Not linked to a requirement yet. |
| D-001 | Rename with compat window (Option B) | Operator choice: the protocol identifiers get the new id too, with a window in which code accepts both names. | The plan's Option A default | Phase 001 T011, T015; phase 002 T008, T013 plus a new first inventory task; phase 003 T005, T006; phase 004 T016 |
| D-002 | Git worktree (Option A) | Operator choice: keeps the primary checkout and its daemon untouched until the merge. | None | Phase 001 T002 |
| D-003 | Build executor: cli-mistral-vibe on DeepSeek Flash at max, as a swarm | Operator instruction for how the build runs. | None | All phases |
| D-004 | Compat window: permanent fallback | Operator choice: old protocol names stay accepted as aliases indefinitely; no removal packet. | Option B's open window length | Phase 001 T011, T015; phase 002 T008, T013; phase 004 T016 |
| D-005 | Commit the packet on main before the worktree | Operator choice: one docs commit of the packet on main (not pushed), then the worktree branches from it. | None | Phase 001 T002 |
| D-006 | Fallback on 429 or 402: cli-pi on DeepSeek V4.1 Flash at max | Operator choice: same model family, the ladder the bots build uses. | None | All phases |
| D-007 | Swarm size: 4 parallel workers | Operator choice: parallel within a phase on non-overlapping file sets; phases stay in order. | None | All phases |
| D-010 | Skill version: system-skilled-advisor goes to v2.1.0.0 (minor), not v3.0.0.0 | Operator choice: the aliases keep the old env names, socket and service id working, and the path consumers are internal, so the rename is not breaking. The operator sets `SKILL.md`'s version and writes the skill changelog with the v4.3.0.0 release notes. | The v3.0.0.0 (major) recommendation | The v4.3.0.0 changelog, outside this packet |
| Q002 | Recorded automatically: Rename with compat window | Same answer as D-001: protocol identifiers get the new id too. | None | Not linked to a requirement yet. |
| Q003 | Recorded automatically: Permanent fallback | Same answer as D-004: old names stay accepted as permanent aliases. | None | Not linked to a requirement yet. |
| Q004 | Recorded automatically: Fall back to cli-pi (Recommended) | Same answer as D-006: a rate-limited Vibe wave moves to cli-pi on the same model family. | None | Not linked to a requirement yet. |
| Q005 | Recorded automatically: 4 workers (Recommended) | Same answer as D-007: four parallel workers on non-overlapping files. | None | Not linked to a requirement yet. |
| Q006 | Recorded automatically: Placeholder for bots | The bots work belongs to another session, so the v4.3.0.0 entry leaves a marked placeholder for it and this packet writes only the rename section. | None | Not linked to a requirement yet. |
| Q007 | Recorded automatically: After both alignments (Recommended) | The changelog is written on the rename branch after both alignment runs and their fixes, so it ships with the merge. | None | Not linked to a requirement yet. |
| Q008 | Recorded automatically: No release yet (Recommended) | No GitHub release until the bots work is merged and the notes are final. | None | Not linked to a requirement yet. |
| Q009 | Recorded automatically: Switch lanes to Vibe (Recommended) | The operator wants the alignment reviews run on Vibe with DeepSeek Flash at max, not on Opus, so both runs' lanes and critics use the vibe-deepseek preset. | None | Not linked to a requirement yet. |
| Q010 | Recorded automatically: Open a draft PR to main (Recommended) | The six workflows AC-005 needs run only on a push to main or skilled/** or on a pull request, so a draft PR to main (marked do not merge) triggers them without touching main. | None | AC-005 |
| Q011 | Fix roster in this PR | The agent-roster check failed on main too, because orchestrate.md cited the gitignored built writer path. The save line now names `/speckit:save` in all seven orchestrate copies. CodeQL alert #15 and the bots race-coverage assertion stay as recorded in phase 004 `scratch/ci-run.txt`. | One small change outside the rename's own scope | AC-005 |
| Q012 | You run for cli pi, opencode and vibe and codex | AC-003 is checked by live headless sessions on Pi, OpenCode, Vibe and Codex, which this session dispatches from the worktree. Claude and the other runtimes are not part of this check. | AC-003 covers four of six runtimes | AC-003 |
| Q013 | Cursor we skip | AC-003 drops the Cursor live session. Claude Code was also checked live; DSH's dispatch shape skips the brief by design, so its live check is open. | Cursor's host loader is not live-checked | AC-003 |
| Q014 | Accept the hook check (Recommended) | DSH counts for AC-003 through its passing headless hook check, because a dispatched DSH run is a fan-out leaf whose advisor hook skips the brief by design. | No live DSH session | AC-003 |
| Q015 | Full sequence (Recommended) | Push the closing evidence, back up the primary graph DB and stop the old daemon, merge PR #109, rebuild in the primary checkout, then phase 005 and the private alignment files. Rollback: revert the merge commit and restart the old launcher. | Main gains the rename | All phases |
| D-011 | Barter re-pin stopped after two staged refusals; Barter overlays restored to HEAD | The phase plan names `/doctor:overlay repin`, and its engine cannot carry an overlay across a moved destination: the rebased manifest is refused at the old pin, and holding the four advisor entries out makes their old-path outputs unowned edits. Two failed stages, so the method goes back to the operator instead of a hand-built third. Plan said `--root barter/ai-speckit`; the vendored tree is `barter/ai-speckit/skilled`. | Phase 005 T003 to T006 stay blocked; Barter stays on pin b53cc3ffe3f | Phase 005 |
| Q016 | Teach the engine renames (Recommended) | Barter gets the rename through a new packet that teaches overlay-engine.cjs a moved destination, then the planned /doctor:overlay re-pin. | Phase 005 waits on that packet | Phase 005 |
| Q017 | Keep as is | The gh CLI stays on the MichelKerkmeester account. | None | None |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:open-decisions -->
## Open Decisions

These decisions span the phases, so they live here and not in a child. Both were answered on 2026-11-29: D-001 Option B, D-002 Option A. When the operator answers, change the status to `Decided`, add the answer to the Operator Decisions table above and record it verbatim in the appendix.

| ID | Status | Question | Recommended | Blocks |
|----|--------|----------|-------------|--------|
| D-001 | Decided | Are the long-name runtime-protocol identifiers kept as legacy names, or renamed with a compatibility window? | Option A, keep | Phase 001 task T001 |
| D-002 | Decided | Does the build run in a git worktree or on the current branch? | Option A, worktree | Phase 001 task T002 |

### D-001: protocol identifiers that embed the long name

Four identifier families embed `system-skill-advisor` and are how a running client finds or configures the daemon, so they are a protocol and not a path:

1. The daemon service name: `serviceName: 'system-skill-advisor'` at `.skilled/bin/system-skill-advisor-launcher.cjs:936`, accepted at `.skilled/bin/lib/launcher-ipc-bridge.cjs:92` and `:102`.
2. The socket directory `/tmp/system-skill-advisor`: `.skilled/skills/system-spec-kit/shared/ipc/socket-server.ts:32`, `.skilled/bin/lib/launcher-ipc-bridge.cjs:24`, `.skilled/bin/skill-advisor.cjs:25` and `hooks/lib/skill-advisor-cli-fallback.ts:92` in the skill folder.
3. The environment variable names: 26 names with the prefix `SYSTEM_SKILL_ADVISOR_`, in 118 live tracked files.
4. The OpenCode plugin tool and status ids: `PLUGIN_ID` at `.opencode/plugins/system-skill-advisor.js:39`, `definePlugin('system-skill-advisor', ...)` at line 1715 and the user config file `~/.config/opencode/plugin/system-skill-advisor.json` at line 168.

The planning pass found a fifth form in the same family that the research did not list: the token `system_skill_advisor` (16 live tracked files), used as the internal server token in `.skilled/hooks/mcp-route-guard/lib/mcp-route-guard.cjs:51`. The plan treats it like the other four. The operator's answer should say whether it is included.

**Option A, keep as legacy names (recommended by the parent session).** The folder, the files and the skill id change; the four families stay as they are. The rename then changes no protocol. A client on a pre-rename checkout and a daemon on a post-rename checkout still find each other, and no operator has to rename an environment variable or a plugin config file. Cost: the old id stays visible in these literals, recorded as keep classes K1 to K4 in `plan.md` section 5.

**Option B, rename with a compatibility window.** The four families get the new id, and for a stated window the code accepts both names. Cost: the uppercase and underscore forms do not match the hyphen search the research used, so 46 files are in no scope list yet and need an inventory first; every reader of a socket path, service id or environment name needs a both-names branch and a test for it; and each runtime is checked twice in phase 004. The window's length and its removal are a further decision.

The plan is written for Option A. Under Option B these tasks change: phase 001 tasks T011 and T015, phase 002 tasks T008 and T013 plus a new first inventory task, phase 003 tasks T005 and T006, and phase 004 task T016. `plan.md` section 4 and each child's `plan.md` say how.

### D-002: workspace for the build

`AGENTS.md` leaves this choice to the operator: "ask the operator to choose **A) Create a git worktree** or **B) Work on current branch**, and wait."

**Option A, git worktree (recommended).** The research's cutover order starts in a worktree. The primary checkout, its running daemon and its graph database stay untouched until the merge, and the pre-merge rollback is to discard the worktree.

**Option B, current branch.** No second checkout to provision. The primary checkout's daemon must be stopped for the whole build, and the tree does not build between phase 001 and phase 004.

### Defaults the planning pass took

These are not operator decisions. They are recorded so the operator can overrule one.

| Default | Why | Where |
|---------|-----|-------|
| Five phase children, not the helper's suggested three | The cutover has five gates with different checks: static path checks, silent-consumer checks, prose residue, rebuilds with runtime proof, and the linked project after a commit exists | `spec.md` phase map |
| Three files named after the plugin are renamed with it: the plugin's two test files and the OpenCode playbook page | Their names mirror the plugin file name; leaving them keeps the old id in three tracked paths. The research listed only the folder, the launcher and the plugin as moved files | Phase 001 T008, phase 002 T015, phase 003 T007 |
| The redirect row may land on the rename branch; the Barter repin waits for the merge | The row is a tracked file; the pin should name a commit on `main` | Phase 005 |
| The parent keeps `plan.md` and `tasks.md` | The phase-parent template says heavy docs belong in children; `phase-definitions.md` section 4 says cross-phase dependencies go in the parent `plan.md`. This packet follows section 4 and keeps the parent plan to what spans the phases | `plan.md` |
| The planning workflow's four explorer dispatches and its context save were not run | The 10-iteration research already answers the explorers' questions; the planning pass was limited to writing inside this folder | `plan.md` section 1 |
<!-- /ANCHOR:open-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_017w2P8U6gY5VgybG1vekF4V:1 -->

Question:
```text
Run mode for /deep:research (10 iterations, cli-codex, Luna, xhigh, fast)?
```

Options:
```text
:auto (Recommended)
:confirm
```

Answer:
```text
:auto (Recommended)
```

### D-001

Question:
```text
Should the runtime identifiers that contain the long name keep their old names after the rename? They are how running clients find and configure the advisor daemon: the service name, the /tmp/system-skill-advisor socket directory, about 120 files using SYSTEM_SKILL_ADVISOR_* variables, the OpenCode plugin ids and the system_skill_advisor token.
```

Options:
```text
Keep legacy names (Recommended)
Rename with compat window
```

Answer:
```text
Rename with compat window
```

### D-002

Question:
```text
Where should the rename build run? (AGENTS.md: the operator chooses the git workspace.)
```

Options:
```text
Git worktree (Recommended)
Current branch (main)
```

Answer:
```text
Git worktree (Recommended)
```

### D-003

Answer:
```text
use cli vibe, with deepseek flash max swarm
```

### D-004

Question:
```text
Renaming the identifiers means the code accepts both the old and new names for a while. How long should that period last before the old names are removed?
```

Options:
```text
Until next release (Recommended)
Permanent fallback
No window
```

Answer:
```text
Permanent fallback
```

### D-005

Question:
```text
The packet (research, plan, five phases) is only staged on main. A worktree branches from a commit, so it won't see these files. How should the packet reach the worktree?
```

Options:
```text
Commit packet on main (Recommended)
Copy into worktree
```

Answer:
```text
Commit packet on main (Recommended)
```

### D-006

Question:
```text
If a Vibe worker hits a rate limit (429) or budget refusal (402), what should the swarm do?
```

Options:
```text
Fall back to cli-pi (Recommended)
Vibe only, pause
```

Answer:
```text
Fall back to cli-pi (Recommended)
```

### D-007

Question:
```text
How many Vibe workers should run in parallel?
```

Options:
```text
4 workers (Recommended)
2 workers
8 workers
```

Answer:
```text
4 workers (Recommended)
```

### Q002
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_013KVSWoMN6sQVi9Lc7BzPoS:0 -->

Question:
```text
Should the runtime identifiers that contain the long name keep their old names after the rename? They are how running clients find and configure the advisor daemon: the service name, the /tmp/system-skill-advisor socket directory, about 120 files using SYSTEM_SKILL_ADVISOR_* variables, the OpenCode plugin ids and the system_skill_advisor token.
```

Options:
```text
Keep legacy names (Recommended)
Rename with compat window
```

Answer:
```text
Rename with compat window
```

### Q003
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01Fs98rscaBtURN1CZmRuCSu:0 -->

Question:
```text
Renaming the identifiers means the code accepts both the old and new names for a while. How long should that period last before the old names are removed? (The packet's decision-record.md D-001 leaves this as a separate decision.)
```

Options:
```text
Until next release (Recommended)
Permanent fallback
No window
```

Answer:
```text
Permanent fallback
```

### Q004
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01Fs98rscaBtURN1CZmRuCSu:2 -->

Question:
```text
If a Vibe worker hits a rate limit (429) or budget refusal (402), what should the swarm do?
```

Options:
```text
Fall back to cli-pi (Recommended)
Vibe only, pause
```

Answer:
```text
Fall back to cli-pi (Recommended)
```

### Q005
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01Fs98rscaBtURN1CZmRuCSu:3 -->

Question:
```text
How many Vibe workers should run in parallel?
```

Options:
```text
4 workers (Recommended)
2 workers
8 workers
```

Answer:
```text
4 workers (Recommended)
```

### Q006
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01VrABcYMdkhxrPoXhRNEQfj:0 -->

Question:
```text
The v4.3.0.0 changelog leads with system-skilled-bots, which another session is still building (branch system-skilled-bots, worktree 549, plus openbot child worktrees). How should I write the bots part?
```

Options:
```text
Draft from bots specs (Recommended)
Placeholder for bots
Rename section only
```

Answer:
```text
Placeholder for bots
```

### Q007
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01VrABcYMdkhxrPoXhRNEQfj:1 -->

Question:
```text
When should the changelog be created, and on which branch? (The rename lives on worktrees/592 and isn't merged; bots isn't merged to main either.)
```

Options:
```text
After both alignments (Recommended)
On main after merges
```

Answer:
```text
After both alignments (Recommended)
```

### Q008
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_01VrABcYMdkhxrPoXhRNEQfj:2 -->

Question:
```text
Should /create:changelog also publish a GitHub release for v4.3.0.0?
```

Options:
```text
No release yet (Recommended)
Create the release
```

Answer:
```text
No release yet (Recommended)
```

### Q009
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_0161GkzL1pd95hutSwmq8U2q:0 -->

Question:
```text
Both alignment runs already have 10 native reviewers (Claude subagents) in progress. What should 'review with Vibe on DeepSeek Flash max' change?
```

Options:
```text
Switch lanes to Vibe (Recommended)
Add a Vibe code review
Both: Vibe lanes + review
```

Answer:
```text
Switch lanes to Vibe (Recommended)
```

### Q010
<!-- source: claude:a565bb64-0939-42ea-b5b2-90a3ff61b149:toolu_016PRrqPZ7dnLhuzoQ5d26ff:0 -->

Question:
```text
'Message Contract' passed, but none of the six workflows phase 004 needs ran. They trigger on a push only to main or skilled/**, otherwise on a pull request. Advisory-checks can also be started by hand. How should CI run for AC-005?
```

Options:
```text
Open a draft PR to main (Recommended)
Dispatch advisory-checks only
Leave CI for now
```

Answer:
```text
Open a draft PR to main (Recommended)
```

### Q011
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
PR #109: all six advisor workflows pass. Three other checks fail. Two also fail on main: the agent-roster check, which flags a gitignored dist path in orchestrate.md, and CodeQL alert #15, which was already open and only moved paths. The third is the bots race-coverage assertion: it hit the race in 18 and 15 of 50 rounds where it needs more than 25, while correctness checks passed and it passes locally. How should AC-005 treat these?
```

Options:
```text
Accept as pre-existing (Recommended)
Fix roster in this PR
Keep AC-005 Unmet
```

Answer:
```text
Fix roster in this PR
```

### Q012
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
AC-003 needs a fresh live session on each of six runtimes to show the advisor brief after the merge. How do you want to handle it?
```

Options:
```text
After merge, you run them (Recommended)
Accept the scripted check
Defer to follow-up
```

Answer:
```text
You run for cli pi, opencode and vibe and codex
```

### Q013
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:chat -->

Question:
```text
Whether Claude Code, Cursor and DSH get live sessions after the merge.
```

Options:
```text
(free-form chat reply)
```

Answer:
```text
Cursor we skip
```

### Q014
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
AC-003: Claude Code, OpenCode, Pi and Vibe (plus Codex) now show the renamed advisor's brief in live sessions, and Cursor is skipped. A dispatched DSH run never shows the brief because the required lineage patch marks it as a fan-out leaf, and the dispatch guard refuses a run without that patch. DSH's advisor hook does pass the earlier headless hook check. How should DSH count?
```

Options:
```text
Accept the hook check (Recommended)
You run DSH after merge
Skip DSH like Cursor
```

Answer:
```text
Accept the hook check (Recommended)
```

### Q015
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
How far should the merge sequence go: push, daemon stop with DB backup, merge PR #109, primary rebuild, phase 005 and the private files?
```

Options:
```text
Push only, I merge
Full sequence (Recommended)
Hold everything
```

Answer:
```text
Full sequence (Recommended)
```

### Q016
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
How should Barter get the rename, given the overlay engine cannot carry an overlay whose destination upstream moved?
```

Options:
```text
Teach the engine renames (Recommended)
Hand-rebase Barter once
Leave Barter on old pin
```

Answer:
```text
Teach the engine renames (Recommended)
```

### Q017
<!-- source: claude:76b1c47b-e35c-453b-a643-426e724fa7bd:AskUserQuestion -->

Question:
```text
Switch the gh CLI back to michelkerkmeester-barter?
```

Options:
```text
Switch back
Keep as is
```

Answer:
```text
Keep as is
```

<!-- /ANCHOR:operator-answers-verbatim -->
