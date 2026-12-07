# Review Iteration 001

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-002` (depth 1 of 3), dimension `correctness`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the docs-truth half: every finding below is a doc sentence that names a shape the code does not have, checked against the module it describes.
- Sources read: `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `runtime/lib/dispatch.ts`, `runtime/lib/runner.ts`, `runtime/lib/conversation.ts`, `runtime/lib/delivery.ts`, `runtime/lib/posture.ts`, `runtime/lib/apps.ts`, `runtime/lib/memory.ts`, `runtime/lib/skills.ts`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`, `review/seeded-findings.json`.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md:1-264`
- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15,60-90`
- `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:321-331,400-527`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:5-6,1057,1370-1400,1495-1545`
- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:480-600`
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:48-65`
- `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:1-143`
- `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-80`
- `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:165-195`
- `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:275-285`
- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The `delivery.ts` row states one channel where the module declares five** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74` -- The row reads "The one channel is `desktop`, sent through `osascript`." The module exports `DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp']` at `delivery.ts:49` and `CHAT_CHANNELS = ['telegram', 'slack', 'signal', 'whatsapp']` at `delivery.ts:55`, and `parseTarget` at `delivery.ts:141-143` accepts any of the five. An operator reading the inventory concludes a bot can only notify the desktop, so the four chat transports that can carry a notice out of the machine are invisible in the one doc that claims to inventory the module. Confirms seeded `F005` (source `L4-3`) and `F010` (source `B-06`), which are the same defect filed from two inputs.
   Finding class: docs-truth
   Scope proof: both sides are inside the declared review target; `README.md:74` and `delivery.ts:49,55,141-143` are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts`
   Case: an operator reads the `delivery.ts` row to decide whether a bot can reach a phone, concludes it cannot, and never configures a `telegram:` target that the code would have honored.
   ```json
   {"type":"docs-truth","claim":"README.md:74 states delivery.ts has one channel, desktop, while delivery.ts:49 declares five and delivery.ts:141-143 accepts all five.","evidenceRefs":["runtime/lib/README.md:74","runtime/lib/delivery.ts:49","runtime/lib/delivery.ts:55","runtime/lib/delivery.ts:141-143"],"counterevidenceSought":"Read delivery.ts:234 onward for a section that narrows the list back to desktop, and grepped the module for a second channel constant; the only narrowing is CHAT_CHANNELS, which removes desktop and keeps four.","alternativeExplanation":"The row may describe only the channel this build can send on, with the other four queued rather than sent. Rejected: delivery.ts:168-171 marks a known chat channel `queued` and an unknown one `not-attempted` with `channel-unsupported`, so the four are honored, not refused.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if a later edit shows the row is scoped to the local-only sender rather than the module's channel set."}
   ```

2. **The `runner.ts` row drops two steps from the fixed order it claims to state** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:73` -- The row reads "`runBot` runs one bot in a fixed order: approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result." The module header at `runner.ts:5-6` states the same order with two more steps: "approval, disable and completed switches, needs-you hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result." The row therefore omits the completed-switch check and the skills load. The skills step is the one that reads untrusted `SKILL.md` bodies into the prompt, so an auditor who trusts the row's order never looks for it. Confirms seeded `F009` (source `B-05`).
   Finding class: docs-truth
   Scope proof: `README.md:73` and `runner.ts:5-6` are both in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`
   Case: an auditor traces the run order from the README row, finds no skills step, and concludes skill bodies never reach the prompt, so the untrusted-block escape at `skills.ts:280` is never checked.
   ```json
   {"type":"docs-truth","claim":"README.md:73 lists ten run steps and omits the completed-switch check and the skills load that runner.ts:5-6 names in the same order.","evidenceRefs":["runtime/lib/README.md:73","runtime/lib/runner.ts:5-6","runtime/lib/skills.ts:280"],"counterevidenceSought":"Read runner.ts:1057-1130 for the actual sequence and grepped for a second order comment; the only other statement of the order is the module header, which carries both missing steps.","alternativeExplanation":"The row may summarize rather than enumerate. Rejected: it opens with 'in a fixed order' and lists ten comma-separated steps, so a reader takes it as the enumeration.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if the row is rewritten to say it summarizes, or if the header is shown to be the stale side."}
   ```

3. **The FILES table omits three modules, `apps.ts` among them** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:87-89` -- The table is the doc's per-module inventory ("File | Group | Responsibility") and holds 48 rows against 51 `.ts` files in the folder. The three absent are `apps.ts`, `contract.ts` and `better-sqlite3.d.ts`. `apps.ts` is a 216-line module that reads the checkout's `.utcp_config.json` and writes each run's filtered copy (`apps.ts:1-20`), and the runner refuses `apps-refused` from it at `runner.ts:1341-1345`. A module that decides which connector servers a run may reach is missing from the inventory that claims to list every module. Confirms seeded `F008` (source `B-04`), which recorded 48 of 50; the folder has since gained one more module, so the gap is now three.
   Finding class: docs-truth
   Scope proof: the table and all three files are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts`
   Case: a reviewer auditing connector reach starts from the FILES table, finds no `apps.ts` row, and never reads the module that filters a run's UTCP config.
   ```json
   {"type":"docs-truth","claim":"README.md's FILES table lists 48 of the folder's 51 .ts files and omits apps.ts, contract.ts and better-sqlite3.d.ts.","evidenceRefs":["runtime/lib/README.md:87-89","runtime/lib/apps.ts:1-20","runtime/lib/runner.ts:1341-1345"],"counterevidenceSought":"Counted the table rows and the folder listing programmatically, and checked whether apps.ts is described in another README section; it is named only in the runner's refusal list, never as a module row.","alternativeExplanation":"The table may deliberately list only modules a reader calls. Rejected: it lists leaf helpers such as `secret-matcher.ts` and `slot-lister.ts`, so the criterion is not callability.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if the table is shown to be scoped to a subset the doc names."}
   ```

### P2 Findings

1. **The stale module count in the overview** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15` -- The overview says "This folder holds the bots domain logic as 32 flat modules, one concern per file." The folder holds 51 `.ts` files. The count is 19 short. Confirms seeded `F007` (source `B-03`). Kept at P2 because a count is a summary figure and no reader acts on it the way they act on a missing module row.
   Finding class: docs-truth
   Scope proof: `README.md:15` is in `review-scope-files.txt`; the count was taken from the same folder.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/README.md`
   Case: a reader uses the count to size the folder's surface and under-reads it by 19 modules.

2. **The chat pre-check measures a prompt without the blocks the real dispatch adds** -- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581-584` -- `prepareHumanMessage` runs the prompt-bound refusal before the append by calling `buildBotPrompt({ body, specFolder, requestPrompt: block })`, passing no `workingPlace`, no `checkoutRoot`, no `memoryBlocks` and no `skillBlocks`. The real dispatch at `runner.ts:1509-1518` passes all four. A message that fits the bound in the pre-check can therefore be appended and then refused `prompt-over-budget` at dispatch, which is the outcome the pre-check exists to prevent. The README row at `README.md:78` states the pre-check as one of "the three refusals before the append" without that limit.
   Finding class: correctness
   Scope proof: `conversation.ts:581-584` and `runner.ts:1509-1518` are both in `review-scope-files.txt`.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts`
   Case: a bot with two full memory files and a full skills list takes a chat message that fits the pre-check's smaller prompt; the message is stored, the run refuses `prompt-over-budget`, and the person sees a refusal after their text was already written to the conversation file.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `contracts/prompt-sections.md:1-264` against `dispatch.ts:448-527` | The nine-block order, the two label sentences, the escape pattern and the 32,000 bound all match the contract. The builder's block list is in the contract's order and the escape at `memory.ts:177` is the contract's regex verbatim. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F005, F007, F008, F009, F010 | Five of the 24 seeded rows reached and confirmed this iteration. The remaining 19 are not yet reached; the protocol stays `partial` until they are. |

## Integration Evidence

- `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545` reviewed as the seam `F-1-002` names. The common allowlist admits `SKILLED_BOT_RUN_ID` and `AI_SESSION_CHILD`; `CALLER_DISPATCH_ENV_KEY` at `:1515` bounds a caller-named key to `UTCP_CONFIG_FILE` and `SKILLED_BOT_SECRET_[A-Z0-9_]+`, and `assertDispatchEnvAllowed` at `:1520-1534` refuses any other key before the merge. No finding: the bot runtime's per-run UTCP path and its per-bot secret keys are the only caller-named keys, and both are inside the namespace.
- `contracts/prompt-sections.md` §6 records the decision that `buildBotPrompt` takes the request prompt as an input and does the header join itself. `runner.ts:1509-1518` passes `requestPrompt` into the builder, so the decision is implemented rather than only written.

## Edge Cases

- The seeded rows carry `findingId`, not `id`, and all 24 are filed at P1. This iteration cites them by `findingId` and re-grades each one against the review doctrine rather than inheriting P1. Two of the five reached were re-graded to P2 (`F007`) or kept at P1 with the reason stated (`F005`/`F010`, `F008`, `F009`).
- `F005` and `F010` are the same defect filed from two inputs (`L4-3` and `B-06`). They are reported once, with both ids cited, so the registry does not count one defect twice.
- `F008` recorded "48 of the 50 modules". The folder now holds 51, so the recorded gap of two is now three. The finding states the current count and keeps the seeded id.
- `better-sqlite3.d.ts` is a declaration file, not a module. It is named in the finding for completeness but is not itself a missing module row; `apps.ts` and `contract.ts` are.

## Confirmed-Clean Surfaces

- `dispatch.ts:448-527` `buildBotPrompt`: the nine blocks are in the contract's order, an absent block contributes no line, and the body is preceded by exactly one blank line.
- `memory.ts:177` `escapeReservedTags`: the regex is the contract's §3 pattern verbatim, and it is the one escape used by memory, skills and conversation.
- `posture.ts:1-143` `validatePosture`: the native kind is refused at `:100-102`, a definition cannot grant itself full access at `:118-119`, and a kind whose log format the runner cannot read is refused at `:130-133`.
- `runner.ts:1509-1518`: the builder receives `requestPrompt`, so the conversation block reaches the budget check.

## Ruled Out

- **The prompt block order diverges from `contracts/prompt-sections.md`.** Ruled out: `dispatch.ts:463-508` lists the blocks in the contract's order and `present.flatMap` preserves it.
- **The escape is applied to a stored file rather than at render.** Ruled out: `memory.ts:177` is called from `memory.ts:190`, `skills.ts:280`, `conversation.ts:495` and `conversation.ts:520`, all render paths; no write path calls it.
- **A caller can slip `PATH` or an arbitrary secret past the per-kind filter.** Ruled out: `executor-audit.ts:1520-1534` refuses a `dispatchEnv` key that is neither in the kind's list nor caller-named, and `:1515` bounds the caller namespace to two patterns.
- **`fitConversation` can leave a half-rendered conversation block.** Ruled out: `dispatch.ts:400-417` removes message lines one at a time, then the whole block with its header and blank line, and never cuts a line.

## Next Focus

- Dimension: security
- Frontier node: F-1-002
- Focus area: `.skilled/skills/system-skilled-bots/runtime/lib/{isolation,delivery,apps}.ts`, `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts`
- Reason: correctness closed the prompt-composition half of `F-1-002`; the node's security dimension is the next uncovered one, and the secret, worktree and connector-reach paths are the trust boundaries it names.
- Rotation status: `F-1-002` correctness complete; security next.
- Blocked/productive carry-forward: productive — reading the module README against the module it describes found four docs-truth defects in one pass.
- Required evidence: file:line for every finding; the secret-literal scan path and the worktree keep/remove decision read against the contract that fixes them.

Review verdict: CONDITIONAL
