---
title: "Implementation Plan: Phase 8: other-recommendations"
description: "Builds Fable section 4 items in the bots runtime: three new runtime modules, two scripts, two workflows and the CLI download, each red first, documented and run as a playbook scenario on the stub and on pi."
trigger_phrases:
  - "other recommendations plan"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 8: other-recommendations

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript runtime under Node 22 with `tsx`, CommonJS CLI and scripts, GitHub Actions YAML |
| **Framework** | None; the bots runtime library and `.skilled/bin/bots.cjs` |
| **Storage** | Request and run record JSON files under the identity's state root; systemd unit files under the account's `~/.config/systemd/user` |
| **Testing** | vitest in `runtime/tests`, golden unit files, playbook scenarios run by `pi-worker.sh` workers |

### Overview
Each item lands as one module or script with its own vitest suite, written red first and kept in `evidence/red/`. Linux schedules reuse the installer's one transaction by giving it systemd seams, so holds, read-back and removal behave as on macOS. The release path is built and dry-run locally, and its publish step waits for the operator.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] `git grep` on base `35d301b310c` finds none of `injectionWarnings`, `systemctl`, `bots-ui-manifest` or `capability-report` in the runtime, scripts or workflows (spec Measured Behavior)
- [x] Each item's finding is confirmed against the code before its test is written
- [x] The crate boundary and the publish hold are named (D1, D2 in `goal.md`)

### Definition of Done
- [x] All acceptance criteria met, except the review row and the first-publish row
- [x] `npm test` in the runtime passes above the 1842 baseline and `npm run typecheck` exits 0, both under `suite-lock.sh`
- [x] Docs updated (spec, plan, tasks, guides, catalog, playbook)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Seams behind one transaction.

### Key Components
- **`runtime/lib/injection-scan.ts`**: six rules over request text. Without it, a hijack attempt leaves no trace.
- **`runtime/lib/systemd-render.ts` and `systemd-seams.ts`**: turn the installer's job document into systemd units and answer the launchctl verbs through `systemctl --user`. Without them, a Linux install stops at lint.
- **`scripts/bots-ui-release.cjs` and `bots ui --download`**: write and verify the release manifest, and install a verified binary. Without them, the screen needs cargo.
- **`scripts/capability-report.cjs`**: joins the catalog tables to vitest and cargo results. Without it, nothing tells a tested feature from an untested one.
- **`tests/payload-contract.vitest.ts`**: freezes three payload shapes per contract. Without it, a runtime change can break the screen with both suites green.

### Data Flow
Request text is scanned when the request is built; the warning list rides the request file, the drain's run request and the run record, and `runs show` reads it from the record. The installer renders one job document; on macOS it is a property list for launchd, and on Linux the seams read the same document and write the matching units.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup confirms each finding and records the base. Implementation builds each item red first. Verification runs the gate and the eight scenario runs.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`npx vitest run tests/injection-scan.vitest.ts tests/systemd-backend.vitest.ts tests/ui-release.vitest.ts tests/capability-report.vitest.ts tests/payload-contract.vitest.ts` must pass after each recorded red; the full `npm test` must pass above 1842. BOT-180 to BOT-183 each need a PASS on the stub and on pi.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

No new package. `systemctl` and `systemd-analyze` on the Linux CI runner only; `/usr/bin/expect` for the typed-yes proof; `gh` in the release workflow.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a regression in the runtime suite or a scheduled job that misbehaves. Revert this lane's one commit. If the operator has published a release, `gh release delete bots-ui-contract-<n> --cleanup-tag --yes` removes it, and `bots ui --download` then refuses with `ui-download-failed`.
<!-- /ANCHOR:rollback -->

---


<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `runtime/lib/installer.ts` `defaultSeams` | Picks the scheduler seams | update: Linux gets systemd seams | `tests/systemd-backend.vitest.ts`, BOT-181 |
| `request-record.ts`, `request-drain.ts`, `runner.ts`, `run-record.ts`, `run-history.ts` | Carry a request into a run and read it back | update: `injectionWarnings` passes through and is validated | `tests/injection-scan.vitest.ts`, BOT-180 |
| `.skilled/bin/bots.cjs` `readTerminalLine` | Reads every typed yes | update: waits out `EAGAIN` | `evidence/red/4.3-typed-yes-eagain-red.txt`, BOT-182 |
| `runtime/bots-tui` payload readers | Read the payloads | not a consumer of the new fields; crate sample lag named for the coordinator | `tests/fixtures/payload-shapes.json` `fixtureLag` |
<!-- /ANCHOR:affected-surfaces -->


<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The base commit `35d301b310c` | Implementation |
| Implementation | Each item's confirmed finding | Verification |
| Verification | Every item green | The commit and the handoff |
<!-- /ANCHOR:phase-deps -->

---
