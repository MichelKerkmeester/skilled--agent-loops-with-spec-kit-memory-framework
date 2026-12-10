# Iteration 3: F-1-003 the screen-versus-CLI read contract

## Focus

Frontier node F-1-003, second slice: how the screen survives a CLI it does not match (plan Q11). This iteration read the read path the screen uses for every surface (status, inbox, chat transcript, conversation list) and asked two questions: does a payload version gate decide skew in both directions, and what does the screen do when a read passes its bound. The drawing half of Q4 and the daily-task half (Q12) remain deferred.

## Findings

1. The payload version gate is one-sided, so a screen newer than the CLI passes the gate and then fails inside the parser. `check_version_for` refuses only a payload version strictly greater than the build's own `CONTRACT`, and returns `Ok` for every older version [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:133-142]. The CLI side stamps one contract number on the payload [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:168-169] and the release workflow publishes prebuilt binaries under a per-contract tag, so a screen and a CLI of different contracts are an expected pairing rather than an accident [SOURCE: .github/workflows/bots-ui-release.yml:1-12]. A screen built for contract 2 that reads a contract-1 payload is therefore accepted by the gate, and the first field the new contract made required turns into a deserialization error whose text names the JSON, not the skew. The operator reads a parse failure where the designed message exists and only fires in the other direction. The smallest change is to give the check a floor as well as a ceiling: refuse a version below the oldest the build reads, and reuse the existing two-number sentence [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:135-138].

2. A read that passes its bound has one outcome and no second attempt, so a slow host draws a read failure on every surface at once. The bound is a fixed ten seconds written into the production `Program` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:50], and a timeout becomes `FailKind::Timeout` with the line `bots-ui: <verb> timed out after <n>s` for status and inbox reads [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:75-81] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:175-181]. Every read pays a `node` boot plus the TypeScript runtime load, because the CLI hands the verb to TypeScript with `tsx` and no build step [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:26], so the bound covers interpreter start-up as well as the read. The tests pin the timeout path only with a one-second override, which shows the line is drawn but not that ten seconds is enough on a loaded host [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:267-273]. Since the read is side-effect free, the smallest change is one retry on `FailKind::Timeout` before the error is drawn.

## Ruled Out

- The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it.
- A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642].
- Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change.

## Dead Ends

- Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only.

## Edge Cases

- Ambiguous input: Q11 names both version skew and the read bound. Both were taken because they share one read path and one test file.
- Contradictory evidence: none.
- Missing dependencies: the release manifest names each binary's contract, but the manifest file itself is produced by the release script rather than checked in, so this iteration could not compare a published contract number against the crate's constant.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:31-142`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:22-45`, `:75-81`, `:175-181`, `:230-239`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/argv.rs:40-56`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:105-140`, `:260-280`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:160-175`, `:635-650`
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:26`
- `.github/workflows/bots-ui-release.yml:1-12`

## Assessment

- New information ratio: 1.0
- Questions addressed: the Q11 half of F-1-003
- Questions answered: none completely; both directions of the read contract are now evidenced

## Reflection

- What worked and why: reading the rejection predicate rather than its doc comment found the asymmetry, because the comment describes only the too-new case and the code agrees with it exactly. Reading the constant beside the spawn argv is what connected the bound to interpreter start-up.
- What did not work and why: two `rg` invocations used `-r`, which is `--replace`, so the matched token was rewritten in the output and looked like a different symbol. The lesson is to keep `rg` to `-n` and never `-r`.
- What I would do differently: check the release manifest for the published contract number first, so the skew finding could name the two concrete versions instead of the direction only.

## Recommended Next Focus

Take the remaining half of F-1-003, what the screen draws for a parked turn and which keys reach the answer flow, which the admitted child node F-2-008 already frames. Do not re-check the version gate's too-new direction or the payload version field.
