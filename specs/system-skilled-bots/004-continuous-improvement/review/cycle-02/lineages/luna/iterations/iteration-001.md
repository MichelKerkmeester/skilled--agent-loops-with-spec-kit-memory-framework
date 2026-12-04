# Deep Review Iteration 001

## Dispatcher

- Session: `fanout-luna-1796345003084-kjg7y1`; iteration: 1 of 3.
- Target: the 11 bot skill documentation files in `review-scope-files.txt`, compared against the bots CLI and runtime.
- Dimension: correctness.
- Operator review focus addressed: checked the enqueue source refusals, extra positional handling, and malformed drained request IDs against the relevant reference text and current CLI/runtime code. Secret handling and setup undo are reserved for later dimensions.

## Files Reviewed

- Documentation search: all 11 files listed in `review-scope-files.txt`.
- Direct documentation reads: `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`.
- Code: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts`.

## Findings - New

## Findings by Severity

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The enqueue command reference omits reserved source refusals** -- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43` -- The reference gives the enqueue form but does not name the reserved `chain`, `answer`, or `git-commit` sources or their exit code. A reader substituting one of those values receives a producer-specific refusal before queueing. The user guide documents the refusals, so this finding is limited to the command reference row. [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md:43] [SOURCE: .skilled/bin/bots.cjs:409] [SOURCE: .skilled/bin/bots.cjs:410] [SOURCE: .skilled/bin/bots.cjs:411] [SOURCE: .skilled/bin/bots.cjs:3317] [SOURCE: .skilled/bin/bots.cjs:310]
Finding class: instance-only
Scope proof: searched all 11 manifest docs for the three source names; `USER-GUIDE.md:2394` documents them, while the enqueue row at `run-queue-and-answer.md:43` does not.
Affected surface hints: ["run-queue-and-answer command reference", "bots enqueue CLI validation"]
Case: a reader substitutes `answer`, `chain`, or `git-commit` for `<name>` and expects the command to queue a request.

## Traceability Checks

- `spec_code`: partial. The reference row has the omission above; the matching user-guide paragraph and current CLI behavior were checked at the cited lines.
- `checklist_evidence`: not applicable. This target is skill documentation and runtime behavior, not a spec acceptance checklist.

## Integration Evidence

- `.skilled/bin/bots.cjs:397` parses enqueue arguments, and `.skilled/bin/bots.cjs:409`, `.skilled/bin/bots.cjs:410`, and `.skilled/bin/bots.cjs:411` reject the reserved sources. `.skilled/bin/bots.cjs:3317` routes the parse error through `usageExit`; `.skilled/bin/bots.cjs:310` returns exit 2. The runtime enqueue path is not called for those values.

## Edge Cases

- A broad discovery query initially surfaced paths outside the pre-bound manifest. No finding uses those results; subsequent searches and reads were limited to the 11 manifest docs and named CLI/runtime surfaces.
- The workflow's run-opening step normally stages its event under the system temp directory. This dispatch confines working files to the lineage, so the event was staged at the lineage's `.gateway-event.json` and still recorded through the append gateway.
- No `steer.md` was present at iteration start.

## Confirmed-Clean Surfaces

- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2394` matches the current producer-specific source refusals and exit 2 behavior.
- `.skilled/bin/bots.cjs:405` names an extra positional word as `unexpected argument: <word>`; no in-scope documentation line claims the older missing-bot-id error for that case.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:384` strips the `.json` suffix for a malformed request's reported id. The in-scope quarantine reference uses only the generic `<request-id>` placeholder at `USER-GUIDE.md:2607`.

## Ruled Out

- Extra positional word: no contradictory documentation claim was found; the command reference displays one bot id and does not specify the error text.
- Malformed drained request id suffix: the docs do not state that the reported id retains `.json`.

## Next Focus

- Dimension: security.
- Focus area: secret prompt cancellation after a typed byte; whether `bots secret list` writes state.
- Reason: verify the two recent secret-path changes against the user guide and mode references.
- Rotation status: correctness completed; security is the next configured dimension.
- Blocked/productive carry-forward: the direct documentation-to-code comparison was productive; keep the scope bounded to manifest paths and named code surfaces.
- Required evidence: exact documentation and code file:line pairs for both secret behaviors.

Review verdict: PASS
