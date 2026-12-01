---
title: "Feature Specification: Phase 18: channel-setup"
description: "One command per channel takes an operator from nothing to a linked chat with a kept-alive listener, doing everything a program may do after a typed yes and printing the exact manual step for the rest."
trigger_phrases:
  - "channel setup"
  - "phase 18 channel setup"
  - "one command per channel"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 18: channel-setup

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator has no one command that takes a channel from nothing to a linked chat, so the verb, the setup record and the resume are missing. This phase adds `bots channel setup <channel>`, which does everything a program may do after a typed yes and prints the exact manual step for the rest. The first goal criterion proves that each of the eleven rows has a named test that passes.

**Key Decisions**:
- D1: Bar before argument checks
- D2: Setup record at 0600
- D3: Live re-check resume
- D4: One typed yes
- D5: No tty exits 4
- D6: Host tools through brew
- D7: Shipped Slack manifest
- D8: Secrets through the vault
- D9: Generated verify token
- D10: Probe names the failure
- D11: Link code and wait
- D12: Listener, daemon, tunnel jobs
- D13: Check reads locally only
- D14: Remove reverses setup
- D15: No playbook scenario

**Critical Dependencies**: `018.017` `017-architecture-map`, `018.001` `001-trust-gates` and `018.002` `002-cli-clarity`, all merged, and `018.007` `007-channel-health`, whose `listen:<channel>` job D12 reuses. `018.012` `012-channel-messages`, `018.013` `013-grants-and-skills` and `018.014` `014-trigger-extensions` no longer gate this child. It builds ahead of them, and they take `bots.cjs`, `state-root.ts` and `installer.ts` after it

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 18 of 19 |
| **Predecessor** | `017-architecture-map` |
| **Successor** | `019-first-run-setup` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 18** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: One command per channel takes an operator from nothing to a linked chat with a kept-alive listener. It does everything a program may do and prints the exact manual step for the rest. Rows: CS-01 to CS-11.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.001`: `001-trust-gates`, which needs 018.017 and 017 merged.
- `018.002`: `002-cli-clarity`, which needs 018.017 and 017 merged.
- `018.007`: `007-channel-health`, which needs 018.017, 018.001, 018.002 and 018.004.
- `018.012`: no gate. This child builds ahead of it and passes it `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`.
- `018.013`: no gate. This child builds ahead of it and passes it `.skilled/bin/bots.cjs`, `state-root.ts`, `contracts/records.md` and `contracts/refusals.md`.
- `018.014`: no gate. This child builds ahead of it and passes it `installer.ts`, `state-root.ts` and `contracts/records.md`.

**Deliverables**:
- `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `channel-setup.ts` and `host-tools.ts`.
- `.skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml`, `telegram.md`, `slack.md`, `signal.md`, `whatsapp.md` and `README.md`.
- `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `state-root.ts` and `lib/README.md`.
- The runtime tests `setup-steps`, `channel-setup`, `cli-channel-setup` and `installer`, with fixtures in `tests/fixtures/channel-setup/`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md` and `records.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator has no one command that takes a channel from nothing to a linked chat, so the verb, the setup record and the resume are missing. Host tools, shipped app configs, secrets, the probe, the link code and the listener jobs are each a manual step, with no typed yes and no named failure. Nothing checks a setup, nothing removes one and no rule keeps a secret outside the vault.

### Purpose
One command per channel takes an operator from nothing to a linked chat with a kept-alive listener, doing everything a program may do after a typed yes and printing the exact manual step for the rest.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root.

```text
$ SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs channel setup telegram 2>&1 | head -1
bots: unknown channel verb: setup
$ node .skilled/bin/bots.cjs channel setup telegram --remove 2>&1 | head -1
bots: unknown option: --remove
$ bash -c 'for v in "run x" drain "channel setup telegram" "channel setup telegram --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
2
$ ls .skilled/skills/system-skilled-bots/assets/channels
ls: .skilled/skills/system-skilled-bots/assets/channels: No such file or directory
$ rg -c 'setup-needs-tty' specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- CS-01: The verb, the bar before argument checks, and the no-tty exit
- CS-02: The setup record and resume
- CS-03: Host tools installed only after a typed yes
- CS-04: Shipped app configs and step sheets
- CS-05: Secrets walked through the vault
- CS-06: The existing probe, with the exact failure named
- CS-07: The link code and the wait
- CS-08: The listener, daemon and tunnel jobs
- CS-09: `--check`
- CS-10: `--remove`
- CS-11: No secret outside the vault

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| CS-01 | The verb, the bar before argument checks, and the no-tty exit | - | - | - |
| CS-02 | The setup record and resume | - | - | - |
| CS-03 | Host tools installed only after a typed yes | - | - | - |
| CS-04 | Shipped app configs and step sheets | - | - | - |
| CS-05 | Secrets walked through the vault | - | - | - |
| CS-06 | The existing probe, with the exact failure named | - | - | - |
| CS-07 | The link code and the wait | - | - | - |
| CS-08 | The listener, daemon and tunnel jobs | - | - | - |
| CS-09 | `--check` | - | - | - |
| CS-10 | `--remove` | - | - | - |
| CS-11 | No secret outside the vault | - | - | - |

### Decisions

| D | Decision |
|---|---|
| D1 | `setupBarRefusal(argv, env)` runs in `main` and in `runChannelVerb` before `parseArgs`. It scans the leading words leniently and refuses every form, `--check` included. An unknown option that swallows the verb still ends in a usage refusal with nothing run |
| D2 | **Record.** `<state root>/<identity key>/setup.json`, written through `writeStateFile` at 0600 under a `setup.lock` beside it. Shape: `{schemaVersion:1, scopes:{"channel:telegram":{startedAt, updatedAt, steps:{<id>:{state, by, at, detail, undo}}}}}`. It holds secret names, never values |
| D3 | **Resume.** Each step is `{id, check(), apply(), undo}`. Every run re-checks every step from the top with a live `check()` and applies only the first that fails. The record never makes a step done; it holds who did it (`by: setup` or `by: found`), a manual wait, and the undo |
| D4 | **Consent.** One `confirmChange` in `bots.cjs` prints the exact commands, asks `Type yes to run them:` and accepts only `yes`. There is no `--yes` flag. It gates every brew install, every launchd job and the first roster owner. Any other answer stops with `setup-waiting` |
| D5 | **No tty.** Without `--check`, the verb prints every pending command, then `bots: setup-needs-tty: nothing changed`, and exits 4. It writes nothing, the record included |
| D6 | **Host tools.** `signal-cli` and `cloudflared` are looked up on the shell's `PATH`. A missing tool plans `brew install <formula>`. With no brew, it prints the formula page and stops as `manual`. Never sudo, never a piped installer |
| D7 | **Shipped configs.** The Slack manifest sets `socket_mode_enabled: true`, `interactivity.is_enabled: true`, the Messages tab on, bot scopes `chat:write` and `im:history`, and bot event `message.im` [3][8][9]. A test pins those to the methods the transport calls. The step sheets are the text setup prints |
| D8 | **Secrets.** Names come from the transport's own constants. Each value is read by the existing echo-off prompt (`bots.cjs:1660`) and stored by `setSecret`. A name already in the index is not asked again |
| D9 | **Verify token.** Setup generates 32 random bytes as hex, stores them, and shows the value once on the terminal, because Meta's panel needs it [17]. It is never logged |
| D10 | **Probe.** `transport.probe()` is called unchanged and each kind maps to one line naming the secret or address to fix. WhatsApp adds a handshake self-test with `hub.mode`, `hub.verify_token` and `hub.challenge` [17] |
| D11 | **Link.** `startLink`, then a poll of `readLinks` on the injected clock until a link for the channel appears or the code's five minutes end. Expiry exits 5, and the rerun resumes at the link step |
| D12 | **Jobs.** `listen:<channel>` reuses 007's job. `daemon:signal` runs `signal-cli daemon --http 127.0.0.1:8080` with no `-a` [11][12]. `tunnel:whatsapp` runs `cloudflared tunnel --url http://127.0.0.1:8787` [16] or `cloudflared tunnel run <name>` [20]. Never `--token`. Each binary path is pinned at install. A named tunnel is the recommended kind. `--tunnel quick` and `--tunnel own` are allowed, and each prints one warning line before the job is installed (Q041, OD-4) |
| D13 | **`--check`.** Local reads only: no provider call, no prompt, no write. Exit 0 when every step is `done` or `skipped`, else 1 |
| D14 | **`--remove`.** Reverse order, only steps recorded `by: setup`, one plan and a typed yes. It uninstalls the jobs, calls `unlinkChannel` and `forgetSecret`, then deletes the scope. It prints the manual lines for what it cannot undo: the Signal linked device and the provider app. A brew tool setup installed (`signal-cli`, `cloudflared`) is uninstalled only after its own typed yes, and a tool that was there before setup is never removed (Q041, OD-5) |
| D15 | No playbook scenario is added (018's D7) |

### What setup does per channel

| Channel | Stays manual | Setup does | Vault names (default) | Jobs |
|---|---|---|---|---|
| telegram | `/newbot` in BotFather, a name, a username ending in `bot` [1]. Open the bot's `t.me` link and send the code | Prompts the token, probes, installs the listener, prints the code and `https://t.me/<username>` from the probe's name [1] | `telegram` | `listen:telegram` |
| slack | Create the app from the manifest, install it, generate an app-level token under Basic Information [5]. DM the app the code | Prints the prefilled create link `https://api.slack.com/apps?new_app=1&manifest_yaml=<encoded>` [4], prompts both tokens | `slack` (app-level, `xapp-`), `slack-bot` (bot, `xoxb-`) [10] | `listen:slack` |
| signal | A phone with Signal to scan the QR that `signal-cli link` prints [11]. Registering a new number stays wholly manual [11] | `brew install signal-cli` after a yes [13], runs `signal-cli link -n skilled-bots` on the tty, prompts the number, installs the daemon job, probes | `signal` (the E.164 number) | `daemon:signal`, `listen:signal` |
| whatsapp | The Meta developer account, business portfolio, app, phone number id and tokens [18]. Enter the callback URL and verify token and subscribe the `messages` field in the WhatsApp Configuration panel [19] | `brew install cloudflared` after a yes [14], generates the verify token, prompts three secrets, installs both jobs, tests the handshake on loopback and through the tunnel, prints the callback URL | `whatsapp`, `whatsapp-app-secret`, `whatsapp-verify-token`, `whatsapp-phone-number-id` | `listen:whatsapp`, `tunnel:whatsapp` |

### Names

| Surface | Name | Owner |
|---|---|---|
| Verbs | `bots channel setup <channel> [--check [--json]] [--remove] [--secret <name>] [--tunnel quick\|named\|own] [--hostname <host>]` and `bots setup [--check [--json]] [--remove]` | 018, 019 |
| Job ids | `daemon:signal`, `tunnel:whatsapp` (beside 007's `listen:<channel>`) | 018 |
| Record | `setup.json`, scopes `channel:<name>` and `first-run` | 018 owns the shape, 019 adds one scope |
| Step states | `done`, `missing`, `manual`, `skipped`, `failed`, `unavailable` | 018 |
| Refusals | `child-write-refused: setup runs no write inside a bot run` (exit 2), `setup-needs-tty` (exit 4), `setup-step-failed` (exit 1), `setup-waiting` (exit 5) | 018 |
| Check document | `{"version":1,"scope","steps":[{"id","state","by","detail"}],"next"}` | 018 |

### Sources

The bracketed numbers in the decisions and the per-channel table cite these pages. The operator's answers that set this child's depth are Q041 of the parent decision record.

1. https://core.telegram.org/bots/features
2. https://core.telegram.org/bots/api
3. https://docs.slack.dev/reference/app-manifest
4. https://docs.slack.dev/app-manifests/configuring-apps-with-app-manifests
5. https://docs.slack.dev/apis/events-api/using-socket-mode
6. https://docs.slack.dev/reference/scopes/connections.write
7. https://docs.slack.dev/reference/methods/apps.connections.open
8. https://docs.slack.dev/reference/methods/chat.postMessage
9. https://docs.slack.dev/reference/events/message.im
10. https://docs.slack.dev/authentication/tokens
11. https://github.com/AsamK/signal-cli/blob/master/man/signal-cli.1.adoc
12. https://github.com/AsamK/signal-cli/blob/master/man/signal-cli-jsonrpc.5.adoc
13. https://formulae.brew.sh/formula/signal-cli
14. https://formulae.brew.sh/formula/cloudflared
15. Not used.
16. https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/trycloudflare/
17. https://developers.facebook.com/docs/graph-api/webhooks/getting-started
18. https://developers.facebook.com/docs/whatsapp/cloud-api/get-started
19. https://developers.facebook.com/docs/whatsapp/cloud-api/guides/set-up-webhooks
20. https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/create-local-tunnel/

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- There is no `--yes` flag (D4)
- Never sudo, never a piped installer (D6)
- Never `--token` (D12)
- No playbook scenario is added (D15)

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Create | The step engine, the record and the seams (D2, D3) |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | Create | One step table per channel and the exported `setupChannel` that the first-run channel step calls (D10) |
| `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts` | Create | The tool table and the brew plan (D6) |
| `.skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml` | Create | Socket Mode, both scopes and the event (D7, REQ-007) |
| `.skilled/skills/system-skilled-bots/assets/channels/telegram.md`, `slack.md`, `signal.md`, `whatsapp.md` and `README.md` | Create | The step sheets are the text setup prints (D7) |
| `.skilled/bin/bots.cjs` | Modify | The bar before `parseArgs`, `confirmChange` and the no-tty exit (D1, D4, D5) |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | The listener, daemon and tunnel jobs (D12, REQ-011) |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Modify | `parseLabel` accepts the daemon and tunnel labels as their own kinds, so the installer reads them and the bot sweep skips them (D12, REQ-011) |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Modify | The Signal and tunnel plists (D12, REQ-011) |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Modify | The identity folder the record sits in (D2, REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | The new modules and the record (Z1) |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts` | Create | `vt setup-steps.vitest.ts CS-02` (REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | Create | The resume, the probe, the link and `--remove` (REQ-004, REQ-013) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts` | Create | The bar, the no-tty exit and `--check` (REQ-002, REQ-003, REQ-012) |
| `.skilled/skills/system-skilled-bots/runtime/tests/fixtures/channel-setup/` | Create | Recorded probe replies (D10) |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | Modify | `vt installer.vitest.ts CS-08` (REQ-011) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | The `setup-needs-tty` refusal (REQ-015) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The `bots channel setup <channel> --check --json` document (REQ-015) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | A new section for `setup.json` (D2, REQ-015) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | CS-01 | Five shapes of the verb, `--check` included, are refused inside a bot run before any argument check | V-001 in `acceptance-criteria.md` prints `5` (prints nothing today) |
| REQ-002 | CS-01 | `AI_SESSION_CHILD=1` is refused the same way, through `runChannelVerb` too | `vt cli-channel-setup.vitest.ts "CS-01 bar"` prints `1` |
| REQ-003 | CS-01 | With no tty the plan prints, the exit is 4 and the state root is byte-identical | `vt cli-channel-setup.vitest.ts "CS-01 no tty"` prints `1` |
| REQ-004 | CS-02 | A setup stopped after the secrets step asks for no stored secret on rerun and resumes at the probe | `vt channel-setup.vitest.ts "CS-02 resume"` prints `1` |
| REQ-005 | CS-02 | The record is 0600, sits in the identity folder and holds no value | `vt setup-steps.vitest.ts CS-02` prints `1` |
| REQ-006 | CS-03 | With `signal-cli` missing, any answer but `yes` runs no brew, and `yes` runs exactly `brew install signal-cli` | `vt channel-setup.vitest.ts CS-03` prints `1` |
| REQ-007 | CS-04 | The manifest holds Socket Mode, both scopes and the event, and the scope test passes | `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' $SK/assets/channels/slack-app-manifest.yaml` prints `4` (no such file today), and `vt channel-setup.vitest.ts CS-04` prints `1` |
| REQ-008 | CS-05 | Each secret reaches `setSecret` from the echo-off prompt, and the generated verify token is stored under `-verify-token` | `vt channel-setup.vitest.ts CS-05` prints `1` |
| REQ-009 | CS-06 | A rejected token and an unreachable daemon each print one line naming what to fix | `vt channel-setup.vitest.ts CS-06` prints `1` |
| REQ-010 | CS-07 | The code line prints, a fake pairing ends the wait as linked, and expiry exits 5 | `vt channel-setup.vitest.ts CS-07` prints `1` |
| REQ-011 | CS-08 | After a yes the launchd fake installs `listen:telegram` and `daemon:signal`. The Signal plist holds `127.0.0.1:8080` and no `-a`. The tunnel plist holds `http://127.0.0.1:8787` and no `--token`. `--tunnel quick` and `--tunnel own` each print the warning line, and any answer but `yes` installs no job | `vt installer.vitest.ts CS-08` prints `1` |
| REQ-012 | CS-09 | `--check` prints one line per step, exits 1 with a step missing, makes zero fetch calls, and `--json` parses | `vt cli-channel-setup.vitest.ts CS-09` prints `1` |
| REQ-013 | CS-10 | After a full fake setup, `--remove` uninstalls the jobs, unlinks, forgets what setup stored and keeps a secret that was there before. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt channel-setup.vitest.ts CS-10` prints `1` |
| REQ-014 | CS-11 | Planted values appear in no file outside `secrets/`, no plist, no spawn argv and no captured line but the one verify-token line. A global `fetch` that throws leaves the suite green | `vt channel-setup.vitest.ts CS-11` prints `1` |
| REQ-015 | CS-09 | The contracts hold the refusal, the check document and the record | `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md` each prints at least `1` |

Each `vt` check prints `1`.

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every one of the eleven rows has a named test and the row tests pass.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: All four write shapes are refused `child-write-refused` inside a bot run.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: One Fable medium review, or an Opus high review under Q049, records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The Slack manifest holds the four pinned strings and neither setup module binds `0.0.0.0`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` `017-architecture-map`, wave W19 | W32 cannot start | W32 waits for W19 to merge |
| Dependency | `018.001` `001-trust-gates`, wave W20 | W32 cannot start | W32 waits for W20 to merge |
| Dependency | `018.002` `002-cli-clarity`, wave W21 | W32 cannot start | W32 waits for W21 to merge |
| Dependency | `018.007` `007-channel-health`, wave W24 | W32 cannot start | W32 waits for W24 to merge |
| Dependency | `018.012` `012-channel-messages` | None. This child builds ahead of it | It takes `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md` after this child merges |
| Dependency | `018.013` `013-grants-and-skills` | None. This child builds ahead of it | It takes `.skilled/bin/bots.cjs`, `state-root.ts`, `contracts/records.md` and `contracts/refusals.md` after this child merges |
| Dependency | `018.014` `014-trigger-extensions` | None. This child builds ahead of it | It takes `installer.ts`, `state-root.ts` and `contracts/records.md` after this child merges |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Med | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: `--check` makes no provider call and no prompt, so a check costs only local reads (D13).

### Security
- **NFR-S01**: The record is written at 0600 and neither setup module binds `0.0.0.0`, so the daemon and the tunnel stay on loopback (D2, D12).

### Reliability
- **NFR-R01**: Every run re-checks every step from the top with a live `check()`, so a stopped setup resumes at the first step that fails (D3).

---

## 8. EDGE CASES

- Empty input: `bots channel setup` with no channel is refused `child-write-refused` inside a bot run before any argument check (REQ-001).
- Maximum input: The link wait ends when the code's five minutes run out and exits 5 (REQ-010).
- Failure path: A rejected token and an unreachable daemon each print one line naming what to fix (REQ-009).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 18, LOC: about 1,300, Systems: 4 channels |
| Risk | 24/25 | Auth: N, API: Y, Breaking: N, Decisions: 15 |
| Research | 8/20 | T001 reads 007's job functions and four channels' provider docs |
| Multi-Agent | 10/15 | Workstreams: 4 |
| Coordination | 14/15 | Dependencies: 7 |
| **Total** | **81/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |
| R-003 | CLI usage checks run before the child bar | M | L | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |

---

## 11. USER STORIES

### US-001: The verb and the bar (Priority: P1)

**As an** operator, **I want** the verb to refuse every form inside a bot run before any argument check, **so that** setup never writes inside a bot run and never changes anything without a terminal.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: The setup record and resume (Priority: P1)

**As an** operator, **I want** a setup record that resumes at the first step that fails, **so that** a stopped setup picks up where it stopped instead of asking again.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Host tools after a typed yes (Priority: P1)

**As an** operator, **I want** host tools installed only after a typed yes, **so that** setup does everything a program may do without running anything I did not approve.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: Shipped app configs and step sheets (Priority: P1)

**As an** operator, **I want** shipped app configs and step sheets, **so that** the manual part of a setup is the exact text setup prints.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: Secrets walked through the vault (Priority: P1)

**As an** operator, **I want** each secret walked through the vault, **so that** no secret is stored outside it.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-006: The probe names the failure (Priority: P1)

**As an** operator, **I want** the existing probe to name the exact failure, **so that** I know which secret or address to fix.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-007: The link code and the wait (Priority: P1)

**As an** operator, **I want** the link code and the wait, **so that** one command takes me from nothing to a linked chat.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-008: The listener, daemon and tunnel jobs (Priority: P1)

**As an** operator, **I want** the listener, daemon and tunnel jobs installed, **so that** the chat stays linked with a kept-alive listener.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-009: Check a setup (Priority: P1)

**As an** operator, **I want** `--check` to read local state only, **so that** I can see which step is missing without a provider call or a write.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-010: Remove a setup (Priority: P1)

**As an** operator, **I want** `--remove` to reverse what setup did, **so that** a channel can be taken back out without touching a secret that was there before.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-011: No secret outside the vault (Priority: P1)

**As an** operator, **I want** no secret outside the vault, **so that** setup does everything a program may do and still keeps every value in one place.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

- None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


