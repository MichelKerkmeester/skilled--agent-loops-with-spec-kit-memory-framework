# Rules for one playbook doc update

You update exactly ONE file of the bots skill's manual testing playbook so it matches the screen described in `facts.md` and `frames.md` in this folder. Read both first, then read your file whole.

- Edit only the file your brief names. Touch nothing else, run no git command that writes, never commit.
- Do not run the scenario, do not build, do not start bots-ui. You are fixing text.
- Change only what the new screen contradicts: quoted strings the screen no longer draws (old footer lines with `·` between key pairs, the second footer line, `● 1 needs you · Alt+2 → inbox` on the status row, `Activity read <age>`, `▌`, `┬`, `━`, `=` underline, `[ ] cycle`, `jk select`, `PgUp/PgDn page`, a caption on the body's first row, "five bands", "raised" surfaces, rule row under the tab bar, body row counts that assumed five chrome rows), and the claims built on them. Name the status bar's labels individually (for example "the status bar names `Enter answer` first") rather than quoting a whole bar line, unless the frame in `frames.md` shows the exact line at that size.
- A scenario's bash blocks that grep a string the screen no longer draws must grep a string it does draw (for example a pane title such as `pb-chat · 2 messages`, which is still drawn, on the pane's top rule). Keep every grep that still matches.
- Keep the document's structure, headings, frontmatter keys, scenario id, turn numbering and voice. Keep `version:` as is unless a `version` line exists in the frontmatter, then bump its last number by one.
- Never write an em dash (U+2014) or an en dash used as a dash. Use commas, colons or full stops.
- Write plain prose. No new sections.
- When a claim cannot be settled from `facts.md` and `frames.md`, leave it and list it in your report.

Finish with a short report: what you changed, turn by turn, and anything you left unsettled.
