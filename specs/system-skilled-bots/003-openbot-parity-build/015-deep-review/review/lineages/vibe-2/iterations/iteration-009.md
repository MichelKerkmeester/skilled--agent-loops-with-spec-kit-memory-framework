# Review Iteration 009

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: cross-reference fallback. All four dimensions are complete on both frontier nodes, so this iteration works the remaining seeded rows.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the coverage half: four capabilities the build added are documented on three surfaces each and exercised by no scenario, and the hub's routing vocabulary is a closed list that the new skill docs' own trigger phrases fall outside.
- Sources read: `.skilled/skills/system-skilled-bots/manual-testing-playbook/**`, `.skilled/skills/system-skilled-bots/hub-router.json`, `.skilled/skills/system-skilled-bots/graph-metadata.json`, `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `.skilled/crates/bots-tui/README.md`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/` (59 scenario files, grepped for `--full-access`, `channel unlink`, `--conversation`, `--ascii`, `NO_COLOR`, `ui-contract-mismatch`, `ui-not-built`)
- `.skilled/skills/system-skilled-bots/hub-router.json:1-120`
- `.skilled/skills/system-skilled-bots/graph-metadata.json:30-60`
- `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`
- `.skilled/crates/bots-tui/README.md:1-12`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **Four capabilities the build added have no operator scenario** -- `.skilled/skills/system-skilled-bots/manual-testing-playbook/` -- The playbook holds 59 scenario files and none of them exercises four capabilities this build added. `--full-access` appears in no file, so the only way a definition's full access is granted has no proof. `channel unlink` appears in no file, so the verb that removes a chat link has no proof. `--conversation` appears in no file, so the named-conversation capability, its `bots: --conversation takes a safe name` refusal and its sharing rule have no proof. `--ascii`, `NO_COLOR` and `ui-contract-mismatch` appear in no file, so the screen's ASCII fallback, its mono palette and the refusal that protects it from a stale binary have no proof; only `ui-not-built` is covered, in two files. Each of the four is documented on at least one shipped surface, so the gap is proof rather than documentation. Confirms seeded `F021`, `F022`, `F023` and `F024`.
   Finding class: traceability
   Scope proof: the playbook and the four capability surfaces are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/manual-testing-playbook/`, `.skilled/bin/bots.cjs`, `.skilled/crates/bots-tui/README.md`
   Case: an operator wants to prove that `bots chat --conversation shared` lets two bots share one conversation file, or that an unsafe name is refused. The playbook has no scenario for the flag, so the capability ships with no operator proof and a regression in it is caught by no scenario.
   ```json
   {"type":"traceability","claim":"None of the 59 playbook scenarios exercises --full-access, channel unlink, --conversation, --ascii, NO_COLOR or ui-contract-mismatch, while each capability is documented on a shipped surface.","evidenceRefs":["manual-testing-playbook/ (59 files, grepped)","manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md:64",".skilled/crates/bots-tui/README.md:105-112"],"counterevidenceSought":"Grepped the whole playbook for each token rather than reading the index, and checked the three terminal-screen scenarios by name for a display-surface case. The only ui refusal covered is ui-not-built, in two files.","alternativeExplanation":"The four may be judged too small to need a scenario. That explains a choice but not the pattern: every other new verb in this build has one, and the contract-mismatch refusal is the one that protects the screen from a stale binary, which is the failure a scenario exists to catch.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if the phase records a decision that these four capabilities are covered by unit tests rather than by an operator scenario, so the gap is a recorded choice."}
   ```

### P2 Findings

1. **The hub pins the literal word order `run the bot <id>`** -- `.skilled/skills/system-skilled-bots/hub-router.json:59` -- The router's aliases carry `run the bot`, `run the bot once` and `chat with the bot` as literal phrases, so the equally natural `run <id> bot` order matches none of them. A bot id is lowercase letters, digits and hyphens by the author mode's own contract, so `release-notes` is a valid id and `run the release-notes bot once now` has no alias to match. Confirms seeded `F019` (source `D-02`).
   Finding class: maintainability
   Scope proof: `hub-router.json` is in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/hub-router.json`
   Case: an operator types `run the release-notes bot once now` instead of `run the bot release-notes once now`; the alias does not match and the request routes by content words instead of by the verb the operator used.

2. **The shipped trigger index does not carry the crate's `bots-ui` trigger phrase** -- `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1` -- The index is 4.6 MB and contains `terminal-screen` and `conversation`, but not `bots-ui`, while `.skilled/crates/bots-tui/README.md:4-7` declares `bots-ui terminal screen`, `bots ui build and run` and `terminal screen keys and glyphs` as its trigger phrases. A request phrased with `bots-ui` therefore has no index entry to hit. Confirms seeded `F020` (source `B-02`) in part: the index is not wholly stale, since two of the three related terms are present.
   Finding class: maintainability
   Scope proof: the index and the crate README are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, `.skilled/crates/bots-tui/README.md`
   Case: an operator asks `how do I build bots-ui`; the index holds no `bots-ui` entry, so the lookup misses the crate README that answers it.

3. **The hub's stage-one vocabulary is a closed list of exact phrases** -- `.skilled/skills/system-skilled-bots/graph-metadata.json:44` -- `intent_signals` is a fixed list (`system-skilled-bots`, `headless bot`, `headless bots`, `file-defined bot`, `author a bot`, `write a bot`, and the rest), so a content word outside it dilutes the score below the confidence threshold and the request routes nowhere. Confirms seeded `F015` (source `D-01`) and explains the three probe misses seeded as `F016`, `F017` and `F018`: probe P08 `list the installed bots with their last run and delivery` returned nothing, P09 `show me what every bot is doing right now grouped by state` returned nothing, and P11 `list the routine bots with their start, outcome and failure streak` returned nothing, each because a word outside the list diluted the score.
   Finding class: maintainability
   Scope proof: `graph-metadata.json` is in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/graph-metadata.json`
   Case: an operator asks `show me what every bot is doing right now grouped by state`; `show` and `grouped` are outside the list, the score falls below the threshold, and the request routes nowhere even though `what every bot is doing` alone routes.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `manual-testing-playbook/` against `bots.cjs` and `crates/bots-tui/README.md` | Each of the four uncovered capabilities is documented on a shipped surface, so the gap is operator proof rather than documentation. |
| `checklist_evidence` | pass | `review/seeded-findings.json` all 24 rows | All 24 seeded rows are now reached: F001 to F024. F001/F002, F003/F004, F005/F010 and F007/F008 are duplicate pairs and are filed once each. |

## Integration Evidence

- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/` holds three scenarios: `banner-and-overlay.md`, `inbox-pane-answers.md` and `screen-refuses-without-binary.md`. The third covers `ui-not-built`; none covers `ui-contract-mismatch`, `--ascii` or `NO_COLOR`.
- `.skilled/crates/bots-tui/README.md:4-7` declares the three trigger phrases the shipped index does not carry under `bots-ui`.

## Edge Cases

- `F020` is confirmed in part rather than whole: the index carries `terminal-screen` and `conversation`, so it is not wholly stale, and the finding states the one term that is missing rather than repeating the row's broader claim.
- `F016`, `F017` and `F018` are probe results rather than code defects, and each is a symptom of the closed vocabulary filed as `F015`. They are recorded as confirmed through that finding rather than filed as three separate P2s, so the registry does not carry one cause four times.
- `F021` to `F024` are four rows describing one class of gap, so they are filed as one P1 that names all four rather than as four findings.

## Confirmed-Clean Surfaces

- The playbook's 59 scenarios do cover the verbs the earlier phases added: `ui-not-built` in two files, and the `conversations/` folder holds the chat scenarios the phase 010 work added.
- `hub-router.json` carries the `run the bot` and `chat with the bot` aliases the run command's argument hint documents, so the aliases are not missing; the gap is the word order they pin.

## Ruled Out

- **The playbook has no terminal-screen scenario at all.** Ruled out: `terminal-screen/` holds three, covering the key table, the inbox answer and the two missing-binary refusals.
- **The trigger index is wholly stale.** Ruled out: it carries `terminal-screen` and `conversation`; only `bots-ui` is absent.
- **The hub router has no run alias.** Ruled out: `hub-router.json` carries `run the bot`, `run the bot once` and `chat with the bot`.

## Next Focus

- Dimension: cross-reference fallback complete
- Frontier node: none; both nodes are complete on all four dimensions and all 24 seeded rows are reached
- Focus area: none remaining; the loop is ready for the stop gate
- Reason: `checklist_evidence` is now pass, which was the one unfinished core protocol the stop gate named.
- Rotation status: all dimensions complete on both nodes; all seeded rows reached.
- Blocked/productive carry-forward: productive — grepping the playbook for each capability token settled four rows in one call.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
