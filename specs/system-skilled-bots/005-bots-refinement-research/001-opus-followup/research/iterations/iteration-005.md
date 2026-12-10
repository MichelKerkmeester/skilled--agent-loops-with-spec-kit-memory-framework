# Iteration 5: O6, O7, and a refutation pass on R1 to R5

## Focus

This iteration checks two things. First, O6 (`/bots:run` chat and remember model one form each) and O7 (the scheduling mode declared `mutatesWorkspace:false` while it installs launchd agents). Second, it tries to refute R1 to R5 by finding a guard the prior run missed. R-F1 to R-F4 from iterations 3 and 4 were not reopened, because no new fact touches them. "Workspace" in O7 is ambiguous. This iteration reads it the way the compiled router uses it and records the literal reading beside that.

## Actions Taken

1. Read the mode registry's `toolSurface` for all four modes, then traced `mutatesWorkspace` into the compiled-routing compiler and the decision contract.
2. Read where `bots schedule install` writes: the install record, the log folder and the launchd plist.
3. Read the run YAML inputs and steps against `VERB_SPECS` for `chat` and `remember`.
4. Re-read the R1, R2, R3, R4 and R5 anchors, plus the create mode's SKILL.md, to look for a guard the prior run missed.
5. Ran a history check against the 001, 003 and 004 decision records under `mutatesWorkspace`, `read-only` and `toolSurface`.

## Findings

1. **O6 is true in code.** The CLI's `chat` verb takes `message`, `transcript`, `list`, `conversation`, `json`, `reset`, `delete`, `prune`, `older-than`, `search` and `rename` [SOURCE: .skilled/bin/bots.cjs:286]. `remember` takes `bot`, `type`, `as`, `list`, `json` and `forget` [SOURCE: .skilled/bin/bots.cjs:234]. The run route declares one input per verb: `message` for chat and `fact` for remember [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:37-39]. It runs only `chat {bot_id} --message '{message}'` and `remember '{fact}'` [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:54-56]. Neither YAML has a refusal for other forms. A grep for `forget`, `search`, `--list` and `refuse` over both run YAMLs finds only the exit-code line. Meanwhile, the mode's own SKILL.md claims "A request to add, list or forget a fact in a bot's memory" [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md:25]. **Concrete failure:** "/bots:run remember: forget that the deploy day is Friday" gets mapped to `fact`, so the route appends that sentence to the bot's memory as a new fact. A chat search request is sent to the bot as a message instead.

2. **New insight: the prior run's structural comparator does not catch O6.** The proposed test resolves each command's declared verbs and flags against `VERB_SPECS` and fails on one that is not there (prior `research.md` §11, Structural). O6 is a form the CLI has and the route lacks, so every declared flag still resolves and the test stays green [INFERENCE: based on bots.cjs:234,286 and bots-run-auto.yaml:37-56]. O6 needs its own guard.

3. **R-F5 (candidate, passes the bar):** add one step to both run YAMLs. When the request asks chat to list, search, show a transcript, reset, delete, prune or rename, or asks remember to list or forget, the route stops with STATUS=FAIL and names the CLI form to run. The step goes before the chat and remember run lines. This is smaller than modelling every form, it keeps the 001/008 route-per-mode shape, and it turns a silent wrong write into a refusal. The history check is partial. 004 ADR-005 changed the run workflows only to single-quote operator text [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:442]. No 001, 003 or 004 entry found under these words chooses one form per verb. The search was vocabulary-bound, so "no decision" is weak evidence.

4. **O7 is true as a label, and arguable as a literal claim.** The registry declares the scheduling mode `mutatesWorkspace: false` [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:69]. The bots compiled-routing compiler maps that flag straight to `effectClass: 'read-only'` [SOURCE: .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs:255-260]. The mode's own SKILL.md says an install "writes and loads a launchd agent" [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:62]. So the read-only effect class is wrong. Read literally, though, the install writes nothing in the checkout. The plist goes to `~/Library/LaunchAgents` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:497]. The install record and log go under the user state root [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:1494-1498], which resolves to `XDG_STATE_HOME` or `~/.local/state` unless a config pins it [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:119-126].

5. **O7 does not pass the five-part bar yet.** The one machine consequence found is the decision contract's degraded-fallback rule. It refuses a fallback only when `mutatesWorkspace === true` [SOURCE: .skilled/bin/lib/compiled-routing/005-decision-evaluator/lib/decision-contract.cjs:279-281]. So a degraded fallback may land on `/bots:schedule`. The mode's confirm-before-install rule [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:62] still stands between that route and a launchd write. Whether the `:auto` schedule YAML honours it was not read this iteration, so no concrete failure is shown. The history check also leans against a flip. 004 ADR-005 met the same shape on the status route, which writes its index under the state root. It fixed the docs and kept the registry allowlist as a "declared contract" [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:430,442]. O7 stays an observation. If it is acted on, the change that fits ADR-005 is one sentence in the scheduling mode's docs, saying the flag means the checkout and that an install writes host state. A registry flip is a larger change that would move the mode's routing effect class and calibration bucket [SOURCE: .skilled/bin/lib/compiled-routing/008-calibration/001-holdout-corpus/lib/calibration-corpus.cjs:146].

6. **R5 is narrowed, not refuted. The prior run missed one prose guard.** The template path loads the create mode's SKILL.md before it copies [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:38], and that file's step 1 says "Confirm the bot id ... The id is lowercase letters, digits and hyphens" [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md:49]. The YAML input text restates the shape [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:31]. Neither is a stop rule. The only "Stop with STATUS=FAIL" on the id sits on the recipe path, in both the YAML [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:42] and the SKILL.md [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md:51]. A model is told the shape on the template path but never told to stop, so R5's failure stays possible, with lower likelihood than the prior run implied. The smallest change is the same: move the existing check ahead of the branch.

7. **R1 to R4 stand, and no missed guard was found.** R1: both `not drained` and `lost-claim` still return `runFailure` [SOURCE: .skilled/bin/bots.cjs:1567-1574], and the screen still restores the draft for any code but 0, 5 and 6 [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:979-980]. R2: drain still returns `runFailure` when `remaining > 0` [SOURCE: .skilled/bin/bots.cjs:974-976], and both run YAMLs still map 1 to run failure with no drain case [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:58] [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:69]. R3: the success template still has no output field [SOURCE: .skilled/commands/bots/assets/bots-run-presentation.txt:74-82]. R4: the inputs still offer `item_id` and `answer_text` only for answer [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:33-34].

## Questions Answered

- Are O6 (/bots:run chat and remember model one form each) and O7 (scheduling mode declared mutatesWorkspace:false while installing launchd agents) true in code, and does any guard the prior run missed refute R1 to R5? Yes for O6. O7 is true as an effect-class label and arguable as a literal claim, and it stays an observation. No guard refutes R1 to R5. One prose guard narrows R5.

## Questions Remaining

- Does the `:auto` schedule YAML honour the confirm-before-install rule? If it does not, O7 gains a concrete failure.
- Was one-form-per-verb chosen anywhere under wording this search did not use?

## Ruled Out

- Refuting R1 through a new screen exit-code guard: `chat.rs:980` is unchanged.
- Refuting R2 through a drain case in the run YAMLs: the exit step is the only mention of code 1.
- Treating the `VERB_SPECS` comparator as covering O6: it checks declared flags exist, not that the CLI's forms are reachable.

## Dead Ends

- A grep for an O6 refusal step in either run YAML found none, so it is not worth retrying.

## Edge Cases

- Ambiguous input: "workspace" in O7. The iteration took the compiled router's reading (effect class) and recorded the literal checkout reading beside it.
- Contradictory evidence: the execution SKILL.md:25 claims list and forget forms that the route cannot run. This is recorded as part of O6.
- Missing dependencies: the `:auto` schedule YAML's install-confirm wording was not read for lack of budget, so O7's failure path is unshown.
- Partial success: none.

## Sources Consulted

- .skilled/bin/bots.cjs:234,286,960-980,1560-1580
- .skilled/commands/bots/assets/bots-run-auto.yaml:28-58
- .skilled/commands/bots/assets/bots-run-confirm.yaml:69
- .skilled/commands/bots/assets/bots-run-presentation.txt:70-92
- .skilled/commands/bots/assets/bots-create-auto.yaml:28-46
- .skilled/skills/system-skilled-bots/mode-registry.json:55-95
- .skilled/skills/system-skilled-bots/skilled-bot-execution/SKILL.md:25
- .skilled/skills/system-skilled-bots/skilled-bot-creation/SKILL.md:49-51
- .skilled/skills/system-skilled-bots/skilled-bot-scheduling/SKILL.md:51,62
- .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:497,1494-1498
- .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:119-126
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:979-980
- .skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/lib/registry-compiler.cjs:255-260
- .skilled/bin/lib/compiled-routing/005-decision-evaluator/lib/decision-contract.cjs:279-281
- specs/system-skilled-bots/004-continuous-improvement/decision-record.md:430-442

## Assessment

- New information ratio: 0.81. Of seven findings, 1, 2, 3 and 6 are new. Findings 4 and 5 are partly new, because the prior run had the O7 label but not its machine consequence or precedent. Finding 7 restates the R1 to R4 confirmations. That gives (4 + 0.5 × 2) / 7 = 0.71, plus the 0.10 simplicity bonus because the iteration closes the last key question.
- Questions addressed: the O6, O7 and R1-R5 refutation question
- Questions answered: the same

## Reflection

- What worked and why: asking what the comparator would *see* for O6 exposed a gap it cannot close. Tracing the flag into the compiler gave O7 a real consequence, where the prior run had only a label.
- What did not work and why: the budget ran out before the `:auto` schedule YAML could be read, so O7's failure path stays inferred.
- What I would do differently: read the schedule YAML's install step first, since it decides whether O7 is a recommendation.

## Recommended Next Focus

The run has reached its five-iteration cap. For synthesis: fold R-F5 into the structural section as a second guard type beside the comparator. Record R5 as narrowed by the SKILL.md:49 prose, and keep O7 as an observation with the ADR-005 precedent. A later pass could read the `:auto` schedule YAML's install step to settle O7.
