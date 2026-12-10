# Iteration 5: Frontier node F-2-007 — the create → check → first-run path

## Focus

Frontier node F-2-007 at depth 2, scope `/bots:create`, `/doctor:bots`, `first-run-setup.ts`, `setup-steps.ts` and `bot-check.cjs`. The question: can a new operator get from `/bots:create` through `/doctor:bots` to a first run without a refusal that names no remedy or an interruption that cannot resume? This also covers Q17's parser question: do `bot-check.cjs` and `LIB/definition.ts` parse a `BOT.md` with the same rules or with two sets that can disagree?

The iteration read both create YAMLs and their presentation, the doctor router and both doctor YAMLs plus the presentation, the definition parser's id rule, the checker's runtime loader, and the first-run setup's closing output.

## Findings

1. **`/bots:create` checks the bot id grammar only on the recipe path, so a template create writes a `BOT.md` the checker immediately refuses.** The recipe path validates `{recipe}` and `{bot_id}` against lowercase letters, digits and hyphens before the copy [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:42], and the confirm twin does the same [SOURCE: .skilled/commands/bots/assets/bots-create-confirm.yaml:44]. The template path has no such step: it copies the template and replaces `<your-bot-id>` with `{bot_id}` as given [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:44], while the route's own input table already says the id is "Lowercase letters, digits and hyphens" [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:31]. The runtime refuses any other id shape with `id-invalid` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:355-356]. The concrete failure: `/bots:create MyBot` writes `bots/MyBot/BOT.md` with `id: MyBot`, then `/doctor:bots` fails `definition.id-invalid`, and the operator must edit or recreate a file the create route should not have written. Why the current design is not enough: the grammar lives in three descriptions (the router input, the presentation table and the recipe step) and only the recipe step executes it, so the template path's guard is a sentence the model may or may not enforce. Smallest change: move the id check ahead of both copies, as one step that runs whether or not a recipe is given, in both create YAMLs. Leave the recipe parameter checks as they are. History check: not in a decision record; cycle 04 fixed setup and channel refusals, not this validation order.

2. **A recipe create cannot resume after an interruption: the file is written, the operator commands are never printed, and the rerun refuses instead of finishing.** The recipe path copies `bot.txt` to `bots/<id>/BOT.md` [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:43], prints the recipe's operator commands only at the end [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:47], and refuses outright when the target file already exists [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:40]. The confirm twin has the same order, and its checkpoint admits the draft is already on disk by then [SOURCE: .skilled/commands/bots/assets/bots-create-confirm.yaml:62]. The concrete failure: an interruption between the copy and the print leaves a valid `BOT.md` and no operator commands; rerunning the same command stops with STATUS=FAIL because "a recipe only creates a new bot", so the operator must find the recipe's commands in the gallery themselves. Why the current design is not enough: the route's resume rule (read the existing file and edit only the named fields) exists only on the template path [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:44], and the recipe path treats an existing file as an error rather than a finished draft. Smallest change: when the target exists on the recipe path, do not write; re-render the recipe's commands from `recipe.json` and report that the file already exists, then end STATUS=OK. Leave the create-new case as it is. History check: not in a decision record; the 004 cycles fixed recipe instantiation and the create-mode rename, not this resume edge.

## Ruled Out

- A second parser in `bot-check.cjs`. The checker loads the runtime's own `definition`, `repo-config`, `identity`, `workflow`, `chain` and `dispatch` modules through `tsx` [SOURCE: .skilled/skills/system-skilled-bots/scripts/bot-check.cjs:113-145], and the definition module states the checker and the runner import the same predicates [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:5-9]. Q17's "two sets that can disagree" concern is answered: there is one set by construction.
- Making `bots setup` a slash command. Decision 13 keeps setup commandless [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:892], and `bots setup` already names `bots run <id>` in its closing output [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172], so the first-run step is not missing from that path.
- Adding an id check to `bot-check.cjs`. The checker is right to refuse an invalid id; the defect is that the create route writes it.

## Dead Ends

- The two parsers agree, so the suspected drift is not there. The checker's import list is the strongest form of the guarantee: it cannot pass a file the runtime would refuse, because it calls the same predicates.
- The doctor setup leg is complete: it shows one line per setup step, adds a "run bots setup" line when a step is left, and never lets the setup leg change the checker's STATUS [SOURCE: .skilled/commands/doctor/assets/doctor-bots-auto.yaml:39]. No remedy gap found there.

## Edge Cases

- Ambiguous input: none; the node names the two commands and the parser files.
- Contradictory evidence: none. The create route's own input table and its steps disagree on when the id grammar is enforced, and the steps are the operative contract.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/commands/bots/assets/bots-create-auto.yaml` (lines 31, 40-47)
- `.skilled/commands/bots/assets/bots-create-confirm.yaml` (lines 33, 42-46, 62)
- `.skilled/commands/bots/assets/bots-create-presentation.txt` (lines 95-105)
- `.skilled/commands/doctor/bots.md`
- `.skilled/commands/doctor/assets/doctor-bots-auto.yaml` (lines 38-39, 43-46)
- `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` (lines 96-115)
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` (lines 5-9, 130, 350-360)
- `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:1172`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` (lines 5-25, 113-145)
- `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:892`

## Assessment

- New information ratio: 1.0
- Questions addressed: F-2-007 (plan Q17)
- Questions answered: F-2-007

## Reflection

- What worked and why: comparing the recipe and template paths step by step showed that the id grammar and the resume rule each exist on one path only; the two paths are near-copies, so the omission is visible only when they are diffed, not when either is read alone.
- What did not work and why: the suspected parser drift was a dead end by design; the checker's `tsx` loader is the answer, and it is worth recording as a positive because the plan asked the question.
- What I would do differently: diff the auto and confirm YAMLs against each other's sibling paths (recipe vs template) rather than only auto vs confirm; the interesting asymmetry here is across the two input shapes, not across the two modes.

## Recommended Next Focus

The two depth-1 and depth-2 nodes this lineage owned are answered. The iterations that remain should broaden the command-surface review: presentation contracts against the YAML outputs, the command metadata and derived bridge, and the `secret`/`grants` surfaces recorded in iteration 1.
