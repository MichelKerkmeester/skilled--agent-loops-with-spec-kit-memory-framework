# BOT-187 -- chat send progress line: run verdicts

Scenario: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/chat-send-progress.md` (v1.0.0.0)
Run: two detached tmux runs of the scenario's first bash block, `VARIANT=stub` then `VARIANT=external`,
each in `env -i` with a clean environment. Raw output kept as `stub.log`, `external.log`, `stub/`,
`external/`.

| Variant | Executor | Model | Verdict |
|---|---|---|---|
| stub | shipped stub executor (`cli-claude-code` runtime + `STUB:event-gap=4`) | n/a | **PASS** |
| external | real `cli-pi` bot | `glm-5.3-flash` on provider `llmgateway` | **PASS** |

## Stub variant -- PASS

Expected signals, each with its proof:

- **Every working row read matches `pb-step · <step>… <n>s · Esc to stop`** -- `stub/steps.txt` holds 7 rows, all in that shape, e.g. `pb-step · starting… 2s · Esc to stop`; the block's `found: Esc to stop` line confirms the row was located by its stop key.
- **The seconds never go down** -- `working 0, starting 2, starting 4, writing 6, writing 8, finishing 10, finishing 12` (independent `sed` extraction over `stub/steps.txt`).
- **The working line names the bot** -- every row starts `pb-step · `, and the pane's chat header reads `pb-step · hello steps · 2 messages` (`stub/final.txt:2`).
- **Steps include `starting`, `writing` and `finishing`, in that order** -- block printed `steps seen: working,starting,writing,finishing,`; the scenario allows the optional first `working`.
- **The step follows the run's event types, never its output text** -- the rows carry only step words and seconds; no row shows text the run wrote.
- **A row holds the reply** -- block printed `22:   ● Looked at the task.`; confirmed at `stub/final.txt:22` (`22|   ● Looked at the task.`, attributed `pb-step · now`).
- **`progress rows: 0` / no progress line reaches a notice or the transcript** -- block printed `progress rows: 0`; independently `grep -c -F '· pb-step ·' stub/final.txt` = `0`, and no row in `stub/final.txt` matches `· <bot> · <step>… <n>s` (`none`).

## External variant -- PASS

Model the bot ran on, as the run record shows it: the pi session record for this world
(`$HOME/.pi/agent/sessions/--private-var-folders-3c-zfqcqsts0kn19cgblj82gqhm0000gn-T-tmp.0nMTquwNHM-checkout--/2026-12-07T17-54-03-934Z_19567a54-....jsonl`) carries
`"provider":"llmgateway"` and `"model":"glm-5.3-flash"` / `"modelId":"glm-5.3-flash"`, and its
assistant message text is `step answer` -- the reply that landed in the chat. The world name
`tmp.0nMTquwNHM` matches the block's `world:` line in `external.log`, so the record is this run's.

Expected signals, each with its proof:

- **Every working row read matches `pb-step · <step>… <n>s · Esc to stop`** -- `external/steps.txt` holds 2 rows: `pb-step · working… 0s · Esc to stop`, `pb-step · working… 2s · Esc to stop`.
- **The seconds never go down** -- `working 0, working 2`.
- **The working line names the bot** -- both rows start `pb-step · `.
- **Every step read is `working` (plain-text log)** -- block printed `steps seen: working,`.
- **The step follows the run's event types, never its output text** -- no row shows run output; the rows are step words and seconds only.
- **A row holds the reply** -- block printed `22:   ● step answer`; confirmed at `external/final.txt:22` (`22|   ● step answer`, attributed `pb-step · now`).
- **`progress rows: 0` / no progress line reaches a notice or the transcript** -- block printed `progress rows: 0`; independently `grep -c -F '· pb-step ·' external/final.txt` = `0`, and no row matches `· <bot> · <step>… <n>s` (`none`).

## Notes

- Stub run: 7 reads over 12 s, world `tmp.OelGkW38n4`; no pi session was created for that world, so the stub executor answered.
- External run: 2 reads over 2 s before the reply landed; a real `pi` session ran in that world's checkout (session `19567a54-f073-4295-846d-9c4f9a484a62`, created `2026-12-07T17:54:03.934Z`, `cwd` = that world's `checkout`).
- Both worlds were removed by the block's cleanup line; worlds named above are the names the logs printed.
- The saved `steps.txt` / `final.txt` were copied before the cleanup removed each world, so both variants' evidence survived.
