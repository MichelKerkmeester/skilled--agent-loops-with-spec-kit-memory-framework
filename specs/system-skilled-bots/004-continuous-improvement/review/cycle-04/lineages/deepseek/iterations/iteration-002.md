# Iteration 002 - security and maintainability: the setup, step and vault text

## Dispatcher

- Mode: review, dimension pass 2 of 2, fan-out lineage `deepseek` (run `fanout-deepseek-1796352779668-mi7o2a`, generation 1, lineageMode `new`).
- Dimensions reviewed: `security` and `maintainability`. `correctness` and `traceability` were completed in iteration 1; this pass reads the four runtime libs for the two dimensions it had not covered, and keeps the operator focus on the text those libs print.
- Review target type: files. Scope is the same 5 pre-bound files; `.skilled/skills/system-skilled-bots/runtime/lib/switches.ts`, `state-root.ts` and `secrets.ts` were read as contradicting evidence where they own a reason code.
- Operator review focus: how this iteration addressed it is recorded under **Focus check** below. No `steer.md` exists in the lineage directory (read attempt: file absent at iteration start).

BINDING: target=system-skilled-bots CLI UX: the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints
BINDING: maxIterations=2
BINDING: convergence=0.1
BINDING: mode=review
BINDING: dimensions=correctness,security,traceability,maintainability
BINDING: specFolder=specs/system-skilled-bots/004-continuous-improvement

**Focus check.** This pass takes the remaining three focus shapes: a refusal that sends the operator nowhere (finding 1 and finding 3), two check paths that disagree about the same channel (finding 2), and one text the operator reads while a value is in flight (finding 4, the security lens). It does not re-report the two known items or anything from iteration 1.

## Files Reviewed

| File | Lines read |
|------|-----------|
| `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts` | 1-200, 200-460, 460-584, 584-790, 790-989 |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | 1-230, 230-340, 560-900, 900-1120, 1120-1319 |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | 1-300, 440-520, 620-1000, 1000-1130, 1130-1358 |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | 1-200, 200-300, 300-517 |
| `.skilled/bin/bots.cjs` | 500-560 (channel and setup parsers), 1600-1770 (listen and probe), 2080-2180 (channel setup verb), 2280-2420 (setup verb and stage one) |
| `.skilled/skills/system-skilled-bots/runtime/lib/switches.ts` (evidence) | 50-80 |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` (evidence) | 380-420 |
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` (evidence) | 140-180, 380-440 |
| `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md` (evidence) | 60-110, 200-220 |

## Findings

### P0 Findings

None. No correctness failure, security vulnerability or spec contradiction at P0 severity was confirmed in this pass.

### P1 Findings

None new. One P1 is active from iteration 1 (`R1-P1-001`, the commit-trigger step naming a read-only route as the hook installer) and is not re-raised here; the verdict below counts it.

### P2 Findings

1. **A bad `--hostname` is a failed "step" named `hostname` at exit 1 in setup, a refusal at exit 4 under `--check`, and exit 2 for a bad `--tunnel`, so one class of bad flag value has three outcomes and one of them names a step no step table contains** -- .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1054 -- `hostnameRefusal` is a flag-value validation, but `setupChannel` returns it as `{ kind: 'failed', step: 'hostname' }`, so `bots channel setup whatsapp --hostname 'not a host'` prints `bots: hostname-invalid: --hostname takes a host name such as bots.example.com, nothing changed` and then `bots: setup-step-failed: hostname: hostname-invalid`, exiting 1. The same value on `bots channel setup whatsapp --check --hostname 'not a host'` goes through `checkChannel`'s `return refused`, so the CLI prints `bots: hostname-invalid: …` through `writeRefusal` and exits 4. A bad `--tunnel` value is refused by the parser at exit 2 with the whole banner. No `--check` row ever lists a `hostname` step, so the failed-step line names a step the operator cannot find in the report.
   - Finding class: `validation-class` (flag validation reported as a failed setup step, at three codes).
   - Scope proof: the refusal and its two consumers are in scope at `channel-setup.ts:1026-1035`, `channel-setup.ts:1051-1055` and `channel-setup.ts:1096-1097`; the three printed forms are in scope at `.skilled/bin/bots.cjs:2132-2134`, `.skilled/bin/bots.cjs:2335-2337` and `.skilled/bin/bots.cjs:516`.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md`.
   - Case: an operator types `bots channel setup whatsapp --hostname bots example.com` without quotes, so argv holds three words and the parser passes `--hostname bots` with a stray positional. The run prints the hostname refusal to stdout and then a `setup-step-failed: hostname` line, exit 1. Nothing changed, which the detail says — but a script reads exit 1 as "a step failed", and a reader looks for a `hostname` step that the `--check` table does not have.

2. **`bots setup --check` reports a pending channel as `missing` with no detail while `bots channel setup <channel> --check` reports the same channel's failing step with its detail, so the first-run report drops the cause** -- .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1018 -- The first-run channel step calls the channel's own check and then reduces the answer to a state: `checked.value.exit === 0 ? done : missing`, with `detail: null` in both branches. The channel check it just ran produced rows whose details name the failing step (`probe missing`, `handshake missing`, `link missing`), and those details are discarded, so the one report an operator runs to decide what to do next says only `channel:telegram missing`. Running the channel's own check prints `probe missing: <detail>` for the same state.
   - Finding class: `diagnostic-loss` (a summary check that drops the detail its own source produced).
   - Scope proof: the reduction is in scope at `first-run-setup.ts:1015-1018`; the discarded rows are produced in scope at `channel-setup.ts:1105-1118`; the two printed forms are in scope at `.skilled/bin/bots.cjs:2335-2337` and `.skilled/bin/bots.cjs:2132-2134`.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`, `.skilled/commands/doctor/bots.md`.
   - Case: a repository whose Telegram secret is stored but whose probe never passed. `bots setup --check` prints `channel:telegram missing` with nothing after it and exits 1. The operator runs `bots channel setup telegram --check` and sees `probe missing: telegram rejected the token in secret telegram-bot-token`, which is the line that names the fix.

3. **The setup waiting line is composed in three places, so a channel that waits inside `bots setup` ends the run on `bots: setup-waiting: channel:telegram: telegram: setup-waiting`, which names no cause and no next action** -- .skilled/bin/bots.cjs:2363 -- `channel-setup` records a generic `'setup-waiting'` detail on every wait it cannot describe (`linkStep`, `secretStep`, `jobStep`, `rosterStep`, `tunnelStep`), `first-run-setup`'s channel step re-wraps it as `<step>: <detail>`, and the two setup verbs then print `bots: setup-waiting: <step>: <detail>`. The generic detail is the same token the verb prints, so the final line repeats `setup-waiting` twice and drops the step that actually waited. When the operator ran `bots setup`, the line names `channel:telegram` and the inner `telegram` but never `link`, which is the step whose five-minute code expired.
   - Finding class: `message-composition` (one waiting line built by three layers, each adding no information).
   - Scope proof: the generic details are in scope at `channel-setup.ts:766`, `channel-setup.ts:227`, `channel-setup.ts:447`; the re-wrap is in scope at `first-run-setup.ts:1026`; the two prints are in scope at `.skilled/bin/bots.cjs:2160-2166` and `.skilled/bin/bots.cjs:2357-2363`.
   - Affected surface hints: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`.
   - Case: an operator answers yes to the Telegram channel offer inside `bots setup`, the pairing code is not sent within five minutes, and the run ends on `bots: setup-waiting: channel:telegram: telegram: setup-waiting`. `linkStep` also printed `bots: the code expired, run this again for a new one`, which is actionable; the exit line that a log or a wrapper keeps is the one with no cause and no command in it.

4. **`bots secret set` resolves the keychain program from the operator's `PATH` and hands it the stored value on stdin, with no check that the program it found is the platform's own, so any earlier `PATH` entry receives the value** -- .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:239 -- `hostKeychainProgram` walks `PATH` and takes the first `security` (macOS) or `secret-tool` (Linux) file that is executable, and `securityBackend.write` pipes the hex form of the value to `security -q -i` on stdin. The CLI deliberately passes the shell's environment so a keychain program the operator's package manager installed is found, and the file store's own reasoning is that the value must never spread; but the resolved path is never compared with the system location, so a directory that precedes `/usr/bin` in `PATH` — a project-local bin dir, a wrapper, a tool that prepends its own shims — receives every stored value in plain hex. The same lookup decides `read` and `remove`, so such a program can also answer a read.
   - Finding class: `secret-exposure` (a value handed to a program chosen by an untrusted search path).
   - Scope proof: the lookup is in scope at `secrets.ts:239-250` and `secrets.ts:257-270`, the write path at `secrets.ts:696-712`, and the environment the CLI passes at `.skilled/bin/bots.cjs:2476-2478` and `.skilled/bin/bots.cjs:2408`.
   - Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts`.
   - Case: an operator works in a repository whose tooling prepends `./node_modules/.bin` (or any writable directory) to `PATH`, and runs `bots secret set telegram-bot-token` from that shell. `hostKeychainProgram` finds that directory's `security` first if one is there, and `security -q -i` receives `add-generic-password … -w <hex of the token>` on stdin. The value is also stored for real only if the fake program forwards the line, so the operator sees a success line either way.

## Traceability Checks

| Protocol | Status | Evidence | Note |
|----------|--------|----------|------|
| `spec_code` | partial | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1026-1035`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1015-1018`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:239-250` | The setup verbs' documented exit table (0 done, 1 failed, 4 no tty, 5 waiting) matches `SETUP_EXIT` and every documented `--check` form; four claims about that surface drift (findings 1-4), one of them a security consequence the docs do not name. |
| `checklist_evidence` | notApplicable | `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:90` | No `checklist.md` governs a CLI target; recorded `applicable: false`. |
| `skill_agent` | pass | `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:935-1005`, `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:60-110` | The channel step tables match the ids the references name (`listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`), and each channel's order matches the reference's dependency order. |
| `feature_catalog_code` | partial | `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:70` | The catalog's statement that the setup verbs exit 1 on a failed step and 5 on a wait matches `setup-steps.ts:493-497`; its claim that setup "ends by naming the next commands" is true of the done path only, which finding 3 shows for the waiting path. |
| `playbook_capability` | notApplicable | `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1` | The playbook names CLI capability flows, not the setup verbs' exit codes; recorded `applicable: false`. |

## Integration Evidence

Named surfaces read for this pass, because they decide what the printed text must do:

- `.skilled/skills/system-skilled-bots/runtime/lib/switches.ts` — `setSwitch`/`clearSwitch` refusals carry a reason and no detail (59-78), so the CLI's bare `bots: <reason>` line loses nothing.
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` — `ensureIdentityState` and the state file modes the vault relies on (380-420).
- `.skilled/bin/bots.cjs` — the channel and setup parsers (505-516), the channel setup check print (2132-2137), the setup check print (2335-2340), the setup outcome prints (2160-2167, 2357-2364), and the keychain environment comment (2408, 2476-2478).
- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` — the first-run step table and the `--check` contract (143, 175, 380-420).
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md` — the channel setup order and the secret-name bounds (60-110, 200-220).

## Edge Cases

- **The security finding's reach is local, not remote.** Nothing outside the operator's own shell can set the `PATH` the lookup reads, so the exposure needs a directory earlier than the system bin that the operator's environment already trusts. The severity reflects that: it is a hardening gap in a path the code chose deliberately, not an outside-controlled input.
- **The two known items were not re-reported.** The keychain refusal's byte count and the `ui-not-built`/`ui-unavailable` lines omitting `--locked` were excluded by the operator focus and do not appear in this pass, even where the code around them was read.
- **`--check` network claims.** `checkChannel` reads only listener health and the local record, so the "no network call" claim holds; the probe step's network call runs only in apply. No finding rests on the opposite.
- **`steer.md` is absent** (second read attempt, file still absent); recorded as in iteration 1.
- **A `--hostname` that is syntactically valid but unreachable** is not this pass's subject: it fails at the handshake with a line naming the address, which is the intended behavior.

## Confirmed-Clean Surfaces

- The vault never prints a value: `setSecret`, `forgetSecret` and `listSecrets` return names, backends and timestamps, and `listSecrets` reads only the index.
- The file backend writes a 0600 temp file and renames it over the value file, so a rewritten secret is 0600 even when the previous file's mode was looser; `prepareFolder` chmods the folder to 0700 and the index to 0600 on every set and forget.
- The set-then-read-back order keeps the index honest: a value the backend did not keep is refused `secret-write-dropped` before the index records it, and the read-back compares in constant time.
- The index is swept of temp files under the same lock that wrote it, and the lock is reclaimed only when its owner is dead or its age is past the stale bound.
- `bots setup` without a tty prints every pending command and exits 4 with `nothing changed`, and `--remove` without a tty does the same; both are the documented behavior.
- `bots setup --remove` never deletes a file whose bytes changed since setup wrote it, never follows a path outside the checkout, and never uninstalls a tool the machine already had; each of those paths prints the reason it kept the file.
- `runSteps` re-checks every step live, so a setup record that lies about the host cannot skip work.

## Ruled Out

- **A secret value in an argv, an environment variable of a spawned program, or a log line.** The keychain write travels on stdin, the file backend writes and renames, and the value is compared in constant time and never returned to a printer. (`secrets.ts:584-601`, `secrets.ts:696-712`)
- **A traversal through a secret name or a channel name.** Both are grammar-checked before they reach a file name, and the state folder is owner-only. (`secrets.ts:150-160`, `.skilled/bin/bots.cjs:2459-2462`)
- **A setup step that writes outside the checkout.** `configStep`, `botStep` and `removeFirstRun` all resolve the target through `checkoutFile` and refuse a symlinked component before writing. (`first-run-setup.ts:238-253`, `first-run-setup.ts:679-690`)
- **A check that a run could pass by lying.** `checkSteps` calls each step's live `check`; the record only supplies provenance and undo, never a state. (`setup-steps.ts:411-440`)
- **A refusal that names a command the CLI does not accept.** Every command the setup and channel text prints was run through the parser in iteration 1 and again here for `bots channel setup <channel> --check`, `bots channel roster add <name> --role owner`, `bots enable daemon:signal` and `bots schedule install drain`.

## Next Focus

- Dimension: none remaining. All four configured dimensions are covered (correctness and traceability in iteration 1, security and maintainability here).
- Focus area: synthesis. The active set is one P1 (`R1-P1-001`) and nine P2 findings; the P0 set is empty.
- Reason: `maxIterations` = 2 reached, which is the run's cap under `stopPolicy: convergence` because the second pass still produced new findings.
- Rotation status: complete.
- Blocked/productive carry-forward: productive through both passes; nothing blocked.
- Required evidence: already recorded per finding.
- Recovery note: none.

Review verdict: CONDITIONAL
