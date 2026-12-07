# Review Iteration 3

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, iteration 3 of 3, status `complete`
- Session: `fanout-deepseek-1796345003084-kjg7y1`, generation 1, lineageMode `new`, executionMode `auto` (autonomous, Gate 3 pre-resolved by the lineage write authority)
- Dimensions: **maintainability** (D4) with a **security** pass over the documented trust boundaries
- Focus coverage: this iteration closed the operator focus over the files the first two iterations did not read (`INSTALL-GUIDE.md`, `bot-definition.md`, `messaging-channels.md`, `schedule-lifecycle.md`) and over every refusal the docs present as a safety bar. Each concrete claim was tested against the code: the `bots ui` build command the guide tells an operator to run against the command `uiBuildOffer` actually runs (`INSTALL-GUIDE.md:302,550` vs `bots.cjs:3189-3193`), the identity-folder inventory against `state-root.ts`'s folder accessors, the `bots workflow check` exit mapping against `workflowVerb`, the child-write bar set against `setupBarRefusal`, `intakeBarRefusal`, `workflowBarRefusal`, `grantsBarRefusal` and the per-verb bars in `main`, the approval word lists, and the schedule id grammar against `label.ts`. The five named code changes needed no further tracing: change 1 is documented in `USER-GUIDE.md:2394` and the packet gap is already recorded, and changes 2 to 5 carry no claim in the files read this iteration.
- Config: `maxIterations=3`, `stopPolicy=max-iterations`, `convergenceThreshold=0.1`, `severityThreshold=P2`

## Files Reviewed

- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:30-60,85-100,135-170,290-325,540-560,640-670` — the dependency table, the setup walk, the screen build and its troubleshooting rows
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2440-2482,2540-2560,2600-2675` — the secret section, the failure table, the state-root inventory and the removal walk
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md:34-90` — the field reference, the event start rules, the `apps`, `skills` and `secrets` claims and the checker paragraph
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md:34-63` — the schedule verb table, the safety rules, the listener and intake job paragraphs
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:20-110` — the channel setup walk, the derived secret names and the length bound
- `.skilled/bin/bots.cjs:170-180,1560-1590,3100-3250,3340-3375` — the ui build offer and refusals, the workflow check, the child bars and the secret child bar
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:60-100,255-420,660-770,1140-1180` — the step table, the step ids and the undo commands
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:40-120,310-390` — the event and cursor rules
- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:140-200,310-400` — the identity folders and the folder accessors
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:23-40` — the seven activity groups
- `.skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:45-100,440-460` — the switch order
- `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:110-160` — the skill size bounds
- `.skilled/skills/system-skilled-bots/runtime/lib/label.ts:140-205` — the id refusal vocabulary
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:420-440` — the checker's exit mapping

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The install guide's manual screen build drops the `--locked` flag the CLI's own build uses** -- `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:302` -- The guide tells an operator to build the terminal screen by hand with `cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` (`.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:302`, repeated as the repair step at `:550`), while the same guide states that the command `bots ui` offers and runs is `cargo build --release --locked --manifest-path <manifest>` (`:145`, `:316`), and `uiBuildOffer` runs exactly that form (`bots.cjs:3191` builds the argv with `'--locked'`). The two paths therefore build the same crate under two different resolver rules from one document.
    - Finding class: `divergent-duplicate-command`
    - Scope proof: both instruction lines and the guided-path lines are in one scope file, and the contradicting flag is quoted from the code line the guide claims to describe; no target file is modified.
    - Affected surface hints: `INSTALL-GUIDE.md` screen sections, `assets/screenshots/*` captures taken from a hand build, `bots ui`'s `ui-not-built` and `ui-contract-mismatch` repairs, and any test fixture that builds the binary by hand.
    - Case: a CI job (or an operator following `:302`) builds the screen without `--locked`; the resulting binary speaks the right payload contract and passes the check, but it was produced from whatever dependency versions the registry resolved that day rather than the versions the lockfile pins, so a screen bug cannot be reproduced from the commit.

2. **The identity-folder inventory omits five folders the runtime writes, including the `cursors` folder the same guide points at** -- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2655` -- The state-root section says "One folder per identity holds `requests`, `leases`, `switches`, `needs-you`, `records`, `installs`, `receipts`, `routines`, `memory`, `secrets`, `proposals` and `conversations`". The runtime also keeps `grants` (`state-root.ts:374-376`), `channels` with its `queue` and `seen` children (`state-root.ts:210,254-259`), `approvals` (`state-root.ts:326-328`) and `deliveries` (`state-root.ts:318-320`) inside that same identity folder, and `cursors` is written under the state root for a bot with `cursor: true` -- the guide itself points a reader at "the state root's `cursors` folder" (`USER-GUIDE.md:2604`) without that folder ever appearing in the inventory.
    - Finding class: `incomplete-inventory`
    - Scope proof: the quoted sentence and the `cursors` reference are both in the scope file; the omitted folders are each quoted from the runtime file that names them.
    - Affected surface hints: the `USER-GUIDE.md` state-root section, `bots grants list`/`revoke`, `bots channel list`, the delivery-claim folder, and the cursor repair step in the failure table.
    - Case: an operator told that a standing grant "is stored" (`USER-GUIDE.md:810`) wants to see or back up the grant files, reads the only inventory of the identity folder, and finds no `grants` folder in it, so they conclude the grant lives in the status index or in `bots/config.json` rather than in `grants/<bot>.<kind>.json`.

## Traceability Checks

- `spec_code` (**core**) -- status `partial`, applicable: true, gateClass `hard`
  - Evidence: `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:302`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md:2655`, `.skilled/bin/bots.cjs:3191`, `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:374`.
  - Summary: across three iterations every `runtime/lib` and `bots.cjs` behavior claim checked agrees with the code except the doc defects recorded; this iteration adds two maintainability gaps and no behavior contradiction.
- `playbook_capability` (**overlay**) -- status `pass`, applicable: true, gateClass `soft`
  - Evidence: `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1522`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:263,343,375,407,728`.
  - Summary: the documented Telegram setup walk names the six steps the step table builds (`secret:telegram`, `config`, `probe`, `roster`, the installer's `job:listen:<channel>`, `link`), and `messaging-channels.md` derives the same secret-name bound the channel setup code enforces.

## Integration Evidence

Checked and named because they influenced the dimension's scope:

- `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` — the only module that decides which folders an identity owns.
- `.skilled/bin/bots.cjs` — `uiBuildOffer` owns the build command the guide duplicates, and the bar functions own every security refusal the docs quote.
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` — the step table and undo commands the messaging reference reproduces.
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` — the checker whose exit codes `bot-definition.md:76` states.

## Edge Cases

- **Security pass, documented bars held.** Every bar the docs present as a boundary was read against its implementation and each claim holds: the bare `bots: child-write-refused` for `answer`, `enable`, `skill`, `run`, `disable`, `pause`, `resume`, `enqueue`, `drain` and `schedule` (`bots.cjs:3357-3360`); the detail forms for `setup`/`channel setup` (`setupBarRefusal`, `bots.cjs:1892`), `intake` in every form including `listen` (`intakeBarRefusal`, `bots.cjs:1946`), `workflow approve` only, leaving `workflow check` open (`workflowBarRefusal`, `bots.cjs:1978`), `grants` in every form including `list` (`grantsBarRefusal`, `bots.cjs:1962`), `secret` except `list` (`bots.cjs:3363-3366`), and `status --unregister`/`--rebuild` (`bots.cjs:3350-3355`). `--as` needs a tty for a name that is not the OS user (`bots.cjs:350,356`), a secret value is never read from an argument (`bots.cjs:2535-2538`), and `ARCHITECTURE.md:787`'s claim that no `runtime/lib` module refuses on the markers is true: `dispatch.ts` sets `AI_SESSION_CHILD` and `SKILLED_BOT_RUN_ID` (`dispatch.ts:578`) and no module refuses on them.
- **Ambiguity: whether the identity-folder sentence is closed.** "One folder per identity holds ..." does not say "only", so the omission is a completeness gap rather than a false statement. Reported at P2 with that reading stated; it would be withdrawn if the guide documents a rule that the inventory lists only folders a setup run creates, since `grants`, `channels`, `approvals`, `deliveries` and `cursors` are made on first use.
- **The `--locked` finding deliberately excludes two lines.** `INSTALL-GUIDE.md:650-651` print the same un-locked command, but they are reproducing the CLI's own `ui-not-built` and `ui-contract-mismatch` message text (`bots.cjs:3236,3247`), so those two lines are correct doc-to-code reproductions. The divergence is in the instruction lines `:302` and `:550`, and the inconsistency in the CLI's own message is a code question outside this doc review.
- **`bot-definition.md` checked and mostly clean.** `EVENT_TYPES_MAX = 20` matches the doc's "one to twenty event type names" (`definition.ts:44`), `cursor-invalid` and `cursor-needs-cron` exist with the documented conditions (`definition.ts:377,381`), the `skills` byte caps match `SKILL_MAX_BYTES`/`SKILL_LIST_MAX_BYTES` usage (`skills.ts:113-154`), and the checker's exit mapping matches `bot-check.cjs:434`.
- **`schedule-lifecycle.md` checked and clean.** The listener, intake, daemon and tunnel id refusals (`listen-channel-invalid`, `intake-provider-invalid`, `daemon-channel-invalid`, `tunnel-channel-invalid`) exist in `label.ts:157-199` and exit 4 through `installerRefusal`; the named tunnel default `skilled-bots` matches `channel-setup.ts:62`; ports 8080 and 8787 match `plist-render.ts:46,49-52`.

## Confirmed-Clean Surfaces

- `bot-definition.md:52` — the event-start rules (`source` only `clickup`, one to twenty events, one to eight field segments) match `definition.ts:44` and its validators.
- `bot-definition.md:76` — "exiting 0 when none fails, 1 when one fails and 2 when the check cannot finish" matches `workflowVerb` (`bots.cjs:3125-3149`), which returns 2 for any checker status other than 0 or 1, 1 when a `FAIL` workflow line printed, else 0.
- `messaging-channels.md:96` — the 48-character WhatsApp secret-name bound derived from the 16-character `-phone-number-id` suffix matches the channel setup's derived-name logic and the secret-name grammar.
- `schedule-lifecycle.md:52` — "A first install is always held disabled" matches `installSchedule`, which binds `hold = 'first-install'` for a job with no prior record (`installer.ts:1381-1388`).
- `status-and-inbox.md:46` — the seven activity groups and their order match `ACTIVITY_GROUPS` (`activity.ts:27-35`).
- `status-and-inbox.md:80` — the five switch words and their precedence match `routineSwitch` (`routine-state.ts:451-457`).
- `USER-GUIDE.md:1522` — the six-step Telegram walk matches the step table in `channel-setup.ts:263,343,375,407,728` plus the installer's listener step.
- `USER-GUIDE.md:2655` — the setup-record description ("`setup.json` ... written at `0600` under `setup.lock` beside it, and it holds secret names and never a value") matches `setup-steps.ts`'s record contract.

## Ruled Out

- **`INSTALL-GUIDE.md:650-651` printing an un-locked build command.** Those rows reproduce the CLI's own message text at `bots.cjs:3236,3247` word for word, so they are not a doc defect; the instruction lines are, which is finding 1.
- **`ARCHITECTURE.md:787` claiming no `runtime/lib` module refuses on the run markers.** `dispatch.ts:578` sets the markers and no module refuses on them, so the claim holds.
- **`status-and-inbox.md:39-40` claiming status prints and emits listener and quarantined rows.** `status.ts:537-591` builds both arrays and the report carries them, so the claim holds.
- **`bot-definition.md:58` claiming a skill body over the bound refuses the run and the list over the bound refuses it.** `skills.ts:113-160` returns `skill-too-large` and `skills-over-budget` exactly, and the checker fails them under its own ids.

## Next Focus

- Dimension: none remaining — synthesis
- Focus area: consolidate the seven open findings into the review report, run the terminal gates and close the lineage
- Reason: the configured three iterations are spent (`stopPolicy: max-iterations`, `maxIterations: 3`); convergence is telemetry for this run
- Rotation status: correctness, traceability, maintainability and security each reviewed at least once
- Blocked/productive carry-forward: productive -- tracing each documented refusal to the bar function that prints it cleared the whole security surface in one pass
- Required evidence: the findings registry plus this iteration's file:line set
- Recovery note: none

Review verdict: PASS
