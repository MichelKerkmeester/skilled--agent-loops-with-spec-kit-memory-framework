# Vibe 3.2.1 capture notes

Captured 2026-12-05 against `vibe 3.2.1` (`~/.local/bin/vibe`, uv tool `mistral-vibe`, installed 12:27 by a process outside this work).
Each run used a fresh scratch cwd outside the checkout, a fresh `VIBE_HOME` holding `.vibe/config.toml` and the rendered hooks, `AI_SESSION_CHILD=1`, `--model deepseek-flash`, `--output-dir` and `</dev/null`.
The `export-*.json` files beside this note are the saved records.

| Run | Probe | Observed |
|---|---|---|
| first-turn | print mode, no tools | exit 0, `outcome` `finished`, `vibe_version` `3.2.1`, `schema_version` 1, `active_model` `deepseek-flash`, row `thinking` `max`, top-level key set unchanged from 3.1.2 |
| add-dir-write | `--add-dir "$RUN_DIR/target"`, `write_file` | exit 0, `finished`, `target/proof.txt` written, `config.tools` `write_file` and `edit` permission `always`, journal tool name `file_system.write_file` |
| bash-denied-default | `bash` with no approval flag | stdout `Tool call denied: file_system.bash (needs approval, which a headless run cannot give)`, exit 0, `finished`, file not created |
| auto-approve-bash | `--auto-approve`, `bash` | exit 0, `finished`, file created, `config.tools` `{}` |
| thinking-low | `--thinking low` | exit 0, `finished`, export row `thinking` `low` (the flag overrides the row) |
| enabled-tools-read-only | `--auto-approve --enabled-tools read_file --enabled-tools grep` | stderr `` `grep` in `enabled_tools` matches no tool (the agent searches through `bash`) ``, writes and shell denied by approval policy, `read_file` worked, exit 0, `finished` |
| add-dir-repo-from-outside | `--add-dir "$REPO"` from a cwd outside git | every guard fails with `Cannot find module '/.vibe/plugins/...'`, tool calls skipped, exit 0, `finished` |
| add-dir-repo-from-inside | `--add-dir "$REPO"` from a scratch folder inside the checkout | write into the checkout landed, exit 0, `finished`, stderr lists `Duplicate hook name` for each of the 18 rendered hooks and `repo-guards: No supported plugin manifest was found` (record not saved; its scratch folder was removed) |
| env-guard | read of a dotenv file in the scratch cwd | the journal holds `is a dotenv file and its values must not reach the model`, the placeholder value is absent from the journal, exit 0, `finished` |

Help diff against the 3.1.2 capture (`001-deep-research/research/evidence/vibe-help.txt`): `--agent` text changed, `--approval-policy <NAME>` added, `--model` text changed, `--thinking <LEVEL>` added. Nothing else.
Config key diff in `export.json`: 13 keys added, 7 removed. `default_approval_policy` is `accept-edits`, `enable_auto_update` and `enable_update_checks` are `true`.
The `VIBE_SESSION=1` shell variable is still set in `vibe/core/utils/shell.py`.
The session reader at `.skilled/hooks/shared/session-readers/vibe.mjs` loads 3.2.1 journals and returns the reply and tool calls.
The tool names listed by `vibe config schema`: `ask_user_question`, `bash`, `edit`, `grep`, `read_file`, `skill`, `task`, `todo`, `web_fetch`, `web_search`, `write_file` and the shell and git variants.
