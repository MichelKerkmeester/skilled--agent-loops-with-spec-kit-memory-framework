# Iteration 6: Command metadata against the command tree

## Focus

Broadening pass after both frontier nodes were answered. The plan's command-surface lens (Q16) has one copy left to check: `command-metadata.json`, the hand-kept entry each hub gives the advisor so it can route to a command the hub owns, and the read-only mirror check that compares it with the command frontmatter. The iteration diffed every metadata entry against the four routers' frontmatter and the workflows they load, and ran the read-only mirror check to see what it reports at HEAD.

## Findings

1. **`/bots:status`'s metadata hint offers `--all` to every view, including the two the command refuses it on.** The metadata entry's `argumentHint` reads `[status|activity|inbox|routines] [--json] [--all] [--repo <path>]` [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:156], while the command's frontmatter separates the views and gives `--all` only to status and inbox [SOURCE: .skilled/commands/bots/status.md:3]. The workflow steps say the activity and routines verbs take no `--all` [SOURCE: .skilled/commands/bots/assets/bots-status-auto.yaml:39], the presentation's input table says the same per view [SOURCE: .skilled/commands/bots/assets/bots-status-presentation.txt:16], the activity verb spec accepts only `--json` and `--explain` [SOURCE: .skilled/bin/bots.cjs:294], and the parser refuses any other option with `<verb> takes no --<option>` [SOURCE: .skilled/bin/bots.cjs:658]. The read-only mirror check reports `/bots:status argumentHint differs from frontmatter` at HEAD and exits 0 because prose divergence is a warning unless `--strict` [SOURCE: .skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs:29-33]. The concrete failure: an agent or reader that takes the catalog hint at face value runs `/bots:status activity --all`, which the route and the CLI refuse; the one copy the advisor reads is the copy that is wrong. Why the current design is not enough: the mirror check sees the divergence but tolerates it as phrasing, and this one is semantic (which flag each view accepts), not phrasing. Smallest change: replace the metadata `argumentHint` with the frontmatter's two-group form. One line; leave the check's warning tier alone. History check: ADR-005 rejected a finding about the command hint's `--all` on the ground that the hint is the union of the views' flags and the workflow names the per-view rule [SOURCE: specs/system-skilled-bots/004-continuous-improvement/decision-record.md:445-447]; this is a different copy (the metadata, not the command hint) and it drops the per-view grouping the command hint keeps, so the new evidence is the mirror check's own warning.

2. **The `/bots:create` metadata claims "make a workflow", but the command has no step that writes a workflow file.** The create entry lists `make a workflow` among its owned signals [SOURCE: .skilled/skills/system-skilled-bots/command-metadata.json:15], and its purpose and steps write only `bots/<bot-id>/BOT.md` from the template or a recipe [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:5] [SOURCE: .skilled/commands/bots/assets/bots-create-auto.yaml:44]. A workflow is a separate file, `bots/<workflow-id>.workflow.yaml`, with its own parser and chain planner [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:1871], and no `/bots:` command owns authoring one. The hub's create vocabulary does not carry the phrase either [SOURCE: .skilled/skills/system-skilled-bots/hub-router.json:52-56], so the claim exists only in the advisor-facing metadata. The concrete failure: "make a workflow that chains these two bots" matches the create command's owned signal, the command writes a BOT.md instead, and the workflow file the request named is never created or mentioned. Why the current design is not enough: the metadata's `ownedSignals` are hand-kept and no check compares them with the command's actual writes; the mirror check compares hints and descriptions, not signals [SOURCE: .skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs:29-33]. Smallest change: delete `make a workflow` from the create entry's owned signals. Leave workflow authoring as a documented hand-written file in USER-GUIDE section 8; a command for it is a product decision, not this fix. History check: the 004 cycle 01 rejected a "workflow check filter", not workflow authoring; not in the 001/003 decision records.

## Ruled Out

- Adding a `/bots:workflow` command or a workflow mode. Decision 11 freezes four modes with one command each [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:890]; the defect is a false routing claim, and deleting it is smaller.
- Promoting every prose divergence to a hard failure in the mirror check. Two of the three at HEAD are legitimate phrasing differences (`/create:changelog`, `/deep:review`); this one is semantic, so the fix is the copy, not the tier.

## Dead Ends

- The four presentation contracts match their routers' hints and their YAML inputs key for key: `run`, `schedule`, `status` and `create` each declare the same input set in the YAML and the resolution table, and the usage line matches the router's `argument-hint`. Q16's presentation half is clean.
- The derived command bridge does not carry the metadata hint (a repo-wide grep finds the wrong status hint only in `command-metadata.json`), so the wrong copy does not propagate further.

## Edge Cases

- Ambiguous input: whether "make a workflow" should become a real command is a product question; the iteration treats it as a false claim to remove and records the alternative.
- Contradictory evidence: none. The mirror check's warning is the observed confirmation that the metadata and frontmatter disagree.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/command-metadata.json` (lines 15, 156)
- `.skilled/commands/bots/status.md:3`
- `.skilled/commands/bots/assets/bots-status-auto.yaml:39`
- `.skilled/commands/bots/assets/bots-status-presentation.txt:16`
- `.skilled/bin/bots.cjs:294,658`
- `.skilled/commands/bots/assets/bots-create-auto.yaml` (lines 5, 44)
- `.skilled/skills/system-skilled-bots/hub-router.json:52-56`
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1871`
- `.skilled/commands/doctor/scripts/command-catalog-mirror-check.cjs` (lines 29-33; run read-only at HEAD)
- `specs/system-skilled-bots/004-continuous-improvement/decision-record.md` (ADR-005)

## Assessment

- New information ratio: 1.0
- Questions addressed: Q16's remaining copy (command metadata), the plan's command-surface lens
- Questions answered: none open; both frontier nodes were answered earlier

## Reflection

- What worked and why: running the read-only mirror check first told me which copies already disagree, so the iteration started from an observed warning rather than a hunch; diffing the metadata's `ownedSignals` against the command's writes then found the second defect the check cannot see.
- What did not work and why: the input-table and usage-line diffs across the four presentations were clean, so the presentation half produced no finding; that is worth recording because the plan expected a pair diff.
- What I would do differently: check `ownedSignals` against the command's step verbs in every metadata entry, not only the one that looked suspicious; that is a table a future iteration can build once and reuse.

## Recommended Next Focus

The command index and catalog rows for the four commands, and whether any row still describes the pre-004 command set; then the `secret` and `grants` surfaces recorded in iteration 1.
