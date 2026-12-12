Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. Edit only the two files named below.

Context: loop.cjs now allows `after` edges on every shape, so a list with an after edge is valid. The refused case in this scenario becomes a list with a `repeat:` line, which the runner refuses with the error `list shape does not allow a repeat line`.

File 1: .skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/check-contract-shape.md
(a) In the bash block, change INVALID="$TEMP_ROOT/list-with-edge" to INVALID="$TEMP_ROOT/list-with-repeat".
(b) In the heredoc that writes "$INVALID/loop.md", change the repair row's after cell from `inspect` to empty (so the row reads `| repair | | local agent | yes | each selected fix has a diff | git diff --check |`), and add the line `repeat: inspect, repair over source files` directly before that heredoc's closing EOF line.
(c) Everywhere in the prose of this file (frontmatter description, overview, realistic user request, exact prompt, expected behavior, expected signals table, pass/fail criteria, failure triage), replace the idea "list contract with an after edge" / "reject dependency edges" / "after-edge error" / "list dependencies" with the repeat-line version: a list contract with a repeat line is refused, the error is `list shape does not allow a repeat line`. Replace the quoted error `list shape does not allow after edges` with `list shape does not allow a repeat line`.

File 2: .skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md
Line 159 (the LM-001 row): change "a list contract with an after edge is refused" to "a list contract with a repeat line is refused".

Change nothing else. Then run the bash block of File 1 by extracting it and running it with bash; it must print valid_exit=0 and invalid_exit=1 and exit 0. Print that output.
