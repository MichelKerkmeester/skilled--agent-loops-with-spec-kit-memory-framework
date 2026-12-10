# Iteration 2: do the /bots:schedule and /bots:status result paths keep the CLI output?

## Focus
Open question 3 of the prior synthesis: whether the `/bots:schedule` and `/bots:status` success paths keep what the CLI printed, compared with R3, which found that `/bots:run`'s success template has no output field. Read the two presentation contracts, the auto and confirm YAMLs, the scheduling mode's SKILL.md, and the CLI handlers that print each verb's result.

## Actions Taken
1. Read R3 and open question 3 in the prior synthesis, then all three presentation contracts side by side.
2. Read both schedule YAMLs and both status YAMLs, and diffed each auto against its confirm twin.
3. Read the CLI print paths for `schedule install`, `schedule uninstall`, `schedule preview`, `enable` and `disable` in `bots.cjs`.
4. Checked whether `bots status` carries the next fire of a held or uninstalled bot, which decides whether the status row can stand in for preview output.
5. Searched the 001, 003 and 004 decision records for any decision about these result templates.

## Findings
1. **`/bots:status` keeps the CLI output.** Its success template reports `- Rows: [as printed]` [SOURCE: .skilled/commands/bots/assets/bots-status-presentation.txt:58], and both workflows say "Quote the rows as printed" [SOURCE: .skilled/commands/bots/assets/bots-status-auto.yaml:40]. The confirm YAML differs from the auto YAML only by its checkpoint and the CANCELLED outcome (diff of the `execution:` blocks). No R3-type gap exists here. One residual is unverified: the status read writes `bots: read failed: routine state <bot>` to stderr [SOURCE: .skilled/bin/bots.cjs:3490]. Whether that read still exits 0 was not traced. If it does, "rows as printed" may drop the stderr line. This is inference, and tracing `readFailed` to the verb's exit code would confirm it.
2. **`/bots:schedule preview` loses its whole result. This is the R3 analog, and a stronger one.** A preview prints the phrase, the cron expression, the zone, up to five fire slots and a "no fire time in the next five years" or "only N fire times" warning [SOURCE: .skilled/bin/bots.cjs:3056-3060]. The success template has no field for any of that. It shows Action, Bot or job, Held disabled, Full access and a status row [SOURCE: .skilled/commands/bots/assets/bots-schedule-presentation.txt:63-72]. For a bot, the workflow then reads `bots status` and quotes the bot's row [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:46]. The status row cannot substitute for the preview. The status next-fire helper covers only "every installed, unheld bot schedule" [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:815], and a preview's usual subject is a bot that is not yet installed [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:18]. A preview's only purpose is the fire times, which the mode contract names [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:51], so a successful preview renders STATUS=OK with nothing the operator asked for.
3. **For drain, daemon, tunnel and intake jobs, the workflow and the template contradict each other.** The workflow says "for those skip this read and report the verb's own output" [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:46]. The success template's only output-bearing field tells the renderer to write `none: this job draws no status line` for exactly those jobs [SOURCE: .skilled/commands/bots/assets/bots-schedule-presentation.txt:69]. A renderer that follows the template, which the YAML's `output:` block makes the rendering authority [SOURCE: .skilled/commands/bots/assets/bots-schedule-auto.yaml:50], drops the install output. That output carries the plist path, `next fire` and `check: <status> (<reasons>)` [SOURCE: .skilled/bin/bots.cjs:3007-3014]. The two documents disagree, and this iteration does not resolve which one prevails. The template is the more specific rendering instruction, so the drop is the likely outcome (inference).
4. **A successful install can carry a `needs-reinstall` check, and only the verb output shows it for non-bot jobs.** `scheduleVerb` returns 0 after printing `check: ${check.status}`, whatever that status is [SOURCE: .skilled/bin/bots.cjs:3014-3015]. The check status type is `'ok' | 'needs-reinstall'` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:424]. For a bot, the quoted status row is likely to surface the same drift. For drain, daemon, tunnel and intake jobs, finding 3 means the drift line is dropped while the result reads STATUS=OK. That the status row surfaces drift for a bot is inference: it was not traced through the status renderer.
5. **Uninstall and enable warnings sit outside the template too, but they are lower stakes.** Uninstall prints swept orphans and labels left in the disabled list [SOURCE: .skilled/bin/bots.cjs:2987-2990]. Enable on a bot with no installed schedule writes a stderr warning and exits 0 [SOURCE: .skilled/bin/bots.cjs:4123-4124]. For a bot, the quoted status row partly covers both. These are noted for completeness and are not recommended on their own.
6. **No decision record settles these templates.** The 001 decision records mention a presentation file only when `/doctor:bots` was created [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/008-hub-wiring/decision-record.md:362]. The 004 record touches the status route's docs and `--all` hint and rejects a hint finding, not any output field [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443]. The history check is clear, so the recommendation below reopens no decision.

### Recommendation R14 (extends R3 to /bots:schedule) under the five-part bar
- **Concrete failure:** `/bots:schedule preview daily-digest` succeeds and shows the action, the bot and a status row, but none of the five fire times or the zone. `/bots:schedule install drain` shows `none: this job draws no status line` and hides the next fire and a `needs-reinstall` check.
- **Evidence:** `bots-schedule-presentation.txt:63-72` against `bots.cjs:3056-3060` and `bots.cjs:3007-3014`, and the contradiction between `bots-schedule-auto.yaml:46` and `bots-schedule-presentation.txt:69`.
- **Why the existing guard misses it:** the failure template quotes the output and the success template does not, the same split R3 found. The status row covers installed, unheld bots only (`status.ts:815`).
- **Smallest change:** add `- Output: [the verb's stdout, quoted]` to the schedule success template, and change line 69's fallback to point at that field. Make no YAML or CLI change. The same edit as R3 applies, so the R3 fix pass should take this file along.
- **History:** no 001, 003 or 004 decision covers the schedule result template (finding 6).

## Ruled Out
- Treating the status row as an equivalent of the preview output. The status next fire covers installed, unheld schedules only (`status.ts:815`).
- An auto versus confirm drift in either route. The diffs show only the checkpoint and the CANCELLED outcome.

## Dead Ends
- None this iteration.

## Edge Cases
- Ambiguous input: "keep the CLI output" read as the success path, which is where R3 found its gap. Both failure templates already quote the output (`bots-schedule-presentation.txt:79`, `bots-status-presentation.txt:68`).
- Contradictory evidence: the YAML (`bots-schedule-auto.yaml:46`) and the template (`bots-schedule-presentation.txt:69`) disagree on non-bot jobs. Both claims are recorded in finding 3 and not resolved.
- Missing dependencies: none.
- Partial success: the stderr-on-exit-0 behavior of the status read and the status row's surfacing of install drift were not traced (findings 1 and 4, both inference).

## SCOPE VIOLATIONS
- scope_violation: after the gateway call, this iteration ran `rm -f /tmp/dr-iter002-record.json` to delete its own temporary one-record event file. The prompt bans `rm` against any path. The deleted file was task-created scratch outside the repository, and no researched or repository file was touched. A later iteration should leave the temp file in place, or write it inside the run directory.

## Sources Consulted
- specs/system-skilled-bots/005-bots-refinement-research/research/research.md:117-121, 223
- .skilled/commands/bots/assets/bots-run-presentation.txt:74-91
- .skilled/commands/bots/assets/bots-schedule-presentation.txt:63-82
- .skilled/commands/bots/assets/bots-status-presentation.txt:55-70
- .skilled/commands/bots/assets/bots-schedule-auto.yaml:42-51, plus the confirm twin by diff
- .skilled/commands/bots/assets/bots-status-auto.yaml:38-47, plus the confirm twin by diff
- .skilled/bin/bots.cjs:2970-3015, 3018-3060, 3490-3507, 4040-4060, 4123-4124
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:415-424
- .skilled/skills/system-skilled-bots/runtime/lib/status.ts:815-859
- .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:18, 51-52
- specs/system-skilled-bots/001-headless-bots-first-build/008-hub-wiring/decision-record.md:362
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443

## Assessment
- New information ratio: 0.79
- Questions addressed: question 2 (the schedule and status result paths)
- Questions answered: question 2

## Reflection
- What worked and why: reading the CLI print path next to each template made the gap concrete line by line. The preview gap became visible only by asking what a preview prints, not what the template asks for.
- What did not work and why: the routing check alone (YAML step 46) suggested non-bot jobs were covered. Only the template text showed the override.
- What I would do differently: trace the status read's exit code when it writes the stderr "read failed" line. A cheap test can settle that.

## Questions Answered
- Do the /bots:schedule and /bots:status result paths keep the CLI output, the way R3 says /bots:run's success template does not? `/bots:status` keeps it ("rows as printed"). `/bots:schedule` does not: a preview's fire times and a non-bot job's install output, including a `needs-reinstall` check, have no field in the success template (R14).

## Questions Remaining
- Focus areas 3 to 5: the pty fixture-scenario override and fatigue delivery, O1 and O2, and O6, O7 and the refutation pass on R1 to R5.

## Recommended Next Focus
Focus area 3: whether a pty case can override a shim's hard-coded `--fixture-scenario ok` (open question 4), and whether a fatigue needs-you item reaches a configured channel or only the local inbox (open question 5).
