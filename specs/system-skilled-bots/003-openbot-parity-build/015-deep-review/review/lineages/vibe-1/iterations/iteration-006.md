# Review Iteration 006

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-006 (depth 1 of 3), dimension traceability
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus from the other side: verbs the code ships that no scenario names, which is the same doc-versus-code gap read in the direction the seeded rows filed it.

## Files Reviewed

- `.skilled/bin/bots.cjs:74`
- `.skilled/bin/bots.cjs:91`
- `.skilled/bin/bots.cjs:179`
- `.skilled/bin/bots.cjs:337-345`
- `.skilled/bin/bots.cjs:727`
- `.skilled/bin/bots.cjs:1268`
- `.skilled/bin/bots.cjs:2094-2095`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1-1063`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md:1-40`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/` (three scenario files)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **No scenario covers `bots schedule install --full-access`, the only way a definition's danger-full-access sandbox is honored** -- `.skilled/bin/bots.cjs:2094` -- The flag is parsed and gated at `bots.cjs:2094-2095` and documented in the help text at `bots.cjs:59`. The playbook's 1,063 lines contain no occurrence of `full-access`, and no scenario file under `manual-testing-playbook/` names it. This confirms seeded row F021 (B-07).
   Finding class: coverage-gap
   Scope proof: `bots.cjs` is named in frontier node F-1-006's scope and the playbook is the operator proof surface for the verbs that file ships.
   Affected surface hints: `bots schedule install --full-access`, `manual-testing-playbook.md` scenario index, seeded row F021
   Case: an operator installs a bot whose definition declares a danger-full-access sandbox, never passes the flag, and the run is refused for a posture the operator believes they configured. No scenario would have shown them the flag.
   ```json
   {
     "type": "coverage-gap",
     "claim": "bots schedule install --full-access is shipped and documented but no manual-testing scenario exercises it.",
     "evidenceRefs": [
       ".skilled/bin/bots.cjs:2094",
       ".skilled/bin/bots.cjs:59",
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1"
     ],
     "counterevidenceSought": "Searched the whole playbook for the flag string and for the word full-access, and listed the scenario folder for a schedule scenario that might cover it under another name. No hit.",
     "alternativeExplanation": "The flag could be covered by a unit test rather than a scenario. It is not a substitute: the playbook is the operator-facing proof surface the phase 013 scenarios were written against.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if a scenario is shown to pass the flag under a different spelling."
   }
   ```

2. **No scenario covers the `bots channel unlink` verb** -- `.skilled/bin/bots.cjs:91` -- The verb is in the help text (`bots.cjs:91`), dispatched at `bots.cjs:337-345` with two option refusals, and executed at `bots.cjs:1268`. The playbook contains no occurrence of `channel unlink`, and no scenario file names it. This confirms seeded row F022 (B-08).
   Finding class: coverage-gap
   Scope proof: `bots.cjs` is named in frontier node F-1-006's scope and the playbook is the operator proof surface for its verbs.
   Affected surface hints: `bots channel unlink`, `manual-testing-playbook.md` scenario index, seeded row F022
   Case: an operator unlinks a channel and the roster keeps the actor, so a later chat still answers as that actor. No scenario checks the roster after an unlink.
   ```json
   {
     "type": "coverage-gap",
     "claim": "bots channel unlink is shipped and documented but no manual-testing scenario exercises it.",
     "evidenceRefs": [
       ".skilled/bin/bots.cjs:91",
       ".skilled/bin/bots.cjs:337",
       ".skilled/bin/bots.cjs:1268",
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1"
     ],
     "counterevidenceSought": "Searched the playbook for the verb and for the word unlink, and read the channel scenario list. The channel scenarios cover link, roster, send, drain and listen, not unlink.",
     "alternativeExplanation": "Unlink could be treated as the inverse of link and left to the link scenario. The link scenario asserts the roster after a link, not after an unlink, so the inverse is unproven.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if a scenario is shown to assert the roster after an unlink."
   }
   ```

3. **No scenario covers `bots chat --conversation <name>`, the named-conversation capability the help text and the run reference both describe** -- `.skilled/bin/bots.cjs:74` -- The option is in the help text (`bots.cjs:74`), in the verb spec (`bots.cjs:179`), validated at `bots.cjs:727` and `bots.cjs:740`, and used to route the run at `bots.cjs:1216`. The playbook contains no occurrence of `--conversation`, and no scenario file names it. This confirms seeded row F023 (F-02).
   Finding class: coverage-gap
   Scope proof: `bots.cjs` is named in frontier node F-1-006's scope and the playbook is the operator proof surface for its verbs.
   Affected surface hints: `bots chat --conversation`, `manual-testing-playbook.md` scenario index, seeded row F023
   Case: an operator names a conversation, the name fails the safe-segment check, and the run exits as a usage refusal. No scenario shows the operator which names are accepted or that a named conversation is reused across runs.
   ```json
   {
     "type": "coverage-gap",
     "claim": "bots chat --conversation is shipped and documented but no manual-testing scenario exercises it.",
     "evidenceRefs": [
       ".skilled/bin/bots.cjs:74",
       ".skilled/bin/bots.cjs:179",
       ".skilled/bin/bots.cjs:727",
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1"
     ],
     "counterevidenceSought": "Searched the playbook for the option string and for the word conversation, and read the chat scenario list. The chat scenarios cover a plain chat, a transcript and a proposal, not a named conversation.",
     "alternativeExplanation": "The option could be covered by the conversation module's unit tests. Those test the file format, not the operator path that validates the name and routes the run.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if a scenario is shown to pass --conversation under a different spelling."
   }
   ```

4. **No scenario drives the terminal screen's display surface, so the four read verbs' payloads are never proven to render** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md:1` -- The playbook holds three screen scenarios: BOT-043 refuses a missing crate and binary, BOT-044 answers an inbox prompt with `y` and `n`, and BOT-045 asserts every bound key is drawn and the tab bar holds four tabs (`banner-and-overlay.md:1-40`). None of the three feeds a status row, an activity group, an inbox item or a routine into a pane and asserts it is drawn. This confirms seeded row F024 (F-03).
   Finding class: coverage-gap
   Scope proof: the terminal-screen scenario folder is the playbook surface for the `bots ui` verb, which frontier node F-1-006 scopes through `bots.cjs`.
   Affected surface hints: `bots ui`, `manual-testing-playbook/terminal-screen/`, `runtime/lib/contract.ts` payload contract, seeded row F024
   Case: `statusReport` renames a field the screen reads, the screen draws an empty pane, and every existing scenario still passes because none of them asserts a drawn row.
   ```json
   {
     "type": "coverage-gap",
     "claim": "The three terminal-screen scenarios prove refusal, key binding and the tab bar, but none proves a payload row is drawn.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md:1",
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/inbox-pane-answers.md:1",
       ".skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md:1",
       ".skilled/skills/system-skilled-bots/runtime/lib/contract.ts:1"
     ],
     "counterevidenceSought": "Read BOT-045 in full, because its title is the closest to a display assertion. It draws every key row and the tab bar into a test backend and asserts labels, not payload rows.",
     "alternativeExplanation": "The crate's own render tests could cover the panes. They assert the frame and the keys; the payload contract the four verbs share is what a display scenario would pin.",
     "finalSeverity": "P1",
     "confidence": "medium",
     "downgradeTrigger": "Downgrade to P2 if a crate test is shown to feed a status or activity payload into a pane and assert the drawn row."
   }
   ```

### P2 Findings

None new this iteration.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | The four seeded playbook rows checked against the verbs the CLI ships: F021, F022, F023 and F024 all confirmed, each by a verb that exists in `bots.cjs` and a playbook that never names it. |
| `checklist_evidence` | notApplicable | This iteration reviewed the scenario index against the CLI, not a phase checklist. |

## Integration Evidence

- `bots schedule install --full-access`: parsed and tty-gated at `bots.cjs:2094-2095`, documented at `bots.cjs:59`, absent from the playbook.
- `bots channel unlink`: help text `bots.cjs:91`, dispatch `bots.cjs:337-345`, execution `bots.cjs:1268`, absent from the playbook.
- `bots chat --conversation`: help text `bots.cjs:74`, verb spec `bots.cjs:179`, validation `bots.cjs:727` and `bots.cjs:740`, absent from the playbook.
- Terminal screen: three scenarios exist under `manual-testing-playbook/terminal-screen/`, none of which asserts a drawn payload row.

## Edge Cases

- The playbook's own index table (`manual-testing-playbook.md:1048-1050`) lists BOT-043, BOT-044 and BOT-045 as the whole terminal-screen group, so the gap is in the group's design rather than in a missing index row.
- F024 is filed at medium confidence rather than high: the crate's render tests do draw frames, and the distinction between "a frame is drawn" and "a payload row is drawn" is the one the finding rests on.

## Confirmed-Clean Surfaces

- Every scenario the playbook indexes resolves to a file that exists; no index row is a phantom entry.
- The three screen scenarios each name the requirement they prove and give one runnable bash block, so the group's shape is right even where its coverage is thin.

## Ruled Out

- "The playbook index is missing rows for scenarios that exist": ruled out. The index and the folder agree at 1,063 lines and three screen files.
- "`bots channel unlink` is an alias of `link` and needs no scenario": ruled out. It has its own dispatch branch and two option refusals (`bots.cjs:344-345`).

## Next Focus

- Dimension: maintainability
- Focus area: the two bound nodes' maintainability dimension — the module headers and section structure the SKILLED TypeScript checklist requires, checked on the modules both nodes scope
- Reason: both nodes have correctness, security and traceability covered; maintainability is the last canonical dimension and the seeded row F012 (headers) already showed the checklist is the right probe
- Rotation status: F-1-001 correctness, security, traceability covered; F-1-006 correctness, security, traceability covered; maintainability next for both
- Blocked/productive carry-forward: productive — searching for the verb string rather than the scenario title found all four gaps in one pass
- Required evidence: the checklist's header and section rules, and each scoped module's first twenty lines

Review verdict: CONDITIONAL
