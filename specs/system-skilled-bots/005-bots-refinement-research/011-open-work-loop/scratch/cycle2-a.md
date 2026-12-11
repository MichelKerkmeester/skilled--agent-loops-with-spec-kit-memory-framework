## Focused File Review: the system-skilled-bots docs against the code

Overall assessment: REQUESTED_CHANGES
Files reviewed: `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` (921 lines), `SKILL.md` (139), `README.md` (106), against `.skilled/bin/bots.cjs` (4149 lines), `runtime/lib/` (67 `.ts` files), `runtime/bots-tui/src/` (crate `bots-tui`), `scripts/bots-ui-release.cjs`, `scripts/bot-check.cjs` and `.github/workflows/bots-runtime.yml`
Baseline used: `sk-code` code-review mode, floor from `references/review-core.md` sections 2, 6, 7 and 8
Surface evidence used: `SKILLED`
Quality gate evidence: absent
Advisory score: 58/100
Rule sources: sk-code universal code-quality-standards, sk-code-skilled universal-checklist, sk-code-skilled skill-authoring. Overrides: review.todo-tracking replace from sk-code-skilled/assets/checklists/universal-checklist.md. Refused: none. Ignored: none. Conflicts: none

**Scope.** Doc statements that are false about the current code: a wrong command, flag, exit code, default, path, `path:line` citation, or behavior a reader would act on. Style and wording preferences are out of scope.

**Method.** Every `path:line` anchor in `ARCHITECTURE.md` was extracted with a script (665 anchors over 921 lines), the cited line printed from the named file and compared with the thing its sentence names. All 665 resolve to an existing file and an in-range line. 152 of them land on a blank line, a lone brace or another declaration. The full set is the table under `## Anchor check`. Behavior claims were verified by reading the code path they name; no CLI verb was executed.

**Advisory score breakdown.**

| Dimension | Score | Basis |
|---|---|---|
| Correctness | 15/30 | 4 sections carry anchors that resolve to unrelated code; 12 of 13 citations in the "What the CLI loads" paragraph are wrong |
| Security | 18/25 | The child-write bar's enforcement table cites 15 wrong lines, so its evidence cannot be checked; the described behavior itself is accurate |
| Patterns | 15/20 | The doc declares its own anchor contract ("the line that holds the named function, constant or sentence") and 23 percent of anchors break it |
| Maintainability | 7/15 | Correcting an anchor requires re-deriving it from scratch in the drifted sections |
| Performance | 3/10 | Chat loads no runtime cost, but a reader following the load-map paragraph cannot bound what a verb loads |

## Findings

### P1 - High

1. **ARCHITECTURE.md:281 — "What the CLI loads" cites 12 of its 13 anchors at unrelated code.**
   - Case: A reader takes the paragraph as the map of which library modules load for which verb, and checks any clause. Each cited line was printed from `bots.cjs`.
   - Evidence: `786` is blank (`loadRuntimeOnce` is at 798); `1658` is a lone `}` (channel group load, 1765); `1861` is `const [name, conversation, text] = parsed.args.slice(1);` (transport row load, 1968); `1939` is `io.stderr.write(...)` (terminal channel adds `run-record` and `delivery` at 2048); `3072` is a comment line and `3345` is `} catch (error) {` (read verbs: `status` 3179, `activity` 3246, `definition` 3452); `2921` is `const chunk = Buffer.alloc(4096);` (schedule preview, 3028); `2304` is `function confirmChange(commands, io)` (`channel-setup` + `setup-steps` load, 2411); `2492` is a JSDoc `*` (`first-run-setup` load, 2599); `2613` is `jobsFor` (`event-intake` load, 2720); `2630` is `stderr.write(question)` (`event-poll-clickup` load, 2737). Only `832` is correct, and `3189` sits inside the right function but on a comment.
   - Impact: This is the only place that states each verb's module set. Every clause but one is unverifiable as cited, and the two clauses a reviewer would use to bound the runtime (terminal channel, schedule preview) resolve to a stderr write and a `Buffer.alloc`.
   - Fix: replace the anchors with 798, 832, 1765, 1968, 3179, 3246, 3452, 3028, 2411, 2599, 2720, 2737, 2048 in sentence order.

2. **ARCHITECTURE.md:816-825 — every evidence cell in the child-write-bar table is wrong, and ARCHITECTURE.md:830 too.**
   - Case: A reader verifies the trust boundary by opening the cited line for each refused verb. All sixteen anchors miss.
   - Evidence: `3741` (`return 1;`) for `remember` writes, actual 3924; `3749` (a comment about the payload contract) for chat sends, actual 3932; `3761` (`bin = path.resolve(override);`) for `status --rebuild`/`--unregister`, actual 3945; `316` (a comment about an answer scope) and `3767` (a `}`) for the twelve verbs, actual `CHILD_REFUSED_VERBS` at 325 and the check at 3951; `3773` (`env: process.env,`) for `secret set`/`forget`, actual 3957; `2405` and `2406` (JSDoc `*`) for the channel bar, actual 2513; `2092`, `3692`, `2397`, `2460` for the setup bar, actual `setupBarRefusal` 2199, `main` 3875, `runChannelVerb` 2408/2504, `runSetupVerb` 2567; `2146`, `3698`, `2602` for the intake bar, actual 2253, 3881, 2709; `2178`, `3704` for the workflow bar, actual 2285, 3887; `2162`, `3710` for the grants bar, actual 2269, 3893. Line 830 cites `3720` (`stdio: ['ignore', ...]`) for the usage error before either check, actual `parseArgs` 3898.
   - Impact: The section's whole claim is "here is where it is enforced today". A reader who checks any row lands in argument parsing, a spawn config or an unrelated verb, so the boundary cannot be audited from the doc, and the twelve-verb row's evidence points at a comment about answer scopes.
   - Fix: replace the sixteen anchors with the lines named above.

3. **ARCHITECTURE.md:704 and :719 — the `bots ui` refusal causes cite three blanks, two JSDoc lines and a `}`.**
   - Case: A reader traces `ui-unavailable`, `ui-not-built`, `ui-contract-mismatch`, `ui-attestation-unavailable`, `ui-attestation-timeout` and `ui-attestation-failed`, all documented as exist-with-a-named-cause.
   - Evidence: For :704, `bots.cjs:3593` is blank, `3633` is a JSDoc `*`, `3644` is `const status = run(...)` inside `uiBuildOffer`; the three refusal prints are 3765, 3793 and 3804. For :719, `bots.cjs:3562` is a JSDoc line of `workflowVerb` ("one fails and 2 when the checker cannot finish"), and `scripts/bots-ui-release.cjs:177` is a `}` in `removeQuietly`; the causes are raised in `ghAttestationVerifier` at `bots-ui-release.cjs` 153-166 (`ui-attestation-timeout` 158, `ui-attestation-unavailable` 161 and 162, `ui-attestation-failed` 165) and carry exit 4 from the `ui` verb's download path.
   - Impact: Both sentences tell a reader exactly which refusal to expect and where it comes from. Neither citation reaches the refusal, and 3562 belongs to a different verb, so a reader debugging a failed `bots ui --download` is sent to the workflow checker.
   - Fix: :704 → 3765, 3793, 3804. :719 → `scripts/bots-ui-release.cjs:153` (and name the `ui` verb as the exit-4 site) instead of `bots.cjs:3562`.

4. **ARCHITECTURE.md:739, :765, :767 and :768 — the setup section's citations point into `runChannelVerb`, `readTerminalLine` and `confirmChange`'s io object.**
   - Case: A reader follows the setup evidence to confirm that `bots setup` exists, that `bots channel setup` adds no verb, that one function asks the typed yes, and that a no-tty run exits 4.
   - Evidence: `bots.cjs:2455` (cited at 118, 739 and 765) is `return checked.value.exit;` inside `runChannelVerb`'s `--check` branch; `runSetupVerb` is at 2562. `2301` is `readTerminalLine`'s JSDoc, not the sub-command dispatch (`setupVerb` 2408, `runChannelVerb` 2504). `2197` is the `@returns` line of `setupBarRefusal`'s JSDoc; the consent function is `confirmChange` at 2304. `2354` is `stderr: io.stderr,` and `2366` is `};`, both inside `confirmChange`; the no-tty exit 4 is `SETUP_EXIT.needsTty` returned at 2465 and 2474. `2486` is `}` and `2503` is a comment about the pre-parse bar; the host-tool consent call is 3686. `first-run-setup.ts:993` is blank (`channelStep` 1072), `1076` is `runSteps`' call site at 1161, and `channel-setup.ts:907` is a JSDoc line (`planChannel` 1143).
   - Impact: Two of these citations carry the doc's only evidence that `bots setup` and `bots channel setup` are refused in every form before the parser runs. As cited, the first lands in the channel verb's check branch and the second in a terminal-reading helper.
   - Fix: 2455 → 2562, 2301 → 2408, 2197 → 2304, 2354 and 2366 → 2465, 2486 and 2503 → 3686, `first-run-setup.ts:993` → 1072, `1076` → 1161, `channel-setup.ts:907` → 1143.

### P2 - Suggestion

5. **ARCHITECTURE.md:811 and :830 — `isBotChild` is cited at a `catch` block.**
   - Case: A reader checks what marks a child. `bots.cjs:359` is `} catch {` in both places; `isBotChild` is defined at 368.
   - Impact: The claim ("a non-empty run id or the child flag is `1`") is true; the citation is not.
   - Fix: both `359` → 368.

6. **ARCHITECTURE.md:26, :42, :110-112 and :114 — the CLI-side anchors in the first two sections are off by one declaration.**
   - Case: Six claims about the loader and the exit codes, checked line by line. `786` is blank (798 is `loadRuntimeOnce`), `820` is `}` (842 is `loadLight`), `830` is `}` (844 is the three-module load), `771` is a comment (783 is `runtimeModule`), `203` is a comment (209 is the exit-code line), `3806` is not `jobEnv`'s `resolveEnv` (3990 is), and `266` is a secret-store comment (275 is `VERB_SPECS`).
   - Impact: The statements hold; only the numbers mislead. The "25 verbs" count at :114 is correct (25 keys at 276-300).
   - Fix: 786 → 798, 820 → 842, 830 → 844, 771 → 783, 203 → 209, 3806 → 3990, 266 → 275.

7. **ARCHITECTURE.md:32, :69 and :177 — the library holds 67 `.ts` files, not 65, and two modules appear in no table.**
   - Case: A reader counts the library. `ls runtime/lib/*.ts` returns 67: 66 modules plus `better-sqlite3.d.ts`. The group tables hold 57 `.ts` rows and the tagged table 9 modules, which covers 65 of the 67; `event-adapters.ts` and `ui-window.ts` are listed nowhere.
   - Impact: A reader sizing the library or checking whether a module is documented gets both numbers wrong, and the two unlisted modules are invisible in the inventory.
   - Fix: "65" → "67" at :32 and :69, and at :177 "lists 56 of its 65 files" → "lists 57 of its 67 files", with `event-adapters.ts` and `ui-window.ts` added to a table or named as unlisted.

8. **ARCHITECTURE.md:166 — `bot-check.cjs` loads sixteen modules, not fifteen.**
   - Case: A reader checks the checker's coupling. `lib('...')` is called for 16 distinct modules at `scripts/bot-check.cjs` 128-143 (`definition`, `repo-config`, `identity`, `cron-translator`, `label`, `isolation`, `delivery`, `posture`, `routine`, `slot-accounting`, `apps`, `skills`, `workflow`, `chain`, `state-root`, `dispatch`). The cited line 125 is the `lib` helper, which is right.
   - Impact: A count in prose that the code contradicts; nothing downstream breaks.
   - Fix: "fifteen" → "sixteen".

9. **ARCHITECTURE.md:220, :235, :276 and :278 — four module-graph rows under-report value imports.**
   - Case: A reader uses the "Calls into" and "Called by" columns to judge coupling, which the section says counts value imports.
   - Evidence: `runner.ts` imports `conversation` (54), `request-record` (91), `run-control` (97) and `injection-scan` (125); its row at :220 lists none of them. `request-queue.ts` imports `run-record` (37), which its row omits, and is imported by `installer.ts` (67) and `status-index.ts` (26), which its "Called by" cell omits. `status.ts` imports `run-control` (28), `conversation` (31) and `definition` (32), none in its row. `run-history.ts` imports `state-root` (18), which its row omits.
   - Impact: The table answers "what does this module pull in" and "who calls it" with an incomplete set, so a removal or a layering check reads cleaner than the code is.
   - Fix: add the four missing names to `runner`'s cell, `run-record` to `request-queue`'s, `installer` and `status-index` to its "Called by", `run-control`, `conversation` and `definition` to `status`'s, and `state-root` to `run-history`'s.

10. **ARCHITECTURE.md:82 — "the first of those refusals sits at `bots.cjs:3951`" is the twelve-verb check, not the first refusal.**
    - Case: A reader reads the refusals in the order `main` runs them. After the five early verbs leave `main` (3911-3917), the first refusal is `remember` at 3924, then chat 3932, `runs show` 3939, status 3945, the twelve verbs 3951, secret 3957.
    - Impact: The sentence places the twelve-verb bar first, so a reader checking the ordering claim sees a different bar than the one named.
    - Fix: `3951` → `3924`.

11. **ARCHITECTURE.md:118, :124 and :128 — three of these anchors miss their verb.**
    - Case: `bots.cjs:2455` at :118 is `runChannelVerb`'s `--check` return, not `bots setup` (2562). `2162` is not `grantsBarRefusal` (2269) and `3710` is `uiOpenWindow`, not the grants bar call (3893). `3730` is `child.once('spawn', ...)`, not the pre-runtime setup dispatch (3913); `2492` is a JSDoc `*` (2599 is the `first-run-setup` load), and `first-run-setup.ts:1076` is not the `runSteps` call (1161).
    - Impact: The verb table's "Refused in every form" column is the reader's check on the bar; `2455` sends them to the channel verb instead.
    - Fix: 2455 → 2562, 2162 → 2269, 3710 → 3893, 3730 → 3913, 2492 → 2599, `first-run-setup.ts:1076` → 1161.

12. **ARCHITECTURE.md:165, :167 and :168 — the cross-tree edges cite the wrong lines.**
    - Case: `bots.cjs:771` is a comment (783 is `runtimeModule`); `dispatch.ts:22` is not the deep-loop import (23 is); `repo-config.ts:82` is not the sk-code require (86 is).
    - Impact: The three edges are the doc's whole cross-tree coupling claim; each resolves one declaration early.
    - Fix: 771 → 783, `dispatch.ts:22` → 23, `repo-config.ts:82` → 86.

13. **ARCHITECTURE.md:312-319, :364, :367, :369 and :385 — the module-detail rows cite other declarations.**
    - Case: `first-run-setup.ts:710` is blank in context (727 is `options.checker`); `routine.ts:190` is not `cronExpressions` (208 is); `runner.ts:1177` is not `recordScheduledFire` (1281 is); `definition.ts:420` is not `raw.cursor` (408 is); `bots.cjs:2631` is `jobsFor`, not the event-poll load (2737). At :367 `run-record.ts:508` is not `writeRunRecord` (574 is); at :369 `approval.ts:96` is not `approveDefinition` (121 is). At :364 the lease row cites `runner.ts:349` for the lease rules, which the code states at 164-172 (`LEASE_HEARTBEAT_TTL_MS` 10 minutes at 170, `LEASE_HEARTBEAT_INTERVAL_MS` 15 seconds at 172). At :385 `status-index.ts:683` does not resolve to the named thing.
    - Impact: Each sentence is true; the evidence for it is not where the doc says, and the lease numbers are the ones an operator tunes.
    - Fix: as listed, and cite `runner.ts:164-172` for the lease rules.

14. **ARCHITECTURE.md:452, :454, :462, :489-500 and :558 — the request, drain and conversation evidence.**
    - Case: `bots.cjs:907` is inside `enqueueCommit`'s body, not the function (903); `891` is not `enqueueFromCheckout` (919). `request-drain.ts:473` is a `}`, not `drainQueue` (587), and the same anchor is reused at :500. `run-context.ts:49` is not `REFUSAL_CAUSES` (51). `dispatch.ts:333` is not `findSecretLiteral` (407), `764` is not `dispatchHeadless` (890), `583` is not `buildGuardEnv` (691), `50` is not `DECISION_MARKER` (52) and `480` is not `buildBotPrompt` (573). `runner.ts:1709` is not `writeNeedsYouItem` (1931) and `1041` is not `runBot` (1150). `delivery.ts:395` has nothing to do with threads: the thread target is `chatTarget` at `request-queue.ts:176`, carried by `channel-slack.ts:993` (`thread_ts`) and `channel-telegram.ts:910` (`message_thread_id`).
    - Impact: These are the doc's citations for the request lifecycle and the guard environment. A reader checking where a chat's thread is kept is sent into delivery's secret-in-output evidence instead.
    - Fix: as listed, and replace `delivery.ts:395` with `request-queue.ts:176` plus the per-transport lines.

15. **ARCHITECTURE.md:564, :586 and :589 — the launchd and status anchors.**
    - Case: `bots.cjs:3777` is not the `--schedule-index` gate (3961); `routine.ts:45` is not `ROUTINE_FLOOR_SECONDS` (50); `1904` is not `sub === 'listen'` (1905).
    - Impact: The schedule gate is a reader's only protection against a hand-run scheduled fire; one line off in two cases, and 3777 is two hundred lines away.
    - Fix: 3777 → 3961, `routine.ts:45` → 50, 1904 → 1905.

16. **ARCHITECTURE.md:716, :721, :723, :729 and :731 — the terminal-app citations.**
    - Case: `argv.rs:137` is `chat_rename_argv`'s doc comment and `150` is its `--conversation` push; the `chat --message -` send is `chat_send_argv` at 160-164 (161) with `--conversation` at 179. `model.rs:147` is blank (150 is `#[serde(default)]`). `attention.rs:231` sits inside `baseline_seen`; the sidebar order is `sidebar.rs` `bot_rows` 74 and `tile_labels` 204, so `sidebar.rs:194` is not `tile_labels` (204 is). `model.rs:91`, `134` and `180` are struct fields; the payload structs start at 24, 165 and 229. `lib.rs:44` is not `CONTRACT` (72 is). `palette.rs:128` is not `palette_listed` (135 is).
    - Impact: The boundary table's Write row for chat sends points a reader at the rename argv, so a reviewer checking how a draft reaches stdin reads the wrong builder.
    - Fix: as listed.

17. **ARCHITECTURE.md:872 — the CI paragraph cites the gate, a comment, a timeout and a blank for four commands.**
    - Case: `.github/workflows/bots-runtime.yml:129` is `if: vars.SKILLED_CI != 'off' ...`, `132` is a comment, `135` is `timeout-minutes: 20` and `173` is blank. The four commands are typecheck at 119, `npm test` at 122, `post-commit-leg.test.sh` at 125 and `cargo test` at 241.
    - Impact: A reader checking what CI runs on every runtime change finds none of the four commands; the sentence's claim is true, so only the evidence fails.
    - Fix: 129 → 119, 132 → 122, 135 → 125, 173 → 241.

18. **ARCHITECTURE.md:828 — not every child refusal prints `bots: child-write-refused`.**
    - Case: `bots runs show` inside a bot run prints `bots: child-read-refused` and exits 2 (`bots.cjs:3940`). The doc's own verb table records that at line 102, and line 830 then lists `bots runs` among the reads that stay open.
    - Impact: A reader grepping a run log for `child-write-refused` to prove a refusal happened misses the one read refusal, and the "pure reads stay open" list is one sub-verb too broad.
    - Fix: name the exception in both sentences: "every write refusal prints `bots: child-write-refused`; `bots runs show` is the one read refusal and prints `bots: child-read-refused`", and qualify the read list at :830 with "`bots runs`, except `runs show`".

## Adversarial self-check

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
|---|---|---|---|---|
| 281 load map | P1 | "The paragraph is prose; a near-miss line still points at the loader" — no: 786 is blank and 2921 is `Buffer.alloc`, so the clause cannot be checked at all | Confirmed | P1 |
| 816-825 bar table | P0 | "Wrong number, right section" — 15 of 16 land in another verb or a JSDoc line, and the twelve-verb row cites a comment about answer scopes | Confirmed, downgraded: no exposure follows from a doc number | P1 |
| 704/719 ui refusals | P1 | "3562 is at least about `bots ui`" — it is `workflowVerb`'s JSDoc, a different verb | Confirmed | P1 |
| 739-768 setup | P1 | "2455 sits in the adjacent verb, close enough" — it is `runChannelVerb`'s check branch, and `bots setup` is 107 lines later | Confirmed | P1 |
| 82 first refusal | P2 | "3951 is a refusal site, just not the first" | Confirmed | P2 |
| 558 threads | P2 | "delivery may mention a thread" — it holds the secret-in-output evidence, no thread code | Confirmed | P2 |

## Positive highlights

- `README.md` and `SKILL.md` checked clean: the four `/bots:*` commands match `mode-registry.json`, every version is `1.0.0.0` with `changelog/v1.0.0.0.md`, the activity groups and the `listener <identity> <channel> up since …` line match what `bots status` prints, and the README's `parent-skill-check.cjs` command was run for this review and passed (`OK: parent-skill-check — all hard invariants passed`, exit 0).
- The verb table at `ARCHITECTURE.md:102` records the `runs show` refusal and its distinct tag correctly, which is what makes finding 18 a wording fix rather than a gap.
- `bots.cjs:3873-3898` (main, the four bars, `parseArgs`) and `3911-3917` (the early verbs) are all cited correctly, so the section that matters most for ordering is sound.
- `setup-steps.ts:90` (`SETUP_EXIT` with `needsTty: 4`), `host-tools.ts:39` and `channel-setup.ts:404` land exactly on what their sentences name.

## Anchor check

Method: a script extracted every `path:line` from `ARCHITECTURE.md` (665 anchors), printed the cited line from the named file and compared it with the thing the sentence names. `ok` means the cited line holds the named function, constant or sentence, or sits inside its declaration or leading comment. `stale` means it is blank, punctuation-only or another declaration. `Correct line` gives the line that holds the named thing where the stale anchor could be resolved. The `Named thing` column is the nearest backticked token before the anchor.

| Doc line | Anchor | Named thing | Cited line content | Verdict | Correct line |
|---|---|---|---|---|---|
| 26 | `.skilled/bin/bots.cjs:9` | tsx | `// A thin CLI over the bots runtime: it parses one verb an` | ok | — |
| 26 | `.skilled/bin/bots.cjs:786` | .skilled/bin/bots.cjs:9 | (blank) | stale | 798 (loadRuntimeOnce) |
| 42 | `runtime/lib/run-record.ts:304` | — | `export interface RunRecord {` | ok | — |
| 42 | `runtime/lib/memory.ts:25` | runtime/lib/run-record.ts:304 | `export const MEMORY_LIMITS = Object.freeze({ entries: 60, ` | ok | — |
| 42 | `runtime/lib/request-record.ts:56` | BOT.md | `export interface QueuedRequest {` | ok | — |
| 42 | `runtime/lib/runner.ts:2088` | until_check | `// The routine's until_check runs only after a completed r` | ok | — |
| 42 | `.skilled/bin/bots.cjs:266` | bots | `// The stores a set may name, mirroring SecretBackend in t` | stale | 275 (VERB_SPECS) |
| 82 | `.skilled/bin/bots.cjs:3873` | main | `async function main(argv) {` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3911` | main | `if (parsed.verb === 'ui') return uiVerb(parsed);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3913` | .skilled/bin/bots.cjs:3911 | `if (parsed.verb === 'setup') return runSetupVerb(argv);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3915` | .skilled/bin/bots.cjs:3913 | `if (parsed.verb === 'workflow' && parsed.args[0] === 'chec` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3916` | .skilled/bin/bots.cjs:3915 | `if (parsed.verb === 'channel') return runChannelVerb(argv,` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3917` | .skilled/bin/bots.cjs:3916 | `if (parsed.verb === 'intake') return runIntakeVerb(argv);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3951` | .skilled/bin/bots.cjs:3917 | `if (CHILD_REFUSED_VERBS.has(parsed.verb) && isBotChild(pro` | stale | 3924 (first child refusal, remember) |
| 82 | `.skilled/bin/bots.cjs:2499` | .skilled/bin/bots.cjs:3911 | `async function runChannelVerb(argv, transports, io = {}) {` | ok | — |
| 82 | `.skilled/bin/bots.cjs:2513` | .skilled/bin/bots.cjs:2499 | `if (!read && isBotChild(env)) { stderr.write('bots: child-` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3875` | .skilled/bin/bots.cjs:2513 | `const setupBar = setupBarRefusal(argv, process.env);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3881` | .skilled/bin/bots.cjs:3875 | `const intakeBar = intakeBarRefusal(argv, process.env);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3887` | .skilled/bin/bots.cjs:3881 | `const workflowBar = workflowBarRefusal(argv, process.env);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3893` | .skilled/bin/bots.cjs:3887 | `const grantsBar = grantsBarRefusal(argv, process.env);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:3898` | .skilled/bin/bots.cjs:3893 | `const parsed = parseArgs(argv);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:2199` | runSetupVerb | `function setupBarRefusal(argv, env) {` | ok | — |
| 82 | `.skilled/bin/bots.cjs:2504` | .skilled/bin/bots.cjs:3875 | `const setupBar = setupBarRefusal(argv, env);` | ok | — |
| 82 | `.skilled/bin/bots.cjs:2567` | .skilled/bin/bots.cjs:2504 | `const setupBar = setupBarRefusal(argv, env);` | ok | — |
| 86 | `.skilled/bin/bots.cjs:4008` | bots run | `if (parsed.verb === 'run') {` | ok | — |
| 87 | `.skilled/bin/bots.cjs:4036` | intake:<provider> | `if ((parsed.verb === 'enable' \|\| parsed.verb === 'disabl` | ok | — |
| 87 | `.skilled/bin/bots.cjs:3951` | .skilled/bin/bots.cjs:4036 | `if (CHILD_REFUSED_VERBS.has(parsed.verb) && isBotChild(pro` | stale | 3924 (first child refusal, remember) |
| 87 | `.skilled/bin/bots.cjs:4062` | .skilled/bin/bots.cjs:3951 | `const set = parsed.verb === 'disable' \|\| parsed.verb ===` | ok | — |
| 88 | `.skilled/bin/bots.cjs:900` | bots enqueue | `function enqueueVerb(rt, parsed, checkoutRoot, resolveEnv)` | ok | — |
| 89 | `.skilled/bin/bots.cjs:937` | bots drain | `async function drainVerb(rt, checkoutRoot, skilledTree, sc` | ok | — |
| 90 | `.skilled/bin/bots.cjs:2983` | [built: channel-health] | `function scheduleVerb(rt, parsed, checkoutRoot, skilledTre` | ok | — |
| 90 | `.skilled/bin/bots.cjs:3022` | .skilled/bin/bots.cjs:2983 | `async function schedulePreviewVerb(rt, parsed, checkoutRoo` | ok | — |
| 91 | `.skilled/bin/bots.cjs:981` | bots answer | `function answerVerb(rt, parsed, checkoutRoot, skilledTree,` | ok | — |
| 92 | `.skilled/bin/bots.cjs:1066` | skill propose | `function skillVerb(rt, parsed, checkoutRoot, skilledTree, ` | ok | — |
| 93 | `.skilled/bin/bots.cjs:1105` | --search | `async function chatVerb(rt, parsed, checkoutRoot, skilledT` | ok | — |
| 94 | `.skilled/bin/bots.cjs:1600` | --list | `async function rememberVerb(rt, parsed, checkoutRoot, reso` | ok | — |
| 95 | `.skilled/bin/bots.cjs:2499` | --check | `async function runChannelVerb(argv, transports, io = {}) {` | ok | — |
| 96 | `.skilled/bin/bots.cjs:2777` | list | `function secretVerb(rt, parsed, checkoutRoot, resolveEnv) ` | ok | — |
| 97 | `.skilled/bin/bots.cjs:3173` | --unregister | `async function statusVerb(rt, parsed, checkoutRoot, resolv` | ok | — |
| 98 | `.skilled/bin/bots.cjs:3073` | bots inbox | `async function inboxVerb(rt, parsed, checkoutRoot, skilled` | ok | — |
| 99 | `.skilled/bin/bots.cjs:3139` | bots inbox --json --with | `async function refreshVerb(rt, parsed, checkoutRoot, skill` | ok | — |
| 100 | `.skilled/bin/bots.cjs:3235` | detail | `async function activityVerb(rt, parsed, checkoutRoot, reso` | ok | — |
| 101 | `.skilled/bin/bots.cjs:3441` | bots routines | `async function routinesVerb(rt, parsed, checkoutRoot, skil` | ok | — |
| 102 | `.skilled/bin/bots.cjs:3288` | child-read-refused | `async function runsVerb(rt, parsed, checkoutRoot, resolveE` | ok | — |
| 102 | `.skilled/bin/bots.cjs:3330` | .skilled/bin/bots.cjs:3288 | `async function runShowVerb(rt, parsed, checkoutRoot, resol` | ok | — |
| 103 | `.skilled/bin/bots.cjs:3395` | no-live-run | `async function stopVerb(rt, parsed, checkoutRoot, resolveE` | ok | — |
| 104 | `.skilled/bin/bots.cjs:3753` | bots ui | `async function uiVerb(parsed) {` | ok | — |
| 110 | `.skilled/bin/bots.cjs:3806` | bots schedule | `}` | stale | 3990 (resolveEnv in jobEnv) |
| 110 | `runtime/lib/installer.ts:1072` | .skilled/bin/bots.cjs:3806 | `export function jobEnv(input: { checkoutRoot: string; botI` | ok | — |
| 111 | `.skilled/bin/bots.cjs:786` | tsx | (blank) | stale | 798 (loadRuntimeOnce) |
| 111 | `.skilled/bin/bots.cjs:820` | inbox | `}` | stale | 842 (loadLight) |
| 111 | `.skilled/bin/bots.cjs:830` | .skilled/bin/bots.cjs:820 | `// the repository config and the installer, so a read neve` | stale | 844 (loadLight four-module set) |
| 111 | `.skilled/bin/bots.cjs:771` | runtimeModule | `return top.status === 0 ? top.stdout.trim() : start;` | stale | 783 (runtimeModule) |
| 112 | `.skilled/bin/bots.cjs:203` | — | `'                 the screen draws in the current terminal` | stale | 209 (exit-code usage line) |
| 112 | `runtime/lib/run-context.ts:39` | .skilled/bin/bots.cjs:203 | `export const EXIT_CODES = Object.freeze({` | ok | — |
| 114 | `.skilled/bin/bots.cjs:266` | stop | `// The stores a set may name, mirroring SecretBackend in t` | stale | 275 (VERB_SPECS) |
| 118 | `.skilled/bin/bots.cjs:2455` | [built: first-run-setup] | `return checked.value.exit;` | stale | 2562 (runSetupVerb) |
| 124 | `.skilled/bin/bots.cjs:2162` | bots grants | `if (io.signal.aborted) stop();` | stale | 2269 (grantsBarRefusal) |
| 124 | `.skilled/bin/bots.cjs:3710` | .skilled/bin/bots.cjs:2162 | `async function uiOpenWindow(io) {` | stale | 3893 (grants bar call in main) |
| 128 | `.skilled/bin/bots.cjs:3730` | bots ui | `child.once('spawn', () => resolve(null));` | stale | 3913 (setup dispatched before the runtime loads) |
| 128 | `scripts/setup-bootstrap.cjs:405` | tsx | `async function stageOne({ mode, json, tty, skilledTree, ch` | ok | — |
| 128 | `scripts/setup-bootstrap.cjs:372` | scripts/setup-bootstrap.cjs:405 | `if (!(await confirm(report.commands))) return { kind: 'wai` | ok | — |
| 128 | `.skilled/bin/bots.cjs:2492` | scripts/setup-bootstrap.cjs:372 | `* given, so this file passes the real table and a test pas` | stale | 2599 (first-run-setup load) |
| 128 | `runtime/lib/first-run-setup.ts:1076` | .skilled/bin/bots.cjs:2492 | `stateRoot: options.stateRoot,` | stale | 1161 (runSteps call) |
| 165 | `.skilled/bin/bots.cjs:771` | tsx | `return top.status === 0 ? top.stdout.trim() : start;` | stale | 783 (runtimeModule) |
| 166 | `scripts/bot-check.cjs:125` | scripts/bot-check.cjs ──▶ runtime/lib/ | `const lib = (name) => loader.import(join(RUNTIME_DIR, 'lib` | ok | — |
| 167 | `runtime/lib/runner.ts:48` | runtime/lib/ ──▶ system-deep-loop/runtime/ | `} from '../../../system-deep-loop/runtime/lib/deep-loop/lo` | ok | — |
| 167 | `runtime/lib/dispatch.ts:22` | runtime/lib/runner.ts:48 | (blank) | stale | 23 (deep-loop import) |
| 167 | `runtime/lib/result-ledger.ts:35` | runtime/lib/dispatch.ts:22 | `} from '../../../system-deep-loop/runtime/lib/mode-append-` | ok | — |
| 168 | `runtime/lib/repo-config.ts:82` | runtime/lib/repo-config.ts ──▶ sk-code | (blank) | stale | 86 (sk-code require) |
| 169 | `runtime/lib/isolation.ts:47` | runtime/lib/isolation.ts ──▶ sk-git | `export const NAMING_SCRIPT = resolve(import.meta.dirname, ` | ok | — |
| 170 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42` | .skilled/skills/system-skilled-bots/runtime/ | `pub fn production(skilled_tree: &Path, repo: &Path) -> Pro` | ok | — |
| 183 | `runtime/lib/repo-config.ts:21` | status-index | `export type Result<T> =` | ok | — |
| 184 | `runtime/lib/definition.ts:18` | workflow | `import { ISOLATION_VALUES } from './repo-config.js';` | ok | — |
| 185 | `runtime/lib/identity.ts:13` | status-index | `import { IDENTITY_PATTERN, readRepoConfig, repositoryIdent` | ok | — |
| 186 | `runtime/lib/actor.ts:21` | runner | `import type { Result } from './repo-config.js';` | ok | — |
| 187 | `runtime/lib/state-root.ts:25` | switches | `import { ALL_ACTION_KINDS } from './action-kind.js';` | ok | — |
| 188 | `runtime/lib/approval.ts:20` | runner | `import { writeStateAtomic } from '../../../system-deep-loo` | ok | — |
| 189 | `runtime/lib/action-kind.ts:11` | state-root | `import type { Result } from './repo-config.js';` | ok | — |
| 190 | `runtime/lib/approval-ladder.ts:15` | skill-proposal | `import type { ActionKind } from './action-kind.js';` | ok | — |
| 191 | `runtime/lib/run-record.ts:17` | status-index | `import { ALL_ACTION_KINDS } from './action-kind.js';` | ok | — |
| 192 | `runtime/lib/switches.ts:17` | status | `import { ensureIdentityState, identityStatePaths, isSafeSe` | ok | — |
| 193 | `runtime/lib/needs-you.ts:16` | status-index | `import { ACTION_MAX, ALL_ACTION_KINDS } from './action-kin` | ok | — |
| 194 | `runtime/lib/routine.ts:14` | status | `import type { Delivery, Trigger } from './definition.js';` | ok | — |
| 195 | `runtime/lib/routine-state.ts:16` | runner | `import { classifyAction, clipAction } from './action-kind.` | ok | — |
| 196 | `runtime/lib/contract.ts:15` | --json | `export const PAYLOAD_CONTRACT = 1;` | ok | — |
| 202 | `runtime/lib/memory.ts:16` | skills | `import { ensureMemoryFolder, identityStatePaths, isSafeSeg` | ok | — |
| 203 | `runtime/lib/skills.ts:15` | skill-proposal | `import { escapeReservedTags } from './memory.js';` | ok | — |
| 204 | `runtime/lib/skill-proposal.ts:18` | answer | `import { classifyAction, clipAction } from './action-kind.` | ok | — |
| 205 | `runtime/lib/secrets.ts:41` | runner | `import { identityStatePaths, STATE_DIR_MODE, STATE_FILE_MO` | ok | — |
| 206 | `runtime/lib/secret-matcher.ts:26` | runner | `export type SecretMatcher = {` | ok | — |
| 212 | `runtime/lib/cron-translator.ts:13` | status | `import { nextSlots } from './slot-lister.js';` | ok | — |
| 213 | `runtime/lib/slot-lister.ts:17` | status | `import type { CalendarEntry, Translation } from './cron-tr` | ok | — |
| 214 | `runtime/lib/slot-accounting.ts:23` | runner | `import { translateCronStarts } from './cron-translator.js'` | ok | — |
| 220 | `runtime/lib/runner.ts:49` | request-drain | `import { classifyAction, clipAction, declaredKinds, grantK` | ok | — |
| 221 | `runtime/lib/run-context.ts:19` | runner | `import { resolveIdentity } from './identity.js';` | ok | — |
| 223 | `runtime/lib/dispatch.ts:29` | skill-proposal | (blank) | stale | not resolved |
| 224 | `runtime/lib/posture.ts:21` | runner | `import { resolveIsolation } from './definition.js';` | ok | — |
| 225 | `runtime/lib/apps.ts:19` | runner | `import type { Result } from './repo-config.js';` | ok | — |
| 226 | `runtime/lib/isolation.ts:40` | runner | `import type { RepoConfig, Result } from './repo-config.js'` | ok | — |
| 227 | `runtime/lib/result-ledger.ts:36` | runner | `import { STATE_DIR_MODE } from './state-root.js';` | ok | — |
| 228 | `runtime/lib/delivery.ts:32` | runner | `import { enqueueChannel, noticeKey, promptForm, splitChatT` | ok | — |
| 234 | `runtime/lib/request-record.ts:27` | status | `import { IDENTITY_PATTERN } from './repo-config.js';` | ok | — |
| 235 | `runtime/lib/request-queue.ts:33` | status | `import { definitionPath, readDefinition } from './definiti` | ok | — |
| 236 | `runtime/lib/request-drain.ts:39` | installer | `// library caller that is not the launchd-started drain jo` | ok | — |
| 237 | `runtime/lib/answer.ts:42` | channel-whatsapp | `import { classifyAction, clipAction } from './action-kind.` | ok | — |
| 238 | `runtime/lib/conversation.ts:17` | request-drain | `import { appendFileSync, closeSync, constants as fsConstan` | ok | — |
| 244 | `runtime/lib/channel.ts:16` | status | `import { channelFolder, ensureChannelState, STATE_DIR_MODE` | ok | — |
| 245 | `runtime/lib/channel-link.ts:16` | channel-whatsapp | `import { normalizeActor } from './actor.js';` | ok | — |
| 246 | `runtime/lib/channel-approval.ts:15` | channel-whatsapp | `import { enqueueChannel, listQueueEntries, promptEditKey, ` | ok | — |
| 247 | `runtime/lib/channel-queue.ts:18` | delivery | `import { BUTTON_LABEL_MAX, CAPABILITY_MATRIX, CHANNEL_NAME` | ok | — |
| 248 | `runtime/lib/channel-terminal.ts:21` | request-queue | `import { answerItem } from './answer.js';` | ok | — |
| 249 | `runtime/lib/channel-telegram.ts:32` | channel-setup | `import { answerItem } from './answer.js';` | ok | — |
| 250 | `runtime/lib/channel-slack.ts:31` | channel-setup | `import { answerItem } from './answer.js';` | ok | — |
| 251 | `runtime/lib/channel-signal.ts:34` | channel-setup | `import { answerItem } from './answer.js';` | ok | — |
| 252 | `runtime/lib/channel-whatsapp.ts:33` | channel-setup | `import { answerItem } from './answer.js';` | ok | — |
| 258 | `runtime/lib/installer.ts:54` | status | `import { PINNED_OPERATOR_ENV, resolveActor } from './actor` | ok | — |
| 259 | `runtime/lib/plist-render.ts:28` | runner | `import { PINNED_OPERATOR_ENV } from './actor.js';` | ok | — |
| 260 | `runtime/lib/label.ts:16` | status | `import { CONFIGURED_CHANNELS } from './channel.js';` | ok | — |
| 261 | `runtime/lib/launchctl-print.ts:16` | status | `import { defaultSeams } from './installer.js';` | ok | — |
| 267 | `runtime/lib/channel-setup.ts:17` | channel setup | `import { channelLockFile, readChannelConfig, readListenerH` | ok | — |
| 268 | `runtime/lib/setup-steps.ts:15` | first-run-setup | `import { withStateLock } from './channel.js';` | ok | — |
| 269 | `runtime/lib/host-tools.ts:36` | installer | `export const HOST_TOOLS: Readonly<Record<'signal-cli' \| '` | ok | — |
| 275 | `runtime/lib/status-index.ts:23` | status | `import { identityKey } from './identity.js';` | ok | — |
| 276 | `runtime/lib/status.ts:27` | system-deep-loop | `import { buildActivity } from './activity.js';` | ok | — |
| 277 | `runtime/lib/activity.ts:20` | status | `import type { IndexSnapshot, RunSummary } from './status-i` | ok | — |
| 278 | `runtime/lib/run-history.ts:17` | run-record | `import { readRunRecord } from './run-record.js';` | ok | — |
| 279 | `runtime/lib/better-sqlite3.d.ts:12` | better-sqlite3 | `declare module 'better-sqlite3' {` | ok | — |
| 281 | `.skilled/bin/bots.cjs:786` | conversation | (blank) | stale | 798 (loadRuntimeOnce) |
| 281 | `.skilled/bin/bots.cjs:832` | needs-you | `const LIGHT_VERBS = new Map([` | ok | — |
| 281 | `.skilled/bin/bots.cjs:1658` | channel-approval | `}` | stale | 1765 (channel group load) |
| 281 | `.skilled/bin/bots.cjs:1861` | .skilled/bin/bots.cjs:1658 | `const [name, conversation, text] = parsed.args.slice(1);` | stale | 1968 (transport row load) |
| 281 | `.skilled/bin/bots.cjs:3072` | contract | `// exit code the plain verb prints. It writes only to io, ` | stale | 3179 (read verbs: status, repo-config, state-root) |
| 281 | `.skilled/bin/bots.cjs:3189` | .skilled/bin/bots.cjs:3072 | `// The state root the installed jobs use, resolved under t` | stale | 3179 (read-verb load; 3189 is a comment inside it) |
| 281 | `.skilled/bin/bots.cjs:3345` | .skilled/bin/bots.cjs:3189 | `} catch (error) {` | stale | 3452 (read verbs: definition and the rest) |
| 281 | `.skilled/bin/bots.cjs:2921` | routine | `const chunk = Buffer.alloc(4096);` | stale | 3028 (schedule preview: definition, cron-translator, routine) |
| 281 | `.skilled/bin/bots.cjs:2304` | setup-steps | `function confirmChange(commands, io) {` | stale | 2411 (channel-setup + setup-steps load) |
| 281 | `.skilled/bin/bots.cjs:2492` | first-run-setup | `* given, so this file passes the real table and a test pas` | stale | 2599 (first-run-setup load) |
| 281 | `.skilled/bin/bots.cjs:2613` | event-poll-clickup | `const jobsFor = io.jobsFor ?? ((tree) => channelSetup.inst` | stale | 2720 (event-intake load) |
| 281 | `.skilled/bin/bots.cjs:2630` | .skilled/bin/bots.cjs:2613 | `stderr.write(question);` | stale | 2737 (event-poll-clickup load) |
| 281 | `.skilled/bin/bots.cjs:1939` | delivery | `io.stderr.write(`${describeRefusal(result)}\n`);` | stale | 2048 (terminal channel adds run-record, delivery) |
| 294 | `runtime/lib/injection-scan.ts:85` | runtime/lib/injection-scan.ts | `export function scanInboundText(text: string): InjectionWa` | ok | — |
| 295 | `runtime/lib/systemd-render.ts:135` | runtime/lib/systemd-render.ts | `export function parsePlistXml(text: string): Result<Record` | ok | — |
| 295 | `runtime/lib/systemd-render.ts:207` | runtime/lib/systemd-render.ts:135 | `export function renderSystemdUnits(job: Record<string, unk` | ok | — |
| 296 | `runtime/lib/systemd-seams.ts:90` | systemctl --user | `export function systemdSeams(input: SystemdSeamInput): Omi` | ok | — |
| 297 | `scripts/bots-ui-release.cjs:94` | scripts/bots-ui-release.cjs | `*/` | stale | not resolved |
| 297 | `scripts/bots-ui-release.cjs:177` | scripts/bots-ui-release.cjs:94 | `}` | stale | 153 (attestation causes) |
| 298 | `scripts/capability-report.cjs:116` | scripts/capability-report.cjs | `function buildReport(input) {` | ok | — |
| 300 | `runtime/lib/channel-setup.ts:992` | assets/channels/ | `function manualLines(channel: ConfiguredChannel): string[]` | ok | — |
| 300 | `runtime/lib/channel-setup.ts:1020` | runtime/lib/channel-setup.ts:992 | `function slackCreateLink(): string \| null {` | ok | — |
| 302 | `runtime/lib/channel-telegram.ts:594` | M17 | `} else if (reset === 'reset') {` | ok | — |
| 302 | `runtime/lib/channel-link.ts:121` | runtime/lib/channel-telegram.ts:594 | `export function mayStartFromChat(stateRoot: string, identi` | ok | — |
| 302 | `runtime/lib/dispatch.ts:550` | REQUEST_UNTRUSTED_LABEL | (blank) | stale | not resolved |
| 302 | `runtime/lib/request-record.ts:341` | renderEventFields | `// ───────────────────────────────────────────────────────` | ok | — |
| 304 | `runtime/lib/first-run-setup.ts:147` | first-run-setup.ts | `/** The bot id rule the gallery and the definition parser ` | ok | — |
| 308 | `runtime/lib/channel.ts:764` | channel.ts | `export function readListenerHealth(stateRoot: string, iden` | ok | — |
| 308 | `runtime/lib/status.ts:567` | runtime/lib/channel.ts:764 | `const counts = new Map<string, number>();` | ok | — |
| 312 | `runtime/lib/channel-setup.ts:1087` | setup.json | `return runSteps({` | ok | — |
| 312 | `runtime/lib/channel-setup.ts:1115` | runtime/lib/channel-setup.ts:1087 | `const checked = await checkSteps({` | ok | — |
| 312 | `runtime/lib/channel-setup.ts:1148` | runtime/lib/channel-setup.ts:1115 | `const checked = await checkSteps({` | ok | — |
| 312 | `runtime/lib/setup-steps.ts:374` | runtime/lib/channel-setup.ts:1148 | `export async function runSteps(input: {` | ok | — |
| 312 | `runtime/lib/channel-setup.ts:17` | host-tools.ts | `import { channelLockFile, readChannelConfig, readListenerH` | ok | — |
| 312 | `runtime/lib/channel-setup.ts:373` | runtime/lib/channel-setup.ts:17-42 | `function probeStep(options: ChannelSetupOptions, base: str` | ok | — |
| 312 | `runtime/lib/first-run-setup.ts:1076` | first-run-setup.ts | `stateRoot: options.stateRoot,` | stale | 1161 (runSteps call) |
| 313 | `runtime/lib/first-run-setup.ts:710` | assets/recipes/ | `};` | stale | 727 (options.checker) |
| 313 | `runtime/lib/first-run-setup.ts:147` | runtime/lib/first-run-setup.ts:710 | `/** The bot id rule the gallery and the definition parser ` | ok | — |
| 315 | `runtime/lib/needs-you.ts:599` | approval-ladder.ts | `export function checkStandingGrant(stateRoot: string, iden` | ok | — |
| 315 | `runtime/lib/approval-ladder.ts:77` | runtime/lib/needs-you.ts:599-600 | `export function decideApproval(input: { kind: ActionKind; ` | ok | — |
| 315 | `runtime/lib/answer.ts:463` | state-root.ts | `if (state === 'open') {` | ok | — |
| 316 | `runtime/lib/answer.ts:243` | skills.ts | `const installed = installProposalDraft({ stateRoot: contex` | ok | — |
| 316 | `runtime/lib/skill-proposal.ts:24` | runtime/lib/answer.ts:243 | `import { checkSkillSize, loadSkills, SKILL_NAME_PATTERN } ` | ok | — |
| 316 | `runtime/lib/skill-proposal.ts:692` | runtime/lib/skill-proposal.ts:24 | `export function installProposalDraft(input: {` | ok | — |
| 318 | `runtime/lib/routine.ts:190` | slot-accounting.ts | `*` | stale | 208 (cronExpressions) |
| 318 | `runtime/lib/cron-translator.ts:386` | runtime/lib/routine.ts:190 | `export function translateCronStarts(expressions: readonly ` | ok | — |
| 318 | `runtime/lib/installer.ts:821` | runtime/lib/cron-translator.ts:386 | `const expressions = cronExpressions(definition.value.routi` | ok | — |
| 318 | `runtime/lib/runner.ts:1177` | runtime/lib/installer.ts:821 | `const runId = newRunId();` | stale | 1281 (recordScheduledFire) |
| 318 | `runtime/lib/definition.ts:420` | cursor | `for (const key of ['sandbox', 'secrets', 'precheck', 'post` | stale | 408 (raw.cursor) |
| 319 | `runtime/lib/event-poll-clickup.ts:464` | request-queue.ts | `export function startPollSchedule(options: PollScheduleOpt` | ok | — |
| 319 | `runtime/lib/event-intake.ts:695` | runtime/lib/event-poll-clickup.ts:464 | `export function pollStartExpressions(checkoutRoot: string,` | ok | — |
| 319 | `.skilled/bin/bots.cjs:2631` | runtime/lib/event-intake.ts:695 | `return readLine().replace(/\r+$/, '');` | stale | 2737 (event-poll-clickup load) |
| 324 | `runtime/lib/state-root.ts:119` | ${XDG_STATE_HOME:-$HOME/.local/state}/system | `export function userStateRoot(config: Pick<RepoConfig, 'st` | ok | — |
| 324 | `runtime/lib/state-root.ts:175` | runtime/lib/state-root.ts:119 | `export function ensureIdentityState(stateRoot: string, ide` | ok | — |
| 324 | `runtime/lib/state-root.ts:134` | state-root.ts | `export function identityStatePaths(stateRoot: string, iden` | ok | — |
| 359 | `runtime/lib/state-root.ts:39` | .skilled/skills/.state/system-skilled-bots/< | `export const RUN_ROOT_RELATIVE = join('.skilled', 'skills'` | ok | — |
| 359 | `runtime/lib/state-root.ts:788` | runtime/lib/state-root.ts:39 | `export function runFolderPath(skilledTree: string, identit` | ok | — |
| 363 | `runtime/lib/state-root.ts:57` | request-queue.ts | `export const REQUEST_FOLDERS = ['inbox', 'tmp', 'claimed',` | ok | — |
| 363 | `runtime/lib/request-queue.ts:189` | runtime/lib/state-root.ts:57 | `// 3. ENQUEUE` | ok | — |
| 364 | `runtime/lib/runner.ts:349` | runner.ts | `// 2. CONTEXT & PATHS` | ok | — |
| 365 | `runtime/lib/switches.ts:59` | switches.ts | `export function setSwitch(stateRoot: string, identity: str` | ok | — |
| 366 | `runtime/lib/needs-you.ts:344` | answer.ts | `export function writeNeedsYouItem(stateRoot: string, item:` | ok | — |
| 366 | `runtime/lib/answer.ts:371` | runtime/lib/needs-you.ts:344 | `const lock = acquireItemLock(stateRoot, identity, input.it` | ok | — |
| 366 | `runtime/lib/needs-you.ts:627` | runtime/lib/answer.ts:371 | `const lock = acquireItemLock(input.stateRoot, input.item.i` | ok | — |
| 366 | `runtime/lib/needs-you.ts:763` | runtime/lib/needs-you.ts:627 | `export function acquireItemLock(stateRoot: string, identit` | ok | — |
| 367 | `runtime/lib/run-record.ts:508` | runner.ts | `\|\| Object.keys(workflow).length !== 2` | stale | 574 (writeRunRecord) |
| 368 | `runtime/lib/state-root.ts:529` | installer.ts | `export function installFile(stateRoot: string, identity: s` | ok | — |
| 369 | `runtime/lib/approval.ts:96` | approval.ts | (blank) | stale | 121 (approveDefinition) |
| 370 | `runtime/lib/state-root.ts:335` | state-root.ts | `export function workflowApprovalFile(stateRoot: string, id` | ok | — |
| 370 | `runtime/lib/state-root.ts:346` | runtime/lib/state-root.ts:335 | `export function readWorkflowApproval(stateRoot: string, id` | ok | — |
| 371 | `runtime/lib/chain.ts:213` | request-drain.ts | `export function chainRunFile(stateRoot: string, identity: ` | ok | — |
| 371 | `runtime/lib/chain.ts:347` | runtime/lib/chain.ts:213 | `export function withChainLock<T>(stateRoot: string, identi` | ok | — |
| 372 | `runtime/lib/slot-accounting.ts:215` | slot-accounting.ts | `export function recordScheduledFire(input: ScheduledFireIn` | ok | — |
| 373 | `runtime/lib/routine-state.ts:101` | routine-state.ts | `export function routineStateFile(stateRoot: string, identi` | ok | — |
| 374 | `runtime/lib/memory.ts:76` | memory.ts | `export function botMemoryFile(stateRoot: string, identity:` | ok | — |
| 374 | `runtime/lib/state-root.ts:166` | runtime/lib/memory.ts:76 | `export function sharedMemoryFile(stateRoot: string): strin` | ok | — |
| 375 | `runtime/lib/secrets.ts:811` | secrets.ts | `*   the other backend survived, or a refusal naming why no` | ok | — |
| 376 | `runtime/lib/skill-proposal.ts:88` | skill-proposal.ts | `export function proposalFolder(stateRoot: string, identity` | ok | — |
| 377 | `runtime/lib/conversation.ts:105` | conversation.ts | `export function conversationFile(stateRoot: string, identi` | ok | — |
| 378 | `runtime/lib/state-root.ts:308` | runner.ts | `export function receiptFolder(stateRoot: string, identity:` | ok | — |
| 379 | `runtime/lib/state-root.ts:318` | delivery.ts | `export function deliveryClaimFolder(stateRoot: string, ide` | ok | — |
| 380 | `runtime/lib/channel.ts:691` | channel.ts | `export function acquireListenLease(` | ok | — |
| 381 | `runtime/lib/channel-link.ts:398` | channel-link.ts | `export function startLink(input: StartLinkInput): ChannelR` | ok | — |
| 381 | `runtime/lib/channel-link.ts:139` | runtime/lib/channel-link.ts:398 | `export function rosterAdd(` | ok | — |
| 382 | `runtime/lib/channel-approval.ts:308` | channel-approval.ts | `export function writePromptEntry(input: {` | ok | — |
| 383 | `runtime/lib/channel-queue.ts:382` | channel-queue.ts | `export function enqueueChannel(input: EnqueueInput): Chann` | ok | — |
| 384 | `runtime/lib/state-root.ts:653` | installer.ts | `export function drainBackoffFile(stateRoot: string, identi` | ok | — |
| 384 | `runtime/lib/state-root.ts:662` | runtime/lib/state-root.ts:653 | `export function agentLogFile(stateRoot: string, identity: ` | ok | — |
| 385 | `runtime/lib/status-index.ts:683` | status-index.ts | `}` | stale | not resolved |
| 386 | `runtime/lib/state-root.ts:758` | installer.ts | `export function registerRoot(stateRoot: string, identity: ` | ok | — |
| 387 | `runtime/lib/result-ledger.ts:140` | result-ledger.ts | `export function openResultLedger(input: OpenResultLedgerIn` | ok | — |
| 388 | `runtime/lib/state-root.ts:837` | runner.ts | `export function resolveRunFolder(input: RunFolderInput): R` | ok | — |
| 389 | `runtime/lib/state-root.ts:232` | setup-steps.ts | `export function setupFile(stateRoot: string, identity: str` | ok | — |
| 389 | `runtime/lib/state-root.ts:242` | runtime/lib/state-root.ts:232 | `export function setupLockFile(stateRoot: string, identity:` | ok | — |
| 389 | `runtime/lib/setup-steps.ts:251` | runtime/lib/state-root.ts:242 | `export function updateSetupScope(` | ok | — |
| 395 | `runtime/lib/setup-steps.ts:28` | first-run-setup.ts | `export const FIRST_RUN_SCOPE = 'first-run';` | ok | — |
| 396 | `runtime/lib/state-root.ts:375` | needs-you.ts | `export function grantsFolder(stateRoot: string, identity: ` | ok | — |
| 396 | `runtime/lib/state-root.ts:441` | runtime/lib/state-root.ts:375-377 | `export function readLiveGrant(stateRoot: string, identity:` | ok | — |
| 401 | `runtime/lib/state-root.ts:560` | event-poll-clickup.ts | `export function cursorFile(stateRoot: string, identity: st` | ok | — |
| 401 | `runtime/lib/event-poll-clickup.ts:127` | runtime/lib/state-root.ts:560 | `export function pollCursorFile(stateRoot: string, identity` | ok | — |
| 411 | `mode-registry.json:23` | /doctor:bots | `"workflowMode": "skilled-bot-creation",` | ok | — |
| 411 | `mode-registry.json:35` | mode-registry.json:23 | `"command": "/bots:create",` | ok | — |
| 412 | `mode-registry.json:43` | node .skilled/bin/bots.cjs | `"workflowMode": "skilled-bot-execution",` | ok | — |
| 413 | `mode-registry.json:63` | node .skilled/bin/bots.cjs | `"workflowMode": "skilled-bot-scheduling",` | ok | — |
| 414 | `mode-registry.json:83` | /bots:status | `"workflowMode": "skilled-bot-status",` | ok | — |
| 414 | `mode-registry.json:90` | mode-registry.json:83 | `"bashAllowlist": ["node .skilled/bin/bots.cjs status", "no` | ok | — |
| 416 | `mode-registry.json:38` | metadata | `"routingClass": "metadata",` | ok | — |
| 416 | `ROUTER.md:101` | hub-router.json | (blank) | stale | 108 |
| 416 | `hub-router.json:7` | ROUTER.md:101 | `"tieBreak": ["skilled-bot-status", "skilled-bot-creation",` | ok | — |
| 416 | `hub-router.json:5` | hub-router.json:7 | `"defaultMode": null,` | ok | — |
| 417 | `.skilled/skills/system-skilled-advisor/runtime/scripts/command-bridges/command-bridges.generated.json:13` | confirm | `"id": "command-bots-create",` | ok | — |
| 418 | `SKILL.md:31` | bots answer | ``bots inbox` belongs to status and `bots answer` belongs t` | ok | — |
| 418 | `ROUTER.md:112` | SKILL.md:31 | `"Name the bot outcome: write a BOT.md, run a bot, change i` | ok | — |
| 419 | `graph-metadata.json:10` | system-skilled-doctor | `"target": "system-deep-loop",` | ok | — |
| 419 | `graph-metadata.json:18` | graph-metadata.json:10 | `"target": "system-skilled-doctor",` | ok | — |
| 425 | `.skilled/bin/bots.cjs:2556` | — | `* process with fake seams.` | ok | — |
| 452 | `.skilled/bin/bots.cjs:907` | enqueueCommit | `}` | stale | 903 (enqueueCommit) |
| 452 | `.skilled/bin/bots.cjs:891` | .skilled/bin/bots.cjs:907 | `function writeRefusal(stream, rt, result, json, prose = de` | stale | 919 (enqueueFromCheckout) |
| 452 | `runtime/lib/request-queue.ts:189` | inbox/ | `// 3. ENQUEUE` | ok | — |
| 452 | `runtime/lib/request-record.ts:38` | resume | `export const REQUEST_KINDS = ['run', 'resume'] as const;` | ok | — |
| 454 | `runtime/lib/request-queue.ts:591` | notBefore | `return null;` | ok | — |
| 454 | `runtime/lib/request-drain.ts:473` | runtime/lib/request-queue.ts:591 | `}` | stale | 587 (drainQueue) |
| 454 | `runtime/lib/request-queue.ts:516` | runtime/lib/request-drain.ts:473 | `const owner = parsed as { pid?: unknown; startToken?: unkn` | ok | — |
| 454 | `.skilled/bin/bots.cjs:962` | runtime/lib/request-queue.ts:516 | `process.stderr.write(`${describeRefusal(result)}\n`);` | stale | not resolved |
| 454 | `runtime/lib/request-queue.ts:48` | notBefore | `/** A request is attempted at most this many times in tota` | ok | — |
| 454 | `runtime/lib/request-queue.ts:614` | runtime/lib/request-queue.ts:48 | `}` | stale | not resolved |
| 454 | `runtime/lib/request-drain.ts:150` | notBefore | `export const TARGET_MISMATCH_REASON = 'target-mismatch';` | ok | — |
| 454 | `runtime/lib/request-queue.ts:631` | runtime/lib/request-drain.ts:150 | `}` | stale | not resolved |
| 454 | `runtime/lib/request-queue.ts:581` | runtime/lib/request-queue.ts:631 | `* from before owners were recorded has no sidecar, so only` | ok | — |
| 454 | `runtime/lib/request-drain.ts:221` | <request id> deferred | `export function routeOutcome(outcome: RunOutcome): Route {` | ok | — |
| 454 | `runtime/lib/request-queue.ts:64` | wait-bound | `*/` | stale | not resolved |
| 454 | `runtime/lib/request-drain.ts:542` | runtime/lib/request-queue.ts:64 | `* the steps now ready. A plain queued run of a workflow's ` | ok | — |
| 454 | `runtime/lib/request-drain.ts:535` | runtime/lib/request-drain.ts:542 | `}` | stale | not resolved |
| 454 | `runtime/lib/request-drain.ts:545` | runtime/lib/request-drain.ts:535 | `*` | stale | not resolved |
| 454 | `runtime/lib/request-drain.ts:553` | runtime/lib/request-drain.ts:545 | `const { link, read } = chained;` | ok | — |
| 454 | `.skilled/bin/bots.cjs:945` | runtime/lib/request-drain.ts:553 | `}` | stale | not resolved |
| 456 | `runtime/lib/request-record.ts:47` | bots chat | `export const COMMIT_SOURCE = 'git-commit';` | ok | — |
| 456 | `runtime/lib/conversation.ts:36` | runtime/lib/request-record.ts:47 | `export const CHAT_SOURCE = 'chat';` | ok | — |
| 456 | `runtime/lib/request-record.ts:44` | resume | `export const ANSWER_SOURCE = 'answer';` | ok | — |
| 456 | `runtime/lib/chain.ts:37` | chain | `export const CHAIN_SOURCE = 'chain';` | ok | — |
| 456 | `runtime/lib/runner.ts:226` | continue | `export const CONTINUE_SOURCE = 'continue';` | ok | — |
| 462 | `runtime/lib/runner.ts:5` | runBot | `// Runs one bot once, in a fixed order: approval, disable ` | ok | — |
| 462 | `runtime/lib/run-context.ts:49` | runtime/lib/runner.ts:5 | (blank) | stale | 51 (REFUSAL_CAUSES) |
| 485 | `runtime/lib/approval.ts:129` | — | `approvedBy: input.by,` | ok | — |
| 486 | `runtime/lib/needs-you.ts:503` | — | `export function holdForBot(stateRoot: string, identity: st` | ok | — |
| 487 | `runtime/lib/runner.ts:331` | bots activity | `/** What a scheduled fire stood for; absent for every othe` | ok | — |
| 487 | `runtime/lib/runner.ts:1280` | runtime/lib/runner.ts:331 | `if (request.kind === 'scheduled') {` | ok | — |
| 487 | `runtime/lib/runner.ts:1282` | runtime/lib/runner.ts:1280 | `stateRoot: context.stateRoot,` | ok | — |
| 487 | `runtime/lib/runner.ts:511` | runtime/lib/runner.ts:1282 | `const written = writeRunRecord(stateRoot, record);` | ok | — |
| 487 | `runtime/lib/runner.ts:161` | runtime/lib/runner.ts:511 | `/** How long a timed-out precheck's group has to exit on S` | ok | — |
| 487 | `runtime/lib/runner.ts:1317` | runtime/lib/runner.ts:161 | `seed.answeredBy = resumeItem.answer?.by ?? null;` | ok | — |
| 487 | `runtime/lib/runner.ts:342` | runtime/lib/runner.ts:1317 | `latenessSeconds: number \| null;` | ok | — |
| 488 | `runtime/lib/posture.ts:83` | — | `export function validatePosture(` | ok | — |
| 489 | `runtime/lib/secrets.ts:946` | — | `* @returns The value, or a refusal naming why it could not` | ok | — |
| 489 | `runtime/lib/dispatch.ts:333` | runtime/lib/secrets.ts:946 | `}` | stale | 407 (findSecretLiteral) |
| 490 | `runtime/lib/isolation.ts:496` | — | `export function createBotWorktree(input: CreateWorktreeInp` | ok | — |
| 491 | `runtime/lib/dispatch.ts:764` | — | `* prints JSON events carries the marker inside a JSON stri` | stale | 890 (dispatchHeadless) |
| 491 | `runtime/lib/dispatch.ts:583` | runtime/lib/dispatch.ts:764 | `memoryBlocks?: readonly string[];` | stale | 691 (buildGuardEnv) |
| 492 | `runtime/lib/dispatch.ts:50` | — | (blank) | stale | 52 (DECISION_MARKER) |
| 492 | `runtime/lib/runner.ts:1709` | runtime/lib/dispatch.ts:50 | `const treeCopy = writeRunUtcpConfig({ runFolder: runFolder` | stale | 1931 (writeNeedsYouItem) |
| 493 | `runtime/lib/result-ledger.ts:256` | — | `export async function sendResultEvent(ledger: Pick<ResultL` | ok | — |
| 494 | `runtime/lib/delivery.ts:335` | — | `* and recorded as `claimed` before the sender runs, then r` | ok | — |
| 498 | `runtime/lib/runner.ts:1041` | runtime/lib/runner.ts | `const current = workingPlaceLine(place);` | stale | 1150 (runBot) |
| 499 | `runtime/lib/dispatch.ts:480` | runtime/lib/dispatch.ts | `* The prompt line that names where a run works. Built in o` | stale | 573 (buildBotPrompt) |
| 500 | `runtime/lib/request-drain.ts:473` | runtime/lib/request-drain.ts | `}` | stale | 587 (drainQueue) |
| 526 | `.skilled/bin/bots.cjs:970` | terminal | `// A light load leaves the drain module out, so the line f` | stale | 981 (answerVerb) |
| 526 | `runtime/lib/channel-telegram.ts:560` | channel:telegram | `surface: `channel:${CHANNEL}`,` | ok | — |
| 526 | `runtime/lib/answer.ts:478` | runtime/lib/channel-telegram.ts:560 | `const written = writeNeedsYouItem(stateRoot, item);` | ok | — |
| 526 | `runtime/lib/answer.ts:5` | runtime/lib/answer.ts:478 | `// `bots answer` is how a parked run continues: it records` | ok | — |
| 526 | `runtime/lib/answer.ts:11` | runtime/lib/answer.ts:5 | `// sends the request; because the key is the item id, send` | ok | — |
| 556 | `runtime/lib/channel-telegram.ts:484` | bots channel listen | `const link = resolveLink(options.stateRoot, options.identi` | ok | — |
| 556 | `runtime/lib/channel-telegram.ts:535` | runtime/lib/channel-telegram.ts:484 | `const outcome = answerFromChat({` | ok | — |
| 556 | `runtime/lib/channel-telegram.ts:625` | runtime/lib/channel-telegram.ts:535 | `replyText = stored.value.reply;` | ok | — |
| 556 | `runtime/lib/channel-telegram.ts:594` | M17 | `} else if (reset === 'reset') {` | ok | — |
| 556 | `runtime/lib/conversation.ts:849` | runtime/lib/channel-telegram.ts:594 | `export function storeChannelMessage(input: {` | ok | — |
| 558 | `runtime/lib/conversation.ts:125` | -t<thread> | `export function channelConversationId(channel: string, cha` | ok | — |
| 558 | `runtime/lib/channel-slack.ts:696` | runtime/lib/conversation.ts:125 | `chatId: String(event.channel ?? ''),` | ok | — |
| 558 | `runtime/lib/channel-telegram.ts:681` | runtime/lib/channel-slack.ts:696 | `chatId: String(chat?.id ?? ''),` | ok | — |
| 558 | `runtime/lib/conversation.ts:849` | runtime/lib/channel-telegram.ts:681 | `export function storeChannelMessage(input: {` | ok | — |
| 558 | `runtime/lib/channel-telegram.ts:606` | runtime/lib/conversation.ts:849 | `const targetBot = addressedBot(options.checkoutRoot, token` | ok | — |
| 558 | `runtime/lib/conversation.ts:826` | /reset | `export function resetCommand(text: string, ownName: string` | ok | — |
| 558 | `runtime/lib/channel-telegram.ts:594` | runtime/lib/conversation.ts:826 | `} else if (reset === 'reset') {` | ok | — |
| 558 | `runtime/lib/request-drain.ts:301` | runtime/lib/channel-telegram.ts:594 | `* the order they were stored. A request that names no stor` | ok | — |
| 558 | `runtime/lib/conversation.ts:708` | runtime/lib/request-drain.ts:301 | `export function renderDispatchBlock(conversationId: string` | ok | — |
| 558 | `runtime/lib/conversation.ts:679` | runtime/lib/conversation.ts:708 | `export function cutNote(count: number): string {` | ok | — |
| 558 | `runtime/lib/channel-queue.ts:176` | message_thread_id | `export function chatTarget(channel: string, chatId: string` | ok | — |
| 558 | `runtime/lib/delivery.ts:395` | runtime/lib/channel-queue.ts:176 | `entry.evidence = 'withheld: secret-in-output';` | stale | none; threads live in request-queue/channel-queue.ts:176 |
| 558 | `runtime/lib/channel-slack.ts:991` | runtime/lib/delivery.ts:395 | `// A run started from a thread answers in that thread. Oth` | ok | — |
| 558 | `runtime/lib/channel-telegram.ts:910` | runtime/lib/channel-slack.ts:991 | `const payload: Record<string, unknown> = { chat_id: intent` | ok | — |
| 560 | `runtime/lib/channel-queue.ts:382` | delivery.ts | `export function enqueueChannel(input: EnqueueInput): Chann` | ok | — |
| 560 | `runtime/lib/channel-queue.ts:718` | runtime/lib/channel-queue.ts:382 | `export async function drainQueue(input: DrainInput): Promi` | ok | — |
| 564 | `.skilled/bin/bots.cjs:3777` | --schedule-index | `contract: await readPayloadContract(),` | stale | 3961 (--schedule-index gate) |
| 564 | `runtime/lib/slot-accounting.ts:152` | .skilled/bin/bots.cjs:3777 | `export function accountFire(input: AccountInput): Result<F` | ok | — |
| 564 | `runtime/lib/plist-render.ts:184` | runtime/lib/slot-accounting.ts:152 | `export function botProgramArguments(input: Pick<BotPlistIn` | ok | — |
| 572 | `runtime/lib/installer.ts:5` | launchctl | `// The one module that writes a job file into ~/Library/La` | ok | — |
| 572 | `runtime/lib/installer.ts:490` | runtime/lib/installer.ts:5 | `export function defaultSeams(platform: NodeJS.Platform = p` | ok | — |
| 572 | `runtime/lib/installer.ts:632` | runtime/lib/installer.ts:490 | `function preflight(input: InstallInput, seams: InstallerSe` | ok | — |
| 572 | `runtime/lib/installer.ts:636` | runtime/lib/installer.ts:632 | `const agent: Preflight['agent'] = input.botId === DRAIN_ID` | ok | — |
| 572 | `runtime/lib/installer.ts:765` | runtime/lib/installer.ts:636 | `if (agent === 'intake') {` | ok | — |
| 572 | `runtime/lib/installer.ts:771` | runtime/lib/installer.ts:765 | `if (agent === 'daemon' \|\| agent === 'tunnel') {` | ok | — |
| 572 | `runtime/lib/installer.ts:13` | bots enable | `// A first install is held disabled. The hold is the sched` | ok | — |
| 572 | `runtime/lib/installer.ts:1537` | runtime/lib/installer.ts:13 | `* now become the ones the bot's unattended runs may use, s` | ok | — |
| 574 | `runtime/lib/label.ts:214` | parseLabel | `export function parseLabel(label: string): Result<ParsedLa` | ok | — |
| 578 | `runtime/lib/label.ts:132` | bots run <id> --schedule-index <n> --repo <p | `export function buildBotLabel(identity: string, botId: str` | ok | — |
| 578 | `runtime/lib/plist-render.ts:184` | runtime/lib/label.ts:132 | `export function botProgramArguments(input: Pick<BotPlistIn` | ok | — |
| 578 | `runtime/lib/plist-render.ts:371` | runtime/lib/plist-render.ts:184 | `export function renderBotPlist(input: BotPlistInput): Resu` | ok | — |
| 579 | `runtime/lib/label.ts:142` | requests/inbox/ | `export function buildDrainLabel(identity: string): Result<` | ok | — |
| 579 | `runtime/lib/plist-render.ts:200` | runtime/lib/label.ts:142 | `export function drainProgramArguments(input: Pick<DrainPli` | ok | — |
| 579 | `runtime/lib/plist-render.ts:408` | runtime/lib/plist-render.ts:200 | `export function renderDrainPlist(input: DrainPlistInput): ` | ok | — |
| 579 | `runtime/lib/installer.ts:205` | runtime/lib/plist-render.ts:408 | `export const DRAIN_THROTTLE_SECONDS = 60;` | ok | — |
| 580 | `runtime/lib/label.ts:153` | bots channel listen <channel> | `export function buildListenLabel(identity: string, channel` | ok | — |
| 580 | `runtime/lib/plist-render.ts:449` | runtime/lib/label.ts:153 | `export function renderListenPlist(input: ListenPlistInput)` | ok | — |
| 580 | `runtime/lib/plist-render.ts:469` | runtime/lib/plist-render.ts:449 | `RunAtLoad: true,` | ok | — |
| 580 | `runtime/lib/installer.ts:208` | runtime/lib/plist-render.ts:469 | `export const LISTEN_THROTTLE_SECONDS = 60;` | ok | — |
| 581 | `runtime/lib/label.ts:167` | [built: channel-setup] | `export function buildDaemonLabel(identity: string, channel` | ok | — |
| 581 | `runtime/lib/plist-render.ts:257` | runtime/lib/label.ts:167 | `export function daemonProgramArguments(input: Pick<DaemonP` | ok | — |
| 581 | `runtime/lib/installer.ts:1333` | runtime/lib/plist-render.ts:257 | `label: pre.label,` | ok | — |
| 581 | `runtime/lib/channel-setup.ts:435` | runtime/lib/installer.ts:1333 | `* does not hold fails before the yes, so a run never asks ` | ok | — |
| 582 | `runtime/lib/label.ts:181` | [built: channel-setup] | `export function buildTunnelLabel(identity: string, channel` | ok | — |
| 582 | `runtime/lib/plist-render.ts:267` | runtime/lib/label.ts:181 | `export function tunnelProgramArguments(input: Pick<TunnelP` | ok | — |
| 582 | `runtime/lib/channel-setup.ts:62` | runtime/lib/plist-render.ts:267 | `export const TUNNEL_NAME = 'skilled-bots';` | ok | — |
| 582 | `runtime/lib/installer.ts:1333` | runtime/lib/channel-setup.ts:62 | `label: pre.label,` | ok | — |
| 583 | `runtime/lib/label.ts:195` | [built: event-intake] | `export function buildIntakeLabel(identity: string, provide` | ok | — |
| 583 | `runtime/lib/plist-render.ts:235` | runtime/lib/label.ts:195 | `export function intakeProgramArguments(input: Pick<IntakeP` | ok | — |
| 583 | `runtime/lib/plist-render.ts:489` | runtime/lib/plist-render.ts:235 | `export function renderIntakePlist(input: IntakePlistInput)` | ok | — |
| 583 | `runtime/lib/installer.ts:117` | runtime/lib/plist-render.ts:489 | `export const INTAKE_ID_PREFIX = 'intake:';` | ok | — |
| 585 | `runtime/lib/state-root.ts:46` | — | `export const PINNED_STATE_ROOT_ENV = 'SKILLED_BOTS_STATE_R` | ok | — |
| 585 | `runtime/lib/identity.ts:29` | runtime/lib/state-root.ts:46 | `export const PINNED_IDENTITY_ENV = 'SKILLED_BOTS_IDENTITY'` | ok | — |
| 585 | `runtime/lib/actor.ts:31` | runtime/lib/identity.ts:29 | `export const PINNED_OPERATOR_ENV = 'SKILLED_BOTS_OPERATOR'` | ok | — |
| 585 | `runtime/lib/plist-render.ts:40` | --schedule-index | `export const SCHEDULED_FIRE_ENV = 'SKILLED_BOTS_SCHEDULED_` | ok | — |
| 586 | `runtime/lib/cron-translator.ts:274` | cron-translator.ts | `export function translateCron(expression: string): Result<` | ok | — |
| 586 | `runtime/lib/routine.ts:45` | runtime/lib/cron-translator.ts:274 | (blank) | stale | 50 (ROUTINE_FLOOR_SECONDS) |
| 587 | `runtime/lib/label.ts:60` | skill-proposals | `export const RESERVED_BOT_IDS: readonly string[] = [DRAIN_` | ok | — |
| 588 | `runtime/lib/launchctl-print.ts:108` | launchctl print | `export function printLabel(label: string, seams?: Partial<` | ok | — |
| 588 | `runtime/lib/status.ts:519` | runtime/lib/launchctl-print.ts:108 | `*` | stale | not resolved |
| 589 | `.skilled/bin/bots.cjs:1904` | bots channel listen <channel> | `}` | stale | 1905 (sub === 'listen') |
| 589 | `runtime/lib/installer.ts:172` | .skilled/bin/bots.cjs:1904 | `function recordKey(botId: string): string {` | ok | — |
| 591 | `runtime/lib/installer.ts:1194` | intake-port-taken | `// An intake job binds the port its install names, else th` | ok | — |
| 591 | `runtime/lib/installer.ts:1201` | runtime/lib/installer.ts:1194 | `const reserved = RESERVED_INTAKE_PORTS.get(port);` | ok | — |
| 593 | `runtime/lib/channel-setup.ts:435` | bots channel setup | `* does not hold fails before the yes, so a run never asks ` | ok | — |
| 593 | `.skilled/bin/bots.cjs:2327` | runtime/lib/channel-setup.ts:435 | `Atomics.wait(pause, 0, 0, 50);` | ok | — |
| 593 | `runtime/lib/installer.ts:1165` | PATH | `if (!checked.ok) return checked;` | ok | — |
| 593 | `runtime/lib/installer.ts:1177` | runtime/lib/installer.ts:1165 | `if (typeof toolPath !== 'string' \|\| !isAbsolute(toolPath` | ok | — |
| 593 | `runtime/lib/installer.ts:821` | [built: channel-setup] | `const expressions = cronExpressions(definition.value.routi` | ok | — |
| 595 | `runtime/lib/installer.ts:490` | systemctl --user | `export function defaultSeams(platform: NodeJS.Platform = p` | ok | — |
| 595 | `runtime/lib/systemd-seams.ts:90` | runtime/lib/installer.ts:490 | `export function systemdSeams(input: SystemdSeamInput): Omi` | ok | — |
| 595 | `runtime/lib/systemd-render.ts:207` | Persistent= | `export function renderSystemdUnits(job: Record<string, unk` | ok | — |
| 599 | `runtime/lib/request-queue.ts:189` | — | `// 3. ENQUEUE` | ok | — |
| 599 | `.skilled/bin/bots.cjs:925` | bots drain | `prompt: options.prompt ?? '',` | ok | — |
| 599 | `.skilled/bin/bots.cjs:942` | .skilled/bin/bots.cjs:925 | `if (outcome.kind === 'backing-off') {` | ok | — |
| 601 | `runtime/lib/request-record.ts:137` | — | `// 2. KEY & ID` | ok | — |
| 602 | `runtime/lib/request-queue.ts:274` | gitHookTrigger | `return names` | ok | — |
| 602 | `runtime/lib/definition.ts:32` | runtime/lib/request-queue.ts:274 | `export const TRIGGER_KINDS = ['cron', 'queue', 'git-hook',` | ok | — |
| 604 | `runtime/lib/request-record.ts:258` | conceal-from-operator | `const warnings = scanInboundText(input.prompt ?? '');` | ok | — |
| 604 | `runtime/lib/injection-scan.ts:85` | runtime/lib/request-record.ts:258 | `export function scanInboundText(text: string): InjectionWa` | ok | — |
| 604 | `runtime/lib/run-record.ts:142` | warning | `injectionWarnings?: InjectionWarning[];` | ok | — |
| 604 | `runtime/lib/run-history.ts:186` | runtime/lib/run-record.ts:142 | `lines.push(`warning request text tripped ${detail.injectio` | ok | — |
| 605 | `runtime/lib/request-drain.ts:130` | held-needs-you | `/** Replaces the bot runner; only tests use it. */` | ok | — |
| 608 | `runtime/lib/installer.ts:1955` | — | `* One start of the scheduled drain job: wait out a back-of` | ok | — |
| 608 | `runtime/lib/installer.ts:1968` | runtime/lib/installer.ts:1955 | `return { kind: 'backing-off', until: current.until, reason` | ok | — |
| 614 | `runtime/lib/runner.ts:1041` | runBot | `const current = workingPlaceLine(place);` | stale | 1150 (runBot) |
| 614 | `runtime/lib/run-record.ts:508` | runtime/lib/runner.ts:1041 | `\|\| Object.keys(workflow).length !== 2` | stale | 574 (writeRunRecord) |
| 614 | `runtime/lib/runner.ts:174` | runtime/lib/run-record.ts:508 | `const WORKFLOW = 'system-skilled-bots';` | ok | — |
| 616 | `runtime/lib/dispatch.ts:480` | AGENTS.md | `* The prompt line that names where a run works. Built in o` | stale | 573 (buildBotPrompt) |
| 616 | `runtime/lib/dispatch.ts:377` | runtime/lib/dispatch.ts:480 | `* vault row keyed `vault:<name>`. Every stored value joins` | ok | — |
| 617 | `runtime/lib/definition.ts:527` | agents-md-too-large | `export function readAgentsFile(checkoutRoot: string, botId` | ok | — |
| 617 | `runtime/lib/runner.ts:1544` | agentsHeader | `const read = readAgentsFile(context.checkoutRoot, input.bo` | ok | — |
| 617 | `runtime/lib/dispatch.ts:552` | runtime/lib/runner.ts:1544 | `export function agentsHeader(path: string): string {` | ok | — |
| 617 | `runtime/lib/dispatch.ts:644` | runtime/lib/dispatch.ts:552 | `name: 'agents',` | ok | — |
| 617 | `runtime/lib/approval.ts:121` | agents-md-unreadable | `export function approveDefinition(input: ApprovalInput & {` | ok | — |
| 617 | `runtime/lib/approval.ts:155` | runtime/lib/approval.ts:121 | `export function checkApproval(input: ApprovalInput & { def` | ok | — |
| 618 | `runtime/lib/dispatch.ts:764` | bots/config.json | `* prints JSON events carries the marker inside a JSON stri` | stale | 890 (dispatchHeadless) |
| 618 | `runtime/lib/dispatch.ts:870` | runtime/lib/dispatch.ts:764 | `if (line.trim() === '') continue;` | ok | — |
| 618 | `runtime/lib/dispatch.ts:68` | runtime/lib/dispatch.ts:870 | (blank) | stale | not resolved |
| 618 | `runtime/lib/repo-config.ts:49` | runtime/lib/dispatch.ts:68 | `export interface RepoConfig {` | ok | — |
| 619 | `runtime/lib/isolation.ts:496` | isolation: worktree | `export function createBotWorktree(input: CreateWorktreeInp` | ok | — |
| 619 | `runtime/lib/isolation.ts:710` | runtime/lib/isolation.ts:496 | `export function finishBotWorktree(checkoutRoot: string, tr` | ok | — |
| 620 | `runtime/lib/apps.ts:152` | apps.ts | `export function resolveApps(checkoutRoot: string, declared` | ok | — |
| 620 | `runtime/lib/apps.ts:173` | runtime/lib/apps.ts:152 | `export function writeRunUtcpConfig(input: UtcpWrite): Resu` | ok | — |
| 621 | `runtime/lib/routine-state.ts:39` | bots/config.json | `export const FATIGUE_THRESHOLD = 10;` | ok | — |
| 621 | `runtime/lib/routine-state.ts:489` | runtime/lib/routine-state.ts:39 | `*` | stale | not resolved |
| 621 | `runtime/lib/repo-config.ts:105` | runtime/lib/routine-state.ts:489 | (blank) | stale | not resolved |
| 622 | `runtime/lib/switches.ts:86` | completed | `export function readSwitch(stateRoot: string, identity: st` | ok | — |
| 623 | `runtime/lib/delivery.ts:335` | deliverRecord | `* and recorded as `claimed` before the sender runs, then r` | ok | — |
| 623 | `runtime/lib/delivery.ts:49` | runtime/lib/delivery.ts:335 | `export const DELIVERY_CHANNELS = ['desktop', 'telegram', '` | ok | — |
| 625 | `runtime/lib/dispatch.ts:550` | REQUEST_UNTRUSTED_LABEL | (blank) | stale | not resolved |
| 627 | `runtime/lib/run-history.ts:83` | run-history.ts | `* state root that does not exist answers empty rather than` | ok | — |
| 627 | `runtime/lib/runner.ts:416` | request.eventKey | `return outcome.recursionGuard ? EXIT_CODES.recursionGuard ` | ok | — |
| 627 | `runtime/lib/runner.ts:1385` | [CURSOR] <value> | `);` | stale | not resolved |
| 627 | `runtime/lib/runner.ts:1774` | runtime/lib/runner.ts:1385 | `let outcome: DispatchOutcome;` | ok | — |
| 641 | `runtime/lib/needs-you.ts:344` | — | `export function writeNeedsYouItem(stateRoot: string, item:` | ok | — |
| 641 | `runtime/lib/run-record.ts:38` | runtime/lib/needs-you.ts:344 | `export const AWAITING_DECISION = 'awaiting-decision';` | ok | — |
| 643 | `runtime/lib/needs-you.ts:60` | dismiss | `export const ITEM_KINDS = ['decision', 'memory-proposal', ` | ok | — |
| 643 | `runtime/lib/needs-you.ts:58` | runtime/lib/needs-you.ts:60 | `* A failure notice tells the operator a bot's run failed, ` | ok | — |
| 644 | `runtime/lib/needs-you.ts:320` | — | `export function needsYouState(item: Pick<NeedsYouItem, 'an` | ok | — |
| 645 | `runtime/lib/answer.ts:72` | channel | `export const ANSWER_SURFACES: readonly AnswerSurface[] = [` | ok | — |
| 646 | `runtime/lib/channel-link.ts:97` | — | `export function isApprover(stateRoot: string, identity: st` | ok | — |
| 647 | `runtime/lib/action-kind.ts:19` | — | `export const ACTION_KINDS = ['pay', 'credentials', 'delete` | ok | — |
| 647 | `runtime/lib/approval-ladder.ts:77` | other | `export function decideApproval(input: { kind: ActionKind; ` | ok | — |
| 647 | `runtime/lib/approval-ladder.ts:33` | runtime/lib/approval-ladder.ts:77-83 | `/** The rungs no store supplies, so they are not implement` | ok | — |
| 648 | `runtime/lib/approval-ladder.ts:40` | conversation | `/** The two scopes an answer may grant. */` | ok | — |
| 648 | `runtime/lib/approval-ladder.ts:51` | runtime/lib/approval-ladder.ts:40 | `export const UNSUPPORTED_SCOPES = ['conversation'] as cons` | ok | — |
| 649 | `runtime/lib/approval.ts:121` | absent | `export function approveDefinition(input: ApprovalInput & {` | ok | — |
| 649 | `runtime/lib/approval.ts:155` | runtime/lib/approval.ts:121 | `export function checkApproval(input: ApprovalInput & { def` | ok | — |
| 651 | `runtime/lib/state-root.ts:402` | bots grants revoke | `export function writeStandingGrant(` | ok | — |
| 651 | `.skilled/bin/bots.cjs:1005` | runtime/lib/state-root.ts:402 | `process.stdout.write(`bots: item ${itemId} answered; ${res` | ok | — |
| 655 | `runtime/lib/memory.ts:25` | — | `export const MEMORY_LIMITS = Object.freeze({ entries: 60, ` | ok | — |
| 655 | `runtime/lib/memory.ts:199` | runtime/lib/memory.ts:25 | `export function renderMemoryBlock(path: string, entries: r` | ok | — |
| 655 | `.skilled/bin/bots.cjs:1493` | bots remember | `return chat.rt.runner.EXIT_CODES.usage;` | ok | — |
| 655 | `runtime/lib/dispatch.ts:56` | .skilled/bin/bots.cjs:1493 | (blank) | stale | not resolved |
| 656 | `runtime/lib/skills.ts:132` | SKILL.md | `export function loadSkills(input: {` | ok | — |
| 656 | `runtime/lib/skills.ts:29` | runtime/lib/skills.ts:132 | `export const SKILL_MAX_BYTES = 16_384;` | ok | — |
| 656 | `runtime/lib/skills.ts:246` | runtime/lib/skills.ts:29 | `export function resolveSkillPins(input: {` | ok | — |
| 657 | `runtime/lib/skill-proposal.ts:387` | bots skill propose <run-id> | `export function writeProposal(input: WriteProposalInput): ` | ok | — |
| 657 | `runtime/lib/skill-proposal.ts:692` | .skilled/skills/<name>/SKILL.md | `export function installProposalDraft(input: {` | ok | — |
| 658 | `runtime/lib/secrets.ts:811` | secrets.ts | `*   the other backend survived, or a refusal naming why no` | ok | — |
| 658 | `runtime/lib/secrets.ts:62` | runtime/lib/secrets.ts:811 | `export const KEYCHAIN_SERVICE = 'skilled-bots';` | ok | — |
| 658 | `runtime/lib/secrets.ts:56` | SKILLED_BOT_SECRET_ | `export const SECRET_ENV_PREFIX = 'SKILLED_BOT_SECRET_';` | ok | — |
| 659 | `runtime/lib/runner.ts:1414` | — | `packetId: key,` | ok | — |
| 659 | `runtime/lib/answer.ts:451` | runtime/lib/runner.ts:1414 | `const secret = findSecretLiteral(input.text, known);` | ok | — |
| 665 | `runtime/lib/conversation.ts:105` | — | `export function conversationFile(stateRoot: string, identi` | ok | — |
| 665 | `.skilled/bin/bots.cjs:1420` | runtime/lib/conversation.ts:105 | `// A stop for one chat --message send can come while the C` | ok | — |
| 665 | `runtime/lib/request-drain.ts:252` | .skilled/bin/bots.cjs:1420 | `case 'failed':` | ok | — |
| 665 | `runtime/lib/conversation.ts:39` | runtime/lib/request-drain.ts:252 | `export const TRANSCRIPT_MAX_MESSAGES = 40;` | ok | — |
| 665 | `runtime/lib/request-drain.ts:301` | runtime/lib/conversation.ts:39 | `* the order they were stored. A request that names no stor` | ok | — |
| 665 | `.skilled/bin/bots.cjs:1186` | --search | `const file = rt.conversation.conversationFile(contextValue` | ok | — |
| 665 | `.skilled/bin/bots.cjs:1161` | .skilled/bin/bots.cjs:1186 | (blank) | stale | not resolved |
| 665 | `.skilled/bin/bots.cjs:3749` | .skilled/bin/bots.cjs:1161 | `// missing or speaks another payload contract, and only th` | stale | 3932 (chat sends) |
| 665 | `runtime/lib/conversation.ts:1002` | .skilled/bin/bots.cjs:3749 | `export function removeConversation(stateRoot: string, iden` | ok | — |
| 667 | `runtime/lib/conversation.ts:1164` | autoTitle | `export function autoTitle(messages: readonly ConversationM` | ok | — |
| 667 | `runtime/lib/conversation.ts:1246` | runtime/lib/conversation.ts:1164 | `export function renameConversation(input: {` | ok | — |
| 667 | `.skilled/bin/bots.cjs:1219` | runtime/lib/conversation.ts:1246 | `const removed = chat.rt.conversation.removeConversation(ch` | ok | — |
| 667 | `runtime/lib/conversation.ts:917` | removeConversation | `export function listConversations(stateRoot: string, ident` | ok | — |
| 667 | `runtime/lib/conversation.ts:1047` | runtime/lib/conversation.ts:917 | `export function searchConversations(stateRoot: string, ide` | ok | — |
| 667 | `runtime/lib/conversation.ts:1002` | runtime/lib/conversation.ts:1047 | `export function removeConversation(stateRoot: string, iden` | ok | — |
| 667 | `runtime/lib/conversation.ts:1212` | titleSecrets | `export function titleSecrets(env: NodeJS.ProcessEnv, check` | ok | — |
| 667 | `.skilled/bin/bots.cjs:1154` | runtime/lib/conversation.ts:1212 | `const at = message.at.replace(/\.\d+Z$/, 'Z');` | ok | — |
| 668 | `runtime/lib/conversation.ts:552` | alias-ambiguous | `export function resolveBotAddress(checkoutRoot: string, to` | ok | — |
| 668 | `runtime/lib/conversation.ts:563` | addressedBot | `export function addressedBot(checkoutRoot: string, token: ` | ok | — |
| 668 | `runtime/lib/conversation.ts:569` | botDisplayName | `export function botDisplayName(checkoutRoot: string, botId` | ok | — |
| 668 | `scripts/bot-check.cjs:407` | runtime/lib/conversation.ts:569 | `fail('duplicate-alias', `${shown} reuses alias ${alias} fr` | ok | — |
| 670 | `runtime/lib/channel.ts:125` | channel.ts | `export interface ChannelAdapter {` | ok | — |
| 670 | `runtime/lib/channel.ts:691` | runtime/lib/channel.ts:125 | `export function acquireListenLease(` | ok | — |
| 674 | `runtime/lib/channel-telegram.ts:60` | channel-telegram.ts | `export const TELEGRAM_API_BASE = 'https://api.telegram.org` | ok | — |
| 674 | `runtime/lib/channel-telegram.ts:303` | runtime/lib/channel-telegram.ts:60 | `export function createTelegramTransport(options: TelegramT` | ok | — |
| 675 | `runtime/lib/channel-slack.ts:60` | channel-slack.ts | `export const SLACK_API_BASE = 'https://slack.com/api';` | ok | — |
| 675 | `runtime/lib/channel-slack.ts:295` | runtime/lib/channel-slack.ts:60 | `export function createSlackTransport(options: SlackTranspo` | ok | — |
| 676 | `runtime/lib/channel-signal.ts:63` | 127.0.0.1:8080 | `export const SIGNAL_DAEMON_URL = 'http://127.0.0.1:8080';` | ok | — |
| 676 | `runtime/lib/channel-signal.ts:200` | runtime/lib/channel-signal.ts:63 | `export function createSignalTransport(options: SignalTrans` | ok | — |
| 677 | `runtime/lib/channel-whatsapp.ts:63` | own | `export const WHATSAPP_LISTEN_HOST = '127.0.0.1';` | ok | — |
| 677 | `runtime/lib/plist-render.ts:52` | runtime/lib/channel-whatsapp.ts:63 | `export const WHATSAPP_LISTEN_PORT = 8787;` | ok | — |
| 677 | `runtime/lib/channel-whatsapp.ts:839` | runtime/lib/plist-render.ts:52 | `created.once('error', onError);` | ok | — |
| 677 | `runtime/lib/plist-render.ts:267` | runtime/lib/channel-whatsapp.ts:839 | `export function tunnelProgramArguments(input: Pick<TunnelP` | ok | — |
| 677 | `runtime/lib/channel-setup.ts:463` | runtime/lib/plist-render.ts:267 | `},` | stale | not resolved |
| 678 | `runtime/lib/channel-terminal.ts:182` | channel-terminal.ts | `export function createTerminalTransport(options: TerminalT` | ok | — |
| 680 | `.skilled/bin/bots.cjs:1920` | bots channel listen <channel> | `} else if (sub === 'unlink') {` | ok | — |
| 680 | `.skilled/bin/bots.cjs:1996` | .skilled/bin/bots.cjs:1920 | `let text;` | ok | — |
| 680 | `.skilled/bin/bots.cjs:2047` | .skilled/bin/bots.cjs:1996 | `runtimeModule('needs-you'),` | ok | — |
| 681 | `runtime/lib/channel-link.ts:398` | bots channel link | `export function startLink(input: StartLinkInput): ChannelR` | ok | — |
| 681 | `runtime/lib/channel-link.ts:605` | runtime/lib/channel-link.ts:398 | `export function pairChat(input: PairInput): ChannelResult<` | ok | — |
| 681 | `runtime/lib/channel-link.ts:552` | runtime/lib/channel-link.ts:605 | `export const MAX_PAIR_ATTEMPTS = 5;` | ok | — |
| 682 | `runtime/lib/channel-link.ts:139` | bots channel setup | `export function rosterAdd(` | ok | — |
| 682 | `runtime/lib/channel-link.ts:54` | runtime/lib/channel-link.ts:139 | `export function readRoster(stateRoot: string, identity: st` | ok | — |
| 682 | `runtime/lib/channel-setup.ts:416` | runtime/lib/channel-link.ts:54 | `state: 'failed',` | ok | — |
| 683 | `runtime/lib/channel-approval.ts:308` | — | `export function writePromptEntry(input: {` | ok | — |
| 683 | `runtime/lib/channel-approval.ts:627` | runtime/lib/channel-approval.ts:308 | `export function answerFromChat(input: ChatAnswerInput): Ch` | ok | — |
| 684 | `runtime/lib/channel-queue.ts:382` | — | `export function enqueueChannel(input: EnqueueInput): Chann` | ok | — |
| 684 | `runtime/lib/channel-queue.ts:48` | runtime/lib/channel-queue.ts:382 | `export const QUEUE_STATES: readonly QueueState[] = ['queue` | ok | — |
| 698 | `runtime/lib/plist-render.ts:48` | [built: channel-setup] | `/** The loopback URL the WhatsApp listener serves, the one` | ok | — |
| 698 | `runtime/lib/plist-render.ts:267` | runtime/lib/plist-render.ts:48 | `export function tunnelProgramArguments(input: Pick<TunnelP` | ok | — |
| 700 | `runtime/lib/channel-link.ts:121` | mayStartFromChat | `export function mayStartFromChat(stateRoot: string, identi` | ok | — |
| 700 | `runtime/lib/channel-link.ts:469` | runtime/lib/channel-link.ts:121 | `export function unlinkChannel(` | ok | — |
| 700 | `.skilled/bin/bots.cjs:1685` | bots channel list | `const actor = rt.actor.resolveActor({` | ok | — |
| 700 | `.skilled/bin/bots.cjs:1690` | .skilled/bin/bots.cjs:1685 | `if (!actor.ok) {` | ok | — |
| 704 | `.skilled/bin/bots.cjs:3593` | bots ui | (blank) | stale | 3765 (ui-unavailable) |
| 704 | `.skilled/bin/bots.cjs:3633` | .skilled/bin/bots.cjs:3593 | `* @returns {boolean} True only when the build ran, exited ` | stale | 3793 (ui-not-built) |
| 704 | `.skilled/bin/bots.cjs:3644` | .skilled/bin/bots.cjs:3633 | `const status = run([cargo, 'build', '--release', '--locked` | stale | 3804 (ui-contract-mismatch) |
| 706 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42` | run_helper | `pub fn production(skilled_tree: &Path, repo: &Path) -> Pro` | ok | — |
| 710 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:56` | --repo | `pub fn read_argv(&self, surface: Surface) -> Vec<String> {` | ok | — |
| 711 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:138` | --repo | `pub fn read_refresh(` | ok | — |
| 712 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:96` | --conversation | `pub fn chat_transcript_argv(&self, bot: &BotId) -> Vec<Str` | ok | — |
| 712 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:109` | .skilled/skills/system-skilled-bots/runtime/ | `pub fn chat_transcript_in_argv(&self, bot: &BotId, convers` | ok | — |
| 713 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:124` | bots chat <id> --list --json | `pub fn chat_list_argv(&self, bot: &BotId) -> Vec<String> {` | ok | — |
| 714 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:66` | --scope always --expires <hours> | `pub fn answer_argv(&self, id: &ItemId, text: &str, scope: ` | ok | — |
| 715 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:85` | bots disable | `pub fn verb_argv(&self, verb: Verb, bot: &BotId) -> Vec<St` | ok | — |
| 716 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:137` | --conversation | `///` | stale | 161 (chat_send_argv) |
| 716 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:150` | .skilled/skills/system-skilled-bots/runtime/ | `argv.push("--conversation".to_string());` | stale | 179 (--conversation in chat_send_in_argv) |
| 718 | `runtime/lib/contract.ts:15` | bots ui | `export const PAYLOAD_CONTRACT = 1;` | ok | — |
| 718 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:44` | runtime/lib/contract.ts:15 | `/// The terminal guard.` | stale | 72 (CONTRACT) |
| 719 | `.skilled/bin/bots.cjs:3562` | ui-attestation-failed | `* one fails and 2 when the checker cannot finish, with its` | stale | not resolved; attestation causes at scripts/bots-ui-release.cjs:153-166 |
| 719 | `scripts/bots-ui-release.cjs:177` | .skilled/bin/bots.cjs:3562 | `}` | stale | 153 (attestation causes) |
| 720 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/child.rs:58` | — | `/// The environment is inherited unchanged, so the child r` | ok | — |
| 721 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs:147` | {identity, waiting} | (blank) | stale | 150 (#[serde(default)]) |
| 722 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/ids.rs:26` | — | `pub enum Tab {` | ok | — |
| 723 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:27` | — | `pub const SIDEBAR_FROM: u16 = 132;` | ok | — |
| 723 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:36` | .skilled/skills/system-skilled-bots/runtime/ | `pub const COMPACT_COLUMN_FROM: u16 = 107;` | ok | — |
| 723 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/attention.rs:231` | checkout.bots | `};` | stale | sidebar.rs:74 (bot_rows) |
| 723 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs:194` | .skilled/skills/system-skilled-bots/runtime/ | `}?;` | stale | 204 (tile_labels) |
| 723 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs:113` | .skilled/skills/system-skilled-bots/runtime/ | `pub fn bot_name(state: &State, bot: &str) -> String {` | ok | — |
| 724 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:113` | chat --transcript | `other => kept.push(other),` | ok | — |
| 724 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:138` | .skilled/skills/system-skilled-bots/runtime/ | `pub fn read_refresh(` | ok | — |
| 724 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:175` | .skilled/skills/system-skilled-bots/runtime/ | `Stop::Timeout => {` | ok | — |
| 725 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:68` | — | `effects.push(effect);` | ok | — |
| 727 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/overlay.rs:97` | ↓n | `}` | stale | not resolved |
| 727 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:191` | .skilled/skills/system-skilled-bots/runtime/ | `);` | stale | not resolved |
| 727 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/overlay.rs:285` | .skilled/skills/system-skilled-bots/runtime/ | `label: "PgUp/PgDn page",` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs:22` | — | `#[derive(Clone, Debug, Default, PartialEq, Deserialize)]` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs:91` | .skilled/skills/system-skilled-bots/runtime/ | `/// The item's id, on a needs-you row.` | stale | 24 (payload struct) |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs:134` | .skilled/skills/system-skilled-bots/runtime/ | `/// The last run a bot recorded, as the sidebar line reads` | stale | 165 (payload struct) |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs:180` | .skilled/skills/system-skilled-bots/runtime/ | `pub title: String,` | stale | 229 (payload struct) |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:83` | FailKind::Cancelled | `kind: FailKind::Cancelled,` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/messages.rs:23` | .skilled/skills/system-skilled-bots/runtime/ | `pub enum Msg {` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/main.rs:9` | EDITOR | `let no_color = std::env::var_os("NO_COLOR");` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/notify_osc.rs:114` | .skilled/skills/system-skilled-bots/runtime/ | `std::env::var_os("TERM_PROGRAM").as_deref(),` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/external_editor.rs:131` | .skilled/skills/system-skilled-bots/runtime/ | `let visual = env::var("VISUAL").ok().filter(\|raw\| !raw.t` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs:92` | --bell-failed | `SyncUpdate,` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs:97` | .skilled/skills/system-skilled-bots/runtime/ | `/// focus. A terminal that does not support them ignores b` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs:54` | .skilled/skills/system-skilled-bots/runtime/ | `/// The run ids a `run failed` notice has named. A failure` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs:208` | .skilled/skills/system-skilled-bots/runtime/ | `/// A second sender, for the event source and the worker.` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:84` | bots answer | `rerun: Some(rerun_command(program, argv)),` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:221` | .skilled/skills/system-skilled-bots/runtime/ | `panel: dock(main, row).1,` | ok | — |
| 729 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:117` | [built: channel-health] | `}` | stale | not resolved |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:85` | disable | `key: KeyMatch::Exact(Key::Char('/')),` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:94` | .skilled/skills/system-skilled-bots/runtime/ | `key: KeyMatch::Exact(Key::Ctrl('p')),` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs:128` | .skilled/skills/system-skilled-bots/runtime/ | `};` | stale | 135 (palette_listed) |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:85` | y | `pub fn verb_argv(&self, verb: Verb, bot: &BotId) -> Vec<St` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/shell.rs:173` | .skilled/skills/system-skilled-bots/runtime/ | `// The shortened filter decides again which row Enter runs` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:373` | .skilled/skills/system-skilled-bots/runtime/ | `key: KeyMatch::Exact(Key::Esc),` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:391` | .skilled/skills/system-skilled-bots/runtime/ | `key: KeyMatch::Exact(Key::Esc),` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:124` | bots chat --list --json --repo <checkout> -- | `pub fn chat_list_argv(&self, bot: &BotId) -> Vec<String> {` | ok | — |
| 731 | `.skilled/bin/bots.cjs:1161` | listVerb | (blank) | stale | not resolved |
| 731 | `.skilled/bin/bots.cjs:3749` | .skilled/bin/bots.cjs:1161 | `// missing or speaks another payload contract, and only th` | stale | 3932 (chat sends) |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/body.rs:38` | bots setup | `let (body, composer) = match state.active_tab {` | ok | — |
| 731 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs:47` | .skilled/skills/system-skilled-bots/runtime/ | `("2 Inbox", "A bot that needs an answer appears here."),` | ok | — |
| 733 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs:55` | bots setup | `/// The body rows from which the tab preview is drawn. A s` | ok | — |
| 733 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:225` | [built: first-run-setup] | (blank) | stale | not resolved |
| 739 | `.skilled/bin/bots.cjs:2455` | bots setup | `return checked.value.exit;` | stale | 2562 (runSetupVerb) |
| 765 | `runtime/lib/channel-setup.ts:907` | channel | `* from the record, so a rerun and a check walk the tunnel ` | stale | 1143 (planChannel) |
| 765 | `.skilled/bin/bots.cjs:2301` | runtime/lib/channel-setup.ts:907 | `* @param {Object} io - The streams to print on and the rea` | stale | 2408 (setupVerb; channel setup is a sub) |
| 765 | `.skilled/bin/bots.cjs:2455` | bots setup | `return checked.value.exit;` | stale | 2562 (runSetupVerb) |
| 765 | `runtime/lib/first-run-setup.ts:993` | .skilled/bin/bots.cjs:2455 | (blank) | stale | 1072 (channelStep) |
| 766 | `runtime/lib/setup-steps.ts:374` | — | `export async function runSteps(input: {` | ok | — |
| 767 | `.skilled/bin/bots.cjs:2197` | — | `* @returns {string\|null} The refusal line, or null when t` | stale | 2304 (confirmChange) |
| 767 | `runtime/lib/channel-setup.ts:210` | cloudflared | `function toolStep(options: ChannelSetupOptions, tool: Host` | ok | — |
| 767 | `runtime/lib/channel-setup.ts:404` | runtime/lib/channel-setup.ts:210 | `function rosterStep(options: ChannelSetupOptions): SetupSt` | ok | — |
| 767 | `runtime/lib/channel-setup.ts:435` | runtime/lib/channel-setup.ts:404 | `* does not hold fails before the yes, so a run never asks ` | ok | — |
| 767 | `.skilled/bin/bots.cjs:2486` | rust | `}` | stale | 3686 (confirmChange for host tools) |
| 767 | `.skilled/bin/bots.cjs:2503` | .skilled/bin/bots.cjs:2486 | `// A parsed setup must never run inside a bot run, so the ` | stale | 3686 (confirmChange for host tools) |
| 767 | `runtime/lib/host-tools.ts:39` | .skilled/bin/bots.cjs:2503 | `cargo: { name: 'cargo', formula: 'rust', page: 'https://fo` | ok | — |
| 768 | `.skilled/bin/bots.cjs:2354` | — | `stderr: io.stderr,` | stale | 2465 (SETUP_EXIT.needsTty) |
| 768 | `.skilled/bin/bots.cjs:2366` | .skilled/bin/bots.cjs:2354 | `};` | stale | 2465 (SETUP_EXIT.needsTty) |
| 768 | `runtime/lib/setup-steps.ts:90` | .skilled/bin/bots.cjs:2366 | `export const SETUP_EXIT = { done: 0, failed: 1, needsTty: ` | ok | — |
| 769 | `.skilled/commands/doctor/_routes.yaml:728` | bots setup --check --json | `gate3_location: "n/a (read-only diagnostic; the definition` | ok | — |
| 769 | `.skilled/commands/doctor/assets/doctor-install-presentation.txt:127` | .skilled/commands/doctor/_routes.yaml:728 | `6) /doctor:bots --root <dir>   [class]` | ok | — |
| 779 | `.skilled/scripts/git-hooks/post-commit:120` | bots: | `# Bots enqueue: a repository that opts in through gitHookT` | ok | — |
| 779 | `.skilled/scripts/git-hooks/post-commit:157` | .skilled/scripts/git-hooks/post-commit:120 | `__pc_bots_err="$(env -u AI_SESSION_CHILD node "$SOURCE_ROO` | ok | — |
| 780 | `mode-registry.json:50` | mode-registry.json | `"bashAllowlist": ["node .skilled/bin/bots.cjs"]` | ok | — |
| 781 | `ROUTER.md:108` | description.json | ``system-skilled-bots` serves compiled routing by default, ` | ok | — |
| 782 | `.skilled/commands/doctor/bots.md:33` | bots/ | `\| Definition checker \| `.skilled/skills/system-skilled-b` | ok | — |
| 782 | `scripts/bot-check.cjs:159` | .skilled/commands/doctor/bots.md:33 | `* @param {{strict?: boolean, env?: NodeJS.ProcessEnv, seen` | ok | — |
| 783 | `runtime/lib/state-root.ts:662` | agent-logs/ | `export function agentLogFile(stateRoot: string, identity: ` | ok | — |
| 784 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42` | — | `pub fn production(skilled_tree: &Path, repo: &Path) -> Pro` | ok | — |
| 785 | `runtime/lib/channel-link.ts:531` | bots channel listen | `export function resolveLink(` | ok | — |
| 789 | `runtime/lib/dispatch.ts:22` | system-deep-loop/runtime/ | (blank) | stale | 23 (deep-loop import) |
| 789 | `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:172` | runtime/lib/dispatch.ts:22 | `'SKILLED_BOT_RUN_ID',` | ok | — |
| 789 | `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1780` | dispatchEnv | `return 0;` | ok | — |
| 789 | `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1978` | .skilled/skills/system-deep-loop/runtime/lib | `if (process.env.SPECKIT_PROVENANCE_CHECK === '1') {` | ok | — |
| 789 | `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1589` | .skilled/skills/system-deep-loop/runtime/lib | `}` | stale | not resolved |
| 789 | `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs:394` | .skilled/skills/system-deep-loop/runtime/lib | `}` | stale | not resolved |
| 790 | `runtime/lib/isolation.ts:47` | — | `export const NAMING_SCRIPT = resolve(import.meta.dirname, ` | ok | — |
| 791 | `runtime/lib/repo-config.ts:82` | — | (blank) | stale | 86 (sk-code require) |
| 792 | `runtime/lib/apps.ts:26` | — | `export const UTCP_CONFIG_NAME = '.utcp_config.json';` | ok | — |
| 793 | `runtime/lib/installer.ts:490` | plutil | `export function defaultSeams(platform: NodeJS.Platform = p` | ok | — |
| 793 | `runtime/lib/secrets.ts:239` | runtime/lib/installer.ts:490 | `export function hostKeychainProgram(options: SecretStoreOp` | ok | — |
| 793 | `runtime/lib/delivery.ts:262` | runtime/lib/secrets.ts:239 | `* Build the macOS desktop notice sender around an `osascri` | ok | — |
| 797 | `.skilled/commands/doctor/_routes.yaml:728` | bots setup --check --json | `gate3_location: "n/a (read-only diagnostic; the definition` | ok | — |
| 797 | `.skilled/commands/doctor/assets/doctor-install-presentation.txt:127` | .skilled/commands/doctor/_routes.yaml:728 | `6) /doctor:bots --root <dir>   [class]` | ok | — |
| 800 | `runtime/lib/channel-setup.ts:326` | signal-cli link | `const status = options.io.runInteractive([tool, 'link', '-` | ok | — |
| 800 | `runtime/lib/host-tools.ts:36` | runtime/lib/channel-setup.ts:326 | `export const HOST_TOOLS: Readonly<Record<'signal-cli' \| '` | ok | — |
| 800 | `.skilled/bin/bots.cjs:2197` | runtime/lib/host-tools.ts:36 | `* @returns {string\|null} The refusal line, or null when t` | stale | 2304 (confirmChange) |
| 800 | `scripts/setup-bootstrap.cjs:372` | rust | `if (!(await confirm(report.commands))) return { kind: 'wai` | ok | — |
| 800 | `runtime/lib/host-tools.ts:39` | scripts/setup-bootstrap.cjs:372 | `cargo: { name: 'cargo', formula: 'rust', page: 'https://fo` | ok | — |
| 810 | `runtime/lib/dispatch.ts:583` | SKILLED_BOT_RUN_ID | `memoryBlocks?: readonly string[];` | stale | 691 (buildGuardEnv) |
| 810 | `runtime/lib/dispatch.ts:47` | runtime/lib/dispatch.ts:583 | (blank) | stale | not resolved |
| 810 | `.skilled/bin/bots.cjs:359` | 1 | `} catch {` | stale | 368 (isBotChild) |
| 816 | `.skilled/bin/bots.cjs:3741` | --list | `return 1;` | stale | 3924 (remember writes) |
| 817 | `.skilled/bin/bots.cjs:3749` | --search | `// missing or speaks another payload contract, and only th` | stale | 3932 (chat sends) |
| 818 | `.skilled/bin/bots.cjs:3761` | --all | `bin = path.resolve(override);` | stale | 3945 (status --rebuild/--unregister) |
| 819 | `.skilled/bin/bots.cjs:316` | intake | `// A scope that would grant every answer in a conversation` | stale | 325 (CHILD_REFUSED_VERBS) |
| 819 | `.skilled/bin/bots.cjs:3767` | .skilled/bin/bots.cjs:316 | `}` | stale | 3951 (CHILD_REFUSED_VERBS check) |
| 820 | `.skilled/bin/bots.cjs:3773` | secret list | `env: process.env,` | stale | 3957 (secret set/forget) |
| 821 | `.skilled/bin/bots.cjs:2405` | channel roster list | `* @param {Object} io - The env, streams and seams this run` | stale | 2513 (runChannelVerb refusal) |
| 821 | `.skilled/bin/bots.cjs:2406` | .skilled/bin/bots.cjs:2405 | `* @returns {Promise<number>} The exit code` | stale | 2513 (runChannelVerb refusal) |
| 822 | `.skilled/bin/bots.cjs:2092` | --check | `...whenGiven('socket', io.socket),` | stale | 2199 (setupBarRefusal) |
| 822 | `.skilled/bin/bots.cjs:3692` | .skilled/bin/bots.cjs:2092 | `io.stdout.write(`bots: bots-ui ${done.value.version} (cont` | stale | 3875 (setup bar call in main) |
| 822 | `.skilled/bin/bots.cjs:2397` | .skilled/bin/bots.cjs:3692 | `*` | stale | 2504 (runChannelVerb bar call) |
| 822 | `.skilled/bin/bots.cjs:2460` | .skilled/bin/bots.cjs:2397 | `// root on this path, so a piped or scheduled run can neve` | stale | 2567 (runSetupVerb bar call) |
| 823 | `.skilled/bin/bots.cjs:2146` | bots intake | `if (report.refusal !== null) io.stderr.write(`bots: ${repo` | stale | 2253 (intakeBarRefusal) |
| 823 | `.skilled/bin/bots.cjs:3698` | .skilled/bin/bots.cjs:2146 | `*` | stale | 3881 (intake bar call in main) |
| 823 | `.skilled/bin/bots.cjs:2602` | .skilled/bin/bots.cjs:3698 | `if (!resolved.ok) { writeRefusal(stderr, rt, resolved, jso` | stale | 2709 (runIntakeVerb bar call) |
| 824 | `.skilled/bin/bots.cjs:2178` | workflow check | `if (timer !== null) clearInterval(timer);` | stale | 2285 (workflowBarRefusal) |
| 824 | `.skilled/bin/bots.cjs:3704` | .skilled/bin/bots.cjs:2178 | `* the ones found.` | stale | 3887 (workflow bar call in main) |
| 825 | `.skilled/bin/bots.cjs:2162` | bots grants | `if (io.signal.aborted) stop();` | stale | 2269 (grantsBarRefusal) |
| 825 | `.skilled/bin/bots.cjs:3710` | .skilled/bin/bots.cjs:2162 | `async function uiOpenWindow(io) {` | stale | 3893 (grants bar call in main) |
| 826 | `.skilled/scripts/git-hooks/post-commit:136` | — | `&& [ -z "${SKILLED_BOT_RUN_ID:-}" ] \` | ok | — |
| 830 | `.skilled/bin/bots.cjs:359` | — | `} catch {` | stale | 368 (isBotChild) |
| 830 | `.skilled/bin/bots.cjs:3720` | runtime/lib/ | `stdio: ['ignore', 'ignore', plan.launcher ? 'pipe' : 'igno` | stale | 3898 (parseArgs) |
| 832 | `runtime/lib/run-context.ts:43` | — | `recursionGuard: 3,` | ok | — |
| 832 | `runtime/lib/dispatch.ts:134` | runtime/lib/run-context.ts:43 | `export interface DispatchOutcome {` | ok | — |
| 836 | `.skilled/bin/bots.cjs:2460` | bots setup | `// root on this path, so a piped or scheduled run can neve` | stale | 2567 (runSetupVerb bar call) |
| 845 | `scripts/bot-check.cjs:159` | /doctor:bots | `* @param {{strict?: boolean, env?: NodeJS.ProcessEnv, seen` | ok | — |
| 845 | `runtime/lib/installer.ts:778` | scripts/bot-check.cjs:159 | `const checked = seams.checker(checkoutRoot, env);` | ok | — |
| 847 | `runtime/lib/approval.ts:155` | AGENTS.md | `export function checkApproval(input: ApprovalInput & { def` | ok | — |
| 849 | `runtime/lib/identity.ts:89` | bots/config.json | `export function identityGuard(checkoutRoot: string, env: N` | ok | — |
| 851 | `runtime/lib/posture.ts:83` | — | `export function validatePosture(` | ok | — |
| 853 | `scripts/capability-report.cjs:116` | not run | `function buildReport(input) {` | ok | — |
| 855 | `runtime/lib/channel-link.ts:97` | operators.json | `export function isApprover(stateRoot: string, identity: st` | ok | — |
| 857 | `runtime/lib/secrets.ts:884` | secrets.ts | `* @returns The rows in name order, or a refusal when the i` | ok | — |
| 859 | `.skilled/bin/bots.cjs:3644` | bots ui | `const status = run([cargo, 'build', '--release', '--locked` | stale | 3804 (ui-contract-mismatch) |
| 872 | `.github/workflows/bots-runtime.yml:129` | .github/workflows/bots-runtime.yml | `if: vars.SKILLED_CI != 'off' && vars.SKILLED_CI_TESTS != '` | stale | 119 (typecheck) |
| 872 | `.github/workflows/bots-runtime.yml:132` | .github/workflows/bots-runtime.yml:129 | `# with golden files, and systemd's own parser then reads e` | stale | 122 (test) |
| 872 | `.github/workflows/bots-runtime.yml:135` | .github/workflows/bots-runtime.yml:132 | `timeout-minutes: 20` | stale | 125 (post-commit leg test) |
| 872 | `.github/workflows/bots-runtime.yml:173` | .github/workflows/bots-runtime.yml:135 | (blank) | stale | 241 (cargo test) |
| 882 | `.skilled/bin/bots.cjs:3767` | — | `}` | stale | 3951 (CHILD_REFUSED_VERBS check) |
| 883 | `runtime/lib/state-root.ts:119` | — | `export function userStateRoot(config: Pick<RepoConfig, 'st` | ok | — |
| 884 | `.skilled/bin/bots.cjs:9` | tsx | `// A thin CLI over the bots runtime: it parses one verb an` | ok | — |
| 885 | `runtime/lib/request-queue.ts:189` | — | `// 3. ENQUEUE` | ok | — |
| 886 | `runtime/lib/installer.ts:5` | launchctl | `// The one module that writes a job file into ~/Library/La` | ok | — |
| 887 | `runtime/lib/runner.ts:17` | — | `// child asks a question parks as a needs-you item and exi` | ok | — |
| 888 | `runtime/lib/runner.ts:7` | — | `// An unattended run (scheduled, queued or a resume) runs ` | ok | — |
| 889 | `runtime/lib/secrets.ts:5` | — | `// This is the only module that reads or writes a stored v` | ok | — |
| 890 | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:42` | — | `pub fn production(skilled_tree: &Path, repo: &Path) -> Pro` | ok | — |
| 891 | `runtime/lib/channel-whatsapp.ts:63` | — | `export const WHATSAPP_LISTEN_HOST = '127.0.0.1';` | ok | — |
| 891 | `runtime/lib/channel-signal.ts:63` | runtime/lib/channel-whatsapp.ts:63 | `export const SIGNAL_DAEMON_URL = 'http://127.0.0.1:8080';` | ok | — |
| 892 | `mode-registry.json:23` | — | `"workflowMode": "skilled-bot-creation",` | ok | — |
| 893 | `.skilled/bin/bots.cjs:2092` | — | `...whenGiven('socket', io.socket),` | stale | 2199 (setupBarRefusal) |
| 896 | `runtime/lib/state-root.ts:361` | — | `export const GRANT_MAX_HOURS = 24;` | ok | — |
## Next steps

1. Fix the four P1 blocks first: the load map at 281, the bar table at 816-825 with 830, the ui refusals at 704 and 719, and the setup section at 739-768.
2. Apply the P2 corrections in one pass: findings 5-18, or the `Correct line` column of the anchor table, which carries all 152 stale anchors.
3. Re-run the anchor extractor after the edit. The target is zero stale rows.

Not checked: the drawn map `assets/architecture-map.html` was not compared with the tables; the `runtime/tests/` vitest suite and the crate's `cargo test` were not run, because this is a read-only review and CI runs both; no CLI verb was executed, so every behavior claim was verified by reading the code path it names rather than by observing output; `status-index.ts:683`, `runner.ts:349` and the `request-queue.ts`/`request-drain.ts` cluster at `ARCHITECTURE.md:454` were left as `not resolved` because the named thing was not located; `SKILL.md` and `README.md` claims that need a live launchd job or a real channel, such as an installed schedule or a listener's state, were checked against the code that produces them and not against a running bot. Confidence: HIGH for the anchor findings, MEDIUM for behavior claims that need a running job.

Review status: REQUESTED_CHANGES
