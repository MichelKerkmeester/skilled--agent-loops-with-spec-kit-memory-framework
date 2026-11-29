# Operator friction from the research

The guides explain today's behavior at these places and document no proposed feature.

| ID | Friction an operator meets today | Guide and section that should explain it |
|----|----------------------------------|-------------------------------------------|
| IO-02 | An actor removed from the roster keeps starting runs from a linked chat. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-01 | The approval overlay cuts a long question and long options to one line, so an item can be approved unread. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-04 | A routine floor violation reads as `checker-failed` rather than naming the invariant `routine-floor-15-minutes`. | `USER-GUIDE.md` WRITE A BOT |
| IO-05 | The skilled tree has to be passed on every call, and the skilled-tree and runner refusals name neither the path tried nor the fix. | `INSTALL-GUIDE.md` CONFIGURATION |
| IO-06 | The chat tab draws an in-flight send under the other conversation, selects the picker by row index, never places the composer cursor and has no picker window. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-03 | Delivery sends a failure message on every failed run instead of one on the first failure after a success. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-13 | `channel listen` runs one transport until it is stopped, nothing restarts it and no verb shows listener health. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-14 | A stored answer holds its text, its instant, who gave it and its scope but no surface, so a chat answer and a terminal answer look the same. | `USER-GUIDE.md` RUN AND ANSWER |
| IO-11 | The routines payload carries no time, and the routine state records no last run and no missed fire. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-15 | `status` shows each bot's last run and `activity` shows a grouping, so a run history is read from the state root by hand. | `USER-GUIDE.md` TROUBLESHOOTING |
| IO-12 | The palette lists key rows and runs nothing, and the screen's one write is the answer to a needs-you item. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-16 | A timed-out answer draws no command to re-run it, a payload without its envelope key reads as an empty list, the first poll draws another checkout's rows and a read cancelled at quit is classed as a timeout. | `USER-GUIDE.md` THE TERMINAL APP |
| WF-11 | A request for a paused or held bot is quarantined and not replayed, and `status` has no quarantine read. | `USER-GUIDE.md` LOOPS AND WORKFLOWS |
| IO-17 | `bots routines` writes a note for a damaged state file and still prints the row from an empty state, and an empty result prints only `bots: no routines`. | `USER-GUIDE.md` TROUBLESHOOTING |
| IO-20 | An approval typed or pressed in a group conversation is answered with reply M16 and never recorded. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-08 | The `bots routines` text row prints the first start, `does`, `until`, the switch and the streak but leaves out `what`. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-09 | Each CLI empty state prints one line such as `bots: no routines` and teaches nothing. | `USER-GUIDE.md` QUICK START |
| IO-10 | `channel list` reads the approval index and prints only its non-approver lines, so a chat's held prompts are not counted. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-18 | The schedule verb is install and uninstall only, so the phrase, the zone and the next fire times cannot be seen before install. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-19 | Each chat message is one run and its reply is the next line, so a typed line gets no receipt until the run finishes. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-22 | A memory entry's `source` is a free string rather than a run id, so a stored fact does not trace back to its run. | `USER-GUIDE.md` MEMORY SKILLS AND SECRETS |
| IO-21 | The fatigue threshold is the constant 10, and the fatigue question does not name the dominant failure. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-23 | The run record keeps the dispatch instant and no end time, and `elapsedMinutes` is its only duration, so the status row shows no duration. | `USER-GUIDE.md` TROUBLESHOOTING |
| WF-14 | The run record's request block holds the request id and no event id, so a run does not name the event that started it. | `USER-GUIDE.md` LOOPS AND WORKFLOWS |
| IO-28 | The WhatsApp send path checks declared capabilities and no customer service window, so a send outside 24 hours fails with no named reason. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-26 | A failing `--json` call writes no structured error object with its reason and its failure class. | `USER-GUIDE.md` TROUBLESHOOTING |
| IO-29 | An approved skill proposal leaves a stub the operator must rewrite, and approving it ends in a manual file move. | `USER-GUIDE.md` MEMORY SKILLS AND SECRETS |
| IO-27 | No transport declares an edit, so a prompt answered from another surface is explained only by a later reply. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-25 | `Enter` is bound to the inbox tab only, and list rows offer select, page and open with no filter, refresh or help view. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-31 | Answers carry `once` or `deny` only, and `--scope always` is refused `grant-scope-unsupported`. | `USER-GUIDE.md` RUN AND ANSWER |
| IO-32 | Parts of the frame hide between the size floor and the mockup size, `--ascii` still draws non-ASCII marks and the README lists two of five flags. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-33 | `bots chat` takes a conversation name and offers no list, so the name has to be remembered. | `USER-GUIDE.md` RUN AND ANSWER |
| IO-34 | The `status --unregister` confirmation line names the identity and prints no count of the rows it hid. | `USER-GUIDE.md` TROUBLESHOOTING |
| IO-07 | Both `bots ui` refusals print the cargo build command and exit 4, and neither names the CLI reads that show the same data. | `USER-GUIDE.md` THE TERMINAL APP |
| IO-35 | The text output prints one `notApprover` line per actor with its count, and the JSON document holds only the channel rows. | `USER-GUIDE.md` MESSAGING CLIENTS |
| IO-37 | A routine with more than one start is refused. | `USER-GUIDE.md` SCHEDULE AND STOP |
| IO-38 | The Slack capability row declares text and buttons and no thread, so one run's messages are not threaded. | `USER-GUIDE.md` MESSAGING CLIENTS |
