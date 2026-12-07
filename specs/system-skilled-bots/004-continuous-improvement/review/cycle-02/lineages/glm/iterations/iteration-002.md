# DEEP-REVIEW — Iteration 2 (glm lineage)

Dispatcher: fan-out lineage glm, session `fanout-glm-1796345003084-kjg7y1`, generation 1, mode review. Route proof: Resolved route: mode=review target_agent=deep-review. Iteration 2 of 3, stop policy max-iterations. Sources read this iteration: `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/steer.md` — absent (does not exist); state log, registry, strategy, config, iteration-001 delta read per Step 2.

## Dimension

**Security** — trust boundaries, secrets handling, input validation in documented flows, applied to the declared target: system-skilled-bots docs and guides against the code (11 scope files vs `.skilled/bin/bots.cjs` and `runtime/lib/*.ts`).

## Operator Review Focus (how this iteration addressed it)

The bound focus (doc-vs-code mismatches, doc file:line + code file:line each) was applied to the security surface this iteration:

1. **Child-write bar read-form lists vs code** — `USER-GUIDE.md:1724,2217` and `INSTALL-GUIDE.md:657` list the reads that stay open inside a bot run. Code verified: chat `--transcript`/`--list` open (`.skilled/bin/bots.cjs:3345`), plain/`--json`/`--all` status open (`bots.cjs:3349-3353`), `secret list` open (`bots.cjs:3363`), `channel list` and `channel roster list` open (`bots.cjs:2193`), `remember --list` open (`bots.cjs:3337`), `workflow check` open (`bots.cjs:3329`), `inbox` unchecked (open, `bots.cjs:3406`), `ui` runs before the child refusals by design (`bots.cjs:3323-3325`, claimed at `ARCHITECTURE.md:785`), `grants` refused in every form including list (`bots.cjs:1958-1965`, claimed at `USER-GUIDE.md:1724`). **No mismatch.**
2. **Vault env contract** — `USER-GUIDE.md:434,2449` and `ARCHITECTURE.md:621` claim the child reads `SKILLED_BOT_SECRET_<NAME>` upper-cased with hyphens as underscores. Code: `secrets.ts:56` (`SECRET_ENV_PREFIX`) and `secrets.ts:207` (`SECRET_ENV_PREFIX + name.toUpperCase().replace(/-/g, '_')`). **Match.**
3. **Intake trust boundary** — `USER-GUIDE.md:1813-1819`: binds `127.0.0.1` only, `x-signature` HMAC-SHA256 over raw body bytes in lower-case hex, bad signature 401 `intake-signature-invalid`, body over 1 MiB 413 `intake-body-too-large`. Code: `event-intake.ts:42` (`INTAKE_HOST = '127.0.0.1'`), `:225` (401 `intake-signature-invalid` over raw bytes), `:224` + `event-adapters.ts:38` (`INTAKE_BODY_LIMIT_BYTES = 1_048_576` = 1 MiB). **Match.**
4. **`--as` identity rule** — `run-queue-and-answer.md:39-40` ("Outside a tty the CLI refuses a name that is not the OS user with `bots: --as needs a tty`"). Code: `bots.cjs:350,356` (`--as needs a tty` exactly when not a tty and the name is not the OS user). **Match.**
5. **Channel credential handling** — `messaging-channels.md:26` ("A secret value is never an argument... reads one line from stdin when stdin is not a terminal and prompts with echo off when it is") matches `bots.cjs:2535-2537` (`readSecretValue`); `messaging-channels.md:96` ("refuses a name longer than 48 characters with `secret-name-invalid` and exit 4") matches the refused-before-dispatch exit mapping (`run-context.ts:39-46`, `refused: 4`). **Match.**
6. **Keychain size bound** — `USER-GUIDE.md:2475` claims a flat per-value bound of 1984 bytes. Code enforces a different bound. **Mismatch found — P2 finding 1.**

## Files Reviewed

- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:434,1724,1806-1822,2217,2449-2478`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:26-124`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:39-46,77-85`
- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:657-659`
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:621,785`
- `.skilled/bin/bots.cjs:3343-3365,3406,350-356,1958-1965,2535-2537` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:56-68,200-215,695-760` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts:42,208-240` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts:38,94-133` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-46` (read-only)
- `.skilled/skills/system-skilled-bots/runtime/lib/actor.ts:96-116` (read-only)

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None new this iteration. R1-P1-001 (stale enforcement-table anchors, iteration 1) remains active and keeps this iteration's verdict at CONDITIONAL.

### P2 Findings

1. **Documented keychain value bound does not match the enforced bound** -- .skilled/skills/system-skilled-bots/USER-GUIDE.md:2475 -- The doc states a flat per-value limit: "The macOS keychain holds at most 1984 bytes for one value, so a longer one prints `bots: secret-too-long: the keychain holds at most 1984 bytes for one value, use --store file` and exits 2." The code refuses on a different measure: `secrets.ts:68` sets `KEYCHAIN_LINE_MAX_BYTES = 4095` (the whole `add-generic-password ... -w <hex>` line, `secrets.ts:695-712`), and the refusal fires only when that line exceeds 4095 bytes — with the value stored as doubled-length hex, the effective raw-value capacity depends on the account-name length and is not a flat 1984. A raw value in the divergence window (just over 1984 bytes) is stored successfully where the doc claims a refusal, and the refusal text itself (`secrets.ts:712`) names the same stale 1984 figure its own check no longer enforces.
   Finding class: wrong/stale claim (documented bound vs enforced bound).
   Scope proof: in-scope doc line `USER-GUIDE.md:2475` vs declared comparator `runtime/lib/secrets.ts:68` and `runtime/lib/secrets.ts:711-712`.
   Affected surface hints: USER-GUIDE.md §9.2 secrets bounds list; the `secret-too-long` refusal text in `runtime/lib/secrets.ts`; the same figure repeated nowhere else in scope (grep over the 11 docs: single occurrence).
   Case: On macOS, run `printf '%s\n' "$(head -c 2000 /dev/urandom | base64)" | bots secret set demo` — a value over the documented 1984-byte bound. The CLI stores it in the keychain and exits 0; the documented rule says it must have been refused `secret-too-long` with exit 2.

## Traceability Checks

- **spec_code** (core): pass — security claims verified line-by-line: read-form lists vs the child-write checks, env naming vs `secrets.ts:207`, intake host/signature/limits vs `event-intake.ts:42,224-225` and `event-adapters.ts:38`, `--as` tty rule vs `bots.cjs:350,356`, exit-code mapping vs `run-context.ts:39-46`. Evidence refs: those pairs.
- **checklist_evidence** (core): pass — the five dispatch-named code changes were re-read through the security lens this iteration (secret prompt abort, secret list state, enqueue producer refusals all re-confirmed clean); the keychain bound check produced R2-P2-001. Evidence refs: `.skilled/bin/bots.cjs:2479-2495`, `.skilled/bin/bots.cjs:2561-2591`, `.skilled/bin/bots.cjs:409-411`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:68`.

## Integration Evidence

Exact integration surfaces reviewed this iteration: `.skilled/bin/bots.cjs` (child-write checks 3343-3365, `--as` gate 350-356, grants bar 1958-1965, secret prompt reader 2535-2537), and runtime modules `secrets.ts` (env naming 207, stores and bounds 56-68, 695-760), `event-intake.ts` (host/signature/body limit 42, 208-240), `event-adapters.ts` (body limit constant 38, adapter wiring 94-133), `run-context.ts` (exit-code contract 39-46), `actor.ts` (actor resolution 96-116) — each named with lines above.

## Edge Cases

- Ambiguity: whether the 1984 figure in the refusal message makes the doc "correct by quotation". Resolution: the doc states the bound as behavior ("holds at most 1984 bytes... so a longer one prints"), not as a quotation of an error string; the enforced behavior contradicts the stated bound, so the mismatch stands at P2 with the message itself named as sharing the stale figure.
- Partial coverage: the post-run redaction forms and the `<8` chars search floor are described in the feature catalog, which is outside the declared review scope; no in-scope doc states them, so no tieable check was possible this iteration (recorded as a scope limit, not a pass).

## Confirmed-Clean Surfaces

- Child-write bar read-form lists (`USER-GUIDE.md:1724,2217`, `INSTALL-GUIDE.md:657`) match the code checks exactly.
- `SKILLED_BOT_SECRET_<NAME>` env naming matches `secrets.ts:56,207`.
- Intake host binding, signature scheme, 401 and 413 (1 MiB) match `event-intake.ts` and `event-adapters.ts`.
- `--as` tty rule matches `bots.cjs:350,356`.
- Channel-link `secret-name-invalid` exit 4 matches `run-context.ts:44`.
- Secret value never an argument; stdin/echo-off split matches `bots.cjs:2535-2537`.

## Ruled Out

- Redaction claims: no in-scope doc states the redaction form list or the minimum search length, so `runner.ts:596-664` has nothing in-scope to contradict (feature-catalog-only content, out of scope).
- `bots secret list` as a child-readable write risk: verified again as a pure read (`bots.cjs:2479-2495`, `secrets.ts:884-893`); the docs' placement of it in the open-reads list is correct.
- Intake stale-timestamp 401 (`event-intake.ts:236`): the in-scope docs do not mention the timestamp check; omission without a contradicting claim, not reported.

## SCOPE VIOLATIONS

None. All writes this iteration stayed inside `specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/lineages/glm/`.

## Next Focus

- Dimension: traceability
- Focus area: doc-vs-code alignment across the remaining untouched scope files — `bot-definition.md` vs `runtime/lib/definition.ts`, `approval-ladder.md` vs `runtime/lib/approval.ts`, `schedule-lifecycle.md` vs `runtime/lib/routine.ts`/`cron-translator.ts`, `status-and-inbox.md` rows vs `status.ts`, plus the cited `bots.cjs`/`lib` line anchors in README.md and INSTALL-GUIDE.md (the anchor-drift pattern from iteration 1), and the remaining core-protocol evidence for `spec_code`/`checklist_evidence`.
- Reason: last iteration under the 3-iteration cap; core protocol coverage and the untouched scope files close here.
- Rotation status: correctness (1) and security (2) complete; traceability third; maintainability will remain uncovered at the cap and is recorded as such at the terminal gates.
- Blocked/productive carry-forward: productive — the anchor-verification sweep generalizes; nothing blocked.
- Required evidence: doc file:line plus contradicting code file:line per finding.
- Recovery note: not applicable.

Review verdict: CONDITIONAL
