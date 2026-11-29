# Example runs

Every block outside MESSAGING CLIENTS ran in its own throwaway world from `mktemp -d`, with its own checkout, home and state root. Every bots command ran with `AI_SESSION_CHILD`, `SKILLED_BOT_RUN_ID` and `MISTRAL_API_KEY` unset, secrets used `--store file`, and the executor was the shipped stub first on `PATH` with `runtime: {kind: cli-codex}`. The only additions to a guide command were `--repo`, `--skilled-tree`, `--store file`, a `STUB:` line and a real id in place of a placeholder. The four provider blocks in MESSAGING CLIENTS need a provider account and were not run.

| Block | Section | State | Exit | Transcript | First line printed, or the reason it was not run | Run note |
|-------|---------|-------|------|------------|--------------------------------------------------|----------|
| I-01 | PREREQUISITES | ran | 0 0 | transcripts/install-prereqs.txt | `v26.13.0` | ran in a fresh clone with its own CLI, no flag added |
| I-02 | INSTALLATION | ran | 0 0 | transcripts/install-npm.txt | `npm warn deprecated prebuild-install@7.1.3: No longer maintained. Please contact the author of the relevant native addon; alternatives are available.` | ran in a fresh clone with its own CLI, no flag added |
| I-03 | INSTALLATION | ran | 0 0 | transcripts/install-help.txt | `(nothing printed)` | ran in a fresh clone with its own CLI, no flag added |
| I-04 | INSTALLATION | ran | 0 0 | transcripts/install-bot.txt | `(nothing printed)` | ran in a fresh clone with its own CLI, no flag added |
| I-05 | INSTALLATION | ran | 0 | transcripts/install-check.txt | `PASS: config: bots/config.json reads cleanly` | ran in a fresh clone with its own CLI, no flag added, three template lines edited by hand before the check |
| I-06 | INSTALLATION | ran | 0 | transcripts/install-run.txt | `[executor-audit] child stdout 10 bytes, not echoed` | ran in a fresh clone with its own CLI, no flag added |
| I-07 | INSTALLATION | ran | 0 0 | transcripts/install-ui-build.txt | `   Compiling proc-macro2 v1.0.107` | ran in a fresh clone with its own CLI, no flag added |
| I-08 | VERIFICATION | ran | 0 0 0 | transcripts/install-verify.txt | `index built 2026-11-29T18:25:06.375Z (/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.jzMnZO5QUp/xdg/system-skilled-bots/index/status.sqlite)` | ran in a fresh clone with its own CLI, no flag added |
| I-09 | CONFIGURATION | ran | 0 | transcripts/install-config.txt | `PASS: config: bots/config.json reads cleanly` | ran in a fresh clone with its own CLI, no flag added, bots/config.json written as the guide shows |
| I-10 | UPGRADE | ran | 0 | transcripts/install-upgrade.txt | ``    Finished `release` profile [optimized] target(s) in 0.04s`` | ran in a fresh clone with its own CLI, no flag added |
| I-11 | UNINSTALLATION | ran | 0 0 0 | transcripts/install-uninstall.txt | `  delete	0	com.skilled.bots.example_2fbots-guide.digest.0` | ran in a fresh clone with its own CLI, no flag added |
| U-01 | QUICK START | ran | 0 | transcripts/user-u01.txt | `(nothing printed)` | - |
| U-02 | QUICK START | ran | 0 | transcripts/user-u02.txt | `PASS: config: bots/config.json reads cleanly` | - |
| U-03 | QUICK START | ran | 0 | transcripts/user-u03.txt | `[executor-audit] child stdout 10 bytes, not echoed` | --repo and --skilled-tree added |
| U-04 | QUICK START | ran | 0 | transcripts/user-u04.txt | `index built 2026-11-29T18:23:29.712Z (/private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.VfxOkk4u2j/state/index/status.sqlite)` | --repo and --skilled-tree added |
| U-05 | WRITE A BOT | ran | 0 | transcripts/user-u05.txt | `PASS: config: bots/config.json reads cleanly` | - |
| U-06 | WRITE A BOT | ran | 1 | transcripts/user-u06.txt | `PASS: config: bots/config.json reads cleanly` | - |
| U-07 | RUN AND ANSWER | ran | 5 | transcripts/user-u07.txt | `[executor-audit] child stdout 64 bytes, not echoed` | STUB:park-edit line added, --repo and --skilled-tree added |
| U-08 | RUN AND ANSWER | ran | 0 | transcripts/user-u08.txt | `open	20261129T182708Z-7f88aa46	digest	other	bot	-	created 2026-11-29T18:27:08.376Z	expires 2026-12-06T18:27:08.376Z` | --repo and --skilled-tree added |
| U-09 | RUN AND ANSWER | ran | 0 | transcripts/user-u09.txt | `bots: item 20261129T182708Z-7f88aa46 answered; resume request rq-a19cde7a8ac15d74635c3435d8535440 enqueued` | --repo and --skilled-tree added, real item id in place of <item-id> |
| U-10 | RUN AND ANSWER | ran | 0 | transcripts/user-u10.txt | `[executor-audit] child stdout 38 bytes, not echoed` | --repo and --skilled-tree added |
| U-11 | RUN AND ANSWER | ran | 0 | transcripts/user-u11.txt | `bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny` | --repo and --skilled-tree added, real item id in place of <item-id> |
| U-12 | RUN AND ANSWER | ran | 0 | transcripts/user-u12.txt | `· digest · working…` | --repo and --skilled-tree added |
| U-13 | RUN AND ANSWER | ran | 0 | transcripts/user-u13.txt | `2026-11-29T18:27:13Z michelkerkmeester → digest: What changed today?` | --repo and --skilled-tree added |
| U-14 | SCHEDULE AND STOP | ran | 0 | transcripts/user-u14.txt | `  render	0` | --repo and --skilled-tree added |
| U-15 | SCHEDULE AND STOP | ran | 0 | transcripts/user-u15.txt | `  enable	0	com.skilled.bots.local_2fbots-guide.digest.0` | --repo and --skilled-tree added |
| U-16 | SCHEDULE AND STOP | ran | 0 0 | transcripts/user-u16.txt | `bots: digest paused` | --repo and --skilled-tree added |
| U-17 | SCHEDULE AND STOP | ran | 0 | transcripts/user-u17.txt | `  bootout	0	com.skilled.bots.local_2fbots-guide.digest.0` | --repo and --skilled-tree added |
| U-18 | THE TERMINAL APP | ran | 4 | transcripts/screen-refusal.txt | `bots: ui-not-built: no bots-ui binary at /private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.KkvQcv8XQ8/clone/.skilled/crates/bots-tui/target/release/bots-ui. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` | --repo and --skilled-tree added |
| U-19 | THE TERMINAL APP | ran | 0 | transcripts/screen-ascii.txt | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s`` | crate pty test stands in for the screen |
| U-20 | MESSAGING CLIENTS | ran | 0 0 0 | transcripts/channel-roster.txt | `(nothing printed)` | --repo and --skilled-tree added |
| U-21 | MESSAGING CLIENTS | ran | 0 0 0 0 | transcripts/channel-link.txt | `bots: signal link code 132796, valid for 5 minutes` | --repo and --skilled-tree added, --store file added |
| U-22 | MESSAGING CLIENTS | not-run | - | - | needs a provider account | - |
| U-23 | MESSAGING CLIENTS | not-run | - | - | needs a provider account | - |
| U-24 | MESSAGING CLIENTS | not-run | - | - | needs a provider account | - |
| U-25 | MESSAGING CLIENTS | not-run | - | - | needs a provider account | - |
| U-26 | MESSAGING CLIENTS | ran | 0 | transcripts/channel-terminal.txt | `Skilled bot reviewer` | --repo and --skilled-tree added |
| U-27 | MESSAGING CLIENTS | ran | 1 0 0 | transcripts/channel-failed-send.txt | `bots: channel signal: send-167f878caa77491adc27ca2a97a2721d is unknown: the send may have landed, so it is not retried` | --repo and --skilled-tree added, --store file added, links file written by hand, stand-in signal daemon started |
| U-28 | LOOPS AND WORKFLOWS | ran | 0 0 0 0 | transcripts/recipe-1.txt | `PASS: config: bots/config.json reads cleanly` | computed slot in place of 0 2 * * *, --repo and --skilled-tree added |
| U-29 | LOOPS AND WORKFLOWS | ran | 0 4 0 | transcripts/recipe-1.txt | `[executor-audit] child stdout 10 bytes, not echoed` | report file made by hand, --repo and --skilled-tree added |
| U-30 | LOOPS AND WORKFLOWS | ran | 0 0 0 0 | transcripts/recipe-2.txt | `[executor-audit] child stdout 10 bytes, not echoed` | --repo and --skilled-tree added |
| U-31 | LOOPS AND WORKFLOWS | ran | 0 0 0 | transcripts/recipe-2-git.txt | `[executor-audit] child stdout 10 bytes, not echoed` | --repo and --skilled-tree added |
| U-32 | LOOPS AND WORKFLOWS | ran | 5 0 0 0 | transcripts/recipe-3.txt | `[executor-audit] child stdout 64 bytes, not echoed` | STUB:park-edit line added, --repo and --skilled-tree added, real item id in place of <item-id> |
| U-33 | LOOPS AND WORKFLOWS | ran | 0 0 0 0 0 0 | transcripts/recipe-4.txt | `· writer · working…` | three-line stand-in executor, --repo and --skilled-tree added, real item id in place of <item-id> |
| U-34 | LOOPS AND WORKFLOWS | ran | 4 0 | transcripts/recipe-5.txt | `bots: writer refused before dispatch (precheck-failed): exit 1` | notes file made by hand, --repo and --skilled-tree added |
| U-35 | LOOPS AND WORKFLOWS | ran | 2 | transcripts/recipe-5-refused.txt | `bots: child-write-refused` | --repo and --skilled-tree added |
| U-36 | MEMORY, SKILLS AND SECRETS | ran | 0 0 | transcripts/user-u36.txt | `bots: entry 1 in /private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.HYyEg3dca5/state/memory/shared.md (1 of 60 entries, 99 of 3600 bytes)` | --repo and --skilled-tree added |
| U-37 | MEMORY, SKILLS AND SECRETS | ran | 0 0 | transcripts/user-u37.txt | `bots: secret demo stored (file)` | --repo and --skilled-tree added |
| U-38 | MEMORY, SKILLS AND SECRETS | ran | 0 0 | transcripts/user-u38.txt | `bots: proposal for skill digest written at proposals/20261129T183005Z-c30635bf` | --repo and --skilled-tree added, real run id in place of <run-id> and <item-id> |

## Other evidence

| Claim | Evidence | Result |
|-------|----------|--------|
| The 80-column frame in THE TERMINAL APP section matches the mockup fixture | `transcripts/screen-cargo-test.txt` | `activity::activity_rows_match_the_frame` in `tests/panes/activity.rs` compares the drawn body against the `mockups.md` frame at 80x24 and 120x40. `     Running tests/panes.rs (.skilled/crates/bots-tui/target/debug/deps/panes-f0429eac747875a7)` and `test result: ok. 51 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.06s`, then `exit=0`. |
| Every launchd job the runs installed was removed | `transcripts/user-u14.txt`, `transcripts/user-u17.txt`, `transcripts/recipe-1.txt` | V-008 prints `clean` over the installed labels. `launchctl list` and `~/Library/LaunchAgents` hold only `com.skilled.deem-update` and `com.skilled.orphan-sweep`, and no `~/stub-receipts` folder exists. One print-disabled entry remains, `com.skilled.bots.local_2fbots-guide.digest.0 => enabled`, with no job behind it, since clearing it needs root |
