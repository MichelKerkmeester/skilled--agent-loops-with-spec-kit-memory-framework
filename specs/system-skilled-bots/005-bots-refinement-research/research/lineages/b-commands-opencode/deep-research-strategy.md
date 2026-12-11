# Deep Research Strategy - Lineage B (commands, modes, docs and tests)

## 1. OVERVIEW

### Purpose

Persistent brain for the `b-commands-opencode` research lineage: what to investigate, what worked, what failed, and where to focus next. Read by the iteration executor before any research action.

### Usage

- **Init:** this file holds Topic, Known Context, Non-Goals, Stop Conditions and Research Boundaries. The Key Questions section is owned by the reducer and starts empty because the frontier rows in `inbox.jsonl` are this lineage's only question intake.
- **Per iteration:** the iteration executor reads Next Focus, writes `iterations/iteration-NNN.md`, records one record through the append gateway, and the reducer rewrites the machine-owned sections.
- **Mutability:** machine-owned sections are rewritten by `reduce-state.cjs`; prose sections above the fence are analyst-owned.

### Question Injection Surface

`inbox.jsonl` in this lineage directory carries the frontier rows dealt to this lineage (F-1-002, F-1-005) plus any admitted proposals. The reducer reads it on every reduce step.

---

## 2. TOPIC

Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering. Read `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md` first: it holds the key questions, the read-first list and the five-part recommendation bar.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Does every bots CLI verb have one owning mode, command path and tool grant, and do the auto and confirm command assets agree with the CLI and with each other? Covers plan Q1, Q16 and Q17.
- [x] Which facts disagree across USER-GUIDE, ARCHITECTURE, mode references, the feature catalog and the playbook, and which tests lean on the clock or leave live paths with no automated stand-in? Covers plan Q15, Q19 and Q20.
- [x] Do the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or can one mode's route run another mode's mutating verb with no refusal?
- [x] Can a new operator get from /bots:create through /doctor:bots to a first run without a refusal that names no remedy or an interruption that cannot resume?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- Implementing any fix; this run reports findings only.
- Re-litigating decisions in `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md`, `003-openbot-parity-build/decision-record.md` and `004-continuous-improvement/decision-record.md`.
- Re-proposing work the 004 cycles already shipped, or items those cycles rejected as documented design.
- Visual redesign of the screen, new channels, new executors or new event providers.
- Style, taste, naming and doc-length preferences with no fact disagreement behind them.
- Running tests, builds or live bots; the research reads code, command assets and docs.

---

## 5. STOP CONDITIONS

- The iteration cap (9) is reached: `stopPolicy` is `max-iterations`, so convergence is telemetry only.
- Three trailing failed iterations.
- A focus whose every candidate direction is already listed under Exhausted Approaches.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- Does every bots CLI verb have one owning mode, command path and tool grant, and do the auto and confirm command assets agree with the CLI and with each other? Covers plan Q1, Q16 and Q17.
- Which facts disagree across USER-GUIDE, ARCHITECTURE, mode references, the feature catalog and the playbook, and which tests lean on the clock or leave live paths with no automated stand-in? Covers plan Q15, Q19 and Q20.
- Do the execution and scheduling modes' declared bash allowlists confine each command to its own verbs, or can one mode's route run another mode's mutating verb with no refusal?
- Can a new operator get from /bots:create through /doctor:bots to a first run without a refusal that names no remedy or an interruption that cannot resume?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- enumerating `VERB_SPECS` first and then subtracting each command's declared verb set turned a vague "docs feel incomplete" into a countable map; opening the four command routers and the eight YAMLs confirmed the subtraction at both the router and the step level, so the finding rests on two independent surfaces rather than one grep. (iteration 1)
- extracting the two keyword lists programmatically and subtracting them turned "the docs feel out of sync" into exactly three phrases; resolving every anchor mechanically first proved the cheap check insufficient, which is what makes the semantic-drift finding honest rather than an assumption. (iteration 2)
- reading each real-time assertion together with the value it injects separated the deterministic deadlines (the Rust test injects 1 s) from the load-sensitive margins (the 1.9 s ceiling), which is what makes the test findings specific instead of "these tests use time". The record's own list of held flaky tests anchored two of the four in prior knowledge rather than discovery. (iteration 3)
- following the free-text `channel_args` into the CLI and then into `channel-setup.ts`'s installer calls turned a wording mismatch into a demonstrated write path; the invariant alone would have been a doc nit, the import of `installSchedule` makes it a boundary failure. (iteration 4)
- comparing the recipe and template paths step by step showed that the id grammar and the resume rule each exist on one path only; the two paths are near-copies, so the omission is visible only when they are diffed, not when either is read alone. (iteration 5)
- running the read-only mirror check first told me which copies already disagree, so the iteration started from an observed warning rather than a hunch; diffing the metadata's `ownedSignals` against the command's writes then found the second defect the check cannot see. (iteration 6)
- taking the CLI's own usage block as the list of forms and then checking each against the route's inputs showed that the route is a single-form view, not a partially complete one; the `--message -` line in the same input table is the tell that the table was written for one form and never revisited. (iteration 7)
- following the route's "read the exit code against the reference" instruction into the reference and then into `drainVerb` showed that the reference itself never states drain's exit 1, so the route had no correct source even if it wanted one. (iteration 8)
- comparing the success and failure templates side by side made the omission obvious; the failure path had solved the same problem with an Output field, so the success path's missing field is a gap rather than a design position. (iteration 9)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- a word-level grep over `.skilled/commands/bots/` for verb names produced false positives because `run`, `status` and `stop` appear in prose; the map had to be built from the declared verb lists and command steps, not from word presence. (iteration 1)
- reading the architecture table alone would have missed the YAML contradiction; the `allowed_targets` lines in the same file as `mutates_workspace: false` are the evidence, so the mode table had to be checked against the command assets. (iteration 2)
- a raw grep for `Date.now` and `setTimeout` produced 40 hits and most were fixture timestamps; the findings came from opening the assertions, not from counting them. (iteration 3)
- the registry allowlists cannot answer the question by themselves because both modes list the whole CLI; the answer had to come from the command steps, which is itself the finding's point. (iteration 4)
- the suspected parser drift was a dead end by design; the checker's `tsx` loader is the answer, and it is worth recording as a positive because the plan asked the question. (iteration 5)
- the input-table and usage-line diffs across the four presentations were clean, so the presentation half produced no finding; that is worth recording because the plan expected a pair diff. (iteration 6)
- looking for a route-level refusal found none; the route does not refuse an unknown form, it resolves the one input it has, which is why the failure is a wrong write rather than a clean error. (iteration 7)
- the first assumption was that exit 1 meant a failed run for every verb; the CLI's return path shows exit 1 is overloaded, and the guide is the only place that says so. (iteration 8)
- checking the YAML for a missing output step found nothing to fix there; the step already delegates to the presentation, so the fix belongs in one file. (iteration 9)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding.

### `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding.

### `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation.

### `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected.

### `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue.

### A fifth `/bots:*` command for the unowned verbs. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890], and the gap is a mapping omission, not a new workflow. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A fifth `/bots:*` command for the unowned verbs. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890], and the gap is a mapping omission, not a new workflow.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A fifth `/bots:*` command for the unowned verbs. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890], and the gap is a mapping omission, not a new workflow.

### A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape.

### A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern.

### A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree.

### A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain.

### A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction.

### Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller.

### Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49]. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49].

### Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names.

### Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it.

### Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable.

### Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it.

### Comparing auto and confirm assets step by step for a divergence found none: after normalizing the execution mode, each pair differs only by its checkpoint block and the CANCELLED output line. The flag check against `parseArgs` found every flag used by the four workflows is accepted for its verb (`--as`, `--source`, `--key`, `--message`, `--full-access`, `--port`, `--team`, `--repo`, `--json`, `--all`, `--explain`) [SOURCE: .skilled/bin/bots.cjs:622-760]. Q16's asset-parity half is clean; the failure is the missing grammar, not a divergence between the two files. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Comparing auto and confirm assets step by step for a divergence found none: after normalizing the execution mode, each pair differs only by its checkpoint block and the CANCELLED output line. The flag check against `parseArgs` found every flag used by the four workflows is accepted for its verb (`--as`, `--source`, `--key`, `--message`, `--full-access`, `--port`, `--team`, `--repo`, `--json`, `--all`, `--explain`) [SOURCE: .skilled/bin/bots.cjs:622-760]. Q16's asset-parity half is clean; the failure is the missing grammar, not a divergence between the two files.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Comparing auto and confirm assets step by step for a divergence found none: after normalizing the execution mode, each pair differs only by its checkpoint block and the CANCELLED output line. The flag check against `parseArgs` found every flag used by the four workflows is accepted for its verb (`--as`, `--source`, `--key`, `--message`, `--full-access`, `--port`, `--team`, `--repo`, `--json`, `--all`, `--explain`) [SOURCE: .skilled/bin/bots.cjs:622-760]. Q16's asset-parity half is clean; the failure is the missing grammar, not a divergence between the two files.

### Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there.

### Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step.

### Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all.

### Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path.

### Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change.

### Narrowing the frontmatter `Bash` grant. ADR-005 held that question for the operator and showed the runtimes read the grammar differently [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-460]; the registry allowlist is the declared surface and is enough for this finding. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Narrowing the frontmatter `Bash` grant. ADR-005 held that question for the operator and showed the runtimes read the grammar differently [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-460]; the registry allowlist is the declared surface and is enough for this finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Narrowing the frontmatter `Bash` grant. ADR-005 held that question for the operator and showed the runtimes read the grammar differently [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-460]; the registry allowlist is the declared surface and is enough for this finding.

### Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation.

### One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix.

### Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier.

### Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449]. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449].

### Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all.

### Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation.

### Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it.

### The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation.

### The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one.

### The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding.

### The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field.

### The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further.

### The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there.

### The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean.

### The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found.

### The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template.

### The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates.

### Treating `bots setup` and `bots ui` as gaps. Decision 13 keeps setup commandless and the status route names the screen deliberately [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892] [SOURCE: .skilled/commands/bots/status.md:21]. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating `bots setup` and `bots ui` as gaps. Decision 13 keeps setup commandless and the status route names the screen deliberately [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892] [SOURCE: .skilled/commands/bots/status.md:21].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `bots setup` and `bots ui` as gaps. Decision 13 keeps setup commandless and the status route names the screen deliberately [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892] [SOURCE: .skilled/commands/bots/status.md:21].

### Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A fifth `/bots:*` command for the unowned verbs. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890], and the gap is a mapping omission, not a new workflow. (iteration 1)
- Comparing auto and confirm assets step by step for a divergence found none: after normalizing the execution mode, each pair differs only by its checkpoint block and the CANCELLED output line. The flag check against `parseArgs` found every flag used by the four workflows is accepted for its verb (`--as`, `--source`, `--key`, `--message`, `--full-access`, `--port`, `--team`, `--repo`, `--json`, `--all`, `--explain`) [SOURCE: .skilled/bin/bots.cjs:622-760]. Q16's asset-parity half is clean; the failure is the missing grammar, not a divergence between the two files. (iteration 1)
- Narrowing the frontmatter `Bash` grant. ADR-005 held that question for the operator and showed the runtimes read the grammar differently [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-460]; the registry allowlist is the declared surface and is enough for this finding. (iteration 1)
- Treating `bots setup` and `bots ui` as gaps. Decision 13 keeps setup commandless and the status route names the screen deliberately [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892] [SOURCE: .skilled/commands/bots/status.md:21]. (iteration 1)
- A mechanical anchor resolver (file exists, line in range) reports 640 of 640 anchors valid, because the drift is semantic: the cited line still exists, it just no longer holds the claim. That ruled out the cheap guard as sufficient and forced the symbol-plus-assertion shape. (iteration 2)
- A new documentation-drift daemon or a doc build step. The failure is one stale projection and one hand-kept duplicate; the check for each fits in the existing test tree. (iteration 2)
- Comparing the feature catalog's activity groups (seven) with `activity.ts` found agreement, so no finding there. (iteration 2)
- Re-litigating the status command's read-only claim or the frontmatter Bash grant. ADR-005 settled both and this iteration proposes neither [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449]. (iteration 2)
- Retention defaults are stated in no user document at all: `DEFAULT_RETENTION` holds 1,000 index rows, 200 run folders, 100 skipped slots and 200 closed items [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts:95-101], and D5 records the same numbers [SOURCE: specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md:759]. That is an omission, not a disagreement, so it is recorded as an observation for the doc owner rather than a recommendation. (iteration 2)
- Rewriting `ARCHITECTURE.md` to bare file references. The anchors are useful when true; the smallest fix names the symbol and asserts it. (iteration 2)
- `action-kind.vitest.ts` asserts two pathological inputs finish under 100 ms, but both are linear-time guards on pure functions and the margin is not a scheduling window; no finding. (iteration 3)
- `chain.vitest.ts` asserts a 200 ms lock wait finishes under 2,000 ms; the tenfold margin makes it load-tolerant, and the behaviour is asserted by the returned fallback, so no finding. (iteration 3)
- `cli-intake.vitest.ts` polls a listening line with a 20 second deadline [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-intake.vitest.ts:57-62]; it is a startup wait for a process to print, not an assertion on elapsed time. Raising the bound is a one-line change but the record already groups it with the held items, so it is recorded as an observation rather than a fourth recommendation. (iteration 3)
- Adding a retry to the whole suite. A retry hides a real flake instead of removing it, and the suite has no retry today by design [SOURCE: .skilled/skills/system-skilled-bots/runtime/vitest.config.ts:49]. (iteration 3)
- Adding a sleep injection to `needs-you.ts` as the first fix. It removes two seconds of test time but adds a runtime parameter; dropping the floor is smaller and removes the failure mode the record names. (iteration 3)
- Treating BOT-094 and BOT-095 as coverable by a PTY. They check a real window opening, which a headless PTY cannot prove; the playbook already gives them a headless part and a SKIP for the window turns. (iteration 3)
- `enqueue`'s producer-owned sources are already refused by the CLI (`--source chain`, `--source answer`, `--source git-commit`), so the run route cannot forge a chain or a resume through enqueue. (iteration 4)
- A new `channel` subverb allowlist in the CLI. The CLI is right to accept every subverb; the restriction is a command-layer concern. (iteration 4)
- Moving `channel setup` to `/bots:schedule`. The guided channel flow is a run-mode task in every doc and the schedule route has no secret-and-link flow; moving it would break the first-run path the 004 cycles built. Correcting the invariant is the smaller and truer change. (iteration 4)
- Narrowing the registry allowlists to per-verb patterns. No runtime enforces them (ADR-005 records the grant as declared, not enforced) [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:443-449], so a narrower list would change no behaviour; the run YAML steps are the live guard. Recorded as an observation. (iteration 4)
- The `drain` verb has two owners on paper (run's manual pass, schedule's installed job), but they are the same verb with different callers and no conflicting write, so it is not a finding. (iteration 4)
- A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction. (iteration 5)
- Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it. (iteration 5)
- Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path. (iteration 5)
- The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there. (iteration 5)
- The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates. (iteration 5)
- Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller. (iteration 6)
- Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier. (iteration 6)
- The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further. (iteration 6)
- The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean. (iteration 6)
- Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable. (iteration 7)
- Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all. (iteration 7)
- The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation. (iteration 7)
- The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one. (iteration 7)
- `drain --scheduled` is the job's form and never runs through the command; its back-off path returns 0 by design, so the route's `drain` step is the only one affected. (iteration 8)
- Changing the CLI to return 0 when requests remain. Exit 1 is the documented signal the drain job and scripts rely on; the command route is what misreads it. (iteration 8)
- One exit table per verb in the route. It would be accurate but repeats the CLI's whole enum; the only divergence found is drain's exit 1, so one exception is the smaller fix. (iteration 8)
- The other seven verbs' exit meanings match the table: run and enqueue use 0/1/2/3/4, answer adds 5, chat adds 6, skill propose settles at 0/4. No second divergence found. (iteration 8)
- A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain. (iteration 9)
- Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step. (iteration 9)
- Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all. (iteration 9)
- The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field. (iteration 9)
- The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template. (iteration 9)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

- Fan-out lineage bound directly to `config.fanout_lineage_artifact_dir`; `resolveArtifactRoot` is skipped and every write stays in this lineage directory.
- Scope is the `system-skilled-bots` skill only. Short names: `SKILL` = `.skilled/skills/system-skilled-bots`, `LIB` = `SKILL/runtime/lib`, `TESTS` = `SKILL/runtime/tests`, `TUI` = `SKILL/runtime/bots-tui`, `CLI` = `.skilled/bin/bots.cjs`, `SPECS` = `specs/system-skilled-bots`.
- The hub has four modes with one command each, `metadata` routed, and holds no per-mode logic (`SKILL/SKILL.md`, `SKILL/mode-registry.json`).
- The CLI describes itself as thin and is 4,147 lines with `main` dispatching about 25 verbs (`CLI` lines 9-13, `main` near line 3871).
- The runtime library is TypeScript run through `tsx`, largest files `runner.ts` (2,204 lines) and `installer.ts` (2,046).
- The screen is a Rust crate under `TUI/src` that reaches bot state only through CLI children with a 10 second read bound.
- Settled: no bot starts, queues, schedules or answers a run of any bot; the queue is files and renames with no queue process. A bot with an open needs-you item has its runs held (D9, D13). Retention is 1,000 index rows, 200 run folders per bot, 100 skipped slots (D5).
- Held, not fixed in the 004 cycles: unlocked rewrites of routine state, run records, registered roots and the slot snapshot; a kill inside a chain follow stalls a chain; several tests lean on the clock.
- Read-first list for this lineage: `SPECS/004-continuous-improvement/cycles.md`, `SPECS/004-continuous-improvement/implementation-summary.md` from line 183, `SKILL/ARCHITECTURE.md` from line 874, `SPECS/001-headless-bots-first-build/decision-record.md` from line 749 and `SPECS/003-openbot-parity-build/decision-record.md` from line 33.
- This lineage's frontier share: F-1-002 (verb ownership: mode, command path, tool grant, auto/confirm asset agreement; plan Q1, Q16, Q17) and F-1-005 (doc fact disagreements plus clock-dependent tests and live paths with no automated stand-in; plan Q15, Q19, Q20).

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 9 (stopPolicy max-iterations; convergence is telemetry only)
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls
- Progressive synthesis: true; `research.md` is written by synthesis in this lineage directory
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A
- Canonical pause sentinel: `research/.deep-research-pause` under the packet root (not used by this lineage)
- Current generation: 1
- Started: 2026-12-09T21:42:30Z
