---
title: "system-skilled-bots scripts"
description: "Read-only BOT.md definition checker that audits a repository's bots folder with the runtime's own predicates, plus its defect fixtures."
trigger_phrases:
  - "bot-check.cjs"
  - "bots definition checker"
version: 1.0.10.0
---

# system-skilled-bots / scripts

---

## 1. OVERVIEW

This folder holds `bot-check.cjs`, the audit a repository's bots folder passes before anything installs it. A bad BOT.md would otherwise fail only at its first unattended fire. The checker loads the runtime's TypeScript modules through the runtime's own `tsx` and calls the same parser, config reader, identity resolver, executor bounds, cron translator, routine floor, label grammar, worktree shared-path resolver, delivery channel list, apps resolver and skills loader the runner and installer use. It restates no field rule, so it cannot pass a file the runtime would refuse.

The checker only reads. It writes no state, installs nothing and never dispatches a bot.

---

## 2. DIRECTORY TREE

```text
scripts/
├── bot-check.cjs            # The definition checker CLI
├── recipe-instantiate.cjs   # Fills a recipe into a new bot, and its --check gate runs the checker on every shipped recipe
├── bots-ui-release.cjs      # Writes and verifies the prebuilt screen's release manifest, and downloads a verified binary
├── capability-report.cjs    # One row per catalog feature, joined to vitest and cargo results
├── setup-bootstrap.cjs      # The dependency check the CLI loads before the runtime
└── fixtures/                # Four clean bots folders plus one folder per hard invariant
```

---

## 3. KEY FILES

| File | Responsibility |
|---|---|
| `bot-check.cjs` | Audits every BOT.md under the target checkout's bots folder and the repository config beside them. Exports `HARD_INVARIANTS` and `ADVISORY_INVARIANTS` for the test suite. The advisory list holds `workflow.quarantined-events` and `workflow.seen-folder-large`. It also checks the workflow files beside the bot folders. |
| `recipe-instantiate.cjs` | Copies one recipe from `../assets/recipes/` into `bots/<id>/BOT.md` with its parameters filled and prints the recipe's operator commands. `--check` fills every shipped recipe with its samples in a temp checkout and runs `bot-check.cjs` on each. Exports `RECIPES_DIR`, `BOT_ID_PATTERN`, `loadRecipe`, `fillRecipe` and `checkRecipes`. |
| `bots-ui-release.cjs` | The release manifest of the prebuilt terminal screen: each macOS target's file, size and SHA-256 beside the version and the payload contract. `manifest` writes it and `verify` checks one asset against it, exiting 4 on `ui-checksum-mismatch`, `ui-release-target-missing`, `ui-manifest-invalid` or `ui-contract-mismatch`. The `Bots UI Release` workflow runs both, and `bots ui --download` calls `downloadAndVerify`, which installs a binary only after the contract, the SHA-256 and the build attestation pass. The checksum catches corruption; the attestation, `ghAttestationVerifier` running `gh attestation verify` against the release workflow and `refs/heads/main` with a 60-second timeout, catches a replaced release. Exports `MANIFEST_NAME`, `releaseTarget`, `assetName`, `buildManifest`, `verifyAsset`, `downloadAndVerify` and `ghAttestationVerifier`. Needs Node, and `gh` for a download. |
| `capability-report.cjs` | Joins each feature catalog entry's "Validation And Tests" rows to a vitest JSON report (`--vitest`) and a cargo test log (`--cargo`) and prints one row per feature: `pass` only when every listed automated test passed, `fail` when one failed, `not run` otherwise. It runs no test, `--json` prints the rows with each test's status, and it exits 1 when a feature failed and 2 when an input does not read. |
| `setup-bootstrap.cjs` | The CLI's first step, in plain CommonJS because every other verb needs tsx: it reads the runtime's Node range, finds npm on PATH and checks that tsx resolves from both runtime roots. `.skilled/bin/bots.cjs` requires it for `bots setup` before any runtime module loads. |
| `fixtures/` | Defect fixtures, one per hard invariant, described in [`fixtures/README.md`](fixtures/README.md). |

---

## 4. ENTRYPOINT

```bash
node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs <checkout-root> [--strict]
```

| Part | Contract |
|---|---|
| Output | One `PASS`, `FAIL`, `WARN` or `INFO` line per finding, in the form `<status>: <id>: <message>`. `WARN` marks an advisory finding. |
| Exit 0 | Every hard invariant passes. |
| Exit 1 | At least one hard invariant fails. |
| Exit 2 | The target is missing or the audit cannot finish. |
| `--strict` | Turns an advisory `WARN` into `FAIL`. It never changes a hard failure. |

The hard invariants are `definition.missing-id`, `duplicate-id`, `definition.missing-trigger`, `definition.trigger-kind-invalid`, `definition.empty-body`, `runtime-kind-unknown`, `definition.budget.maxIterations-invalid`, `budget.timeoutSeconds-out-of-bounds`, `cron-reboot`, `identity-missing`, `config.identity-invalid`, `isolation-undeclared`, `definition.isolation-invalid`, `worktree-shared-paths-unresolved`, `delivery-channel-unknown`, `reserved-id`, `executor-kind-native`, `posture-unhonorable`, `apps-unknown-server`, `definition.routine-trigger-conflict`, `definition.routine-tell-with-targets`, `definition.routine-starts-empty`, `definition.routine-starts-multiple-cron`, `definition.routine-starts-cron-not-first`, `definition.routine-starts-multiple`, `definition.routine-until-check-without-outcome`, `definition.routine-until-shell-metacharacters`, `routine-floor-15-minutes`, `skills-unknown`, `skills-too-large`, `skills-over-budget`, `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle` and `workflow.event-source-unknown`. `executor-kind-native` and `posture-unhonorable` come from the runner's own posture check, so a bot the runner would refuse before dispatch never passes here. A refusal outside this list still reports under its own named reason, such as `definition.<reason>` for a parse refusal, `config.<reason>` for a config refusal or the translator's own id for a cron refusal. An unreadable skill file reports as `skills-unreadable`. A folder whose name differs from its bot id fails as `folder-id-mismatch`, because the runner and the installer refuse that definition.

---

## 5. BOUNDARIES

| Boundary | Rule |
|---|---|
| Imports | Loads `../runtime/lib/` modules through the `tsx` in `../runtime/`. Holds no field rule of its own. |
| Writes | None. The checker writes nothing to the state root or the checkout. |
| Identity | Resolves from the target checkout's remote or its declared config identity. Run it on a copy outside this repository to keep this checkout's remote out of the answer. |

---

## 6. VALIDATION

Run from the repository root. This example copies the clean fixture into a temp repository with no remote, then checks it.

```bash
tmp="$(mktemp -d)" && cp -R .skilled/skills/system-skilled-bots/scripts/fixtures/clean/bots "$tmp/" && git -C "$tmp" init -q && node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs "$tmp"
```

Expected result, exit 0:

```text
PASS: config: bots/config.json reads cleanly
PASS: identity: local/tool (from config)
PASS: definition: bots/nightly-digest/BOT.md parses as nightly-digest
PASS: executor-bounds: bots/nightly-digest/BOT.md: runtime cli-codex within the executor's bounds
PASS: isolation: bots/nightly-digest/BOT.md: shared
PASS: posture: bots/nightly-digest/BOT.md: cli-codex honors sandbox workspace-write
PASS: schedule: bots/nightly-digest/BOT.md: "0 9 * * *" translates to 1 calendar dictionaries
PASS: routine-floor-15-minutes: bots/nightly-digest/BOT.md: "0 9 * * *" fires at most every 15 minutes
PASS: label: bots/nightly-digest/BOT.md: com.skilled.bots.local_2ftool.nightly-digest.0
```

`../runtime/tests/bot-check.vitest.ts` runs the checker on every fixture and is part of the runtime suite.

---

## 7. RELATED

- [Skill README](../README.md)
- [Checker fixtures](fixtures/README.md)
- [Runtime library](../runtime/lib/README.md)
- [Runtime tests](../runtime/tests/README.md)
- [Bot definition reference](../skilled-bot-creation/references/bot-definition.md)
