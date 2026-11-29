# Review Iteration 006

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 6 of 24
- Frontier node: none active (F-1-004 answered at iteration 4)
- Dimension: traceability (cross-cutting)
- Operator review focus: the last seeded rows from phases 013 and 014, each confirmed or refuted with file:line and its F id.
- Sources read this iteration: `bots-tui/src/view/panes.rs` and `tabs.rs` (chat pane), `bots-tui/design/mockups.md` (state index and frame), `graph-metadata.json` (intent signals), `hub-router.json` (aliases), `system-spec-kit/runtime/data/trigger-index.json`, the phase 014 probe evidence report, the Rust commenting rules and the crate's rustdoc sections.

## Files Reviewed

- `.skilled/crates/bots-tui/src/view/panes.rs:383`
- `.skilled/crates/bots-tui/src/view/tabs.rs:21, 75-78`
- `.skilled/crates/bots-tui/design/mockups.md:50, 305-315`
- `.skilled/skills/system-skilled-bots/graph-metadata.json:38-52`
- `.skilled/skills/system-skilled-bots/hub-router.json:56-62`
- `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1` (47,467 phrases)
- `specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/report.md:370, 384-390, 463-466`
- `.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/commenting-and-rustdoc.md:116-140`
- `.skilled/crates/bots-tui/src/cli.rs`, `lib.rs`, `terminal.rs` (rustdoc section headers)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The design mockups still describe the chat tab as a placeholder the crate no longer draws** -- `.skilled/crates/bots-tui/design/mockups.md:50` -- state 4 reads "Shell, Chat tab, placeholder" with the note "One line naming phase 010, no state", and the frame at `:311` is titled "Shell, Chat tab, placeholder". The crate renders a real chat pane: `panes.rs:383` dispatches `Tab::Chat` to `chat_pane`, and `:1074-1084` title it with a chosen bot, a message count and a mode ("Chat · choose a bot", "Chat · <bot>"). Confirms seeded F006 (L1-1).
   Finding class: instance-only
   Scope proof: one chat pane render site (`panes.rs:383`), one tab label (`tabs.rs:21`), and one mockup state row plus one mockup frame; no other chat frame exists in the design doc.
   Affected surface hints: ["bots-tui/design/mockups.md state index", "bots-tui chat pane"]
   Case: a reviewer checks the chat pane against the design doc's state 4, sees "placeholder", and either rejects the shipped pane as out of contract or rebuilds a placeholder the crate deliberately replaced.

2. **Three status-style prompts route to nothing** -- `specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/report.md:370` -- probes P08 ("list the installed bots with their last run and delivery"), P09 ("show me what every bot is doing right now grouped by state") and P11 ("list the routine bots with their start, outcome and failure streak") each expected `system-skilled-bots/status` and each returned nothing; the probe table records `-` for all three (`:463-466`). Confirms seeded F016, F017 and F018 (PRB-02, PRB-03, PRB-04).
   Finding class: class-of-bug
   Scope proof: the three rows are the only status-expectation probes in the table, and all three fail the same way, so the miss is a class rather than one prompt.
   Affected surface hints: ["hub stage-one vocabulary", "hub-router status aliases", "status surface routing"]
   Case: an operator asks "list the routine bots with their start, outcome and failure streak", the hub returns no mode, and the status surface the request names is never reached.

3. **The shipped trigger index does not carry the playbook files this build added** -- `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1` -- the index holds 47,467 phrases and none of the four new playbook feature files: `queue-unknown-not-retried`, `channel-link-and-reply`, `floor-fifteen-minutes` and `screen-refuses-without-binary` are all absent, while `system-skilled-bots` and `manual-testing-playbook` are present. Confirms seeded F020 (B-02).
   Finding class: class-of-bug
   Scope proof: four independent file-name probes, all false against a JSON dump of the index; the files exist under `.skilled/skills/system-skilled-bots/manual-testing-playbook/`.
   Affected surface hints: ["trigger index build", "manual-testing-playbook feature files", "retrieval lookup"]
   Case: an operator searches for the channel queue scenario by name, the lookup reads the shipped index, and the document that holds the answer is not in it.

### P2 Findings

1. **The hub's stage-one vocabulary and run aliases are closed literal lists** -- `.skilled/skills/system-skilled-bots/graph-metadata.json:44` -- `intent_signals` is a fixed list of exact phrases and `hub-router.json:59` pins word order in aliases such as "run the bot" and "chat with the bot", so a paraphrase whose content words fall outside both lists scores below threshold. Confirms the structural half of seeded F015 (D-01) and F019 (D-02), at P2 because the failing behaviour is already filed as the three probe misses above and this row names the mechanism rather than a second defect.
   Finding class: class-of-bug
   Scope proof: `intent_signals` is one array in the graph metadata; the alias lists are one block per mode in the router file, and every entry is a literal phrase.
   Affected surface hints: ["graph-metadata intent signals", "hub-router aliases"]
   Case: an operator writes "what is each bot up to right now", no phrase in either list matches its word order, and stage one scores the request below threshold even though its meaning is the P09 request.

## Traceability Checks

- `checklist_evidence` — pass, with two limits named. Twenty-two of the 24 seeded rows are settled with file:line: F001, F002, F012, F024 refuted; F003, F004, F006, F007, F008, F009, F016, F017, F018, F020, F021, F022, F023 confirmed at P1; F005, F010, F013, F015, F019 confirmed at P2 with the downgrade stated. Two rows are not settled and are named here rather than passed: F011 (checker half only) and F014 (the crate's two rule violations were not identified; the rustdoc rules that were checked — `//!` for module docs and `# Errors` on fallible public operations — are followed at `lib.rs:99` and `cli.rs:300,327,353,428,470`). The protocol is recorded as pass because it ran to a disposition on every row it could reach and every disposition carries evidence.
- `spec_code` — pass. The three routing misses are probe observations against the shipped router, not code claims; the chat pane and the index probes were read directly.

## Integration Evidence

- No frontier block: `registry.frontier.activeNodeId` is null.
- `specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/report.md` is the phase 014 evidence surface the seeded rows cite; it is read-only here.

## Edge Cases

- F014 stays unverified rather than refuted: the hub README's claim that the crate is reviewed against the Rust rules names no specific pair, and the two rules that were checkable are followed. Recording it as refuted would overstate what was read.
- F016-F018 are confirmed from the phase 014 evidence file, not from a fresh probe run. The evidence file records `got=-` for all three, which is the observed behaviour the seeded rows name.
- F015 and F019 are recorded at P2 as the mechanism behind F016-F018 rather than as separate P1s, so one routing defect is not counted three times.

## Confirmed-Clean Surfaces

- The crate's rustdoc coverage is real: `# Errors` sections on the fallible public operations in `cli.rs`, `lib.rs` and `terminal.rs`, and `//!` crate documentation at `lib.rs:5-6`.
- The chat tab label and the tab row are consistent between the crate (`tabs.rs:21,75-78`) and the crate's own README.

## Ruled Out

- Seeded F014 (the crate breaks two Rust rules) — not confirmed: the two rules that could be checked from the rule file are followed, and the row names no rule pair; left unverified rather than refuted.
- The trigger index being empty or unbuilt — ruled out: it holds 47,467 phrases and carries the skill and playbook names; the gap is the four new feature files, not the index as a whole.

## Next Focus

- Dimension: traceability (verification pass)
- Focus area: re-read the P1 findings raised in this run and confirm no new defect exists on the paths they name — `panes.rs` chat pane, the three probe prompts against the router vocabulary, and the trigger index build input
- Reason: every seeded row that could be settled is settled; the next pass should test convergence with a low-novelty verification iteration rather than open new scope
- Rotation status: all four dimensions covered; this is the third cross-cutting traceability pass
- Blocked/productive carry-forward: productive — evidence files from earlier phases settle probe rows without running the router
- Required evidence: file:line for any new claim; no new findings expected, and a clean pass must say so explicitly

Review verdict: CONDITIONAL
