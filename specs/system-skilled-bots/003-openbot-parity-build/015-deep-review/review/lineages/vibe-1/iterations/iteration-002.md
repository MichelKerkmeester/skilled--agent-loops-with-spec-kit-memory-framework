# Review Iteration 002

## Dispatcher

- Mode: review
- Target agent: deep-review
- Resolved route: Resolved route: mode=review target_agent=deep-review
- Session: fanout-vibe-1-1795942815799-kltu0c, generation 1, lineageMode new
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec-folder)
- Frontier node: F-1-006 (depth 1 of 3), dimension correctness
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus by checking every `--json` envelope `contracts/cli-json.md` fixes against the verb that prints it, by checking the help text's verb and flag list against the parser's verb table, and by confirming or refuting the two seeded findings that name this node's files.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md:1-101`
- `.skilled/bin/bots.cjs:30-200`
- `.skilled/bin/bots.cjs:740-770`
- `.skilled/bin/bots.cjs:1020-1050`
- `.skilled/bin/bots.cjs:1140-1180`
- `.skilled/bin/bots.cjs:1830-1900`
- `.skilled/bin/bots.cjs:1950-1960`
- `.skilled/bin/bots.cjs:2160-2190`
- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:250-270`
- `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:120-190`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:530-545`
- `.skilled/skills/system-skilled-bots/runtime/lib/status.ts:716-745`
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:60-70`
- `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:230-240`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:270-280`
- `.skilled/skills/system-skilled-bots/runtime/lib/contract.ts:15`
- `.github/workflows/bots-runtime.yml:1-190`
- `.skilled/crates/bots-tui/Cargo.toml:1-25`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:170-190`
- `.skilled/skills/system-skilled-bots/runtime/tests/{definition,dispatch,needs-you,posture,run-record,runner,state-root}.vitest.ts:1-3`
- `specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/findings.json` (row A-01)

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The definition checker passes a bot that declares `apps` when `.utcp_config.json` does not parse, so `bots install` accepts a definition that cannot run** -- `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:260` -- The checker's apps row fails only on `apps-unknown-server` (`bot-check.cjs:263`). Every other `resolveApps` refusal — `utcp-config-missing` (`apps.ts:128`), `utcp-config-invalid` (`apps.ts:133`, `apps.ts:135`, `apps.ts:139`) and `utcp-config-unwritten` (`apps.ts:88`) — is printed as an `info` line (`bot-check.cjs:264-265`), so the checker exits 0. `bots install` gates on that checker (`installer.ts:594`), so the install succeeds and the schedule is written; the run then refuses before dispatch with the same `resolveApps` reason. Confirms seeded finding F013 (A-02).
   Finding class: validation-gap
   Scope proof: `bot-check.cjs`, `apps.ts` and `installer.ts` are all inside the declared review target; `bot-check.cjs` is named in frontier node F-1-006's scope and `installer.ts` is the install path the node's question covers.
   Affected surface hints: `bots install`, `bots schedule install`, `scripts/bot-check.cjs` apps row, `runtime/lib/apps.ts` `resolveApps`, `runtime/tests/bot-check.vitest.ts`
   Case: an operator's checkout has a `.utcp_config.json` with a trailing comma and a bot whose `BOT.md` declares `apps: [github]`. The checker prints `info: ... does not read (utcp-config-invalid: ...)`, exits 0, `bots install` writes the job, and every scheduled fire refuses `utcp-config-invalid` before dispatch.
   ```json
   {
     "type": "validation-gap",
     "claim": "bot-check.cjs reports every resolveApps refusal other than apps-unknown-server as an info line, so a bot that declares apps passes preflight in a checkout whose .utcp_config.json does not parse, and bots install accepts it.",
     "evidenceRefs": [
       ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:260",
       ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:263",
       ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:264",
       ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts:128",
       ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts:133",
       ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:594"
     ],
     "counterevidenceSought": "Read the whole apps row (bot-check.cjs:260-266) for a later fail on the same reason; there is none. Checked whether the installer re-resolves apps after the checker; it does not — validatePosture (installer.ts:624) reads the definition's posture, not the checkout's .utcp_config.json.",
     "alternativeExplanation": "The info line could be deliberate if a missing or unreadable .utcp_config.json were legal for a bot that declares apps. It is not: resolveApps refuses at run time with the same reason, so the definition cannot run in that checkout.",
     "finalSeverity": "P1",
     "confidence": "high",
     "downgradeTrigger": "Downgrade to P2 if the run path is shown to tolerate an unreadable .utcp_config.json for a bot that declares apps, making the checker's info line the correct severity."
   }
   ```

### P2 Findings

None new this iteration.

## Traceability Checks

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | partial | Every `--json` envelope in `contracts/cli-json.md` section 2 checked against the verb that prints it: `status` (`status.ts:533-539`), `activity` (`activity.ts:240`), `inbox` (`bots.cjs:2182`), `routines` (`bots.cjs:1954`), `chat --transcript` (`bots.cjs:760`), `remember --list` (`bots.cjs:1035-1041`), `channel list` (`bots.cjs:1175`). All seven print a top-level integer `version` and the envelope key the table names. |
| `checklist_evidence` | notApplicable | This iteration reviewed a CLI front door, a checker and a CI workflow, not a phase checklist. |

## Integration Evidence

- `.github/workflows/bots-runtime.yml:150-160` runs `npm --prefix .skilled/skills/system-skilled-bots/runtime test`, the same command the phase's completion criterion names, and `bots-runtime.yml:161` runs the post-commit harness.
- `.github/workflows/bots-runtime.yml:186-190` diffs the crate's shipped design copies against the packet copies under `003-terminal-screen/002-architecture-and-contracts/design/payloads/`; all four payload files exist at that path.
- `bots ui` resolves `target/release/bots-ui` (`bots.cjs:1987`), and `Cargo.toml:16-18` declares `[[bin]] name = "bots-ui"`, so the verb and the crate agree.

## Edge Cases

- Seeded finding F012 (A-01) is **refuted**: all seven test files it names now open with a `// MODULE:` header — `tests/definition.vitest.ts:2`, `tests/dispatch.vitest.ts:2`, `tests/needs-you.vitest.ts:2`, `tests/posture.vitest.ts:2`, `tests/run-record.vitest.ts:2`, `tests/runner.vitest.ts:2`, `tests/state-root.vitest.ts:2`. The phase 014 fix landed after the finding was filed, so the row is stale rather than open.
- The CI job's sparse-checkout excludes `specs/**/review/`, `scratch/`, `research/` and `z_archive/` (`bots-runtime.yml:139-146`). The runtime suites read fixtures only under `specs/.../design/fixtures` and `specs/.../contracts/fixtures`, so no excluded path is read. Recorded as a clean surface.
- `bots channel` declares `json` in its verb options for every sub-verb (`bots.cjs:181`) and refuses it for any sub other than `list` at parse time (`bots.cjs:338`). The contract's "no other verb takes `--json`" holds at the surface, so this is not a finding.

## Confirmed-Clean Surfaces

- Help text against the parser: every verb in `USAGE` (`bots.cjs:33-129`) has a `VERB_SPECS` entry (`bots.cjs:168-189`), and every flag the help names is in that verb's option list or in `FLAG_OPTIONS` (`bots.cjs:140`).
- Exit codes: `USAGE` (`bots.cjs:131`) and `EXIT_CODES` (`runner.ts:134-141`) agree on 0/1/2/3/4/5.
- `bots channel list --json` row shape (`bots.cjs:1169-1173`) matches `cli-json.md` section 3.3 field for field.
- `bots remember --list --json` document (`bots.cjs:1035-1043`) matches `cli-json.md` section 3.2 field for field.
- `bots chat --transcript --json` empty shape (`bots.cjs:760`) matches `cli-json.md` section 3.1, and `tests/cli-chat.vitest.ts:176` asserts exactly that object.
- The answer scope rule: `answer.ts:278-279` records `deny` for a NO even when `once` was given, and `answer.ts:159-160` forces `once` for `confirm` and `deny` for `reject` on a review item. Matches `records.md` section 2.

## Ruled Out

- "`bots ui` looks for a binary the crate does not build": ruled out. `Cargo.toml:16-18` declares `[[bin]] name = "bots-ui"`, the name `bots.cjs:1987` resolves.
- "A `--json` verb prints a human line on stdout": ruled out for `status` (`bots.cjs:1831` routes info to stderr when `--json` is set) and for `routines` (`bots.cjs:2292` writes its warning to stderr).
- "The CI workflow reads a path its sparse checkout excludes": ruled out; no suite reads under `review/`, `scratch/`, `research/` or `z_archive/`.

## Next Focus

- Dimension: security
- Focus area: frontier node F-1-001's security dimension — the secrets and secret-matcher modules, the redaction token, and the state-root file modes
- Reason: both bound nodes have their correctness pass; security is the next uncovered canonical dimension and F-1-001 carries the vault modules
- Rotation status: F-1-001 correctness covered, F-1-006 correctness covered; security next
- Blocked/productive carry-forward: productive — checking the contract's envelope table against each printing site cleared seven verbs in one pass
- Required evidence: `secrets.ts` and `secret-matcher.ts` against `contracts/records.md` section 8 and `008-vault/design/leak-checks.md`, the `[redacted: <name>]` token, and the 0600/0700 modes `state-root.ts` sets

Review verdict: CONDITIONAL
