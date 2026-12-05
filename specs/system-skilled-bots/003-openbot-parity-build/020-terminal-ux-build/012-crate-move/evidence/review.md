# Review of 020.012 crate move

The coordinator's Opus 5.5 medium review (Q127) read `316e2cb3fdc..a8f06f2e485` read-only on 2026-12-05 (`review-020-012-z2-r1.md` in the build state folder).

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| z2 r1: the move, `316e2cb3fdc` to `a8f06f2e485` | PASS, P0 0, P1 0, P2 6 | opus | medium | pass |
| P2-1: the old `target/` at `.skilled/crates/bots-tui/` shows as untracked once `.gitignore` names only the new place | Removed in the integration worktree on 2026-12-05 with the operator's yes. Each other checkout removes `.skilled/crates/` after it merges, as Known Limitations says | opus | medium | pass |
| P2-2: the summary said criterion 6 was not yet amended | `2a9388c5ad0` amended it, and the summary now says so | opus | medium | pass |
| P2-3: the 020 spec's live rules named the old crate path | The two rules now name the new path, and the Files tables note that rows before 020.012 name the old place as history | opus | medium | pass |
| P2-4: `package_skill.py` skips every name under a crate root, so a misnamed doc inside the crate goes unflagged | Recorded as a known limit. Nothing is hidden today | opus | medium | deferred |
| P2-5: `9f18a27505c`'s message describes rewrites it does not hold | Recorded. Commits are not amended | opus | medium | deferred |
| P2-6: `.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json:3912-3913` maps `crates/` to `.skilled/crates/`, which no longer exists | Outside this unit's files. Left for the sk-doc owner | opus | medium | deferred |
