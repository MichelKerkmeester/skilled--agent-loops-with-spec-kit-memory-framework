---
title: "Decision Record: Phase 18: channel-setup"
description: "The per-channel facts setup relies on: what stays manual, what setup does, the vault names and the jobs, each with its source page."
trigger_phrases:
  - "channel setup decision record"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
    last_updated_at: "2026-12-01T01:00:00Z"
    last_updated_by: "018-018-unit-orchestrator"
    recent_action: "Recorded the per-channel setup facts"
    next_safe_action: "Build the setup modules"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-018-dr"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 18: channel-setup

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: What setup does and leaves manual per channel

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-01 |
| **Deciders** | The 018 plan and the operator's Q041 answers |

---

### Context

`bots channel setup <channel>` takes an operator from nothing to a linked chat. Each chat channel draws a different line between what a program may do and what only a person at the provider's panel can do. The line is fixed once here, with the page each fact came from, so the setup modules and their tests read one record.

### Constraints

- No secret value leaves the vault. Setup holds secret names and shows the generated verify token once on the terminal
- No host command runs before one typed `yes`. There is no `--yes` flag and never sudo
- A missing `signal-cli` or `cloudflared` is planned through brew. With no brew, setup prints the formula page and stops as `manual`
- The listener is 007's `listen:<channel>` job reused, not a new job shape
- A tunnel job never carries `--token`
- A named tunnel is the recommended kind. `--tunnel quick` and `--tunnel own` are allowed and each prints one warning line before the job is installed

---

### Decision

**Summary**: setup does the program work for one channel after a typed yes and prints the exact manual step for the rest. One row holds each channel's manual remainder, its program work, its vault names, its jobs and the pages that back them.

| Channel | Stays manual | Setup does | Vault names | Jobs | Sources |
|---------|--------------|------------|-------------|------|---------|
| telegram | `/newbot` in BotFather, a name, a username ending in `bot` [1]. Open the bot's `t.me` link and send the code | Prompts the token, probes, installs the listener, prints the code and `https://t.me/<username>` from the probe's name [1] | `telegram` | `listen:telegram` | [1] https://core.telegram.org/bots/features [2] https://core.telegram.org/bots/api |
| slack | Create the app from the manifest, install it, generate an app-level token under Basic Information [5]. DM the app the code | Prints the prefilled create link `https://api.slack.com/apps?new_app=1&manifest_yaml=<encoded>` [4], prompts both tokens | `slack` (app-level, `xapp-`), `slack-bot` (bot, `xoxb-`) [10] | `listen:slack` | [3] https://docs.slack.dev/reference/app-manifest [4] https://docs.slack.dev/app-manifests/configuring-apps-with-app-manifests [5] https://docs.slack.dev/apis/events-api/using-socket-mode [6] https://docs.slack.dev/reference/scopes/connections.write [7] https://docs.slack.dev/reference/methods/apps.connections.open [8] https://docs.slack.dev/reference/methods/chat.postMessage [9] https://docs.slack.dev/reference/events/message.im [10] https://docs.slack.dev/authentication/tokens |
| signal | A phone with Signal to scan the QR that `signal-cli link` prints [11]. Registering a new number stays wholly manual [11] | `brew install signal-cli` after a yes [13], runs `signal-cli link -n skilled-bots` on the tty, prompts the number, installs the daemon job, probes | `signal` (the E.164 number) | `daemon:signal`, `listen:signal` | [11] https://github.com/AsamK/signal-cli/blob/master/man/signal-cli.1.adoc [12] https://github.com/AsamK/signal-cli/blob/master/man/signal-cli-jsonrpc.5.adoc [13] https://formulae.brew.sh/formula/signal-cli |
| whatsapp | The Meta developer account, business portfolio, app, phone number id and tokens [18]. Enter the callback URL and verify token and subscribe the `messages` field in the WhatsApp Configuration panel [19] | `brew install cloudflared` after a yes [14], generates the verify token, prompts three secrets, installs both jobs, tests the handshake on loopback and through the tunnel, prints the callback URL | `whatsapp`, `whatsapp-app-secret`, `whatsapp-verify-token`, `whatsapp-phone-number-id` | `listen:whatsapp`, `tunnel:whatsapp` | [14] https://formulae.brew.sh/formula/cloudflared [16] https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/trycloudflare/ [17] https://developers.facebook.com/docs/graph-api/webhooks/getting-started [18] https://developers.facebook.com/docs/whatsapp/cloud-api/get-started [19] https://developers.facebook.com/docs/whatsapp/cloud-api/guides/set-up-webhooks [20] https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/create-local-tunnel/ |

---

### Alternatives Considered

- A doc page per channel with no verb. The facts stay right, and there is no resume, no probe and no job install, so each operator carries every step by hand
- One generic flow for all four channels. Fewer step tables, and the print would mix steps a program can run with steps only a person can
- Running the host commands without the typed bar. A shorter path on paper, against the one behaviour the plan forbids
- Leaving the Signal daemon and the WhatsApp tunnel manual. Two long-lived jobs lost on reboot, which is what 007's kept-alive listener exists to prevent

**Why Chosen**: every fact above is a page the provider publishes, and setup is the one place that turns those pages into a probe, a job and a printed step.

---

### Consequences

**Positive**:
- One table answers what setup does per channel, so the step sheets and their tests share a source
- The manual remainder prints as one exact line instead of a paragraph

**Negative**:
- Four rows to keep current when a provider changes a panel
- Setup depends on 007's `listen:<channel>` job staying as it is

**Risks**:
- A provider renames a panel or a token prefix, and the printed step goes stale. Mitigation: each row cites its page, so the correction starts from the source
- `signal-cli` or `cloudflared` changes its daemon or tunnel flags, and a job fails at load. Mitigation: each binary path is pinned at install

---

### Implementation

The listener this phase reuses is 007's, read from the code:

- `installSchedule`, `enableSchedule` and `uninstallSchedule` in `runtime/lib/installer.ts` take the id `listen:<channel>`
- `buildListenLabel` in `runtime/lib/label.ts` builds the label
- `renderListenPlist` in `runtime/lib/plist-render.ts` renders the job file with `RunAtLoad` and `KeepAlive` true and a 60 second `ThrottleInterval` (`LISTEN_THROTTLE_SECONDS`)
- a first install is held disabled until `bots enable`

The two new jobs:

- `daemon:signal` runs `signal-cli daemon --http 127.0.0.1:8080` with no `-a`
- `tunnel:whatsapp` runs `cloudflared tunnel --url http://127.0.0.1:8787` or `cloudflared tunnel run <name>`, never `--token`

<!-- /ANCHOR:adr-001 -->
