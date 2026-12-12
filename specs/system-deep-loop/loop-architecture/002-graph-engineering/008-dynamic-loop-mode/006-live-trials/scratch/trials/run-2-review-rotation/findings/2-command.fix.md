# Command Review Fix Outcomes (Run 2)

P0: None reported.

## P1: Runner error exits close the loop with no stop

Confirmed and fixed. `loop.cjs next` and `loop.cjs status` exit 1 with `{"ok":false,"errors":["loop-state.jsonl is bound to a different packet or worktree"]}`, an object with no `stop` field. The workflow only branched on `next.stop`, so an error line fell to `if_other`, entered `phase_close`, failed again at `status`, and `step_report` reported an undefined stop. `record` had no nonzero-exit rule either.

Fix in `.skilled/commands/deep/assets/deep-loop.yaml`:

- `step_get_next` now has `on_exit_0`, `on_exit_1` and `on_exit_2`. Exit 1 prints the errors array and stops as BLOCKED instead of treating the error line as a stop value.
- `step_status` now has `on_exit_0`, `on_exit_1` and `on_exit_2`. Exit 1 reports BLOCKED with the runner's refusal and never prints a stop value the runner did not print.
- `step_dispatch_ready` now has `on_fail`: a nonzero `record` stops as BLOCKED, because re-calling `next` would re-dispatch the same unfinished item.

Regression test: `deep-loop workflow stops on runner error exits instead of reporting an undefined stop`.

## P1: Record command double-quotes free-text values

Confirmed and fixed. Reproduced with the declared verify cell `test "$(git status --porcelain)" = ""`: the old double-quoted template let the shell expand `$()` and end the argument at embedded quotes, so `record` exited 2 with a usage error and wrote no row. The same command with single quotes stored the exact command, and the standard shell escape `'\''` preserved a verify cell containing single quotes.

Fix in `.skilled/commands/deep/assets/deep-loop.yaml`:

- `record_command` now wraps `{item.verify}` in single quotes.
- `area_argument` and `repair_arguments` now single-quote `{item.area}`, `{old_verify}`, `{repair_reason}` and `{new_verify}`.
- New `quoting_rule` requires single quotes for every free-text value, names the `'\''` escape for embedded single quotes, and forbids double quotes because the shell expands `$`, backticks and variables.

Regression test: `deep-loop workflow records findings and shell-quotes free-text arguments` now asserts single-quoted placeholders and the `'\''` rule.

## P2

Left untouched as instructed.

## Verification

- `node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/`: 47 passed, 0 failed, exit 0. Baseline was 46 tests; one workflow-error test was added and the quoting test was updated.
- Workflow YAML parsed with PyYAML; the parsed `quoting_rule` contains the exact four-character sequence `'\''`.
- No commit was made and `validate.sh` was not run.
