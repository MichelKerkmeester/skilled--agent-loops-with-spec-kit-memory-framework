---
title: "Signal channel setup"
description: "The steps only the operator can do for a Signal channel, what bots channel setup signal does, its vault names and how remove undoes it."
trigger_phrases:
  - "signal channel setup"
  - "bots channel setup signal"
  - "signal-cli link"
importance_tier: "normal"
contextType: "reference"
version: 1.0.0.0
---

# Signal channel setup

This is the sheet `bots channel setup signal` prints, and it lists the steps only the operator can do. Setup does the rest after a typed yes.

## Manual steps

1. Have a phone with Signal on the number the bot will use. Registering a new number stays manual, see `https://github.com/AsamK/signal-cli/blob/master/man/signal-cli.1.adoc`
2. When setup runs signal-cli link -n skilled-bots, scan the QR code it prints with Signal on that phone under Settings, Linked devices.
3. Enter the account's number in E.164 form, such as +15551234567, when setup asks.
4. When setup prints a link code, send the code to that number from your own Signal.

## What setup does

- Installs signal-cli with brew after a typed yes. With no brew it prints `https://formulae.brew.sh/formula/signal-cli` and stops as manual.
- Runs signal-cli link -n skilled-bots on the terminal and waits while you scan the QR code.
- Prompts the account number with echo off and stores it in the vault.
- Installs the `daemon:signal` job, which runs signal-cli daemon --http 127.0.0.1:8080 with no account flag.
- Installs the `listen:signal` job, probes the daemon and prints the link code.

## Vault names

- `signal` holds the account number in E.164 form.
- A different base name comes from `--secret <name>`.

## Remove

- `bots channel setup signal --remove` uninstalls the `daemon:signal` and `listen:signal` jobs, unlinks the chat and forgets only the secrets setup stored, after one typed yes. A signal-cli that setup installed goes only after its own typed yes, and one that was there before setup is never removed.
- It cannot undo the linked device on your phone. That line is printed as a manual step, because the device stays linked under Settings, Linked devices until you remove it there.
- Registering or releasing the number stays manual, so the number keeps its own owner either way.
