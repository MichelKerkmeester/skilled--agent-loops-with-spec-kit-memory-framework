# Review Iteration 003

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `devin`)
- Session: fanout-devin-1795942815799-kltu0c, generation 1, lineageMode new
- Iteration: 3 of 24
- Frontier node: F-1-004 (depth 1), the channel modules and their inventory doc
- Dimension: traceability
- Operator review focus: docs that name a verb, flag, field or file the code lacks, with every seeded row confirmed or refuted by file:line and cited by its F id.
- Sources read this iteration: `.skilled/skills/system-skilled-bots/runtime/lib/README.md` (overview and FILES table), the module directory listing, `delivery.ts` (channel table, senders), `runner.ts` (fixed order), `channel-whatsapp.ts` (signature check), `seeded-findings.json` rows F003-F011.

## Files Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15, 45-90`
- `.skilled/skills/system-skilled-bots/runtime/lib/` (directory listing, 50 `.ts` modules plus one `.d.ts`)
- `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:15-20, 48-70, 238-270`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1-25`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts:10-22, 232-246, 669-706`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The module inventory's opening sentence undercounts the folder by eighteen modules** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15` -- "This folder holds the bots domain logic as 32 flat modules, one concern per file." The folder holds 50 `.ts` modules plus one `.d.ts` declaration file. Confirms seeded F003 (L4-1) and F007 (B-03).
   Finding class: instance-only
   Scope proof: `ls runtime/lib/*.ts | grep -v '\.d\.ts' | wc -l` returns 50; no grouping of the directory yields 32, so the number is stale rather than a different unit.
   Affected surface hints: ["runtime/lib/README.md overview", "module inventory"]
   Case: a reader uses the opening sentence to size the module surface or to check that every module is documented, and comes away believing eighteen modules do not exist.

2. **The FILES table omits two modules while listing a declaration file** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:47` -- the table's 49 rows cover 48 of the 50 modules: `apps.ts` and `contract.ts` have no row, and `better-sqlite3.d.ts` occupies one as if it were a module. Confirms seeded F004 (L4-2) and F008 (B-04).
   Finding class: instance-only
   Scope proof: a name-set comparison of the table rows against `readdirSync` returns exactly `missing: [apps.ts, contract.ts]` and `extra: [better-sqlite3.d.ts]`.
   Affected surface hints: ["runtime/lib/README.md FILES table", "module inventory"]
   Case: an operator looks up `apps.ts` or `contract.ts` in the only per-module inventory and finds no entry, so a change to either module has no documented responsibility to check against.

3. **The runner row states a fixed order that is not the code's fixed order** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:69` -- the row reads "approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result", while `runner.ts:5-6` states and implements "approval, disable and completed switches, needs-you hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result". Two steps are dropped: the `completed` switch and `skills`. Confirms seeded F009 (B-05).
   Finding class: instance-only
   Scope proof: the row is the only place the README states the run order, and `runner.ts:5-6` is the only other statement of it in the module.
   Affected surface hints: ["runtime/lib/README.md runner row", "runner.ts run order"]
   Case: a reviewer checks that a new step is ordered correctly by reading the README row, and the two omitted steps are invisible, so a change that moves `skills` before `secret check` looks conformant.

### P2 Findings

1. **The delivery row states one channel where the module declares five and queues four** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74` -- the row reads "The one channel is `desktop`, sent through `osascript`." `DELIVERY_CHANNELS` declares five names (`delivery.ts:49`), `DEFAULT_SENDERS` holds only the desktop sender (`:270`), and the four chat channels queue their notice through `channel-queue` (`:20`). Confirms seeded F005 (L4-3) and F010 (B-06), downgraded from P1: the sentence is true of the senders this module calls and omits the queueing path rather than naming a channel that does not exist.
   Finding class: instance-only
   Scope proof: one sender table (`DEFAULT_SENDERS`), one channel table (`DELIVERY_CHANNELS`), and one routing predicate (`isChatChannel`, `:59-62`).
   Affected surface hints: ["runtime/lib/README.md delivery row", "delivery.ts channel table"]
   Case: an operator reads that delivery has one channel and concludes a `telegram:` target is unsupported, when the module accepts it and queues the notice.

## Traceability Checks

- `spec_code` — pass for the rows checked. The Telegram row's "cut at 4,096 bytes" matches `CHANNEL_DESCRIPTORS.telegram` (`channel.ts:198`), Slack's "3,900 characters" matches `:199`, Signal's "2,000 characters" matches `:200`, WhatsApp's "4,096 characters" matches `:201`, and the WhatsApp row's "checks `X-Hub-Signature-256` over the raw bytes before any parse" matches `channel-whatsapp.ts:240-246,705-706`, where an HMAC is compared in constant time before the body is read.
- `checklist_evidence` — partial. F003, F004, F007, F008, F009 confirmed at P1; F005 and F010 confirmed at P2 with the downgrade stated; F011 (C-06, two state-root-relative paths read as repository paths by `check_readme_references.py`) deferred to the maintainability iteration, which will read the checker's resolution rules rather than run the tool.

## Integration Evidence

- `.skilled/commands/deep/assets/deep-review.yaml` `step_dispatch_iteration` binds this iteration's FRONTIER block from `frontier-admit.cjs block --node-id F-1-004 --dimension traceability`.
- `.skilled/skills/system-skilled-bots/runtime/lib/README.md` is a review-scope file; it is read-only for this lineage, and every finding above is a report, not an edit.

## Edge Cases

- F003/F007 and F004/F008 and F005/F010 are duplicate pairs filed by two different phases against one file. Each pair is merged into one finding that cites both F ids, so the merged registry counts one defect rather than two.
- The module count depends on whether `better-sqlite3.d.ts` counts as a module. It is a type declaration with no runtime concern, so the count is 50 modules and the table's 49 rows contain one non-module row; the finding states both facts so a reader can re-derive the number.
- F011 could not be settled without reading the checker's path rules; it is deferred rather than recorded as a pass.

## Confirmed-Clean Surfaces

- The channel rows in the FILES table match their modules on the points read: terminal surface (`README.md:82` vs `channel-terminal.ts:230`), approval index ownership (`:84` vs `channel-approval.ts:8-10`), queue forward-only states (`:85` vs `channel-queue.ts:370-389`), and the WhatsApp signature claim.
- The `channel.ts` row's inventory of what the module holds (capability matrix, config file, state locks, seen record, listen lease, reply table, token redaction) matches the module's sections one for one.

## Ruled Out

- The four chunk-limit claims in the channel rows — ruled out as defects: each matches its descriptor entry in `channel.ts:196-202`.
- The `channel-whatsapp.ts` signature claim — ruled out as an unbacked doc claim: the code verifies the HMAC over the raw bytes before parsing (`channel-whatsapp.ts:240-246,705-706`).
- The `runner.ts` row's precheck claim — ruled out: the precheck process-group sentence matches the module header (`runner.ts:9-11`).

## Next Focus

- Dimension: maintainability
- Focus area: frontier node F-1-004's remaining docs and tooling surface — `check_readme_references.py` path resolution (seeded F011) and the README's per-row import lists, which are the rows a follow-on change is checked against
- Reason: traceability is covered on F-1-004 with three P1s and one P2 carried; maintainability is the node's last uncovered dimension
- Rotation status: correctness, security and traceability covered on F-1-004; maintainability next
- Blocked/productive carry-forward: productive — comparing the doc's tables against `readdirSync` and the module headers settled five seeded rows in one pass
- Required evidence: file:line for each claim, and the checker's own resolution rules before F011 is confirmed or refuted

Review verdict: CONDITIONAL
