# Iteration 2: F-1-006 CLI thinness and the two cross-boundary contracts

## Focus

Frontier node F-1-006: do module boundaries still hold? This iteration tested the plan's Q5 claim that the CLI is thin against `.skilled/bin/bots.cjs`, and it took the two contracts that cross the CLI-to-screen seam: the chat progress line and the chat send outcome map. Q13 (channel transport drift) and the rest of Q14 are deferred to a later visit of this node.

## Findings

1. The chat progress line is a protocol with two hand-kept copies and no shared fixture. The CLI writes `· <bot> · <step>…` and owns the step vocabulary in `SEND_STEPS`, mapping the run record's last event word to `starting`, `writing`, `using a tool` or `finishing` [SOURCE: .skilled/bin/bots.cjs:1394-1410] and writing the first line before the run [SOURCE: .skilled/bin/bots.cjs:1543]. The screen breaks the same line back apart by stripping a literal `· ` prefix and a literal `…` suffix and splitting on ` · ` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:296-304], then drops the lines it recognised before composing a warning [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:311-320]. Only literals hold the two sides together: the Rust tests feed hand-written strings [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:707-710], and no CLI-side test asserts the emitted shape. A changed separator, ellipsis or step word therefore fails silently in the direction that matters: `progress_step` returns none, the progress line survives `without_progress`, and the operator reads `· bot · writing…` as the send's warning while the step row stops advancing. The JSON payload contract beside it does have a shared test [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/payload-contract.vitest.ts:1-20], so the gap is specific to this line protocol.

2. The chat send outcome map exists twice, once inline in the CLI and once as a `match` in the screen, and neither copy is the owner. The CLI maps six drain outcomes and failure modes to `EXIT_CODES` inside `sendMessage` [SOURCE: .skilled/bin/bots.cjs:1566-1588] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-48], and the screen maps those same codes back to a drawn state and a draft restore [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:446-464] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:956-988]. `ARCHITECTURE.md` states the CLI "parses one verb... and hands the verb to a library module" [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:26], but this policy is inline and no library test can reach it; the only pin on the whole map is one parked-send assertion [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:225-231]. The conflation recorded in iteration 1 is the visible symptom of this shape: a policy with two readers and no owner drifts on the side nobody tests.

## Ruled Out

- Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it.
- The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands.

## Dead Ends

- Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding.
- Searching for a shared fixture for the progress line: none exists under the runtime test tree.

## Edge Cases

- Ambiguous input: F-1-006 spans Q5, Q13 and Q14. This iteration took Q5 plus the seam contracts, and deferred Q13 and the symbol-level half of Q14.
- Contradictory evidence: `ARCHITECTURE.md:26` calls the CLI thin while `sendMessage` holds the outcome policy. Recorded as finding 2 rather than resolved by choosing one reading.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/bin/bots.cjs:1-40` (module header, thin-CLI claim), `:1270-1400` (chat loop, `chatCommand`, `deferredNotice`, `SEND_STEPS`, `watchSend`), `:1465-1590` (`sendMessage`), `:2853-2930` (secret prompt), `:3412` (`requestStop` in `stopVerb`)
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:26`, `:171`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs:296-320`, `:446-464`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:700-712`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:956-996`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88`
- `.skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:39-48`
- `.skilled/skills/system-skilled-bots/runtime/tests/payload-contract.vitest.ts:1-20`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:220-232`
- `.github/workflows/bots-runtime.yml:1-40`

## Assessment

- New information ratio: 0.75
- Questions addressed: the Q5 half of F-1-006, and the Q14 premise as a negative
- Questions answered: none completely; the boundary claim is now evidenced in both directions

## Reflection

- What worked and why: following one datum across the language seam (the progress line) and one policy across it (the outcome map) found both defects. Walking the seam rather than the file is what made the two copies visible.
- What did not work and why: the first glob for step words failed on zsh option parsing, so the vocabulary search had to be re-run with `rg`. Q14's premise cost one workflow read to disprove, which was worth it because the plan presented it as an open gap.
- What I would do differently: read `.github/workflows/*.yml` path filters before forming a Q14 hypothesis, since a covered import is a negative worth recording early.

## Recommended Next Focus

Revisit F-1-003 for what the screen draws once an outcome is recorded (the failed turn, the waiting notice, the transcript rows), or take Q13 on the four channel transports if the frontier prefers F-1-006. Do not re-derive the exit-code map or re-check the CI path filters.
