# Iteration 3: security

## Dispatcher

- Run 3 of 10, session 2026-12-11T05:00:06Z, generation 1, lineageMode new.
- Dimension: security. Focus: how `loop.cjs` resolves and writes `--packet` paths, how `loop.md` verify cells reach a shell, the `deep-loop.yaml` quoting rules, the child-loop verify pattern and the four runtime mirrors.
- Iteration number derived from the state log (two prior iteration records) and matches the dispatch.

## Files Reviewed

- `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` (lines 1-160 parsing, 160-330 table and repeat parsing, 333-365 `checkPacket`, 400-460 `parseRunnerArgs`, 464-510 `resolveBinding` and `readState`, 715-745 `validateRecordOptions`, 748-820 `runRunner`)
- `.skilled/commands/deep/assets/deep-loop.yaml` (whole file, 75 lines)
- `.skilled/commands/deep/loop.md` (mode and spec-folder lines)
- `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` (lines 26-30, 90-98, 114)
- `.skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md` (scope of the guard)
- Empirical probes against throwaway packets in the session scratchpad (symlinked state file, symlinked packet directory, substituted verify command).

## Findings - New

### P0 Findings

None.

### P1 Findings

None. One candidate (R3-P2-001) was weighed at P1 and downgraded at the referee step; the adjudication is recorded under that finding.

### P2 Findings

1. **R3-P2-001 `record --status verified` accepts any `--verify-cmd`, so an item closes on a command other than its declared verify** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:739 -- `validateRecordOptions` checks only that `--verify-cmd` is present and `--exit` is 0 (loop.cjs:739-740). It never compares the command with the item's declared `verify` (parsed at loop.cjs:291 and handed out by `next` at loop.cjs:708), and the runner never reads `repair.new_cmd` back (written once at loop.cjs:795, no reader), so it cannot compare against a repaired command either. Probe: a list packet whose only item declares `test -f x | cat` accepted `record --item a --status verified --verify-cmd 'true' --exit 0` with exit 0, and `status` then printed `"stop":"done","reason":"every item is verified"`. loop-contract.md:30 says the verify cell is the command "the AI runs exactly as written", and deep-loop.yaml:60 says to record verified "only after the current verify command exits 0", so the evidence gate that names the mode rests entirely on the AI recording the command it ran. The substituted command does stay visible in the row (`verify.cmd`), which is what keeps this auditable.
   Finding class: integrity gap in the evidence gate (self-attested verification).
   Scope proof: the only verified-status guard in the runner is loop.cjs:739-740; no other code path reads `verify.cmd` or `repair.new_cmd`.
   Affected surface hints: loop.cjs `validateRecordOptions` and the state reader (track the current verify per item from loop.md plus the latest repaired row), loop-contract.md:98, verified-record-guard.md playbook scenario.
   Case: an executor whose declared verify still fails records `--status verified --verify-cmd 'true' --exit 0`; the runner accepts it and `status` reports done.

   ```json
   {"type":"integrity_gap","claim":"The runner accepts a verified row whose --verify-cmd differs from the item's declared or repaired verify, so an item can close without its verify having passed.","evidenceRefs":[".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:739",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:708",".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:795",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:30",".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:98"],"counterevidenceSought":"Searched loop.cjs for any reader of verify.cmd, new_cmd or item.verify during record; read loop-contract.md:98 and the verified-record-guard playbook for a promise that the command must match.","alternativeExplanation":"By design the runner is a ledger that never executes commands (deep-loop.yaml:48), and the repaired status needs a command that differs from loop.md, so strict equality with the loop.md cell would break repairs; the contract's guard (loop-contract.md:98) promises only presence and exit 0.","finalSeverity":"P2","confidence":0.8,"downgradeTrigger":"Raised to P1 if the contract or the workflow is amended to promise that record refuses a verify command other than the current declared or repaired one, and the runner still does not check it."}
   ```

   Referee note: kept at P2 under review-core.md section 2 Reach Calibration; the guard claims only the presence-and-exit class it checks, and no stated contract line promises a command match.

2. **The approved `loop.md` and `goal.md` are not pinned: every runner call re-reads them, so a mutating executor can rewrite a verify cell or the cap mid-loop** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:752 -- `runRunner` calls `checkPacket` on every `next`, `record` and `status` (loop.cjs:752), which re-reads both files (loop.cjs:350-357). The confirm gate approves "the complete loop.md" once (deep-loop.yaml:17-24), and nothing records a hash or snapshot of what was approved. Mutating executors work in the same repository and may touch any file, including the packet. A later `next` then hands out the rewritten verify (loop.cjs:708), and a raised cap in goal.md changes the stop decision, with no row in `loop-state.jsonl` showing the change.
   Finding class: trust-boundary gap between approval and execution.
   Scope proof: `checkPacket` is the only reader of goal.md and loop.md and runs per call; the state rows carry no contract digest (row fields at loop.cjs:775-797).
   Affected surface hints: loop.cjs `runRunner` and state row shape (store a contract hash on the first row and refuse on mismatch, or report it), deep-loop.yaml `gate_confirm`, loop-contract.md state-row table.
   Case: in a confirm run, a mutating executor edits its own row's verify cell in loop.md to `true` before verification; the next call returns the weakened verify and the approved one is never run.

3. **`record` follows a symlinked `loop-state.jsonl` and appends outside the packet** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:813 -- `readState` builds the state path with `path.join(path.resolve(packetDir), 'loop-state.jsonl')` (loop.cjs:487) and `runRunner` appends with `fs.appendFileSync` (loop.cjs:813-814) after `ensureTrailingNewline` (also appending). Neither checks `lstat` or the realpath of the state file. Probe: with `pkt/loop-state.jsonl -> ../outside/victim.txt` (empty target), `record` exited 0 and the JSON row landed in `outside/victim.txt`. The binding check (loop.cjs:507) refuses only non-empty files whose rows name another packet, so an empty or newly created target passes. Impact is bounded: anyone able to plant the symlink can also write loop.md verify cells, and git can carry such a symlink in a cloned packet.
   Finding class: write-outside-boundary hardening.
   Scope proof: the only state writes are loop.cjs:504 (none, read), loop.cjs:520-522 and loop.cjs:813-814; all use the joined, non-realpath path.
   Affected surface hints: loop.cjs `readState`, `ensureTrailingNewline`, `runRunner` append (refuse a state file that is a symlink or whose realpath leaves the packet).
   Case: a packet whose `loop-state.jsonl` is a symlink to a file outside the packet; one `record` call appends a JSON line to that outside file.

4. **Outside git the binding uses the unresolved path while inside git it uses the realpath, so the same packet reached two ways is refused** -- .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:478 -- In the git branch `packet_path` is computed from `fs.realpathSync(resolvedDir)` (loop.cjs:472); in the fallback branch both `packet_path` and `worktree` are the plain `path.resolve` result (loop.cjs:478-481). Probe: a non-git packet recorded through a symlinked directory `linkpkt -> real` stored `packet_path: .../linkpkt`; `status --packet real` then refused with `loop-state.jsonl is bound to a different packet or worktree` (exit 1). The refusal fails closed, so this is an availability and consistency gap, not a bypass.
   Finding class: path canonicalisation inconsistency.
   Scope proof: `resolveBinding` (loop.cjs:464-484) is the only producer of binding values; the two branches differ only in the realpath call.
   Affected surface hints: loop.cjs `resolveBinding` fallback branch.
   Case: a packet outside any git repository, first recorded via a symlinked path, then read via its real path; the runner refuses its own state.

5. **`{spec_folder}` is interpolated unquoted into all four runner commands, and the quoting rule does not cover it** -- .skilled/commands/deep/assets/deep-loop.yaml:53 -- The check, next, record and status commands put `--packet {spec_folder}` bare (deep-loop.yaml:13, 35, 53, 69). The value comes from the operator's `--spec-folder=PATH` (.skilled/commands/deep/loop.md:3). The `quoting_rule` (deep-loop.yaml:54) names only the verify command, area and repair values as free text to single-quote. A path with a space splits into two arguments (usage error, exit 2), and a path holding `$(...)` or backticks is expanded by the shell before `loop.cjs` sees it. The item id is safe because `ID_PATTERN` restricts it (loop.cjs:11, 260), and the status token is a fixed word. The `--note` omission was already filed as R2-P2-001 and is not repeated here.
   Finding class: shell-quoting gap in a command template.
   Scope proof: these four lines are the only places `{spec_folder}` reaches a shell in the workflow.
   Affected surface hints: deep-loop.yaml command templates and `quoting_rule`; mirrors inherit through the command doc pointers.
   Case: `/deep:loop ... --spec-folder='specs/my packet'` makes `loop.cjs check --packet specs/my packet` exit 2 with a usage error instead of checking the packet.

## Traceability Checks

- `spec_code` (partial): the runner's record guard matches loop-contract.md:98 as written, but loop-contract.md:30 ("runs exactly as written") and deep-loop.yaml:60 ("current verify command") are not enforced by the runner (R3-P2-001); the confirm gate's approved loop.md is not pinned (R3-P2-002).
- `agent_cross_runtime` (pass, carried): iteration 2 confirmed the claude and cursor mirrors are symlinks and the codex and pi files are generated pointers; no mirror carries its own command text, so the quoting gap (R3-P2-005) lives only in deep-loop.yaml.
- `playbook_capability` (partial): verified-record-guard.md tests only the presence-and-exit guard (its line 87 records `--verify-cmd true`); no scenario covers a substituted verify command or a symlinked state file.

## Integration Evidence

- Workflow: `.skilled/commands/deep/assets/deep-loop.yaml` lines 13, 35, 50, 53-56, 69 (where packet path and verify text reach a shell).
- Command: `.skilled/commands/deep/loop.md` line 3 (`--spec-folder=PATH` origin), lines 54-55 (confirm and auto behavior).

## Edge Cases

- Verify cells are executed shell text by design (loop-contract.md:30, deep-loop.yaml:50). In `:auto` the loop starts after `check` passes with no human approval (deep-loop.yaml:25-27, loop.md:55). The AI drafts loop.md itself at step_draft_packet, so the author is normally the runner of the cells; the residual risk is mid-loop rewriting, filed as R3-P2-002 rather than as a separate finding.
- The prompt's verdict mapping counts only this iteration's findings (PASS), while the agent contract maps over findings still active. Two P1 findings from iterations 1 and 2 remain active, so the final line is CONDITIONAL.

## Confirmed-Clean Surfaces

- Escaped pipes: `splitMarkdownRow` turns `\|` into `|` (loop.cjs:56-58); the probe's verify `test -f x \| cat` came back from `next` as `test -f x | cat`, so contract:30's escaping rule works.
- Item ids cannot carry shell metacharacters: `ID_PATTERN` `^[a-z0-9][a-z0-9-]*$` (loop.cjs:11) is enforced at check (loop.cjs:260), and record refuses an unknown id (loop.cjs:717-719).
- Area values on record must equal a declared area (loop.cjs:725-727), and the quoting rule covers areas.
- Numeric flags are regex-checked and range-checked (loop.cjs:448-459).
- Child-loop verify (loop-contract.md:114): a runner refusal prints `ok:false` and exits 1, grep finds no `"stop":"done"`, and JSON escaping prevents a reason string from forging the match.
- Foreign state rows: `readState` refuses rows bound to another packet or worktree (loop.cjs:507-508).

## Ruled Out

- Markdown escaping of pipes in verify cells: unescaped correctly (loop.cjs:56-58, probe).
- Shell injection through item ids: blocked by ID_PATTERN (loop.cjs:11, 260).
- Child-loop verify spoofing through the reason text: JSON-escaped quotes cannot match `'"stop":"done"'`.
- Mirror-specific quoting drift: mirrors carry no command text of their own (iteration 2).

## Next Focus

- Dimension: traceability.
- Focus area: loop-contract.md, SKILL.md, README.md, the command doc and the four loop-mode playbook scenarios against loop.cjs behavior; the feature-catalog classification entry; hub registry wiring (mode-registry.json, hub-router.json, command-metadata.json, leaf-manifest.json, description.json) and the v2.3.0.0 and v2.3.0.1 changelogs against what shipped; canary fixtures.
- Reason: correctness and security are covered; the registry, catalog, playbook and changelog surfaces have not been read.
- Rotation status: correctness and security done; traceability next, then maintainability.
- Blocked/productive carry-forward: scratchpad probes stay productive; the playbook scripts can be read but must not be edited.
- Required evidence: file:line for each doc claim checked against loop.cjs or the registry JSON; record checklist_evidence explicitly.

Review verdict: CONDITIONAL