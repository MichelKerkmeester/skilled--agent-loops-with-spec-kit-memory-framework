# BOT-186 — chat stop/send — run verdict

Scenario: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/chat-stop-send.md`
Runner: detached tmux + clean env (`env -i`), one run per `VARIANT`, block copied verbatim from §3 Commands.

| Variant | Verdict | Model the bot ran on |
|---|---|---|
| `stub` | **PASS** | stub executor (`STUB:event-gap=8`), no real model |
| `external` | **PASS** | `glm-5.3-flash` on llmgateway via `cli-pi` |

## Expected signals — proof

Paths abbreviated: `R` = `.skilled/skills/.state/vibe-runs/c002-002-186`.

### `stub` (log `R/stub.log`, frames `R/stub/{working,stopping,stopped}.txt`)

- **Working line ends `· Esc to stop` before the stop** — `R/stub.log:9` `found: Esc to stop`; `R/stub/working.txt:23` `⠙ pb-stop · starting… 3s · Esc to stop`.
- **After the first Esc the working row reads `pb-stop · stopping…` with no `Esc to stop`** — `R/stub.log:11` `23:   ⠼ pb-stop · stopping… 4s`; `R/stub/stopping.txt:23` same row; `R/stub.log:12` `stop key left: 0`.
- **A row reads `⊘ stopped by you`** — `R/stub/stopped.txt:22` `⊘ stopped by you`.
- **No row holds `failed: stopped-by-operator`** — `R/stub.log:18` `raw failure rows: 0` (grep over the whole of `stopped.txt`).
- **Input row reads `Message pb-stop`** — `R/stub/stopped.txt:26` `│ ❯   Message pb-stop …`.
- **Status line holds `Enter send` and `Esc leave`** — `R/stub/stopped.txt:28` `main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave`.
- **The stopped turn is still drawn once the send returns** — `R/stub.log:15,17` `found: stopped by you`, `found: Enter send`; `R/stub/stopped.txt:22` still carries the `⊘ stopped by you` row inside the same frame as the returned `Message pb-stop` input.
- **`bots status` prints `stopped-by-operator` on the `pb-stop` row** — `R/stub.log:21` `ok	local/bots-playbook	pb-stop	<checkout>	last 20261207T175347Z-07ac3e2d stopped-by-operator	delivery local-only:not-attempted	branch main	duration 0.1m`.
- **`other run alive: yes`** — `R/stub.log:22` `other run alive: yes` (the trailing `Terminated: 15` on line 23 is the block's own cleanup kill of that bg run, after the check).

### `external` (log `R/external.log`, frames `R/external/*.txt`)

- **Working line ends `· Esc to stop` before the stop** — `R/external.log:9` `found: Esc to stop`; `R/external/working.txt:23` `⠦ pb-stop · working… 3s · Esc to stop`.
- **After the first Esc the working row reads `pb-stop · stopping…` with no `Esc to stop`** — `R/external.log:11` `23:   ⠏ pb-stop · stopping… 4s`; `R/external.log:12` `stop key left: 0`.
- **A row reads `⊘ stopped by you`** — `R/external/stopped.txt:22`.
- **No row holds `failed: stopped-by-operator`** — `R/external.log:18` `raw failure rows: 0`.
- **Input row reads `Message pb-stop`** — `R/external/stopped.txt:26`.
- **Status line holds `Enter send` and `Esc leave`** — `R/external/stopped.txt:28`.
- **The stopped turn is still drawn once the send returns** — `R/external.log:15,17` `found: stopped by you`, `found: Enter send`; `R/external/stopped.txt:22`.
- **`bots status` prints `stopped-by-operator` on the `pb-stop` row** — `R/external.log:21` `ok	local/bots-playbook	pb-stop	<checkout>	last 20261207T175411Z-df623940 stopped-by-operator	delivery local-only:not-attempted	branch main	duration 0.1m`.
- **No `other run alive` line** — correct for this variant: §3 states the external variant starts no `pb-other` run and prints no such line; `R/external.log` ends at line 21 with no `other run alive:`.
- **Model the bot ran on** — `glm-5.3-flash`. Real executor session, not a stub: the run spawned a `pi` session at `~/.pi/agent/sessions/--private-var-folders-3c-zfqcqsts0kn19cgblj82gqhm0000gn-T-tmp.xB7s5pCOvy-checkout--/2026-12-07T17-54-12-153Z_cfbf3275-adcf-4af0-8f86-ab1622c9e6a6.jsonl`, whose record holds `"model":"glm-5.3-flash"`, timestamp matching run id `20261207T175411Z-df623940`. The bot's own config (`R/block.sh:17`) pins `runtime: {kind: cli-pi, model: glm-5.3-flash}`.

## Observations (do not change the verdict)

- **Second Esc was inert.** Both logs show exactly one `⊘ stopped by you` turn, the header counts `2 messages` (`R/*/stopped.txt:2` — the sent line plus the one reply, no second turn), `bots status` lists one run, and the input was not left (`Esc leave` still on the status line with `Message pb-stop` in the field). A second Esc neither added a run nor left the input.
- **The footer key-hint line still reads `Esc stop` while stopping** (`R/*/stopping.txt:28,30`). That is the global keybar, not the working row the contract names: the working row is `⠼/⠏ pb-stop · stopping… 4s` and `stop key left: 0` proves no `Esc to stop` text anywhere in the frame. Read as an observation about the keybar, not a contract miss.
- **`✗ pb-stop failed +1` in the Activity counter footer** (`R/*/stopped.txt:30`) is Failure Triage item 4: the Activity read files an operator stop as failed, a known runtime finding that the scenario explicitly says does not fail it. The contract's own surface — the turn row and the run record — both say `stopped by you` / `stopped-by-operator`.
- **`external` stop landed well before the model could finish**: the model was asked for 1..2000 in words and stopped at `3s`/`4s` with no full reply in the transcript, so Triage item 2 does not apply.

## Bottom line

| Variant | Verdict |
|---|---|
| `stub` | **PASS** |
| `external` | **PASS** |
