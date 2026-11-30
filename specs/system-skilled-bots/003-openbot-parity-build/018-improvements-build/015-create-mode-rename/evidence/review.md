# Review Evidence: Phase 15: create-mode-rename

One Fable medium review read `git diff aa8a3bbb016..be2f1dea184` against the REQ rows, the build goal's D1 to D6, this child's D-rows and the child-write bar. The coordinator relayed the result: 0 P0, 0 P1 and 4 P2. The four P2 findings are fixed in the commit that follows `be2f1dea184`. Each fix row names the check that proves it. Fable medium re-read the fix commit `4533228097e` in a second round: 0 P0, 0 P1.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| be2f1dea184 | Whole-diff review of the rename, with 0 P0 and 0 P1 | The clean-rename check (V-005) prints nothing | yes | fable | medium | pass |
| 4533228097e | P2: `mode-registry.json` line 9 still read `Author uses template-scaffold` | `rg -n 'Author uses' .skilled/skills/system-skilled-bots/mode-registry.json` prints nothing | yes | fable | medium | fixed |
| 4533228097e | P2: six prose leftovers named the author workflow, verbs or step in `create.md`, `bots-create/README.md`, `bots-create/SKILL.md` and `bots-create-presentation.txt` | `rg -n -i 'author (workflow\|verbs\|step)' .skilled/skills/system-skilled-bots .skilled/commands/bots` prints nothing | yes | fable | medium | fixed |
| 4533228097e | P2: the playbook file name `hub-routing/author-new-bot.md` keeps the old word | None. Kept by decision and recorded in `implementation-summary.md` | n/a | fable | medium | kept by decision |
| 4533228097e | P2: the decision to keep the user phrase "author a bot" as a request phrase that routes to the create mode had no decisions row | None. The row is added to `implementation-summary.md` | n/a | fable | medium | recorded |

## Pass 2

One Fable medium review read the pass 2 diff `git diff 8081b58630f..c8c8e241073`. The coordinator relayed the result: 0 P0, 1 P1 and 1 P2, verdict `revise`. Each finding is fixed in its own commit, and each fix row names the check that proves it. Fable medium re-read the two fix commits in a second round, confirmed both and found one more P1, fixed in `a7d70d6c04d`. A third round re-read that commit: 0 findings, verdict `pass`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| c8c8e241073 | Whole-diff review of pass 2, with 0 P0, 1 P1 and 1 P2 | V-014 and V-019 print nothing | yes | fable | medium | revise |
| 2b656d78758 | P1: `assets/architecture-map.html` still read `/BOTS:AUTHOR` at line 1014 and "status, author, schedule, run" at line 1091 | Goal criterion 1, whose first `rg` now takes `-i`, lists the map on `8081b58630f` and prints nothing on the fix | yes | fable | medium | fixed |
| 18c9964c540 | P2: the 018 `spec.md` file-map row at line 89 described only the first rename beside the `skilled-bot-creation/` path | `sed -n 89p specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md \| rg -c 'then the packet and mode id to'` prints `1` | yes | fable | medium | fixed |
| a7d70d6c04d | P1 from the second round: `skilled-bot-execution/SKILL.md` line 70 still read "Author owns that." | Goal criterion 1, whose third `rg` now also matches `\bAuthor owns\b`, lists the line on `9480897ecfc` and prints nothing on the fix | yes | fable | medium | fixed |
| a7d70d6c04d | Third-round re-read of the fix, with 0 findings | Criterion 1, V-014 and V-019 print nothing | yes | fable | medium | pass |
