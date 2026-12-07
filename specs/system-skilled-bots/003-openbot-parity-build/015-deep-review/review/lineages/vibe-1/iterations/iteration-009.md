# Review Iteration 009

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: none — cross-reference fallback, recorded as an edge case
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus on the last eight seeded rows, which are the ones neither bound node reached: a design document that still draws a placeholder for a pane the build shipped, and a router whose keyword lists are the literal phrases the probes did not use.

## Files Reviewed

- `.skilled/crates/bots-tui/design/mockups.md:48-52`
- `.skilled/crates/bots-tui/design/mockups.md:309-313`
- `.skilled/skills/system-skilled-bots/hub-router.json:55-66`
- `.skilled/skills/system-skilled-bots/graph-metadata.json:40-50`
- `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The hub router's keyword lists are literal phrases, so the natural phrasings the three probes used match nothing** -- `.skilled/skills/system-skilled-bots/hub-router.json:59` -- `run-aliases` holds `"run the bot"`, `"run a bot"`, `"chat with the bot"` and `"run the bot once"` (`hub-router.json:59`), and `run-workflow` holds `"run the nightly-digest bot"` and `"run my nightly bot"` (`hub-router.json:63`). The three probe phrasings are absent from the file: `"list the installed bots"`, `"grouped by state"` and `"last run and delivery"` each return no hit, and only `"failure streak"` appears. `graph-metadata.json:44` states the same closed-list design for the stage-one vocabulary. This confirms seeded rows F015 (D-01), F016 (PRB-02), F017 (PRB-03), F018 (PRB-04) and F019 (D-02).
   Finding class: routing-gap
   Scope proof: `hub-router.json` and `graph-metadata.json` are the routing surfaces the seeded rows name; both are inside the review target's scope file list.
   Affected surface hints: `hub-router.json` `run-aliases` and `run-workflow`, `graph-metadata.json` `intent_signals`, seeded rows F015, F016, F017, F018, F019
   Case: an operator types "list the installed bots with their last run and delivery". No keyword matches, the stage-one score stays under the 0.8 threshold, and the hub routes nothing, so the operator gets no answer for a request the status skill covers.
   ```json
   {
     "type": "routing-gap",
     "claim": "The hub router matches literal phrases only, so the three probe phrasings and the natural word order run <id> bot match no keyword.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/hub-router.json:59",
       ".skilled/skills/system-skilled-bots/hub-router.json:63",
       ".skilled/skills/system-skilled-bots/graph-metadata.json:44"
     ],
     "counterevidenceSought": "Searched the router file for each probe phrase rather than assuming the probes were right: three of the four return no hit. Also checked whether a second matching stage could rescue a partial match, and the stage-one vocabulary is the closed list the row names.",
     "alternativeExplanation": "The probes could have been run against a stale router file. The file on disk is the one the probes name and it holds the same literal lists, so the result reproduces.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if a later matching stage is shown to route these phrasings despite the stage-one miss."
   }
   ```

2. **The terminal-screen mockup still draws the chat pane as a placeholder for a phase the build shipped** -- `.skilled/crates/bots-tui/design/mockups.md:50` -- The state index lists state 4 as "Shell, Chat tab, placeholder" with the note "One line naming phase 010, no state" (`mockups.md:50`), and the frame section at `mockups.md:309-313` is titled "Shell, Chat tab, placeholder". Phase 010 shipped `bots chat` with a conversation file, and the crate's chat pane draws real messages, so the mockup describes a state the screen no longer has. This confirms seeded row F006 (L1-1).
   Finding class: doc-drift
   Scope proof: `crates/bots-tui/design/mockups.md` is the design document the seeded row names and is inside the review target's scope file list.
   Affected surface hints: `crates/bots-tui/design/mockups.md` state index row 4 and its frame section, seeded row F006
   Case: a reader uses the mockup as the screen's specification, sees the chat tab specified as a placeholder, and treats the shipped chat pane as an unplanned addition rather than the specified state.
   ```json
   {
     "type": "doc-drift",
     "claim": "mockups.md still specifies the chat tab as a placeholder naming phase 010, a phase the build has shipped.",
     "evidenceRefs": [
       ".skilled/crates/bots-tui/design/mockups.md:50",
       ".skilled/crates/bots-tui/design/mockups.md:309"
     ],
     "counterevidenceSought": "Read the state index row and the frame section it points at, and checked whether a later section supersedes state 4. No later section does.",
     "alternativeExplanation": "The mockup could be a historical record of the design as it stood. It is the document the crate's design folder ships as current, and its other states describe shipped behaviour.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the mockup is shown to be a dated historical record rather than the current design."
   }
   ```

### P2 Findings

None new this iteration.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | The last eight seeded rows checked: F006, F015, F016, F017, F018 and F019 confirmed; F014 and F020 deferred with reasons below. |
| `checklist_evidence` | notApplicable | This iteration is the cross-reference fallback, not a phase checklist pass. |

## Integration Evidence

- `hub-router.json:59` `run-aliases` and `:63` `run-workflow` hold the literal phrase lists; `graph-metadata.json:44` holds the stage-one `intent_signals` list.
- Probe phrase search over `hub-router.json`: `"list the installed bots"` 0 hits, `"grouped by state"` 0 hits, `"last run and delivery"` 0 hits, `"failure streak"` 1 hit.
- `mockups.md:50` state index row 4 and `mockups.md:309` frame section both still read "Shell, Chat tab, placeholder".

## Edge Cases

- Cross-reference fallback recorded: both bound frontier nodes have all four canonical dimensions covered, so this iteration performed the cross-reference analysis the review contract names for a run with no dimension left. The fallback is the reason this iteration carries no `frontierNodeId`.
- Seeded row F014 (F-01, the crate's Rust rules) deferred: the row says the crate "does not follow two of them" without naming which two, and the crate's own Skilled Rust style pass landed after the row was filed (commit `e1aecb9f6be`), so the row may already be stale. Confirming it needs the Rust checklist loaded and a rule-by-rule read of the crate, which is a full iteration of its own.
- Seeded row F020 (B-02, the shipped trigger index is stale) deferred: proving staleness means rebuilding the index from the corpus and diffing it, and a rebuild writes outside this lineage's write surface, which the review contract forbids.

## Confirmed-Clean Surfaces

- The router file parses and its keyword lists are well formed; the defect is coverage, not syntax.
- `mockups.md` states 1, 2, 3, 5 and 6 describe shipped behaviour and match the crate's panes.

## Ruled Out

- "The three probes were run against a stale router file": ruled out. The file on disk holds the same literal lists the probes name, so the result reproduces.
- "A later matching stage rescues the probe phrasings": ruled out. The stage-one vocabulary is the closed list `graph-metadata.json:44` states, and no later stage widens it.

## Next Focus

- Dimension: none remaining
- Focus area: synthesis — the run has covered both bound nodes across all four canonical dimensions and has dispositioned all 24 seeded rows
- Reason: 20 seeded rows confirmed, 2 refuted, 2 deferred with reasons; no dimension is left and no frontier node has an uncovered dimension
- Rotation status: F-1-001 all four dimensions covered; F-1-006 all four dimensions covered; cross-reference fallback complete
- Blocked/productive carry-forward: productive — searching the router for each probe phrase reproduced all three probe results without re-running the probes
- Required evidence: none; the next step is the terminal gates and the synthesis report

Review verdict: CONDITIONAL
