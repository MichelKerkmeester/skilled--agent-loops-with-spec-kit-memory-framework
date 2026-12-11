# Iteration 10: Scheduler semantics across launchd and systemd

## Focus
Frontier node F-1-004 (depth 1, scope runtime/lib (installer, systemd-seams, systemd-render, plist-render, event-intake, event-adapters, routine, delivery, status)): Which triggers (launchd and systemd backends, event intake for ClickUp, GitHub and Linear, routines, the post-commit hook) can stop or differ silently with no operator-visible notice? Covers plan Q7, Q8 and Q18.

Narrowed angle: compare the documented systemd calendar, restart, disabled-hold and catch-up behavior with launchd. The reducer's Next Focus, F-2-008, overlaps the exhausted approach “No direct quarantine recovery or prune API surfaced in the runtime and CLI paths searched”; I followed iteration 9's distinct scheduler comparison instead. F-2-005's same-job overlap hypothesis also remains blocked because no repository evidence simulates that collision. This revisit of the parent frontier does not change its resolved key-question status.

## Actions Taken
- Compared the generated systemd units with the corresponding launchd property-list fields for calendar timers, interval timers, kept-alive listeners and disabled jobs.
- Read the systemd backend and installer test cases that pin missed-fire, calendar-day, restart, and first-install hold behavior. Tests were not run.
- Searched the 001, 003 and 004 decision records for scheduler decisions; no decision was reopened or changed.

## Findings
1. No refinement recommendation meets the evidence bar in this angle. The repository documents calendar catch-up on the next boot with `Persistent=true`, while launchd catches up after sleep; systemd interval timers omit persistence and count their interval again from boot; kept-alive listeners map to `Restart=always` with `RestartSec` from `ThrottleInterval`; systemd preserves launchd's Day-or-Weekday behavior by emitting separate `OnCalendar` lines; and a disabled first install leaves no systemd unit, matching launchd's unloaded job [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,169-180,217-266] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398,425-435,441-475] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:93-105,127-171]. Backend and installer tests pin these distinctions, including missed calendar fires, interval persistence, listener restart, calendar day matching and disabled first install [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-239] [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812]. This is a documented design difference rather than a demonstrated failure; the checks use repository fakes and do not establish host-specific systemd or launchd behavior [INFERENCE: based on systemd-render.ts:5-16,217-266 and systemd-backend.vitest.ts:51-124].

## Questions Answered
- Which documented systemd calendar, restart, disabled-hold and catch-up behaviors intentionally differ from launchd? Calendar timers have a next-boot catch-up on systemd; interval timers omit persistence and count again from boot; kept-alive listeners use `Restart=always` and `RestartSec` from `ThrottleInterval`; calendar day-field OR behavior and disabled-first-install holds are documented and test-backed in repository evidence.

## Questions Remaining
- Does the Rust terminal screen or chat flow expose delivery outcomes for the specific needs-you item it displays?
- Can repository evidence establish same-job scheduler overlap without relying on external platform assumptions? The existing tested paths do not establish such an overlap.
- What operator-supported recovery or deletion path exists for quarantined requests? The previously searched runtime and CLI paths did not surface one, so this iteration did not retry that exhausted approach.

## Ruled Out
- Adding launchd parity for systemd calendar catch-up or interval timers. The current difference is explicit in the renderer and pinned by tests, and no failure evidence contradicts it.
- Recommending a scheduler lock based on the unproven same-job overlap hypothesis.
- Repeating the runtime/CLI search for quarantine recovery or pruning APIs.

## Dead Ends
- The broad search of 001/003/004 scheduler decision text did not expose a decision contradicted by current renderer or test evidence.

## Edge Cases
- Ambiguous input: none; this pass narrowed the carried-forward scheduler-difference question.
- Contradictory evidence: none in the repository sources inspected.
- Missing dependencies: the host schedulers were not run; this pass is limited to repository-rendered contracts and tests.
- Partial success: the documented repository behavior is covered, while live host-specific scheduling behavior remains unverified by this evidence-only pass. The iteration graph upsert exited successfully but reported that no finding edge was derived; its output listed no graph events, no graph question or no matched answer as possible causes, so no graph edge is claimed for this narrowed question.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts:5-16,169-180,207-275`
- `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:386-398,425-435,441-475`
- `.skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts:90-107,127-178`
- `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts:51-124,208-244`
- `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:322-376,1795-1812,2300-2306`
- `specs/system-skilled-bots/001-headless-bots-first-build/002-schedule-predicates-and-checker/decision-record.md` (read-only search; no decision changed)
- `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` (read-only search; no decision changed)
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md` (read-only search; no decision changed)
- `specs/system-skilled-bots/005-bots-refinement-research/research/lineages/a-runtime-luna/deep-research-strategy.md:124-257,299-315`

## Assessment
- New information ratio: 0.5 (one partially new synthesis of the scheduler behavior and its test coverage; iteration 7 had already examined the unproven overlap question).
- Questions addressed: the documented launchd and systemd calendar, restart, disabled-hold and catch-up differences.
- Questions answered: which behavior differences are intentional and pinned by repository tests.

## Reflection
- What worked and why: comparing the two renderers with the backend tests separated an intentional host difference from an implementation gap.
- What did not work and why: repository tests use seams and golden files, so they cannot confirm how a supported host scheduler behaves at runtime.
- What I would do differently: inspect the TUI and chat refresh payload for the per-item delivery state gap from iteration 9, which is not blocked by the scheduler overlap or quarantine searches.

## Recommended Next Focus
Check whether the Rust terminal screen and chat flow display the originating run's queued, failed or unknown delivery state for each needs-you item.

## Recorded
2026-12-09 22:43:37 UTC
