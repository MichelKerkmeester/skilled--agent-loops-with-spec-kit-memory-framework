# Review Evidence: Phase 15: create-mode-rename

One Fable medium review read `git diff aa8a3bbb016..be2f1dea184` against the REQ rows, the build goal's D1 to D6, this child's D-rows and the child-write bar. The coordinator relayed the result: 0 P0, 0 P1 and 4 P2. The four P2 findings are fixed in the commit that follows `be2f1dea184`. Each fix row names the check that proves it. Fable medium re-read the fix commit `4533228097e` in a second round: 0 P0, 0 P1.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| be2f1dea184 | Whole-diff review of the rename, with 0 P0 and 0 P1 | The clean-rename check (V-005) prints nothing | yes | fable | medium | pass |
| 4533228097e | P2: `mode-registry.json` line 9 still read `Author uses template-scaffold` | `rg -n 'Author uses' .skilled/skills/system-skilled-bots/mode-registry.json` prints nothing | yes | fable | medium | fixed |
| 4533228097e | P2: six prose leftovers named the author workflow, verbs or step in `create.md`, `bots-create/README.md`, `bots-create/SKILL.md` and `bots-create-presentation.txt` | `rg -n -i 'author (workflow\|verbs\|step)' .skilled/skills/system-skilled-bots .skilled/commands/bots` prints nothing | yes | fable | medium | fixed |
| 4533228097e | P2: the playbook file name `hub-routing/author-new-bot.md` keeps the old word | None. Kept by decision and recorded in `implementation-summary.md` | n/a | fable | medium | kept by decision |
| 4533228097e | P2: the decision to keep the user phrase "author a bot" as a request phrase that routes to the create mode had no decisions row | None. The row is added to `implementation-summary.md` | n/a | fable | medium | recorded |
