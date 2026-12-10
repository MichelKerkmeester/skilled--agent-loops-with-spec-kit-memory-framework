# Iteration 9: The run route's success display against the CLI's stdout

## Focus

Final broadening pass before synthesis. The `/bots:run` route's success template carries Verb, Bot/item/run, Input and Exit, but no field for the CLI's own output. This iteration follows what each covered verb prints on stdout and asks whether the display the operator sees contains the product of the verb.

## Findings

1. **The run route's success template drops the CLI's stdout, so a chat reply, a run outcome, an enqueue id and an answer's queued-resume line never reach the display.** The success template is Verb, Bot/item/run, Input, Exit and STATUS=OK [SOURCE: .skilled/commands/bots/assets/bots-run-presentation.txt:72-83]; the failure template, by contrast, carries `- Output: [the CLI output, quoted]` [SOURCE: .skilled/commands/bots/assets/bots-run-presentation.txt:85-91]. The route's output block says to render the success template on a zero exit [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:61-63], and the router says success output lives only in the presentation contract, so the executor is not free to add the reply itself [SOURCE: .skilled/commands/bots/run.md:63]. What is dropped: `chat` prints the bot's reply and appends it to the conversation [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:822-824]; `run` prints `bots: <id> run <run-id> completed` or its failure line [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:144-149]; `answer` prints the resume line and, with a standing grant, the grant line [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:697-725]; `enqueue` prints the request id the operator needs to follow it. The concrete failure: an operator asks `/bots:run chat digest --message "what shipped?"`; the run completes, the reply is stored and printed by the CLI, and the command shows only "Verb: chat … Exit: 0" with STATUS=OK, so the answer to the question is invisible until a second read. The same happens for a run's outcome and an enqueue's id. Why the current design is not enough: the success template was written for a route whose product was the exit code, but four of the eight verbs it covers produce text the operator asked for; the failure path already shows the fix, and the success path never got it. Smallest change: add `- Output: [the CLI stdout, quoted]` to the success template, as the failure template already has one. One file; the YAML output blocks already say to render that template. History check: not in a decision record; the 004 chat redesign changed the screen, and the cycle 04 CLI UX work changed refusals and setup flow, not this display.

## Ruled Out

- A per-verb success template. One `Output` field covers every verb, and a per-verb set would multiply the surfaces for no gain.
- Letting the executor improvise the reply in prose. The router forbids inventing visible wording outside the presentation contract [SOURCE: .skilled/commands/bots/run.md:63], which is why the omission is visible at all.
- Echoing stderr on success. The success path should quote stdout; stderr is where deferrals and warnings land and the failure template already covers a failed step.

## Dead Ends

- The schedule and status presentations already show their product: schedule quotes the verb output and the status row, status quotes the rows as printed. The defect is specific to the run route's success template.
- The `enqueue` request id is also printed by the CLI and, for the event and key forms, the id is derived; quoting stdout covers both without a new field.

## Edge Cases

- Ambiguous input: none; the template and the CLI output are read directly.
- Contradictory evidence: none. The failure template's Output field is the in-repo precedent.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/commands/bots/assets/bots-run-presentation.txt` (lines 72-91)
- `.skilled/commands/bots/assets/bots-run-auto.yaml` (lines 54-63)
- `.skilled/commands/bots/assets/bots-run-confirm.yaml` (lines 65-75)
- `.skilled/commands/bots/run.md:63`
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md` (lines 144-149, 697-725, 822-824)

## Assessment

- New information ratio: 1.0
- Questions addressed: the run route's success display against the CLI's stdout
- Questions answered: none open

## Reflection

- What worked and why: comparing the success and failure templates side by side made the omission obvious; the failure path had solved the same problem with an Output field, so the success path's missing field is a gap rather than a design position.
- What did not work and why: checking the YAML for a missing output step found nothing to fix there; the step already delegates to the presentation, so the fix belongs in one file.
- What I would do differently: for every route, list what its verb prints on stdout before reading the template; the template is a summary, and the summary can silently omit the product.

## Recommended Next Focus

No further iteration: the cap is reached. The synthesis should rank the twenty findings by the five-part bar and name the command-surface fixes that share one root cause (the hand-kept single-form input tables).
