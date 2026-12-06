---
title: "WhatsApp channel setup"
description: "The steps only the operator can do for a WhatsApp channel, what bots channel setup whatsapp does, its vault names and how remove undoes it."
trigger_phrases:
  - "whatsapp channel setup"
  - "bots channel setup whatsapp"
  - "whatsapp webhook tunnel"
importance_tier: "normal"
contextType: "reference"
version: 1.0.0.0
---

# WhatsApp channel setup

This is the sheet `bots channel setup whatsapp` prints, and it lists the steps only the operator can do. Setup does the rest after a typed yes.

## Manual steps

1. Create a Meta developer account, a business portfolio and an app with the WhatsApp product, see `https://developers.facebook.com/docs/whatsapp/cloud-api/get-started`
2. Copy the access token, the app secret and the phone number id. Setup asks for each with echo off.
3. For a named tunnel run cloudflared tunnel login, cloudflared tunnel create skilled-bots and cloudflared tunnel route dns skilled-bots <hostname>, add an ingress rule that sends <hostname> to `http://127.0.0.1:8787` in ~/.cloudflared/config.yml, then pass --hostname <hostname>. See `https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/do-more-with-tunnels/local-management/create-local-tunnel/`
4. In the WhatsApp Configuration panel enter the callback URL and the verify token setup prints, then subscribe the messages field. See `https://developers.facebook.com/docs/whatsapp/cloud-api/guides/set-up-webhooks`
5. When setup prints a link code, send the code to the business number from WhatsApp.

## What setup does

- Installs cloudflared with brew after a typed yes. With no brew it prints `https://formulae.brew.sh/formula/cloudflared` and stops as manual.
- Generates 32 random bytes as hex, stores them as the verify token and shows that value once on the terminal, because the Meta panel needs it.
- Prompts the access token, the app secret and the phone number id, each with echo off, and stores each in the vault.
- Installs the `listen:whatsapp` and `tunnel:whatsapp` jobs and prints the callback URL.
- Tests the handshake on loopback and again through the tunnel, so a failure names the secret or the address to fix.
- The named tunnel is the recommended kind. `--tunnel quick` and `--tunnel own` are allowed and each prints a warning line first, because a quick tunnel's hostname changes on every start.

## Vault names

- `whatsapp` holds the access token for the app.
- `whatsapp-app-secret` holds the app secret.
- `whatsapp-verify-token` holds the generated verify token that you enter in the WhatsApp Configuration panel.
- `whatsapp-phone-number-id` holds the phone number id.
- A different base name comes from `--secret <name>`.

## Remove

- `bots channel setup whatsapp --remove` uninstalls the `listen:whatsapp` and `tunnel:whatsapp` jobs, unlinks the chat and forgets only the secrets setup stored, after one typed yes. A cloudflared that setup installed goes only after its own typed yes, and one that was there before setup is never removed.
- It cannot undo the Meta app, the business portfolio or the phone number. That line is printed as a manual step, because those live in your Meta account.
