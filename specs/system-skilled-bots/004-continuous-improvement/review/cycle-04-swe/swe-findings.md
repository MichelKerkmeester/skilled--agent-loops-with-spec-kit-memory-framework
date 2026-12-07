I'll review the bots CLI UX. Starting by reading the five files in scope.

The files are large. Let me continue reading bots.cjs — the parser, dispatch and exit-code logic matter most.

Now let me read the remaining portions of the other files.

I have the full picture of the five files. Now let me cross-check a few runtime contracts the CLI depends on (exit codes, enqueue flag semantics, secret-name validation, asset files).

The enqueue `--event-id`/`--key` semantics are now clear — the key silently wins. Let me check whether `/doctor:git setup` actually installs hooks, and check the git routes/workflow.

Let me verify a few remaining contracts: `resolveActor`, `isSafeSegment`, the `stateRoot` config key name, and `serviceJob`/`listenChannel` id parsing.

Key confirmations captured. Now checking the `ui` verb's refusal paths safely (no binary spawn):

`remember --list --type user` silently ignored the type filter (exit 0, full list). A few more probes, including the `--hostname` non-tty path and the `secret`/`remember` exit classes:

The file shows `--locked` in USAGE now. Continuing with the previously truncated regions — VERB_SPECS through the parsers:

The tail verbs (enable/disable/pause/resume) share the same custom prose at line 3434. Verifying the bare `identity-unknown` line there, then reading the remaining library files:

Line 837 now correctly names `bash .skilled/scripts/install-git-hooks.sh` (which exists) — that candidate dead-end is moot. Continuing:

Setup-steps detail drops confirmed (lines 384, 398, 412 lose `readable.detail`/`written.detail` — the file path). Now the remaining secrets.ts sections:

Now channel-setup.ts — reading the remaining ~875 lines:

All five files are fully read now. Let me get the exact USAGE line for the enqueue alternation and verify one last probe — the whatsapp `--tunnel own` cloudflared question:

All five files are now fully read. One last check — does `bots channel link` work on an unconfigured channel, since `EMPTY_TEACHING.channels` (line 220) names it as the next step:

Now the remaining library files. Secrets.ts evidence lines:

Now first-run-setup.ts — reading the remaining gaps:

Last verification — `deriveIdempotencyKey` in request-record.ts, plus a live re-check of the `chat --list --conversation` usage disagreement:

Final live probes to nail the exit codes for each finding:

The probe didn't hit — let me debug the actual path resolution:

The env var isn't reaching the verb the way I assumed. Let me see exactly what the resolved state root is under `jobEnv`:

All evidence gathered. Let me get the exact `secretStep` lines in channel-setup.ts for the `--secret` dead-end evidence:

All five files are fully read, every probe is run, and every line is cited. Here is the report.

---

```
FINDING 1
severity: P1
file: .skilled/bin/bots.cjs:413
evidence: `if (options['event-id'] === undefined && options.key === undefined) return 'enqueue needs --event-id or --key';` — no refusal when BOTH are given. USAGE at line 51 prints `enqueue <id> --source <name> (--event-id <id> | --key <key>)`. Live: `bots enqueue bot --source ops --event-id e1 --key k1` passed the parser (exit 4 on identity). request-record.ts:123-129 `deriveIdempotencyKey` returns `key` first, silently discarding `eventId`.
claim: usage shows --event-id and --key as an either/or alternation; the parser accepts both and the key silently wins, so the dedup id is silently not the one the operator named with --event-id.
expected: refuse `enqueue ... --event-id e --key k` with a usage error, as other either/or pairs are refused (`chat takes --message or --transcript, not both`).
fix: in checkEnqueue add `if (options['event-id'] !== undefined && options.key !== undefined) return 'enqueue takes --event-id or --key, not both';`

FINDING 2
severity: P1
file: .skilled/bin/bots.cjs:2759
evidence: `writeRefusal(io.stderr, rt, context, ..., `bots: ${context.reason}${context.detail ? `: ${context.detail}` : ''}`)` — a custom prose string that bypasses describeRefusal's identity-unknown branch (line 791). The same custom prose is passed at line 3436 for enable/disable/pause/resume. Live: `bots inbox --repo <fresh>` prints bare `bots: identity-unknown` (exit 4), while `bots grants list` on the same repo prints `bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote`.
claim: inbox and the enable/disable/pause/resume tail print `bots: identity-unknown` with no remediation; every other verb prints the line that says what to do.
expected: the same refusal prints the same line on every verb.
fix: drop the custom prose argument at 2759 and 3436 so writeRefusal uses describeRefusal.

FINDING 3
severity: P1
file: .skilled/bin/bots.cjs:907
evidence: `...(parsed.options.expires === undefined ? {} : { expires: /^[0-9]+$/.test(parsed.options.expires) ? Number(parsed.options.expires) : Number.NaN })` then line 912 `return rt.runner.EXIT_CODES.refused`. Live: `bots answer item text --expires bogus --scope always` → `bots: grant-expiry-required` exit 4; `bots answer item text --scope bogus` → exit 2. `--expires 0` or `--expires 25` (outside the documented 1-24) exits 4 the same way.
claim: a malformed or out-of-range --expires value reaches the runtime and is refused with exit 4, while every other malformed flag value in the CLI is a usage error at exit 2 (checkActorOptions handles --scope at lines 342-345 as usage).
expected: a bad --expires is a usage error, exit 2, like its sibling flags.
fix: validate --expires (whole number 1-24) in checkActorOptions beside the --scope checks and return a usage message.

FINDING 4
severity: P1
file: .skilled/bin/bots.cjs:643
evidence: `if (options.secret !== undefined && (!SECRET_NAME_PATTERN.test(options.secret) || ...)) return { error: '--secret takes a secret name' }` — intake validates at parse (live: exit 2). parseChannel (lines 451-522) never validates --secret for link or setup: `channel link --secret 'BAD!NAME'` reaches startLink → `secret-name-invalid` (channel-link.ts:415) → refused, exit 4. For `channel setup --secret 'BAD!NAME'` the name becomes `base` and every secretStep prints `bots secret set BAD!NAME` as the plan command (channel-setup.ts:264) — a command that itself exits 2 `secret-name-invalid`, so the printed plan can never succeed; the tty run exits 1 `setup-step-failed: secret:BAD!NAME: secret-name-invalid` with the grammar detail dropped (channel-setup.ts:276 uses `stored.reason`, not `stored.detail`).
claim: the same malformed --secret value is a usage error (2) on intake listen, a runtime refusal (4) on channel link, and on channel setup an unrunnable command / step failure (1) with the grammar hint dropped.
expected: one exit class — usage error 2 — on all three, since the name shape is knowable at parse.
fix: check --secret against SECRET_NAME_PATTERN/SECRET_NAME_MAX in parseChannel for link and setup, returning `{ error: '--secret takes a secret name' }`.

FINDING 5
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1056
evidence: `const refused = hostnameRefusal(options); if (refused !== null) { options.io.out(...); return { kind: 'failed', step: 'hostname', detail: refused.reason }; }` — a malformed --hostname is a step failure (exit 1 via outcomeExit) on a tty run and a refused plan (exit 4) non-tty. Live non-tty: `bots channel setup whatsapp --hostname 'bad host'` → `bots: hostname-invalid: --hostname takes a host name such as bots.example.com, nothing changed` exit 4. Every sibling value check (`--tunnel`, `--secret` on intake, `--port`, `--team`) is a parse refusal at exit 2.
claim: --hostname is the only flag whose value shape is validated after parsing, so a typo exits 4 or 1 where its siblings exit 2.
expected: `hostname-invalid` is a usage error, exit 2.
fix: run the HOSTNAME_PATTERN check in parseChannel (`{ error: 'hostname-invalid: --hostname takes a host name such as bots.example.com' }`).

FINDING 6
severity: P1
file: .skilled/bin/bots.cjs:2485
evidence: `secret list` on an unreadable index: `process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`); return 4;` — and `set`/`forget` map non-usage refusals to 4 (lines 2514, 2523), so `secret-write-dropped` and `secret-store-unreadable` (a backend that broke mid-operation) also exit 4. The same class of "state file broke" exits 1 elsewhere: `grants list` → runFailure (line 952), `status`/`activity` index failures → runFailure (lines 2877, 2940), `inbox` listError → runFailure (line 2767).
claim: a broken secrets store exits 4 ("refused before dispatch") where every other verb's broken-state failure exits 1 ("run failure") — a script reading the exit taxonomy gets the wrong class.
expected: store-read and store-write breakages exit 1, as status/activity/grants/inbox read failures and the installer's INSTALL_STEP_FAILED do.
fix: in secretVerb, map the non-usage refusals (`secret-store-unreadable`, `secret-write-dropped`, keychain read/write errors) to `rt.runner.EXIT_CODES.runFailure` instead of the bare `4`.

FINDING 7
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:953
evidence: the whatsapp table always starts `toolStep(filled, HOST_TOOLS.cloudflared)`. Under `--tunnel own`, tunnelStep is `skipped` when --hostname is given (lines 567-570) or `manual` without it (578-588), installs no job, and no other step uses cloudflared (listen:whatsapp → serviceTool null at 448-450). So `channel setup whatsapp --tunnel own` still requires cloudflared on PATH and proposes `brew install cloudflared`; --check reports `tool:cloudflared` as pending and exits 1.
claim: an own-tunnel setup asks to install a tool nothing in that configuration uses, and a host without it can never reach check-exit 0 for an own tunnel.
expected: skip the cloudflared tool step when `tunnelKind(filled) === 'own'`.
fix: in channelSteps, emit the cloudflared toolStep only when `tunnelKind(filled) !== 'own'`.

FINDING 8
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:384
evidence: `if (!readable.ok) return { kind: 'failed', step: input.steps[0].id, detail: readable.reason };` — same pattern at 398 and 412 (`detail: written.reason`). `readable.detail`/`written.detail` carry the paths: `malformed(path)` puts the setup.json path in detail (line 150) and `setup-busy` puts the lock file path in detail (line 274). The check path keeps the detail (checkSteps returns the refusal whole at 435), so `bots setup --check` prints `setup-record-malformed: <path>` while a run prints `bots: setup-step-failed: state: setup-record-malformed` — no file named, no remedy.
claim: on a run, a damaged setup record or a held lock fails with the bare reason and neither the file to fix nor the lock to wait on; the identical refusal on --check names the file.
expected: the run's step-failed detail carries the path the refusal already computed.
fix: use `detail: refusalText(readable)` / `refusalText(written)` (reason plus detail) instead of the reason alone.

FINDING 9
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:954
evidence: `if (!isSecretName(name)) return unknownName(name);` → unknownName (line 185) produces `BAD!NAME is not stored, run bots secret set BAD!NAME`. The suggested command exits 2: `bots secret set 'BAD!NAME'` → `bots: secret-name-invalid: BAD!NAME` (bots.cjs:2462-2464).
claim: for a name that fails the grammar, the refusal's own remedy command dead-ends in a second refusal.
expected: an invalid name is reported as invalid, with the grammar, not as "not stored" with an unrunnable fix.
fix: return a name-invalid refusal (`secret-name-invalid`, e.g. `${name} is not a secret name; names take lowercase letters, digits and hyphens`) instead of unknownName at line 954.

FINDING 10
severity: P1
file: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:639
evidence: `return body === challenge ? null : `bots: whatsapp handshake failed at ${shown}: HTTP ${response.status}`;` — when the status is 200 and the body is not the challenge, the line reads `bots: whatsapp handshake failed at <host>: HTTP 200`.
claim: a challenge-mismatch (listener up but answering the wrong value) is reported as "HTTP 200", which reads as transport success and sends the operator to the wrong layer.
expected: a distinct cause, e.g. `bots: whatsapp handshake failed at ${shown}: the challenge did not come back`.
fix: `if (response.status !== 200) return ...; return body === challenge ? null : `bots: whatsapp handshake failed at ${shown}: wrong challenge echoed back`;`

FINDING 11
severity: P1
file: .skilled/bin/bots.cjs:2288
evidence: runSetupVerb resolves `rt.stateRoot.userStateRoot(config.value, env)` with the SHELL env, which honors SKILLED_BOTS_STATE_ROOT as an absolute pinned root (state-root.ts:120-121). Every other verb resolves under `rt.installer.jobEnv` (bots.cjs:3398, 2471, 1319), which rebuilds launchd's bare env and, for a repo with no installed job and no config `stateRoot`, passes only `XDG_STATE_HOME: dirname(shellRoot)` (installer.ts:1074). Live: with `SKILLED_BOTS_STATE_ROOT=/tmp/ZZZ_MARKER_ROOT`, `bots remember --list` reads `/tmp/system-skilled-bots/memory/shared.md` — not the pinned root.
claim: `bots setup` writes the state root at the SKILLED_BOTS_STATE_ROOT the operator exports, while status/secret/remember/inbox silently resolve `dirname(that)/system-skilled-bots` — two different roots, no warning.
expected: one resolution per shell: the pinned env is either honored by the job env too, or refused with a line naming the mismatch (as STATE_HOME_CHANGED does at install).
fix: carry the shell's SKILLED_BOTS_STATE_ROOT into jobEnv's reconstructed environment (or have runSetupVerb resolve under jobEnv like the other verbs).

FINDING 12
severity: P2
file: .skilled/bin/bots.cjs:365
evidence: checkRemember refuses `--list`+fact and `--list`+`--forget` but not `--list`+`--type` or `--list`+`--as`; rememberVerb's list path (1342-1367) never reads either. USAGE line 101 documents `remember --list [--bot <id>] [--json]` only. Live: `remember --list --type user` → exit 0, filter silently ignored; `remember --list --as someone` → `bots: --as needs a tty` exit 2 — a flag the verb ignores still fails a read (checkActorOptions runs for remember at line 3372).
claim: --list accepts flags it ignores, and one of them can kill a read-only listing.
expected: refuse `--type`/`--as` with `--list` (`remember --list takes no --type/--as`), as `chat --list takes no --conversation` does.
fix: in checkRemember add `if (list && options.type !== undefined) return 'remember --list takes no --type';` and the same for `as`.

FINDING 13
severity: P2
file: .skilled/bin/bots.cjs:564
evidence: `if (!optionsDone && (token === '--help' || token === '-h')) return { help: true };` — help short-circuits before the verb is validated. Live: `bots badverb --help` → full USAGE, exit 0; `bots channel badsub --help` → exit 0.
claim: `--help` on an unknown verb or subverb silently succeeds; the `unknown verb` error is never reported.
expected: help prints for known verbs; `bots badverb --help` reports `unknown verb: badverb` (exit 2), or at minimum exits non-zero.
fix: parse the verb first and only return `{ help: true }` once the verb (and channel sub-verb) is known, or print `bots: unknown verb: <v>` when help is requested for one.

FINDING 14
severity: P2
file: .skilled/bin/bots.cjs:514
evidence: `if (options.remove === true) { const given = ['secret', 'tunnel', 'hostname'].find(...) ... }` — 'as' is missing from the refused list, so `channel setup telegram --remove --as me` is accepted; removeChannel ignores `options.actor` entirely. Live: accepted (ran to `setup-needs-tty`).
claim: --as is silently accepted and ignored on `channel setup --remove`, while its sibling flags are refused.
expected: `channel setup --remove takes no --as`.
fix: add `'as'` to the refused list at line 515.

FINDING 15
severity: P2
file: .skilled/bin/bots.cjs:1373
evidence: `if (result.reason === 'memory-entry-unknown') { ...; return 2; }` — a missing memory entry is a usage error, while `channel roster remove nobody` prints `bots: nobody is not on the roster` and exits 0 (line 1635), `secret forget` on an unheld name exits 0 (`bots: secret X was not held`, line 2530), and `grants revoke` on a missing id exits 4 (line 944).
claim: removing something that is not there exits 0, 2 or 4 depending on the verb — a script cannot read one consistent class.
expected: one treatment for "the named thing is not there" — e.g. refused 4 like grants, or a 0-with-note like secrets/roster.
fix: align the three: make `memory-entry-unknown` and roster-nonmember share the grant/secrets convention (0-with-note or 4-refusal) and document the choice.

FINDING 16
severity: P2
file: .skilled/bin/bots.cjs:3533
evidence: `check bots/config.json stateRoot and XDG_STATE_HOME` — the env that actually outranks both in a job file, SKILLED_BOTS_STATE_ROOT (state-root.ts:46, pinned via plist-render.ts:333), is not named.
claim: the warning points the operator at the two lower-precedence knobs and omits the one an installed job file pins.
expected: name all three resolution inputs, e.g. `check SKILLED_BOTS_STATE_ROOT, bots/config.json stateRoot and XDG_STATE_HOME`.
fix: add `SKILLED_BOTS_STATE_ROOT` to the warning text.

FINDING 17
severity: P2
file: .skilled/bin/bots.cjs:262
evidence: `setup: { ids: 0, options: ['check', 'remove', 'json'] }` — no `as`, while `channel setup` takes `--as` (line 251 spec; USAGE lines 128-133 show the asymmetry). runSetupVerb hard-pins `resolveActor({ as: null, ...})` at line 2292. `bots setup --as me` → `setup takes no --as` exit 2; when no operator resolves, the channel roster step fails and its detail tells the operator to leave the guided run for `bots channel setup <channel> --as <name>` (channel-setup.ts:417).
claim: the same --as flag exists on the channel walk but not on the top-level setup that walks it, so a first run cannot name its roster owner.
expected: `setup --as <name>` accepted and passed into the channel steps' actor.
fix: add `'as'` to the setup spec options and pass it through runSetupVerb's resolveActor.

FINDING 18
severity: P2
file: .skilled/bin/bots.cjs:2501
evidence: `process.stderr.write('bots: --store keychain: no keychain program on this host\n'); return 2;` — and the lib's own `keychainUnavailable` (secrets.ts:169-170) carries the same text. The sibling length refusal in the same file names the fallback: `use --store file` (secrets.ts:714).
claim: a keychain-less host is told only that there is no keychain, not that `--store file` is the working path.
expected: append `use --store file` to both messages.
fix: `bots: --store keychain: no keychain program on this host, use --store file` and the same suffix on secrets.ts:170's detail.

FINDING 19
severity: P2
file: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:294
evidence: `return unreadable(`index unreadable: ${code}`)`, `'index-invalid: not JSON'` (301), `'index-invalid: schemaVersion'` (306-308) — the `path` computed at line 287 never reaches the detail, so `secret list`/`set`/`forget` print e.g. `bots: secret-store-unreadable: index-invalid: not JSON` with no file named. The setup record's sibling refusal does name its file (`malformed(path)`, setup-steps.ts:150).
claim: a damaged secrets index is reported with a reason and an errno but no path to repair.
expected: the detail names `join(secretsFolder, INDEX_FILE)`.
fix: include the index path in the unreadable details (e.g. `index-invalid: not JSON: ${path}`).

FINDING 20
severity: P2
file: .skilled/bin/bots.cjs:1809
evidence: `io.stderr.write(`bots: ${name} rejected the credential\n`); return 1;` and line 1813 `bots: channel-daemon-unreachable: ${probe.detail}` — the same probe outcomes inside `channel setup` print the fix: probeFailureLine (channel-setup.ts:845-858) prints `set a new one with bots secret set ${base}` and `start it with bots enable daemon:signal`.
claim: `channel listen`'s probe failures name the failure but not the secret to fix or the job to start, while the identical outcomes under setup name both.
expected: reuse probeFailureLine (or its text) in the listen path so the remediation matches.
fix: route the listen probe failure through probeFailureLine before exiting.

FINDING 21
severity: P2
file: .skilled/bin/bots.cjs:1567
evidence: `io.stderr.write(`bots: channel-unlinked: ${name}:${conversation}\n`); return refused;` — names what is missing but not the command that links it, unlike the sibling lines `add an owner first`, `run bots schedule install ${id}`, `set "identity": ...`.
claim: the refusal says the chat is not linked and stops; the link verb is never named.
expected: e.g. `bots: channel-unlinked: telegram:conv; link it with bots channel link telegram`.
fix: append the link command to the line.

FINDING 22
severity: P2
file: .skilled/bin/bots.cjs:94
evidence: USAGE `chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]` places --conversation outside the alternation, reading as valid on all three forms; checkChat refuses it on --list: `return 'chat --list takes no --conversation'` (line 426, live: exit 2).
claim: the usage line advertises --conversation for `chat --list` which the parser refuses.
expected: the usage scopes the flag, e.g. `chat <id> [--message <text> | --transcript [--json]] [--conversation <name>]` plus the `chat <id> --list [--json]` form.
fix: restructure the chat usage line so --conversation appears only on the send/transcript form.

FINDING 23
severity: P2
file: .skilled/bin/bots.cjs:2463
evidence: `process.stderr.write(`bots: secret-name-invalid: ${name}\n`); return 2;` — the bare name, no grammar. The runtime's own message says `a secret name takes lowercase letters, digits and hyphens` (channel-link.ts:415) and intake's sibling says `--secret takes a secret name`.
claim: a bad secret name on `secret set`/`forget` is refused without saying what the grammar is.
expected: the line carries the grammar: `bots: secret-name-invalid: BAD!NAME (lowercase letters, digits and hyphens, at most 64 characters)`.
fix: append the grammar to the stderr line.

TOTAL 23
```

Notes on what I checked and did not report: `enqueue --git-commit` exiting 0 silently for a repo with no git-hook bots is deliberate (post-commit hook path); the `intake listen --port` 1-65535 vs `schedule install intake:` 1024-65535 split is deliberate (foreground vs installed job); `channel listen` listing `terminal` while setup/link list four is correct (`LISTEN_CHANNELS` vs `CHANNEL_NAMES`); `/doctor:git setup` and `.skilled/scripts/install-git-hooks.sh` both exist as named; `workflow check`'s exit 2 for a checker failure is documented in its own contract; and every verb's `--help` printing the one shared USAGE is by design except the unknown-verb case in finding 13.
