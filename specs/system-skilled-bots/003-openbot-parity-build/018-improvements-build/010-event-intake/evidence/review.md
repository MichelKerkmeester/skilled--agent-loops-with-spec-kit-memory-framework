# Review Record

The pre-review ran on Opus 5.5 high under operator decision Q049, and round one ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or its mutant is applied. The orchestrator ran every proof below and restored the file each time.

## Pre-review

The pre-review read the open build at `2de26f0be25` and returned VERDICT revise with 4 P1 and 7 P2. The review is `.skilled/skills/.state/openbot-build/prereview-018-010.md`. P1-4 parts 1 and 3 followed the operator's ruling Q050, "Amend D4, gate GitHub", in `1321ab03c41`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 2de26f0be25 | Whole-diff pre-review of the open build, with 4 P1 and 7 P2 | The row tests, then one test per finding below | Yes | opus | high | revise |
| ae51fd068f8 | pre P1-1: the server reported the constant host, not the address it bound | `WF-09 secret` case `reads the secret from the vault by name, binds loopback and never prints the value` | Yes. Binding with no host, the reviewer's mutant, fails it | opus | high | pass |
| 24a904bdc2f | pre P1-2: no test sent a request without a signature | `WF-09 clickup` case `refuses a missing or empty signature and enqueues nothing` | Yes. Mutant M17, a missing header taken as valid, fails it | opus | high | pass |
| bcb0575de91 | pre P1-3: the rendered prompt was not pinned | The exact prompt in `WF-09 clickup` case `enqueues one request for a signed event and answers a resend as a duplicate` | Yes. Mutant M16, every body field rendered, fails it | opus | high | pass |
| fb6b8846946 | pre P1-4 part 2: the Linear event name came from an unsigned header | `WF-09 linear` case `reads the event name from the signed body, not the header` | Yes. Reverting the adapter fails it | opus | high | pass |
| bf0df05f0d9 | pre P2-5: no header or request timeout and no live 413 | The timeout read-back and the live 413 in `WF-09 secret` | Yes. Dropping the timeouts fails it, and so does mutant M7, the listener's 413 branch dropped | opus | high | pass |
| 3f4bf21048e | pre P2-6: the prune at start had no test | `WF-18 listener prunes old seen markers when it starts` | Yes. Mutant M10, the prune skipped, fails it | opus | high | pass |
| b9ba222a85e | pre P2-7: the log carried the client's path | The log line assertions in `WF-09 secret` | Yes. Reverting fails it | opus | high | pass |
| ad7538ca19c | pre P2-8: an empty stored secret was accepted as the HMAC key | `WF-09 secret` case `refuses to start when the stored secret is empty` | Yes. Reverting fails it | opus | high | pass |
| 912b6393583 | pre P2-9: an event no bot takes was refused for a missing id | `WF-09 clickup` case `answers a signed event no bot takes with 200 even when it carries no event id` | Yes. Reverting fails it | opus | high | pass |
| ad4dadc37dd | pre P2-10: the recipe told the operator to run the listener in the foreground | `WF-13 every shipped recipe passes the checker` | Not applicable, a recipe text change. The recipe gate passes all six recipes | opus | high | pass |
| a60cda14670 | pre P2-11: the implementation summary overstated the partial build | None, docs | Not applicable, docs. Strict validation prints `RESULT: PASSED` | opus | high | pass |

## Round one

The Z2 review read the build at `62a776aac54` and returned VERDICT pass with 11 P2 and no P0 or P1. It killed 33 of 38 mutants. All eleven pre-review fixes held, and every security probe held: the signature over the raw body compared in constant time, timestamps refused on both sides, 12 concurrent duplicates queueing 2 requests for 2 bots, a loopback-only bind, and no secret in any log line or answer. The review is `.skilled/skills/.state/openbot-build/review-018-010-r1.md`. The coordinator asked for all eleven fixed before the merge, one commit each.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 62a776aac54 | Whole-diff review of the build after the surface wave, with 11 P2 | The row tests, then one test per finding below | Yes | fable | medium | pass |
| 2680f476352 | r1-1: the queue-source lead said three sources beside a fourth and a fifth | None, docs | Not applicable, docs | fable | medium | pass |
| cc3127f4dc5 | r1-2: the launchd row counted five job kinds and the job-only id list left out `intake:<provider>` | None, docs | Not applicable, docs | fable | medium | pass |
| c8074710270 | r1-3: the pages counted 21 verbs and named the setup bar as the one pre-parse check | None, docs. The two other 21-verb lines in `ARCHITECTURE.md`, 104 and 710, are fixed in the same commit | Not applicable, docs | fable | medium | pass |
| 8b9035deaa4 | r1-4: the architecture page counted five recipes | None, docs | Not applicable, docs | fable | medium | pass |
| 8d100fcc4ed | r1-5: the records contract named five install record agents and missed a comma | None, docs | Not applicable, docs | fable | medium | pass |
| 17458c1f3f4 | r1-6: three `lib/README.md` citations in the runtime contract were not moved | None, docs | Not applicable, docs | fable | medium | pass |
| 69454133f9e | r1-7: eight inherited citations named a blank line or a brace | None, docs. Seven are re-pointed. `refusals.md:295` already cites `repo-config.ts:230-233`, the `fatigueThreshold` block it describes, so it stays | Not applicable, docs | fable | medium | pass |
| f8cd382359f | r1-8: a Linear body stamped ten minutes ahead was not pinned | `WF-09 linear` case `refuses a correctly signed event stamped ten minutes ahead as intake-timestamp-stale` | Yes. Mutant M06, `Math.abs` dropped at `event-adapters.ts:208`, fails it with 1 failed and 21 passed | fable | medium | pass |
| a951160350e | r1-9: the job's argument vector was pinned only in part | The whole-vector pin in `WF-09 intake job` case `installs intake:clickup as a held kept-alive job ...` and `WF-09 bots intake listen` case `parses the argument vector the installed job runs as the intake verb` | Yes. Mutant M18, `--skilled-tree` dropped from `intakeProgramArguments`, fails the first, and a parser that refuses `--skilled-tree` for intake fails the second | fable | medium | pass |
| ef7d39eb8bc | r1-10: the CLI's copies of the default port and the providers were not tied to the runtime | `WF-09 bots intake listen` case `repeats the runtime's default port and providers, which the parser checks before the runtime loads` | Yes. Mutant M27, 47800 to 47801 in `bots.cjs`, fails it, and so does dropping the two exports | fable | medium | pass |
| 1a249dded93 | r1-11: no page said one machine runs one installed intake job | None, docs. A port stored per install is the operator's decision, not this unit's | Not applicable, docs | fable | medium | pass |

After the fixes the citation checker reports, for every doc this unit touched and every contract page, nothing moved and nothing broken against both `62a776aac54` and the `7df3d5a1474` base, and no single-line citation into a changed file lands on a blank line or a brace.

## Per-install port

The operator chose a port per install on 2026-12-01. The narrow Fable re-review, round two below, read each of these commits and passed them.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| efcab270c51 | Operator decision: the installed argv must parse with its port | `WF-09 bots intake listen` case `parses the argument vector the installed job runs, port included, as the intake verb` | Yes. Dropping `port` from the intake verb's options fails it | fable | medium | pass |
| 18f7311b529 | Operator decision: the record and the job argv carry the port | `WF-09 intake job` case `records the port an install names and passes it to the listener` and the whole-vector pin | Yes. Reversing the installer and renderer hunks fails both | fable | medium | pass |
| 1b66ecc2ee0 | Operator decision: a plain reinstall keeps the port | `WF-09 intake job` case `keeps the recorded port when a reinstall names none` | Yes. Dropping the recorded port from the fallback fails it | fable | medium | pass |
| 3547e442e37 | Operator decision: the default port is 47800 | `WF-09 intake job` case `binds the default port on a first install and over a record that holds none` | Yes. A fallback of 47801 fails it and the whole-vector pin | fable | medium | pass |
| c84aa251232 | Operator decision: a held port is refused `intake-port-taken` | `WF-09 intake job` case `refuses a port another installed intake job holds and writes nothing` | Yes. Turning the refusal off fails it, and dropping the self-skip fails three cases | fable | medium | pass |
| 0cc2fc3ddcc | Operator decision: an out-of-range port and `--port` on another id are refused `intake-port-invalid` | `WF-09 bots intake listen` case `refuses a schedule port out of range or on an id that is not an intake` and `WF-09 intake job` case `refuses an out-of-range port and a port on a job that is not an intake, writing nothing` | Yes. Dropping either parser check fails the first, and dropping either installer check fails the second | fable | medium | pass |
| c6b15144a8d | Operator decision: the docs name the per-install port rule. `b1aa236ddec` drops a serial comma from it | None, docs | Not applicable, docs | fable | medium | pass |

## Round two

The narrow r2 review read `62a776aac54..98d82a046d9` and returned VERDICT pass with 7 P2 and no P0 or P1. It killed 22 of 27 mutants, and every refusal it probed left the job file, the record and the scheduler untouched. Each finding was fixed in its own commit, and the coordinator spot-checks the fixes with no further review.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 98d82a046d9 | Narrow review of the per-install port with 7 P2. r2-1 a null record threw out of the port scan, fixed in `77401321c88`. r2-2 the wrong-id `--port` line had no reason word, fixed in `f462438a0eb`. r2-3 four reverts passed the tests, pinned in `59e949e3478`. r2-4 a false test comment, fixed in `314cfa77dd0`. r2-5 the Signal and WhatsApp ports were open to an intake job, refused in `4816bbce270`. r2-6 two playbook citations into `records.md`, re-pointed in `623c7437828`. r2-7 these rows, filled in the commit that carries this table | The clash case with a null record, the CLI port case, the tampered record case, the 47900.5 range case, the port-less clash, the CLI exit 4 case and the reserved port case | Yes. Each code and test fix fails its case when reverted, listed in `implementation-summary.md` under Round two fixes | fable | medium | pass |
