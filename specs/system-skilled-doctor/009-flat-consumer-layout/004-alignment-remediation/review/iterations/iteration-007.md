# Review Iteration 7

## Dispatcher

- Route: `Resolved route: mode=review target_agent=deep-review`, execution=single_review_iteration, native executor (cli-pi).
- Iteration 7 of 10. Run `2026-12-08T17:29:46.897Z`, session `2026-12-08T17:29:46.897Z`, generation 1, lineageMode `new`.
- Review target: `.skilled/commands/doctor/scripts/overlay-engine.cjs` (files target). Scope file: `.skilled/commands/doctor/scripts/tests/overlay-engine-fixtures.cjs`.
- Declared dimension in the dispatch header: `traceability`. Declared focus in strategy section 12: cross-reference closure. The two agree: this iteration runs the three overlay traceability protocols that no prior iteration had run (`skill_agent`, `agent_cross_runtime`, `feature_catalog_code`) instead of re-running the two core protocols.
- Prior state: 0 P0, 5 P1, 6 P2 open. Dimension coverage 4/4 complete before this iteration.

## Files Reviewed

- `.skilled/commands/doctor/scripts/overlay-engine.cjs` — 23-53 (the `Usage:` block that declares every invocation form and exit code), 60-90 (constants, `ENGINE_COMMAND`).
- `.skilled/commands/doctor/overlay.md` — :3 (`argument-hint`), :6 (`skill_agent` frontmatter), :55-61 (execution targets), :64-74 (flag table), :79 (`allowed_flags` rejection), :110 (re-pin workflow step 13).
- `.skilled/commands/doctor/_routes.yaml` — :23-24 (the router index comment), :646-700 (`/doctor:overlay` `status` and `apply` route blocks).
- `.skilled/skills/system-skilled-doctor/README.md` — :48 (owned-command row), :112-116 (overlay section), :146-150 (symptom table), :163, :173-175.
- `.skilled/skills/system-skilled-doctor/references/overlays.md` — :51 (sibling-repository refusal naming every command), :346 (`--guard`), :366 (`pre-commit`), :497 (engine pointer).
- `.skilled/skills/system-skilled-doctor/SKILL.md` — :8-9 (`Owns:` line), :49, :131, :137.
- `.skilled/skills/system-skilled-doctor/ROUTER.md` — :25, :47, :69, :74.
- `.skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md` — :3, :17, :25, :31, :51.
- `.claude/agents/`, `.codex/agents/`, `.opencode/agents/` — directory listings, for the `agent_cross_runtime` check only.

## Findings - New

### P0 Findings

None.

### P1 Findings

None new. Five P1 findings remain active from iterations 1, 2 and 6.

### P2 Findings

1. **The engine's two hook entry points are named in the reference but in no doctor-owned surface an operator starts from** — `.skilled/commands/doctor/overlay.md:64` — Description: the engine's header presents nine invocation forms, two of which are entry points rather than flags of `status`/`apply`/`repin`: `node overlay-engine.cjs --guard <path>` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:34] and `node overlay-engine.cjs pre-commit [--root <tree>]` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:41]. Those two implement the only write-time gate the engine has, and `pre-commit` gates it on the manifest's `strictWrites` switch [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:42]. The `/doctor:overlay` router names neither: its execution-target table is exactly `status`, `apply` and `repin` [SOURCE: .skilled/commands/doctor/overlay.md:59], and its flag table lists ten rows, none of them `--guard` or `pre-commit` [SOURCE: .skilled/commands/doctor/overlay.md:64]. The route manifest agrees with the router and routes only those three targets [SOURCE: .skilled/commands/doctor/_routes.yaml:646]. The skill's owned-command table — the surface `SKILL.md` says loads first and names what each command does [SOURCE: .skilled/skills/system-skilled-doctor/SKILL.md:49] — has one `/doctor:overlay` row that names `status --audit` and `apply --relayout` and neither entry point [SOURCE: .skilled/skills/system-skilled-doctor/README.md:48]. Both appear exactly once each, inside `references/overlays.md` [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:346] [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:366]. That reference *is* loaded by every overlay request [SOURCE: .skilled/skills/system-skilled-doctor/ROUTER.md:47], which is why this is a P2 and not a P1: the entry points are reachable, but only from inside a document whose stated subject is the sync states, never from a target list, a flag table or an owned-command row. The same document also names the `--guard` entry point two ways, as `guard` in a sentence that lists every command [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:51] and as `--guard` where it documents the refusal [SOURCE: .skilled/skills/system-skilled-doctor/references/overlays.md:346], and the engine accepts only `--guard` [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:34]. A reader who takes `:51` literally types `guard`, which the engine does not have.
   Finding class: documentation_gap (traceability, `skill_agent` protocol)
   Scope proof: the defect is a missing reference *to* the declared review target, established entirely from lines inside it (the usage block at 23-53) plus the doc surfaces the `skill_agent` protocol names: the command file that routes to the engine, the route manifest that binds it, and the skill that owns it. No claim is made about a code path, and no finding is raised against a file outside the review target.
   Affected surface hints: `overlay-engine.cjs:23-53` (usage block), `overlay.md:64-74` (flag table), `overlay.md:59-61` (target table), `_routes.yaml:646`, `README.md:48`, `references/overlays.md:51`, `:346`, `:366`
   Case: an operator sets `"strictWrites": true` in `overlay-manifest.json` and asks how the gate is enforced. `/doctor:overlay`'s targets are `status`, `apply` and `repin`, and its flag table has no `pre-commit` row, so nothing on the router says a hook is the answer. The skill's owned-command table has no row either. The answer exists, at `references/overlays.md:366`, but reaching it requires asking a sync-state question rather than "how do I enforce strict writes", and an operator who instead copies the entry point's name from `:51` gets `guard`, which the engine rejects.

   Claim adjudication:
   ```json
   {
     "type": "documentation_gap",
     "claim": "overlay-engine.cjs's --guard and pre-commit entry points, which implement the engine's only write-time gate, are absent from every routing surface an /doctor:overlay request starts from (target table, flag table, route manifest, owned-command row) and appear only inside references/overlays.md, which also misspells --guard as guard once",
     "evidenceRefs": [
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:34",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:41",
       ".skilled/commands/doctor/scripts/overlay-engine.cjs:42",
       ".skilled/commands/doctor/overlay.md:59",
       ".skilled/commands/doctor/overlay.md:64",
       ".skilled/commands/doctor/_routes.yaml:646",
       ".skilled/skills/system-skilled-doctor/README.md:48",
       ".skilled/skills/system-skilled-doctor/SKILL.md:49",
       ".skilled/skills/system-skilled-doctor/ROUTER.md:47",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:51",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:346",
       ".skilled/skills/system-skilled-doctor/references/overlays.md:366"
     ],
     "counterevidenceSought": "counted both tokens in overlay.md, README.md and the feature catalog (0 in each; the catalog holds no overlay row beyond its target list); checked whether _routes.yaml adds a target the router omits (it does not; its three blocks are status, apply, repin); checked whether the reference is loaded unconditionally for overlay requests (ROUTER.md:47 and SKILL.md:49 both load it, which is what keeps this at P2); checked whether the manifest switch itself is undocumented (it is documented at overlays.md:346, so only the hook entry point is missing from the routing surfaces)",
     "alternativeExplanation": "the two entry points are deliberately unrouted because they are meant for a git hook rather than for /doctor:overlay, and the reference is the right place for them — this holds for the routing omission but not for the naming drift at :51, and no installer in the reviewed surfaces writes such a hook, so the operator still has to connect them",
     "finalSeverity": "P2",
     "confidence": 0.74,
     "downgradeTrigger": "evidence that a doctor or sk-git hook installer writes an overlay pre-commit hook and documents the wiring, or that the engine's `guard` sentence at overlays.md:51 is meant as prose rather than a command name"
   }

## Traceability Checks

| Protocol | Level | Status | Evidence |
|----------|-------|--------|----------|
| `skill_agent` | overlay | partial | The binding itself is correct and complete: the router declares `<!-- skill_agent: system-skilled-doctor -->` [SOURCE: .skilled/commands/doctor/overlay.md:6] and that skill owns the command [SOURCE: .skilled/skills/system-skilled-doctor/SKILL.md:9]. The gap is coverage, not binding: the two hook entry points the engine declares are absent from the router's target and flag tables and from the owned-command row (finding R7-P2-001). `_routes.yaml` carries no `skill_agent` field on any route (0 occurrences), so the frontmatter is the single binding site and nothing drifts from it. |
| `agent_cross_runtime` | overlay | notApplicable | No agent surface exists for this capability to drift. `.skilled/agents/` holds no overlay or doctor agent, and the runtime mirrors (`.claude/agents/`, `.codex/agents/`, `.opencode/agents/`) hold the same twelve generic agents and no overlay entry. The router says as much in its own contract: "Do not dispatch agents from this Markdown file" [SOURCE: .skilled/commands/doctor/overlay.md:14]. `applicable: false`. |
| `feature_catalog_code` | overlay | pass | The catalog's row for the router reads `/doctor:overlay <status\|apply\|repin>` and describes it as overlay check, apply and re-pin with read-only `status` as the bare-command default [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md:51]. That matches the router's three execution targets and the default-target binding in the route manifest exactly [SOURCE: .skilled/commands/doctor/overlay.md:59] [SOURCE: .skilled/commands/doctor/_routes.yaml:648]. The catalog's claim that `/doctor:overlay` is covered by the playbook's `overlays/` category rather than `doctor-commands/` [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md:31] resolves: `.skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/` exists. |
| `playbook_capability` | overlay | partial | Carried at `partial` from iterations 4 and 6, and this iteration adds the hook gap to it: the playbook's overlay category exercises `apply` and `status` through the engine [SOURCE: .skilled/skills/system-skilled-doctor/manual-testing-playbook/overlays/dropped-item-is-removed.md:30] and no scenario in it covers `pre-commit` or `--guard`, so the strictWrites gate has no manual-testing coverage either. The earlier `partial` items (the `keys` and `REGEN` contracts broken by the capture literal, the `protectedPaths` refusal sentence being stronger than the check) are unchanged. |

Core protocols were not re-run this iteration: `spec_code` passed in iteration 1 and `checklist_evidence` was re-confirmed in iteration 5, so neither is recorded here rather than being recorded as re-executed.

## Integration Evidence

- `/doctor:overlay` router → engine: the router resolves its route from `_routes.yaml` and rejects a flag outside the route's `allowed_flags` [SOURCE: .skilled/commands/doctor/overlay.md:79]; the manifest's `status` route allows `--json`, `--audit`, `--root <dir>` [SOURCE: .skilled/commands/doctor/_routes.yaml:650] and its `apply` route allows `--root <dir>`, `--capture <path>`, `--adopt <path>`, `--relayout` [SOURCE: .skilled/commands/doctor/_routes.yaml:672]. Both sets match the engine's `status` and `apply` flag surface [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:24] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:29] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:31] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:38] [SOURCE: .skilled/commands/doctor/scripts/overlay-engine.cjs:44].
- `repin --stage <dir>` is not a router flag and correctly never appears in one: the router documents it as an internal step of the re-pin workflow, run by the workflow itself with the same `--upstream`, `--to` and `--root` [SOURCE: .skilled/commands/doctor/overlay.md:110].
- Skill → reference: `system-skilled-doctor` loads `references/overlays.md` for any overlay request [SOURCE: .skilled/skills/system-skilled-doctor/ROUTER.md:47] and states that `references/overlays.md` says what each sync state means and what resolves it [SOURCE: .skilled/skills/system-skilled-doctor/SKILL.md:131]. That load is the only path from a routed request to the two hook entry points, which is the fact that bounds R7-P2-001 at P2.

## Edge Cases

1. **Dispatch dimension vs strategy focus.** The dispatch header declared `traceability`; strategy section 12 named cross-reference closure. Unlike iterations 2, 3 and 6 they do not conflict — traceability is the dimension the cross-reference closure runs in, and the three overlay protocols selected were the unrun ones. No precedence rule was needed.
2. **Traceability was marked complete in iteration 2 while three overlay protocols were never run.** Section 6 lists `traceability` as complete, but section 14 still carried `[pending/pass/partial/fail/blocked/notApplicable]` placeholders for `skill_agent`, `agent_cross_runtime` and `feature_catalog_code`. The dimension-complete flag recorded the core protocols only. This iteration runs the three, and the section 14 rows are now populated rather than left as placeholders.
3. **Out-of-scope but verified: `/doctor:bots` is a real doctor router that the owning skill's surfaces do not name.** `.skilled/commands/doctor/bots.md` is a doctor router with its own frontmatter and its own route in the manifest index [SOURCE: .skilled/commands/doctor/_routes.yaml:24]. The skill's `Owns:` line claims "every /doctor command" and enumerates seventeen, omitting `/doctor:bots` [SOURCE: .skilled/skills/system-skilled-doctor/SKILL.md:9], and the owned-command table has no `bots` row at all. The same seventeen-item list and the same omission appear in the feature catalog's router count and enumeration [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md:17]. This is the same class of defect as R7-P2-001 but it concerns a different command and a different target, so it is recorded here and not filed: filing it would broaden this review's findings beyond its declared target. It belongs to a review of `bots.md` or of the skill surface itself.
4. **Out-of-scope but verified: the catalog undercounts the `/doctor:ci` tests.** It says the `/doctor:ci` script tests are `ci-report.test.cjs` and `doctor-ci-contract.test.cjs` [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md:31]; the tests directory also holds `ci-report-profile.test.cjs`. Recorded, not filed, for the same scope reason.
5. **Overlap disclosure with iteration 6.** Iteration 6 approached `--guard` and `pre-commit` as a security question and left the guard implementations at 8440 and 8978 unread. This iteration approaches them only as documentation routability and did not re-enter the security question; those two call sites remain unread and still named as omitted high-risk targets.
6. **The `--stage` direction was opened and closed inside this iteration** rather than carried: it looked like a missing flag-table row until `overlay.md:110` showed it is an internal workflow step. See `## Ruled Out` item 1.

## Confirmed-Clean Surfaces

- `feature_catalog_code`: the catalog's description of the router's target set and default matches `overlay.md` and `_routes.yaml` line for line [SOURCE: .skilled/skills/system-spec-kit/feature-catalog/doctor-commands/category-overview.md:51].
- `_routes.yaml` flag gating: the `status` and `apply` `allowed_flags` sets are exactly the engine's flags for those targets, with no flag owned by another target leaking in [SOURCE: .skilled/commands/doctor/_routes.yaml:650] [SOURCE: .skilled/commands/doctor/_routes.yaml:672].
- `skill_agent` binding: present, singular, and pointing at the skill that claims the command [SOURCE: .skilled/commands/doctor/overlay.md:6] [SOURCE: .skilled/skills/system-skilled-doctor/SKILL.md:9].
- `agent_cross_runtime`: no surface to drift.

## Ruled Out

1. **`repin --stage <dir>` missing from the router's flag table.** It appears at `overlay.md:110` as step 13 of the re-pin workflow, run by the workflow itself with the same `--upstream`, `--to` and `--root`, and the route manifest's `allowed_flags` for `repin` therefore correctly omits it. Documentation gap: none.
2. **A `skill_agent` field missing from `_routes.yaml`.** The file carries the field on no route (0 occurrences). The binding lives in the command file's frontmatter [SOURCE: .skilled/commands/doctor/overlay.md:6], so the manifest was never meant to hold it and nothing has drifted.
3. **The catalog's overlay row being wrong about the router.** It matches the router's three targets and its default-target binding.
4. **`agent_cross_runtime` drift.** No agent definition and no runtime mirror exists for this capability, so there is nothing to compare.

## Next Focus

- Dimension: cross-reference closure, carried from this iteration; all four configured dimensions and all six traceability protocols are now covered.
- Focus area: decide whether the five active P1 findings and seven P2 findings leave the loop as one remediation packet, and name the required evidence for that handover.
- Reason: this iteration closed the last three unrun protocols without adding a P1, so the remaining question is packet shape, not further discovery. The loop has two iterations left (8 and 9) before the max-iterations stop at 10.
- Rotation status: correctness (1, 5), traceability (2, 7 — core in 2, overlay in 7), security (3, 6 re-confirm), maintainability (4) — all complete.
- Blocked carry-forward: the `--guard` implementations at `overlay-engine.cjs:8440` and `:8978` remain unread across two iterations; if the packet is to claim the write gate is verified, that read is owed.
- Productive carry-forward: counting tokens across the four routing surfaces in one pass (`overlay.md`, `README.md`, `references/overlays.md`, the feature catalog) turned a vague "the router may be incomplete" into an exact set of three surfaces that name neither entry point, and reading `overlay.md:110` before filing anything dissolved the `--stage` hypothesis in the same call.
- Required evidence: current line content for the capture state literal at `:6179-6185` before the packet is written, since three of the five P1 rows point at it.
- Recovery note: not applicable; the iteration completed normally.

Review verdict: CONDITIONAL
