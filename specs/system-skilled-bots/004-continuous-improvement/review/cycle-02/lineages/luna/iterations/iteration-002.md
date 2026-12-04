# Deep Review Iteration 002

## Dispatcher

- Session: `fanout-luna-1796345003084-kjg7y1`; iteration: 2 of 3.
- Target: the 11 bot skill documentation files in `review-scope-files.txt`, compared against the bots CLI and runtime.
- Dimension: security.
- Operator review focus addressed: checked whether the docs accurately describe secret prompt aborts and the child-run behavior of `bots secret list`, including whether listing writes state.
- Prior active findings carried forward: one P2 from iteration 1.

## Files Reviewed

- Documentation search: all 11 files listed in `review-scope-files.txt`.
- Direct documentation reads: `.skilled/skills/system-skilled-bots/README.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md`, `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`.
- Code: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts`.

## Findings - New

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The README says no mode or command runs `bots secret list`** -- `.skilled/skills/system-skilled-bots/README.md:49` -- The sentence groups `set`, `list`, and `forget` together and says no mode or command runs them. The CLI blocks only non-list secret verbs inside a bot run, so a child run can call `bots secret list`; that path reads the index and prints names, backends, and timestamps, never values. [SOURCE: .skilled/skills/system-skilled-bots/README.md:49] [SOURCE: .skilled/bin/bots.cjs:3363] [SOURCE: .skilled/bin/bots.cjs:2479] [SOURCE: .skilled/bin/bots.cjs:2490] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:884]
Finding class: instance-only
Scope proof: searched all 11 manifest docs for secret-list and child-run claims; USER-GUIDE.md:1724 correctly lists secret list among child-readable forms, while README.md:49 says no command runs it.
Affected surface hints: ["README secret command summary", "bot-child secret command boundary"]
Case: a bot run invokes `bots secret list`; the current CLI allows the read, despite the README sentence.

2. **The secret error list omits prompt aborts as a no-input case** -- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2474` -- The documented `secret-no-input` case covers an empty pipe, but the terminal prompt also returns that refusal when Ctrl+C or Ctrl+D is pressed after any typed byte. The CLI prints the refusal and exits 2, so the error entry omits a current prompt cancellation path. [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:2474] [SOURCE: .skilled/bin/bots.cjs:2560] [SOURCE: .skilled/bin/bots.cjs:2564] [SOURCE: .skilled/bin/bots.cjs:2591] [SOURCE: .skilled/bin/bots.cjs:2503] [SOURCE: .skilled/bin/bots.cjs:2505]
Finding class: instance-only
Scope proof: searched the manifest docs for `secret-no-input`, `Ctrl+C`, and `Ctrl+D`; the user-guide error row mentions the empty pipe while the prompt implementation accepts either abort byte regardless of prior input.
Affected surface hints: ["USER-GUIDE secret error reference", "bots secret set terminal prompt"]
Case: an operator types one secret byte, then presses Ctrl+C or Ctrl+D; the command prints `bots: secret-no-input: <name>` and exits 2.

## Traceability Checks

- `spec_code`: partial. The README's access claim and the user-guide error conditions omit current CLI behavior; exact documentation/code pairs are cited above.
- `checklist_evidence`: not applicable. This target is skill documentation and runtime behavior, not a spec acceptance checklist.

## Integration Evidence

- `.skilled/bin/bots.cjs:3363` keeps `secret list` open inside a bot run while refusing secret writes. `.skilled/bin/bots.cjs:2479-2495` returns from the list branch before `ensureIdentityState`, and `runtime/lib/secrets.ts:884-892` only reads the index and builds rows.
- `.skilled/bin/bots.cjs:2560-2564` treats Ctrl+C and Ctrl+D as prompt abort bytes; `.skilled/bin/bots.cjs:2591` maps a stopped prompt to `secret-no-input`, and `.skilled/bin/bots.cjs:2503-2505` prints it and returns exit 2.

## Edge Cases

- No `steer.md` was present at iteration start.
- The secret listing exposes names and metadata but not values; the mismatch is that the README says the command is not run by any mode or command.
- Prompt cancellation after typed input shares the `secret-no-input` refusal with other stopped/no-input cases; no value is stored because refusal occurs before `setSecret`.

## Confirmed-Clean Surfaces

- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1724` correctly lists `bots secret list` among read forms that stay open inside a run.
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2471` matches the empty-index and unreadable-index list outcomes.
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:812` correctly says a listing never prints a secret value.
- `bots secret list` does not create identity state folders: `.skilled/bin/bots.cjs:2479-2495` returns before the state-folder creation call, and `listSecrets` at `runtime/lib/secrets.ts:884-892` is a read path.

## Ruled Out

- Secret value exposure through listing: `runtime/lib/secrets.ts:884-892` returns only name, backend, timestamps, and setter metadata; `.skilled/bin/bots.cjs:2490` prints name, backend, and timestamps.
- Secret list state mutation: the CLI returns from the read branch before `ensureIdentityState`, and the runtime listing only reads the index.
- EAGAIN prompt read: `INSTALL-GUIDE.md:659` describes the empty-buffer EAGAIN path; this is separate from the newly handled Ctrl+C/Ctrl+D abort path.

## Next Focus

- Dimension: traceability.
- Focus area: verify setup-record job undo documentation against the requirement that undo carries its job id, then check related setup command examples and cross-references.
- Reason: the operator review focus names this latest setup-record change, and the final iteration should close the concrete doc/code comparisons still within the bounded target.
- Rotation status: correctness and security reviewed; traceability is next. Maintainability remains unreviewed at the three-iteration cap.
- Blocked/productive carry-forward: direct documentation-to-code comparisons found actionable mismatches; keep searches within the manifest and named CLI/runtime surfaces.
- Required evidence: exact setup guide and runtime/CLI file:line pairs, plus current core traceability status.

Review verdict: PASS
