# Review Record

The pre-review and round one ran on Opus 5.5 high under operator decision Q049, because Fable was out when each was sent, and round two ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or its mutant is applied. The orchestrator ran every proof below and restored the file each time. The re-review of the round two fixes ran on Fable 5.2 medium and passed, and its two P2 are fixed in round three.

## Pre-review

The pre-review read the build of T000 to T007 at `026490ff7ca` and returned VERDICT revise with 4 P1 and 12 P2. Its probes ran in a scratch copy that was removed afterwards.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 026490ff7ca | Whole-diff pre-review of T000 to T007, with 4 P1 and 12 P2 | The row tests, then one test per finding below | Yes | opus | high | revise |
| e16e99b9da5 | pre P1-1: a fetch error quoted the whole handshake URL, so the verify token was printed and stored a second time | `CS-11 no secret outside the vault` cases `keeps the verify token out of a handshake error` and `refuses a malformed hostname before any step runs` in `channel-setup.vitest.ts` | Yes. Reverting the redaction and the hostname refusal fails both cases | opus | high | pass |
| 2e51b6a4e6f | pre P1-2: the handshake check read done from listener health alone, so a first run skipped the self-test and the callback URL line | `CS-07 the handshake and the callback URL` case `runs the handshake even when the listener is already up, and prints the callback URL` | Yes. Reverting the record veto fails it | opus | high | pass |
| 6b7c6214ff1 | pre P1-3: a held job read as installed, and an install whose enable failed stayed in place | `CS-08` cases `reads a held job as not installed` and `uninstalls a job whose enable failed and enables it on the rerun` in `installer.vitest.ts` | Yes. Reverting the fix fails both cases | opus | high | pass |
| 236e471ebf5 | pre P1-4: the setup tests reached the host keychain through the real PATH | The PATH seam in `setupWorld` and the CS-08 `setupOptions` helper | Yes. With a logging `security` shim first on PATH the two files make 0 keychain calls, and 3 with the seam removed | opus | high | pass |
| 3cf86ba5d95 | pre P2-5: a plain schedule install of `daemon:signal` or `tunnel:whatsapp` was always refused | `CS-08` cases `installs the Signal daemon with the signal-cli found on PATH when no tool path is given`, `reinstalls the tunnel with the kind its last install recorded` and `refuses a tunnel with no recorded kind and names setup` | Yes. Reverting the fix fails all three | opus | high | pass |
| 4264467d818 | pre P2-6: the Signal listener's ready line logged the account number | `transport signal` case `probes the daemon before the stream` in `channel-transports.vitest.ts` | Yes. Removing the `private` mark fails it | opus | high | pass |
| f353cec53e9 | pre P2-7: the yes path of a brew uninstall was untested | `CS-10` case `runs brew uninstall signal-cli after its own yes` | Yes. Faking the uninstall run fails it | opus | high | pass |
| f76ee583fc7 | pre P2-8: the handshake's pass path and its challenge check were untested | `CS-07` cases `sends the handshake to loopback and then through the named tunnel` and `fails the handshake when the body is not the challenge` | Yes. Accepting any body fails the second, and dropping the public GET fails the first | opus | high | pass |
| a45684d4715 | pre P2-9: nothing checked that the config step keeps other channels | The CS-11 case that sets up three channels on one state root now reads the channel config | Yes. Writing only the current channel fails it | opus | high | pass |
| f143bf98315 | pre P2-10: no test read the printed sheet or the Slack create link | `CS-04` case `prints the Slack sheet and the create link before the first prompt` | Yes. Dropping either print fails it | opus | high | pass |
| 1af144ebd8f | pre P2-11: a held `setup.lock` threw instead of refusing | `CS-02` case `refuses with setup-busy while another setup holds the lock, and writes nothing` in `setup-steps.vitest.ts` | Yes. Reverting the catch fails it with `channel-busy` | opus | high | pass |
| ad85bdc3fcc | pre P2-12: a failed `signal-cli link` was untested | `CS-05` case `stops when signal-cli link fails and asks for no number` | Yes. Removing the exit-status check fails it | opus | high | pass |
| 271fdc8eff8 | pre P2-13: the record's no-value check could not fail, and a wrong `schemaVersion` was untested | `CS-02` cases `writes setup.json at 0600 in the identity folder, with its lock beside it and no value in it` and `refuses a malformed record and runs no step` | Yes. Removing the `schemaVersion` check fails 1 case | opus | high | pass |
| 4ab0d6696b2 | pre P2-14: the named-tunnel line left out the ingress rule | `CS-07` case `names the ingress rule a named tunnel needs` | Yes. Reverting the line fails it | opus | high | pass |
| 6ca0a770853 | pre P2-15: an own tunnel with no hostname pointed at a tunnel log that does not exist | `CS-07` case `stops an own tunnel with no hostname and asks for one` | Yes. Reverting the step fails it | opus | high | pass |
| 974e1eda206 | pre P2-16: the implementation summary said nothing was built | None, docs | Not applicable, docs. Strict validation prints `RESULT: PASSED` | opus | high | pass |

## Round one

The Z2 review read `git diff 384f58ee723...7d95ecd8180` and returned VERDICT revise with 13 P2 and no P0 or P1. It killed 47 of 54 mutants, and its logging shims recorded 0 host calls. The review is `.skilled/skills/.state/openbot-build/review-018-018-r1.md`. Commit `8583d4177c9` then moved 66 citations that the round one fixes had shifted. It is upkeep, not a finding.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 7d95ecd8180 | Whole-diff review of the build after the surface set, with 13 P2 | The row tests, then one test per finding below | Yes | opus | high | revise |
| 3afb76549f7 | r1-1 P2: the CLI's binding of `confirmChange` was untested | `CS-01 consent accepts only a typed yes` case `asks the operator through the CLI and runs nothing on a no` in `cli-channel-setup.vitest.ts`, which runs signal setup with a tty, a fake brew that only touches a marker and the answer no | Yes. Binding the confirm to always yes fails it with exit 1 for 5 | opus | high | pass |
| cc5e9caded0 | r1-2 P2: the tunnel kind and hostname lived only in the run's flags, so a flagless check or rerun read a different setup | `CS-07 the handshake and the callback URL` cases `reads an own tunnel back on a flagless check` and `reruns a named tunnel through the public host with no flags` | Yes. Building the steps from the flags alone fails both | opus | high | pass |
| 7577366be4c | r1-3 P2: the tunnel step's uninstall on a refused enable was untested | `CS-08` case `uninstalls the tunnel job whose enable failed and enables it on the rerun` | Yes. Deleting that uninstall fails it | opus | high | pass |
| a24bd290013 | r1-4 P2: the CS-09 zero-fetch check could not fail on an empty state root | `CS-09` case `prints one line per step and exits 1 while a step is missing`, which now stores the telegram token first | Yes. A probe check that calls the probe fails it on the throwing fetch | opus | high | pass |
| cc1e26b4bdd | r1-5 P2: the exit 0 and null `next` of a settled check were untested | `CS-02` case `exits 0 and names no next step once every row is done or skipped` in `setup-steps.vitest.ts` | Yes. A `checkExit` that always fails fails it | opus | high | pass |
| 20a5248427b | r1-6 P2: the tunnel plan printed schedule lines that refuse with no record, and lines for an own tunnel | `CS-07 the tunnel plan names commands that work`, four cases | Yes. Planning the schedule lines for every kind fails three of the four | opus | high | pass |
| d6090d22cc2 | r1-7 P2: `records.md` named a `--tunnel` flag the schedule verb refuses | None, docs | Not applicable, docs. The sentence now reads "A plain tunnel reinstall keeps the kind its record holds" | opus | high | pass |
| 3bb29df273e | r1-8 P2: the setup bar stopped reading at `--` | `CS-01 bar refuses every form inside a bot run` case `reads the leading words leniently`, two new assertions | Yes. Restoring the `break` fails it | opus | high | pass |
| 25a370db9fa | r1-9 P2: the `registered-roots` citation pointed at a closing brace | None, docs | Not applicable, docs. `runtime-architecture.md` cites `state-root.ts:158`, which holds `registeredRoots: join(stateRoot, 'registered-roots')` | opus | high | pass |
| d93402ba3c7 | r1-10 P2: the hub's schedule leaves line did not name the two service jobs | None, docs | Not applicable, docs. The intent-signal check prints `RESULT: PASSED` with 0 missing and 0 orphans, and the compiled-route check matches all 69 served copies | opus | high | pass |
| 5977c0b5f2f | r1-11 P2: AC-020, S6 and SC-005 accepted only a Fable medium row | None, docs | Not applicable, docs. Each now takes the Q049 either-form check the goal uses | opus | high | pass |
| 4c9fdb528d1 | r1-12 P2: the architecture page said a setup tool runs only as a launchd job | None, docs | Not applicable, docs. The clause now names `signal-cli link` on the terminal and cites `channel-setup.ts:321` | opus | high | pass |
| f6fdad77bf4 | r1-13 P2: no deviation recorded that the verb takes `--as` | None, docs | Not applicable, docs. Deviation 14 in `implementation-summary.md` | opus | high | pass |

## Round two

The re-review of the round one fixes ran on Fable 5.2 medium. It read `git diff 7d95ecd8180..9b51aff5bf3` and returned VERDICT revise with 3 P2 and no P0 or P1. Twelve of the thirteen round one fixes held under revert. The citation move checked out at 259 citations with 0 hits, and its logging shims recorded 0 host calls. The review is `.skilled/skills/.state/openbot-build/review-018-018-r2.md`. Commit `aab14523a98` then moved nine citations the round two fixes had shifted and named the tunnel job's detail in the check contract. It is upkeep, not a finding.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 9b51aff5bf3 | Narrow re-review of the round one fixes, with 3 P2: the tunnel host held for one rerun only, a host read back from the record skipped the hostname check, and two new branches had no test | One test per finding below | Yes | fable | medium | revise |
| e25d47b091c | r2-1 P2: the installed tunnel check wrote a null detail over the stored host, so the third run lost it and a host changed on a rerun was lost too | `CS-07 the handshake and the callback URL` cases `keeps the named host through two flagless reruns` and `uses a host changed on a rerun in the next flagless run` | Yes. Restoring `detail: null` in the installed branch fails both | fable | medium | pass |
| c1a13dc8982 | r2-2 P2: a host read back from the record skipped `HOSTNAME_PATTERN` | `CS-11 no secret outside the vault` case `reads no host with a slash back from the record` | Yes. Dropping the pattern test from the fill fails it with a fetch to `https://evil.example/x/` | fable | medium | pass |
| c69fa38ceb8 | r2-3a P2: the install-record fallback for the tunnel kind had no test | `CS-07 the tunnel plan names commands that work` case `reads a quick tunnel from its install record when the step detail names none` | Yes. `const resolved = kind;` fails it on the row detail. Its plan assertion passes either way, because an installed job plans the schedule verbs whatever the kind | fable | medium | pass |
| dd336abf5e0 | r2-3b P2: the value reset at `--` in the setup bar had no test | `CS-01 bar refuses every form inside a bot run` case `reads the leading words leniently`, the `--role --` assertion | Yes. Deleting `skipValue = false;` at `--` fails it with `expected null` | fable | medium | pass |

## Round three

The re-review of the round two fixes ran on Fable 5.2 medium. It read `git diff 9b51aff5bf3..0e1f70c1f00` and returned VERDICT pass with 2 P2 that do not block and no P0 or P1. All three round two fixes held under revert, its logging shims recorded 0 host calls and `npm test` passed 1153 tests with exit 0. The review is `.skilled/skills/.state/openbot-build/review-018-018-r3.md`. Both P2 are fixed below, and the coordinator checks their revert proof in place of another review.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 0e1f70c1f00 | Narrow re-review of the round two fixes, with 2 P2: a tunnel flag that contradicts the installed job stuck in the record, and the round two upkeep count was off by one | One fix per finding below | Yes | fable | medium | pass |
| 7729ed46200 | r3-1 P2: the installed tunnel check wrote the run's `--tunnel` flag into the detail, so a rerun with named flags over a quick job sent later flagless runs to a host the job never serves | `CS-07 the tunnel plan names commands that work` case `keeps the installed quick kind when a rerun names another` | Yes. Putting back `tunnelDetail(kind, hostname)` in the installed branch fails it | fable | medium | pass |
| 93e0ae8e417 | r3-2 P2: the round two section said the upkeep moved eight citations, and it moved nine | None, docs | Not applicable, docs. The sentence now reads "moved nine citations" | fable | medium | pass |
