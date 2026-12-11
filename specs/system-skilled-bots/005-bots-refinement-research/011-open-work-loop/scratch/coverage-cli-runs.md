# Coverage scenario runs: CLI and routes

Run by the orchestrator on 2026-12-11 in throwaway checkouts under the session scratchpad, each with its own `SKILLED_BOTS_STATE_ROOT` and `env -u AI_SESSION_CHILD`. Paths are shown as `<tmp>`.

| # | Behavior | Command | Output | Exit | Verdict |
|---|----------|---------|--------|------|---------|
| 1 | Unresolved runner names a fix that works | `bots schedule install drain --repo <tmp>/bare` (no `.skilled` there) | `bots: runner-unresolved: <tmp>/bare/.skilled/bin/bots.cjs is missing; install Skilled in that checkout or link its .skilled folder, then run this again` | 4 | PASS |
| 2 | Linked worktree refusal prints its sentence | `bots run alpha --repo <tmp>/repo --skilled-tree <linked worktree 671>` with `isolation: worktree` | `bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json` | 4 | PASS |
| 3 | Missing BOT.md is definition-missing | `bots schedule preview nosuchbot --repo <tmp>/repo` | `bots: read failed: nosuchbot BOT.md: definition-missing` | 4 | PASS |
| 4 | Declined setup step prints no "nothing changed" | `printf 'no\n' \| script -q /dev/null bots setup --repo <tmp>/fresh` | `Type yes to run them: bots: setup-waiting: config: setup-waiting`; no `bots/` folder written | 5 | PASS |
| 7 | /bots:run stop with nothing running | `bots stop alpha --repo <tmp>/repo`; route rule in `bots-run-auto.yaml` | `bots: no-live-run: alpha has no run in flight`; the route maps that exit 4 to STATUS=OK ("A stop that exits 4 because no run is in flight also ends with STATUS=OK") | 4 | PASS |
| 8 | --skilled-tree passthrough | `bots drain --repo <tmp>/repo --skilled-tree <primary checkout>`; route text in `bots-run-auto.yaml` and `bots-schedule-auto.yaml` | Empty drain, no output; the run route's drain and run steps and the schedule install step carry `[--skilled-tree "{skilled_tree}"]` | 0 | PASS |
