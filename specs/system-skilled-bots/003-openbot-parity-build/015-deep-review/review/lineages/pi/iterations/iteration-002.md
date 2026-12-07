# Iteration 2 - Frontier node F-1-008: correctness

## Dispatcher

- Mode: review, fan-out lineage `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Frontier node: F-1-008, depth 1, scope the skill docs, the mode references, the feature catalog, the bot template and the manual testing playbook
- Dimension this iteration: correctness (docs name only what the built code has)
- Operator review focus: every seeded row this iteration reached was confirmed or refuted in place and cited by its F id rather than re-derived; each doc claim was checked against the code that must back it, and each playbook gap against the verb the code actually ships. Addressed by checking the module inventory against `ls`, the `delivery.ts` and `runner.ts` rows against their modules, the mockup state index against the crate's tab bar, and four playbook gaps against the CLI's option table.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:13-107` (overview, FILES table, packages)
- `.skilled/skills/system-skilled-bots/bots-schedule/SKILL.md:50,60`
- `.skilled/crates/bots-tui/design/mockups.md:48-52,309-313`
- `.skilled/crates/bots-tui/src/view/tabs.rs:21,75-85`
- Playbook corpus `.skilled/skills/system-skilled-bots/manual-testing-playbook/` (grep sweep over all scenarios)
- Context read for traceability: `.skilled/bin/bots.cjs:76-91,179,727,1268-1269`, `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:49-55`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1-20`, `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:21-60`

## Findings - New

### P0 Findings

None.

### P1 Findings

None. Every finding this iteration is a documentation or coverage gap, which the severity table rates P2; the ten seeded rows reached here were filed at P1 by phase 014 and are recorded below at their calibrated P2 with the seeded severity kept visible.

### P2 Findings

1. **F003 and F007 confirmed: the module inventory's opening count is stale by 18 modules** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:15 -- The overview says the folder holds "32 flat modules, one concern per file". The folder holds 50 modules (51 `.ts` files including `better-sqlite3.d.ts`), so the count is stale by 18. Seeded rows F003 and F007 both name this line; they are one finding.
   Finding class: documentation
   Scope proof: `ls .skilled/skills/system-skilled-bots/runtime/lib/*.ts` lists 51 files, 50 of them modules and one the ambient declaration; the claim is `README.md:15`.
   Affected surface hints: the folder's own map, any reader who sizes the module surface from the overview
   Case: a reader opening the README to learn the surface reads 32 modules and then scrolls a 49-row table under it, with no way to tell which number is current.
   Seeded: F003 (P1, ownSeverity P2), F007 (P1, ownSeverity P2). Confirmed, calibrated P2.

2. **F004 and F008 confirmed: the FILES table lists 48 of the 50 modules** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:45 -- The table's contract is the per-module inventory (header `File | Group | Responsibility`, `README.md:47`), and `apps.ts` and `contract.ts` have no row, so two shipped modules are unreachable from the folder's own map. Seeded rows F004 and F008 both name this table; the table holds 49 rows and one of those is not a module, see the next finding.
   Finding class: documentation
   Scope proof: 50 modules on disk; 49 rows of which `better-sqlite3.d.ts` is one; the two modules with no row are `apps.ts` (`readUtcServernames`-class app resolution, which the table's own group list has no entry for) and `contract.ts`.
   Affected surface hints: the folder map, the two modules' discoverability from the README
   Case: a reader looking for the module that resolves a bot's declared apps scans the FILES table, finds no `apps.ts` row, and concludes the capability lives elsewhere.
   Seeded: F004 (P1, ownSeverity P1), F008 (P1, ownSeverity P2). Confirmed, calibrated P2.

3. **The module inventory's 49th row is the ambient declaration, so the table reads one module fuller than it is** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:97 -- The FILES table carries a row for `better-sqlite3.d.ts` under group "Status index". A declaration file has no runtime behaviour and no concern of its own, so counting it as a row of a module inventory hides the shortfall F004 and F008 describe: the table holds 49 rows over 50 modules, and a reader counting rows concludes exactly one module is missing when two are.
   Finding class: documentation
   Scope proof: the row is `README.md:97`; the file is `runtime/lib/better-sqlite3.d.ts`; the module count and the two missing rows are the previous finding's evidence.
   Affected surface hints: the FILES table, any row-count reconciliation against `ls`
   Case: a reviewer reconciles `ls | wc -l` (51) against the table (49 data rows) and has to guess whether the two-file gap is the declaration plus one module, or two modules.
   Fix recommendation: move the declaration note out of the table into the packages paragraph at `README.md:107`, which already names `better-sqlite3`.
   Refines: F008.

4. **F005 and F010 confirmed: the `delivery.ts` row states a single channel the module does not have** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:74 -- The row says "The one channel is `desktop`, sent through `osascript`." The module declares five channels, `DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp']`, and separates the four chat channels into `CHAT_CHANNELS` whose notice is queued rather than sent (`delivery.ts:49-55`). The README still describes the pre-011 shape. Seeded rows F005 and F010 name the same line; they are one finding.
   Finding class: documentation
   Scope proof: claim at `README.md:74`; the five-channel declaration at `delivery.ts:49` and the chat split at `:55`.
   Affected surface hints: delivery reference, operator expectations about which channels a run can reach
   Case: an operator reading the table concludes delivery is desktop-only and does not configure a chat channel target that the code would accept.
   Seeded: F005 (P1, ownSeverity P1), F010 (P1, ownSeverity P2). Confirmed, calibrated P2.

5. **F009 confirmed: the `runner.ts` row drops two steps from the fixed order it claims to state** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:69 -- The row lists "approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result". `runner.ts:5-6` states the order as "approval, disable and completed switches, needs-you hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result", so the row omits the completed switch and the skills step, and it also leaves out the resume hold, both of which a reader of the table would not know exist.
   Finding class: documentation
   Scope proof: table row `README.md:69`; the module's own order at `runner.ts:5-6`.
   Affected surface hints: run-order reference, the definition `skills` block's expected effect
   Case: an author debugging why an approved-but-completed bot did not run, or why a definition's skills never appeared in a prompt, reads the table's order and finds neither step in it.
   Seeded: F009 (P1, ownSeverity P2). Confirmed, calibrated P2.

6. **F006 confirmed: the mockup state index still calls the Chat tab a placeholder the crate no longer draws** -- .skilled/crates/bots-tui/design/mockups.md:50 -- State 4 is still "Shell, Chat tab, placeholder" with "One line naming phase 010, no state", and the frame below it is still headed "Shell, Chat tab, placeholder" (`mockups.md:311-313`). The crate draws a real Chat tab: `view/tabs.rs:21` labels it "4 Chat" and `:75-85` renders it as one of the four active tabs.
   Finding class: documentation
   Scope proof: the state index row is `mockups.md:50`; the frame heading is `:313`; the crate's chat tab is `view/tabs.rs:21`.
   Affected surface hints: the design reference a TUI change is reviewed against
   Case: a reviewer comparing the crate against its design doc reads that the chat pane lands with phase 010 and concludes the tab is unfinished.
   Seeded: F006 (P1, ownSeverity P2). Confirmed, calibrated P2.

7. **F011 confirmed: two state-root-relative paths are named in a README whose reference checker resolves repository paths** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:80 -- The `skill-proposal.ts` row names `answer.json` "beside the proposal" and the `channel-queue.ts` row names "the durable send queue under `channels/queue/`" (`README.md:84`). Both are paths under the identity's state root, not paths in this checkout. The S5-readme-references battery resolves every reference from the README's folder and the folders above it (`check_readme_references.py:21,60`), so both references resolve nowhere and the row fails the check.
   Finding class: traceability
   Scope proof: the two references are `README.md:80` and `:84`; the checker's resolution rule is `check_readme_references.py:21,60`; the state-root locations are `skill-proposal.ts:86-98` (`proposalFile` under `identityStatePaths(...).proposals`) and the queue folders in `request-queue.ts:113-116`.
   Affected surface hints: the README reference battery, the operator who looks for `answer.json` in the repository
   Case: the battery runs over the README and reports two unresolved references, so a doc that is correct about the state root reads as a broken link.
   Seeded: F011 (P1, ownSeverity P2). Confirmed, calibrated P2.
   Fix recommendation: mark both as state-root paths in prose (for example "under the identity's state root at `proposals/<run>/answer.json`") so no reader or checker treats them as repository paths.

8. **F021 confirmed: no scenario covers the one flag that keeps a definition's full-access sandbox** -- .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1 -- `bots schedule install --full-access` is documented on four surfaces, including `bots-schedule/SKILL.md:50,60`, and it carries a tty refusal, a reinstall-drops-the-grant rule and a check on the installed job. A grep over the whole playbook corpus for `full-access` returns no file, so the grant that decides whether a bot runs sandboxed as declared has no operator proof.
   Finding class: traceability
   Scope proof: verdict from a corpus-wide grep (0 files); the documented flag is `bots-schedule/SKILL.md:50`; its install path is the schedule installer the playbook's install scenarios already exercise.
   Affected surface hints: manual testing playbook, the scheduled-install scenario family
   Case: a bot declaring `danger-full-access` is installed without the flag, the installer caps it to `workspace-write`, and no scenario in the corpus would have caught the silent cap.
   Seeded: F021 (P1, ownSeverity P1). Confirmed, calibrated P2.

9. **F022 confirmed: no scenario covers `bots channel unlink`** -- .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1 -- The verb ships (`bots.cjs:91` in the verb table, `:339-345` for its option refusals, `:1268-1269` for the call into the link module) and the playbook's `unlink` hits are the `channel-unlinked` refusal text, not the verb. The link path has a scenario and the unlink path has none.
   Finding class: traceability
   Scope proof: corpus-wide grep for `channel unlink` returns no file; the verb is `bots.cjs:91,339-345,1268-1269`.
   Affected surface hints: manual testing playbook, the channel-link scenario family
   Case: an unlink that leaves the roster or the approval index behind would ship unseen, because no scenario exercises the verb.
   Seeded: F022 (P1, ownSeverity P2). Confirmed, calibrated P2.

10. **F023 confirmed: no scenario covers `bots chat --conversation <name>`** -- .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1 -- The flag is in the chat verb's option table (`bots.cjs:179`), it carries its own refusal (`bots.cjs:727`: `--conversation takes a safe name`), and several bots may share one conversation file, but a corpus-wide grep for `--conversation` returns no scenario. The default conversation name is exercised; the named one is not.
    Finding class: traceability
    Scope proof: corpus-wide grep for `--conversation` returns no file; the flag and refusal are `bots.cjs:179,727`.
    Affected surface hints: manual testing playbook, the chat scenario family
    Case: a `--conversation` name that escapes its folder, or two bots writing one file, has no operator proof, and the refusal path is only covered by unit tests.
    Seeded: F023 (P1, ownSeverity P2). Confirmed, calibrated P2.

11. **F024 confirmed: the terminal screen's display surface has no scenario** -- .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1 -- The three terminal-screen scenarios cover the key table, the inbox answer and the two missing-binary refusals. Greps over the corpus for `ascii`, `NO_COLOR` and `ui-contract-mismatch` each return no file, so the ASCII fallback, the mono palette and the contract-mismatch refusal have no operator proof.
    Finding class: traceability
    Scope proof: three corpus-wide greps, each 0 files; the only `bots ui` scenario in the corpus is `terminal-screen/screen-refuses-without-binary.md`.
    Affected surface hints: manual testing playbook, the terminal-screen scenario family
    Case: a terminal that reports no color support falls back to the ASCII glyph table, and nothing in the playbook would have exercised it.
    Seeded: F024 (P1, ownSeverity P2). Confirmed, calibrated P2.

12. **The `answer.ts` responsibility row states one third of what the module does** -- .skilled/skills/system-skilled-bots/runtime/lib/README.md:81 -- The row says `answerItem` "records an operator answer on a needs-you item, then enqueues one `resume` request keyed by the item id, and the lock that guards the item write sits beside the item". The module also runs the roster and actor gate before the lock (`answer.ts:287-290`), settles the two review kinds in place instead of queueing a run (`answer.ts:154-216`, `:375-383`), refuses a secret literal and an unreadable vault (`answer.ts:341-346`), and stamps the parked run's record with the answerer (`answer.ts:369`, `:640-647`). A reader of the table would not know an answer can settle a proposal or be refused on roster grounds.
    Finding class: documentation
    Scope proof: the row is `README.md:81`; the behaviours it omits are `answer.ts:287-290`, `:154-216`, `:341-346`, `:640-647`.
    Affected surface hints: the FILES table, the operator learning which refusals `bots answer` can produce
    Case: an operator debugging why a chat answer was refused as `answer-not-approver` reads the row and finds no roster gate in it.
    Fix recommendation: name the roster gate and the review settle in the row, as the neighbouring `skill-proposal.ts` row already names its two seams.

## Traceability Checks

- `spec_code` -- status: partial, gateClass: hard, applicable: true -- the doc rows and the code disagree at eight places, all recorded above; each carries its `file:line` pair. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/README.md:15]`, `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:49]`.
- `checklist_evidence` -- status: notApplicable, gateClass: hard, applicable: false -- no checklist row governs the skill's own module inventory; the phase packets' acceptance criteria are not this node's artifact.
- `playbook_capability` -- status: fail, gateClass: soft, applicable: true -- four shipped capabilities have no scenario: `schedule install --full-access`, `channel unlink`, `chat --conversation`, and the terminal screen's ASCII/mono/contract-mismatch refusals. Evidence: corpus-wide greps returning zero files for `full-access`, `channel unlink`, `--conversation`, `ascii`, `NO_COLOR` and `ui-contract-mismatch`.
- `feature_catalog_code` -- status: partial, gateClass: soft, applicable: true -- `feature-catalog/operator-loop/run-delivery.md` already names all five delivery channels, so the catalog and the `lib` README disagree about the same module. Evidence: `[SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/README.md:74]`.

## Integration Evidence

- `bots channel unlink` verb table and dispatch: `bots.cjs:91` (usage), `:339-345` (option refusals), `:1268-1269` (call into the link module), checked against the playbook corpus for coverage.
- `bots chat --conversation`: `bots.cjs:179` (option table entry) and `:727` (the `--conversation takes a safe name` refusal), checked against the playbook corpus for coverage.
- Crate tab bar: `.skilled/crates/bots-tui/src/view/tabs.rs:21,75-85` draws the four tabs the mockup still calls a placeholder.
- Reference checker: `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:21,60` resolves a reference from the README's folder and the folders above it, which is why the two state-root paths fail.

## Edge Cases

- My first row count of the FILES table read 49 rows as 49 listed modules; the last row is `better-sqlite3.d.ts`, so the table lists 48 modules. Recorded because the first reading would have refuted F008's count, and the corrected reading confirms it. The correction is the evidence for finding 3.
- The seeded rows F003/F007, F004/F008 and F005/F010 are duplicate pairs from two source batteries (doc-alignment and skilled-alignment) naming the same line. Each pair is reported once with both ids so the registry does not count three drifts as six.
- F016, F017 and F018 (hub routing probes) and F019, F020, F012, F013, F014 are outside this node's scope; they remain unreached and are recorded in the strategy as carried work, not as confirmed or refuted.

## Confirmed-Clean Surfaces

- `bots schedule install --full-access` is documented and refused as documented: the tty requirement is stated at `bots-schedule/SKILL.md:50` and the grant rule at `:60`; only the scenario is missing.
- The five delivery channels are declared once and split once (`delivery.ts:49-55`), so the drift is in the README, not the module.
- The crate's tab bar and the mockup disagree only on the chat placeholder state; the other three tabs' mockup rows still describe the drawn shell (`mockups.md:48-52`).

## Ruled Out

- "The `delivery.ts` row might be right because only desktop sends from the CLI": refuted, `CHAT_CHANNELS` and `deliverRecord` handle all five (`delivery.ts:49-55`), and `feature-catalog/operator-loop/run-delivery.md` already documents five.
- "The playbook's absence of `--full-access` may be covered by a schedule scenario that names the sandbox without the flag": refuted by a corpus-wide grep for `full-access`, which returns no file, so no scenario names the sandbox at all.
- "The state-root references may resolve because the checker walks upward": refuted, the walk starts at the README folder inside the checkout and never reaches the user state root (`check_readme_references.py:60`).

## Next Focus

- Dimension: security
- Focus area: frontier node F-1-008, second pass (docs that instruct an operator to do something unsafe, secrets in docs, the bot template's default posture)
- Reason: correctness is covered for this node; the next uncovered dimension is security
- Rotation status: correctness complete for F-1-008
- Blocked/productive carry-forward: what worked -- reconciling a doc claim against `ls` and a corpus-wide grep, which produced an exact count instead of an impression; what failed -- no scenario execution, so playbook gaps are proven by absence of text only
- Required evidence: `assets/bot-template.txt` default sandbox and secrets posture, `SKILL.md` warning sections, mode references that grant a capability
- Recovery note: none

Review verdict: PASS
