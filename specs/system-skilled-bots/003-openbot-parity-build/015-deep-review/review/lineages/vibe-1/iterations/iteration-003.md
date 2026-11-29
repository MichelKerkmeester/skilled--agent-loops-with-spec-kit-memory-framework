# Review Iteration 003

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-001 (depth 1 of 3), dimension security
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus by checking the vault's durable record against the reader that accepts it, and by running the design's own verification table against the code it quotes.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:286-380`
- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:811-989`
- `.skilled/skills/system-skilled-bots/runtime/lib/secret-matcher.ts:1-100`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:650-740`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:52-62`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:264-292`
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:47-50`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:288-340`
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:35-36`
- `specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md:16-120`
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:441-470`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1655`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **`readSecretsIndex` accepts and re-persists a `value` key on an index entry, which `contracts/records.md` section 8 forbids** -- `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:329` -- The contract says "The index holds metadata and never a value." The reader builds each entry as `{ ...raw, backend, createdAt, updatedAt, setBy }` (`secrets.ts:329`), so any key the entry carries survives, and `writeSecretsIndex` writes `{ ...index, entries }` (`secrets.ts:341-342`), so a `value` key is written back on the next `set` or `forget`. `listSecrets` (`secrets.ts:888-891`) builds its rows field by field and does not print it, so nothing leaks through the listing; the gap is that the runtime never removes a value the contract says the file cannot hold.
   Finding class: validation-gap
   Scope proof: `secrets.ts` is inside frontier node F-1-001's scope and inside the declared review target.
   Affected surface hints: `runtime/lib/secrets.ts` `readSecretsIndex` and `writeSecretsIndex`, `contracts/records.md` section 8, `runtime/tests/secrets.vitest.ts`
   Case: an index written by a hand edit or by a runtime that stored values carries `"demo": {"backend":"file","createdAt":"...","updatedAt":"...","setBy":"ada","value":"hunter2"}`. `bots secret set other` rewrites the index and the `value` key is still there.

2. **The leak-check design's verification table quotes three line numbers and one call-site count that no longer match the code** -- `specs/system-skilled-bots/003-openbot-parity-build/008-vault/design/leak-checks.md:117` -- The table's first row says `rg -n 'MIN_SECRET_LENGTH = ' .../dispatch.ts` prints `54:export const MIN_SECRET_LENGTH = 8;`; the constant is at `dispatch.ts:61` and line 54 is `VIBE_RUN_UNFINISHED`. The second row says `collectKnownSecrets(env, context.checkoutRoot)` prints "one line, 942" in `runner.ts`; that call does not exist — the only call is `collectKnownSecrets(env, checkoutRoot)` at `dispatch.ts:309`. The third row says `collectKnownSecrets(` prints "four lines, one each in `answer.ts`, `delivery.ts`, `dispatch.ts` and `runner.ts`"; it prints two lines, both in `dispatch.ts` (`dispatch.ts:264` and `dispatch.ts:309`). The fourth row says `process.stderr.write(stderr)` prints "one line, 1637" in `executor-audit.ts`; it is at `executor-audit.ts:1655`. Section 3 of the same file also cites `dispatch.ts:54` and `dispatch.ts:289` for the short-value residual; line 54 is `VIBE_RUN_UNFINISHED` and line 289 is a closing brace.
   Finding class: stale-reference
   Scope proof: the design document is inside the declared review target; the code it quotes is inside frontier node F-1-001's scope.
   Affected surface hints: `008-vault/design/leak-checks.md` sections 3 and 5, `runtime/lib/dispatch.ts`, `runtime/lib/runner.ts`, `system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`
   Case: an operator verifying the leak-check design runs the table's first command, gets `61:export const MIN_SECRET_LENGTH = 8;` instead of the quoted `54:`, and cannot tell whether the design was implemented or the code moved.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | `contracts/records.md` section 8 checked against `secrets.ts`: the name grammar (`secrets.ts:50`), the 64-character bound (`secrets.ts:53`), the environment prefix (`secrets.ts:56`), the 0600 index write (`secrets.ts:342`) and the 0700 folder (`secrets.ts:355`) all match. The "never a value" rule does not (finding 1). |
| `checklist_evidence` | notApplicable | This iteration reviewed the vault modules and a design document, not a phase checklist. |

## Integration Evidence

- Redaction token: `runner.ts:726` writes `[redacted: ${name}]`, and `scanForms` (`runner.ts:676-698`) strips the `vault:` prefix so a vault value redacts under the secret's name, as `records.md` section 17 fixes.
- The 8-character floor is a stated residual, not a defect: `leak-checks.md:35` records it as threat-model row T9 and `dispatch.ts:61` defines it.
- File modes: `state-root.ts:47-50` fixes `STATE_DIR_MODE = 0o700` and `STATE_FILE_MODE = 0o600`; `memory.ts:294` and `memory.ts:338` write memory files 0600, `routine-state.ts:35-36` chmods the routine state file 0600 after every write, and `secrets.ts:342` writes the index 0600.

## Edge Cases

- `writeStateAtomic` sets no file mode, so a needs-you item file takes the process umask. `contracts/records.md` section 1 claims only "written by temp file and rename" for that file and claims owner-only for the routine state file, which does chmod. The state root folder is 0700 (`state-root.ts:47`), so the item is not readable by another user. Recorded as a clean surface with the note that the contract makes no mode claim here.
- `redactText` falls back to the literal name `secret` when no form matches a stretch (`runner.ts:722`). That produces `[redacted: secret]`, a token whose name is not a secret name. It is reachable only when the matcher reports a range no form covers, which the matcher's own construction makes unlikely. Recorded as an edge case, not a finding.

## Confirmed-Clean Surfaces

- `readSecretsIndex` refuses a non-integer or newer `schemaVersion`, a non-object `entries`, an invalid name, an unknown backend and a non-instant timestamp (`secrets.ts:303-327`).
- `setSecret` refuses an empty value and a value over 16,384 code points, writes through the backend, reads the value back and compares it before it writes the index (`secrets.ts:811-866`).
- `forgetSecret` removes the index row before it deletes the value, so a crash leaves a value with no row rather than a row with no value (`secrets.ts:904-940`).
- `knownSecretValues` keys vault rows `vault:<name>` and returns a refusal rather than a partial map when one row cannot be read (`secrets.ts:971-988`).
- `secret-matcher.ts` is a one-pass matcher with a state cap and a per-value fallback past it (`secret-matcher.ts:41-100`), so a very long value cannot exhaust memory.

## Ruled Out

- "A secret shorter than 8 characters is silently unredacted by mistake": ruled out as a defect. `leak-checks.md:35` states the floor and files it as threat-model row T9, and `dispatch.ts:61` documents why the floor exists.
- "The secrets index is written world-readable": ruled out. `secrets.ts:342` writes with `STATE_FILE_MODE` (0600) and `prepareFolder` chmods the folder 0700 and re-narrows the index on every write (`secrets.ts:353-361`).
- "`listSecrets` prints a stored value": ruled out. It builds each row from five named fields (`secrets.ts:888-891`).

## Next Focus

- Dimension: security
- Focus area: frontier node F-1-006's security dimension — the CLI's argument handling, the `--as` actor gate, the tty requirement on `answer --as` and `schedule install --full-access`, and the recursion guard
- Reason: F-1-001's security pass is complete; F-1-006's security dimension is uncovered and the CLI is the trust boundary every verb crosses
- Rotation status: F-1-001 correctness and security covered; F-1-006 correctness covered, security next
- Blocked/productive carry-forward: productive — running the design's own verification table against the code found four stale rows in one pass
- Required evidence: `bots.cjs`'s tty checks and `--as` gate against `contracts/refusals.md`, the recursion guard, and the `secret set` stdin path

Review verdict: CONDITIONAL
