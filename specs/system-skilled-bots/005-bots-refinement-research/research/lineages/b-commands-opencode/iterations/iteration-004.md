# Iteration 4: Frontier node F-2-006 — do the declared allowlists confine each command to its own verbs?

## Focus

Frontier node F-2-006 at depth 2, scope `mode-registry.json`, `.skilled/commands/bots/` and `.skilled/bin/bots.cjs`. The question: do the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or can one mode's route run another mode's mutating verb with no refusal?

The iteration read the two modes' `toolSurface` blocks, both run workflow YAMLs and their presentation contract, the channel subverbs the run route accepts, the installer calls behind `channel setup`, and the CLI usage for `channel listen` and `channel setup`.

## Findings

1. **`/bots:run` can install a launchd job through `channel setup`, contradicting its own invariant that the route "never writes a plist, calls launchctl".** The run route accepts `channel` as a free-text argument and lists `setup` among its subverbs [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:38] [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:40], and its step passes that text straight to the CLI [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:55]. `bots channel setup` is the guided flow that stores secrets, starts the channel's jobs and links the operator [SOURCE: .skilled/bin/bots.cjs:141-146], and the setup module calls `installSchedule` and `uninstallSchedule` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:1310]. The same run route declares in its mutation boundary that it "never writes a plist, calls launchctl or edits the bots runtime by hand" [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:22] [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:24], and the registry lists job installation as the scheduling mode's work [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:63-70]. The concrete failure: `/bots:run channel setup telegram` installs a launchd agent from the execution route, so the route a reviewer trusts as "no plist, no launchctl" performs the one write the scheduling mode exists to own; an operator or policy that approves execution but not scheduling gets an install anyway. Why the current design is not enough: the allowlist is the whole CLI for both modes [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:50] [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:70], and the only hold on the step is the model reading the invariant, which the route's own input list contradicts. Smallest change: keep `channel setup` in the run route (the guided channel flow lives there and moving it would strand the documented first-run path), and replace the absolute clause in both run YAML invariants with the one exception: a plist is written and launchctl called only through `channel setup`, which asks its own typed yes. Leave the CLI, the scheduling route and the registry alone. History check: ADR-005 corrected the status command's read-only claim, not the run route's plist claim [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449]; the 004 cycle 04 fixed the channel `--secret` grammar, not this boundary.

2. **`/bots:run channel listen` never returns, so a route whose purpose is to report one exit code blocks the session instead.** The run route's channel subverbs include `listen` [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:38], and `bots channel listen <channel>` runs one transport "until stopped" [SOURCE: .skilled/bin/bots.cjs:139-140]. The route's purpose is to "run exactly one bots CLI verb … and report its exit code with its meaning" [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:5], and its output contract ends with STATUS=OK or STATUS=FAIL [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:61-63]. The concrete failure: an operator asking `/bots:run channel listen telegram` gets a foreground process that holds the session until they interrupt it, and the route can never print its result; the supported way to keep a listener alive is the installed `listen:<channel>` job, which `/bots:schedule` owns [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:44]. Why the current design is not enough: the free-text `channel_args` makes every channel subverb legal, and nothing distinguishes a verb that returns from one that does not. Smallest change: drop `listen` from the channel subverb list in the run router, both YAMLs, and the presentation resolution table, and point a listener request at `/bots:schedule listen:<channel>`. Leave `channel send`, `drain`, `link`, `unlink`, `roster` and `list` in run. History check: not in a decision record and not fixed by a 004 cycle; cycle 04's channel work covered the `--secret` grammar and the setup steps.

## Ruled Out

- Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change.
- Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation.
- A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern.

## Dead Ends

- The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding.
- `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue.

## Edge Cases

- Ambiguous input: which mode should own `channel setup` is a real ambiguity. The iteration keeps it in run because the docs, the first-run setup and the presentation all place it there, and records the deferred alternative (move it to schedule) so the lead can overrule it.
- Contradictory evidence: the route's invariant and its own input list contradict each other; the code settles it in favour of the input list, so the invariant is the wrong statement.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/mode-registry.json` (lines 43-70)
- `.skilled/commands/bots/assets/bots-run-auto.yaml` (lines 5, 22, 38, 55, 61-63)
- `.skilled/commands/bots/assets/bots-run-confirm.yaml` (lines 24, 40)
- `.skilled/commands/bots/assets/bots-run-presentation.txt:22`
- `.skilled/commands/bots/assets/bots-schedule-auto.yaml:44`
- `.skilled/commands/bots/run.md:15`
- `.skilled/bin/bots.cjs:139-146`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:29,1310`
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md` (ADR-005)

## Assessment

- New information ratio: 1.0
- Questions addressed: F-2-006
- Questions answered: F-2-006

## Reflection

- What worked and why: following the free-text `channel_args` into the CLI and then into `channel-setup.ts`'s installer calls turned a wording mismatch into a demonstrated write path; the invariant alone would have been a doc nit, the import of `installSchedule` makes it a boundary failure.
- What did not work and why: the registry allowlists cannot answer the question by themselves because both modes list the whole CLI; the answer had to come from the command steps, which is itself the finding's point.
- What I would do differently: check the route's output contract against each verb it accepts; `listen` is the only subverb that cannot end, and the "report one exit code" purpose makes that a cheap test.

## Recommended Next Focus

Frontier node F-2-007: the create → check → first-run path, and whether `bot-check.cjs` and `LIB/definition.ts` parse a `BOT.md` with the same rules.
