---
title: Deep Review Strategy - vibe-2 lineage
description: Runtime strategy for the vibe-2 fan-out lineage of the phase 015 deep review over the OpenBot parity build.
importance_tier: normal
contextType: planning
---

# Deep Review Strategy - vibe-2 lineage

## 2. TOPIC

Review: specs/system-skilled-bots/003-openbot-parity-build (spec-folder target, read-only).
Lineage vibe-2 of the five-lineage fan-out, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
Frontier scope bound to this lineage: `F-1-002` (runtime seams) and `F-1-007` (bots-tui crate).

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS

- Not fixing anything. This lineage is read-only over the review target; the fix pass is a separate step (goal D4).
- Not re-deriving the 24 seeded findings from `review/seeded-findings.json`. Each one reached is confirmed or refuted with file:line evidence and cited by its `F` id.
- Not auditing phases 001 to 014's own acceptance criteria. Phase 014's cleanliness is goal D1's precondition, already recorded.
- Not reviewing the deep-loop runtime beyond the executor-audit seam `F-1-002` names.

---

## 5. STOP CONDITIONS

- Convergence per `convergence.cjs`: composite stop score clears `convergenceThreshold` 0.1, or the frontier drains with at least one answered node.
- No frontier node stays open or active; the `frontierOpen` veto holds the loop at CONTINUE while one does.
- The three quality gates pass: evidence, scope, coverage.
- `maxIterations` 24 reached without a false-positive STOP is a legal stop and is recorded as `maxIterationsReached`.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 7
- P2 (Suggestions): 10
- Resolved: 2

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Reading the module README against the module it describes: four docs-truth defects in one pass, each with both sides at file:line (iteration 1)
- Counting the FILES table rows against the folder listing programmatically instead of by eye: named the three absent modules exactly (iteration 1)
- Extracting every backticked identifier from a README's symbol column and grepping the module it is listed against: 96 doc claims checked in one call, and the single apparent miss was an extraction false positive rather than a defect (iteration 3)
- Diffing the crate's shipped design and payload copies against their packet sources instead of trusting the CI job's existence: all six are byte-equal, so the cross-phase record is clean (iteration 3)
- Checking one completeness claim against the surface it claims to cover: grepping the whole playbook corpus for the five shipped surfaces named by seeded `F021` to `F024` found the omission that two module sweeps missed, and gave the defect a line (iteration 12)
- Separating a filesystem primitive from a CLI verb before filing: `unlinkSync` in `channel.ts` is not `channel unlink`, and checking that first kept a false positive out of the registry (iteration 12)
- Checking the registry against the config's own scope record instead of trusting the findings to be in scope: the terminal scope gate failed on exactly one row, and the check named it without a sweep (iteration 13)

---

## 9. WHAT FAILED

- Reading `contracts/prompt-sections.md` end to end before the modules: it cost most of the iteration budget and produced one P2, because the builder already matches the contract (iteration 1)
- Reading the crate's 13,000 lines module by module before checking its docs: the code was clean and the docs were clean, so the sweep produced one inert P2; the mechanical symbol check would have found the same answer in a fraction of the budget (iteration 3)
- Filing a corpus-omission finding against the corpus directory instead of the line that states the completeness claim: the row carried no `file:line`, so it could not satisfy the evidence gate and had to be resolved and re-filed at a line (iteration 9, corrected in iteration 12)
- Sweeping whole modules for two iterations after the frontier drained: iterations 10 and 11 filed nothing and drove the stop decision to `STUCK_RECOVERY`, because a module sweep with no completeness claim to test has no defect to find (iterations 10-11)
- Filing a finding against a file outside the declared review scope: `V2-R9-P2-002` cited the system-spec-kit trigger index, which is not one of the 380 `reviewScopeFiles` entries, so the terminal scope gate failed and the row had to be resolved on scope (iteration 9, corrected in iteration 13)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`--full-access` is a debug-only flag.** Ruled out: it is a member of the shared `FLAG_OPTIONS` set at `bots.cjs:140` and is bound to the `schedule` verb at `:184`, the same path every documented flag takes. -- RULED OUT (iteration 12, 1 attempt)
- What was tried: **`--full-access` is a debug-only flag.** Ruled out: it is a member of the shared `FLAG_OPTIONS` set at `bots.cjs:140` and is bound to the `schedule` verb at `:184`, the same path every documented flag takes.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`--version` is undocumented.** Ruled out: `README.md:101` documents it and its output shape. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **`--version` is undocumented.** Ruled out: `README.md:101` documents it and its output shape.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`BOTS_UI_BIN` is an undocumented execution path.** Ruled out: it is exercised at `runtime/tests/cli-ui.vitest.ts:29,84-137` and named in the manual-testing playbook at `screen-refuses-without-binary.md:64,119`. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **`BOTS_UI_BIN` is an undocumented execution path.** Ruled out: it is exercised at `runtime/tests/cli-ui.vitest.ts:29,84-137` and named in the manual-testing playbook at `screen-refuses-without-binary.md:64,119`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`channel unlink` is not a shipped verb.** Ruled out: `bots.cjs:91-92` documents it and `:337,344-345` route and validate it; the `unlinkSync` calls in `channel.ts` are the filesystem primitive. -- RULED OUT (iteration 12, 1 attempt)
- What was tried: **`channel unlink` is not a shipped verb.** Ruled out: `bots.cjs:91-92` documents it and `:337,344-345` route and validate it; the `unlinkSync` calls in `channel.ts` are the filesystem primitive.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`chat_send` reports a refused send as sent.** Ruled out: `cli.rs:521-524` treats exit 4 (`refused`) as an error, and only 0 (`completed`) and 5 (`awaitingDecision`) reach `ChatOk`. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **`chat_send` reports a refused send as sent.** Ruled out: `cli.rs:521-524` treats exit 4 (`refused`) as an error, and only 0 (`completed`) and 5 (`awaitingDecision`) reach `ChatOk`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`Ctrl+Z` leaves the terminal in raw mode.** Ruled out: `terminal.rs:204` installs no SIGTSTP handler, but crossterm's raw mode clears `ISIG`, so the key never becomes a suspend, and `keys.rs` binds no `Ctrl+Z`. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **`Ctrl+Z` leaves the terminal in raw mode.** Ruled out: `terminal.rs:204` installs no SIGTSTP handler, but crossterm's raw mode clears `ISIG`, so the key never becomes a suspend, and `keys.rs` binds no `Ctrl+Z`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`delivery.ts` duplicates `isWithin` by oversight.** Ruled out: it does not import `isolation.ts`, and the two predicates differ on the parent case by design. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: **`delivery.ts` duplicates `isWithin` by oversight.** Ruled out: it does not import `isolation.ts`, and the two predicates differ on the parent case by design.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`F011`'s two paths both fail the checker.** Ruled out: `check_readme_references.py:277-303` treats only `channels/queue/` as a path; `.local/state` and `secrets/index.lock` fail its suffix and trailing-slash tests. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **`F011`'s two paths both fail the checker.** Ruled out: `check_readme_references.py:277-303` treats only `channels/queue/` as a path; `.local/state` and `secrets/index.lock` fail its suffix and trailing-slash tests.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`fitConversation` can leave a half-rendered conversation block.** Ruled out: `dispatch.ts:400-417` removes message lines one at a time, then the whole block with its header and blank line, and never cuts a line. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`fitConversation` can leave a half-rendered conversation block.** Ruled out: `dispatch.ts:400-417` removes message lines one at a time, then the whole block with its header and blank line, and never cuts a line.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`graph-metadata.json` declares `bots-ui`, making the index stale rather than the declaration missing.** Ruled out: a grep of `graph-metadata.json` for `bots-ui` returns zero hits, so the declaration is absent at its in-scope owner. -- RULED OUT (iteration 13, 1 attempt)
- What was tried: **`graph-metadata.json` declares `bots-ui`, making the index stale rather than the declaration missing.** Ruled out: a grep of `graph-metadata.json` for `bots-ui` returns zero hits, so the declaration is absent at its in-scope owner.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`installerRefusal` rewrites `checker-failed` back to the invariant id.** Ruled out: it prints the reason it is given. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **`installerRefusal` rewrites `checker-failed` back to the invariant id.** Ruled out: it prints the reason it is given.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`trigger-index.json` is inside the declared review scope.** Ruled out: it is not among the 380 `reviewScopeFiles` entries and is not under the review target, so the scope gate reports it as `findings-out-of-scope`. -- RULED OUT (iteration 13, 1 attempt)
- What was tried: **`trigger-index.json` is inside the declared review scope.** Ruled out: it is not among the 380 `reviewScopeFiles` entries and is not under the review target, so the scope gate reports it as `findings-out-of-scope`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A bot id, item id or chat draft can be read as a flag by the CLI.** Ruled out: `cli.rs:100,114,127` put `--` before every positional and `bots.cjs:227` refuses a flag-looking value for a non-free-text option. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **A bot id, item id or chat draft can be read as a flag by the CLI.** Ruled out: `cli.rs:100,114,127` put `--` before every positional and `bots.cjs:227` refuses a flag-looking value for a non-free-text option.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A bot's text can inject a terminal escape.** Ruled out: `theme.rs:257-267` replaces every control character and both bidi override ranges, and every untrusted string in `view/` passes through it. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **A bot's text can inject a terminal escape.** Ruled out: `theme.rs:257-267` replaces every control character and both bidi override ranges, and every untrusted string in `view/` passes through it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A caller can slip `PATH` or an arbitrary secret past the per-kind filter.** Ruled out: `executor-audit.ts:1520-1534` refuses a `dispatchEnv` key that is neither in the kind's list nor caller-named, and `:1515` bounds the caller namespace to two patterns. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **A caller can slip `PATH` or an arbitrary secret past the per-kind filter.** Ruled out: `executor-audit.ts:1520-1534` refuses a `dispatchEnv` key that is neither in the kind's list nor caller-named, and `:1515` bounds the caller namespace to two patterns.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A caller can slip a secret past the executor audit gate.** Ruled out: `executor-audit.ts:1515,1520-1534` bounds the caller namespace and refuses any other key. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A caller can slip a secret past the executor audit gate.** Ruled out: `executor-audit.ts:1515,1520-1534` bounds the caller namespace and refuses any other key.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A detached answer leaks a process that outlives the screen.** Ruled out: `cli.rs:432-447` sets `process_group(0)` and the child is a `bots answer` write that finishes on its own; the zombie is reaped by the OS when the screen exits, and the doc comment plus the lint allow record the choice. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A detached answer leaks a process that outlives the screen.** Ruled out: `cli.rs:432-447` sets `process_group(0)` and the child is a `bots answer` write that finishes on its own; the zombie is reaped by the OS when the screen exits, and the doc comment plus the lint allow record the choice.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A module imports a sibling its row omits.** Ruled out: the reverse check found none. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: **A module imports a sibling its row omits.** Ruled out: the reverse check found none.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A notice carrying a stored value is sent.** Ruled out: `delivery.ts:338,447-460` withholds on a literal hit, on `secret-in-output`, and on an unreadable vault. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A notice carrying a stored value is sent.** Ruled out: `delivery.ts:338,447-460` withholds on a literal hit, on `secret-in-output`, and on an unreadable vault.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A planted symlink redirects the chat stderr write.** Ruled out: `cli.rs:478` opens with `create_new(true)`, which is `O_EXCL` and fails rather than following a link. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **A planted symlink redirects the chat stderr write.** Ruled out: `cli.rs:478` opens with `create_new(true)`, which is `O_EXCL` and fails rather than following a link.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A README row names an import the module lacks.** Ruled out: every claim resolves. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: **A README row names an import the module lacks.** Ruled out: every claim resolves.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A second install path returns the invariant id directly.** Ruled out: `bots.cjs:1780` and the `install` verb both reach the one checker call at `installer.ts:592`. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **A second install path returns the invariant id directly.** Ruled out: `bots.cjs:1780` and the `install` verb both reach the one checker call at `installer.ts:592`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A seeded row cites a record that does not exist.** Ruled out: every `evidencePath` resolves. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **A seeded row cites a record that does not exist.** Ruled out: every `evidencePath` resolves.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A seeded row is duplicated under two ids without being the same defect.** Ruled out: the four duplicate pairs name the same file and the same claim. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **A seeded row is duplicated under two ids without being the same defect.** Ruled out: the four duplicate pairs name the same file and the same claim.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A shared path can link outside the checkout.** Ruled out: `isolation.ts:437` skips a source whose real path is not strictly inside the checkout. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A shared path can link outside the checkout.** Ruled out: `isolation.ts:437` skips a source whose real path is not strictly inside the checkout.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A test asserts a stale payload shape.** Ruled out: `tests/panes/support.rs:36-68` parses the four samples into the current `model.rs` types, and the samples are byte-equal to the packet copies the CI job guards. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **A test asserts a stale payload shape.** Ruled out: `tests/panes/support.rs:36-68` parses the four samples into the current `model.rs` types, and the samples are byte-equal to the packet copies the CI job guards.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A test asserts the superseded Chat placeholder.** Ruled out: `tests/panes/chat.rs:32` asserts its absence, which is the current shape. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **A test asserts the superseded Chat placeholder.** Ruled out: `tests/panes/chat.rs:32` asserts its absence, which is the current shape.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **A worktree holding only gitignored changes is removed.** Ruled out: `isolation.ts:688` returns `ignored-changes` before the removal path. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **A worktree holding only gitignored changes is removed.** Ruled out: `isolation.ts:688` returns `ignored-changes` before the removal path.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **An `unsafe` block lacks a documented invariant.** Ruled out: every one of the five carries an adjacent `// SAFETY:` comment. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **An `unsafe` block lacks a documented invariant.** Ruled out: every one of the five carries an adjacent `// SAFETY:` comment.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **No file under `src/` carries the mandatory `// MODULE:` header.** Ruled out: 18 files carry it, `lib.rs:2` and `main.rs:2` among them, so this half of seeded `F014` no longer holds. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **No file under `src/` carries the mandatory `// MODULE:` header.** Ruled out: 18 files carry it, `lib.rs:2` and `main.rs:2` among them, so this half of seeded `F014` no longer holds.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The checker reports the floor failure under a generic id.** Ruled out: `bot-check.cjs:300-301` passes `floor.reason`, which is `routine-floor-15-minutes`. -- RULED OUT (iteration 8, 1 attempt)
- What was tried: **The checker reports the floor failure under a generic id.** Ruled out: `bot-check.cjs:300-301` passes `floor.reason`, which is `routine-floor-15-minutes`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The crate is a pure-core crate and so needs `#![forbid(unsafe_code)]`.** Ruled out: it calls `libc::sigaction` at `terminal.rs:207-217`, so it is the boundary kind and the applicable attribute is `#![deny(unsafe_op_in_unsafe_fn)]`. -- RULED OUT (iteration 7, 1 attempt)
- What was tried: **The crate is a pure-core crate and so needs `#![forbid(unsafe_code)]`.** Ruled out: it calls `libc::sigaction` at `terminal.rs:207-217`, so it is the boundary kind and the applicable attribute is `#![deny(unsafe_op_in_unsafe_fn)]`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The crate's design copy has drifted from the packet source.** Ruled out: both diffs at `.github/workflows/bots-runtime.yml:186-187` are empty. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **The crate's design copy has drifted from the packet source.** Ruled out: both diffs at `.github/workflows/bots-runtime.yml:186-187` are empty.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The crate's README documents a flag or exit code the binary lacks.** Ruled out: `lib.rs:108-114` parses `--repo`, `--skilled-tree`, `--mono`, `--ascii` and `--version`, and all five are documented (`README.md:101,105-112,189-201`); the exit codes 0, 1, 2, 101 and 128+N all match `lib.rs:178-197` and `main.rs:9`. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **The crate's README documents a flag or exit code the binary lacks.** Ruled out: `lib.rs:108-114` parses `--repo`, `--skilled-tree`, `--mono`, `--ascii` and `--version`, and all five are documented (`README.md:101,105-112,189-201`); the exit codes 0, 1, 2, 101 and 128+N all match `lib.rs:178-197` and `main.rs:9`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The crate's READMEs name a symbol the code lacks.** Ruled out: all 96 identifiers in the four READMEs' symbol columns resolve in the module they are listed against. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **The crate's READMEs name a symbol the code lacks.** Ruled out: all 96 identifiers in the four READMEs' symbol columns resolve in the module they are listed against.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The escape is applied to a stored file rather than at render.** Ruled out: `memory.ts:177` is called from `memory.ts:190`, `skills.ts:280`, `conversation.ts:495` and `conversation.ts:520`, all render paths; no write path calls it. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **The escape is applied to a stored file rather than at render.** Ruled out: `memory.ts:177` is called from `memory.ts:190`, `skills.ts:280`, `conversation.ts:495` and `conversation.ts:520`, all render paths; no write path calls it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The exit-code table names a code the binary does not return.** Ruled out: `lib.rs:178-197` returns 0, 1 and 2, `main.rs:9` passes the code out, and 101 is Rust's panic default. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **The exit-code table names a code the binary does not return.** Ruled out: `lib.rs:178-197` returns 0, 1 and 2, `main.rs:9` passes the code out, and 101 is Rust's panic default.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The hub router has no run alias.** Ruled out: `hub-router.json` carries `run the bot`, `run the bot once` and `chat with the bot`. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **The hub router has no run alias.** Ruled out: `hub-router.json` carries `run the bot`, `run the bot once` and `chat with the bot`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The KEYS table names a binding the code lacks.** Ruled out: every row resolves in the context it names, and the too-small screen's single row matches `keys.rs:244` and the assertion at `keys.rs:1312`. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **The KEYS table names a binding the code lacks.** Ruled out: every row resolves in the context it names, and the too-small screen's single row matches `keys.rs:244` and the assertion at `keys.rs:1312`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The omission is a duplicate of a seeded row already answered.** Ruled out: `F021` to `F024` name the same five surfaces, and this iteration confirms them rather than re-deriving them; the seeded rows carry no line, which is why the replacement is filed at one. -- RULED OUT (iteration 12, 1 attempt)
- What was tried: **The omission is a duplicate of a seeded row already answered.** Ruled out: `F021` to `F024` name the same five surfaces, and this iteration confirms them rather than re-deriving them; the seeded rows carry no line, which is why the replacement is filed at one.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The overlay can draw a tenth numbered option the key table cannot reach.** Ruled out: `overlay.rs:145-152` takes nine and `keys.rs:335` binds a digit, so the tenth option is drawn as a `more` line rather than a number. -- RULED OUT (iteration 6, 1 attempt)
- What was tried: **The overlay can draw a tenth numbered option the key table cannot reach.** Ruled out: `overlay.rs:145-152` takes nine and `keys.rs:335` binds a digit, so the tenth option is drawn as a `more` line rather than a number.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The playbook covers the five surfaces under another scenario name.** Ruled out: the owning sections are BOT-020..BOT-021 for schedule, the channels section for `channel`, BOT-026..BOT-034 for conversations and BOT-043..BOT-045 for the terminal screen, and none of them passes the flag or sets the variable. -- RULED OUT (iteration 12, 1 attempt)
- What was tried: **The playbook covers the five surfaces under another scenario name.** Ruled out: the owning sections are BOT-020..BOT-021 for schedule, the channels section for `channel`, BOT-026..BOT-034 for conversations and BOT-043..BOT-045 for the terminal screen, and none of them passes the flag or sets the variable.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The playbook has no terminal-screen scenario at all.** Ruled out: `terminal-screen/` holds three, covering the key table, the inbox answer and the two missing-binary refusals. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **The playbook has no terminal-screen scenario at all.** Ruled out: `terminal-screen/` holds three, covering the key table, the inbox answer and the two missing-binary refusals.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The prompt block order diverges from `contracts/prompt-sections.md`.** Ruled out: `dispatch.ts:463-508` lists the blocks in the contract's order and `present.flatMap` preserves it. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **The prompt block order diverges from `contracts/prompt-sections.md`.** Ruled out: `dispatch.ts:463-508` lists the blocks in the contract's order and `present.flatMap` preserves it.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The remaining 17 findings include another out-of-scope row.** Ruled out: the scope check over all 13 distinct finding files returns exactly one out-of-scope path. -- RULED OUT (iteration 13, 1 attempt)
- What was tried: **The remaining 17 findings include another out-of-scope row.** Ruled out: the scope check over all 13 distinct finding files returns exactly one out-of-scope path.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The run's UTCP copy resolves a variable and so carries a credential.** Ruled out: `apps.ts:96-108` rewrites `env_file_path` to an absolute path and reads no file, so the copy holds a path and never a value. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **The run's UTCP copy resolves a variable and so carries a credential.** Ruled out: `apps.ts:96-108` rewrites `env_file_path` to an absolute path and reads no file, so the copy holds a path and never a value.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The seeded file's count disagrees with its rows.** Ruled out: `seededCount` 24 equals `rows.length` 24. -- RULED OUT (iteration 10, 1 attempt)
- What was tried: **The seeded file's count disagrees with its rows.** Ruled out: `seededCount` 24 equals `rows.length` 24.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The shipped design and payload copies have drifted from the packet.** Ruled out: all six diffs are empty. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **The shipped design and payload copies have drifted from the packet.** Ruled out: all six diffs are empty.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The signal handler is not async-signal-safe.** Ruled out: `terminal.rs:194-196` performs one atomic store and returns. -- RULED OUT (iteration 4, 1 attempt)
- What was tried: **The signal handler is not async-signal-safe.** Ruled out: `terminal.rs:194-196` performs one atomic store and returns.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The six seams follow different structural conventions.** Ruled out: all six use the numbered section headers. -- RULED OUT (iteration 11, 1 attempt)
- What was tried: **The six seams follow different structural conventions.** Ruled out: all six use the numbered section headers.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The trigger index is wholly stale.** Ruled out: it carries `terminal-screen` and `conversation`; only `bots-ui` is absent. -- RULED OUT (iteration 9, 1 attempt)
- What was tried: **The trigger index is wholly stale.** Ruled out: it carries `terminal-screen` and `conversation`; only `bots-ui` is absent.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **The unresolved reference fails a gate.** Ruled out: no CI job and no `validate.sh` path invokes `check_readme_references.py`. -- RULED OUT (iteration 5, 1 attempt)
- What was tried: **The unresolved reference fails a gate.** Ruled out: no CI job and no `validate.sh` path invokes `check_readme_references.py`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS

- The prompt block order diverges from `contracts/prompt-sections.md`: `dispatch.ts:463-508` lists the blocks in the contract's order (iteration 1, evidence: `dispatch.ts:463-508`)
- The escape is applied to a stored file rather than at render: every caller of `escapeReservedTags` is a render path (iteration 1, evidence: `memory.ts:190`, `skills.ts:280`, `conversation.ts:495,520`)
- A caller can slip `PATH` or an arbitrary secret past the per-kind filter: `assertDispatchEnvAllowed` refuses it (iteration 1, evidence: `executor-audit.ts:1515,1520-1534`)
- `fitConversation` can leave a half-rendered conversation block: it removes whole lines, then the whole block (iteration 1, evidence: `dispatch.ts:400-417`)
- The crate's four READMEs name a symbol the code lacks: all 96 identifiers in their symbol columns resolve in the module they are listed against (iteration 3, evidence: `src/README.md:75-85`, `src/view/README.md:48-54`, `tests/README.md:64-65`)
- The crate's README documents a flag or exit code the binary lacks: `lib.rs:108-114` parses five flags and all five are documented, and the exit codes 0, 1, 2, 101 and 128+N match `lib.rs:178-197` and `main.rs:9` (iteration 3, evidence: `README.md:101,105-112,189-201`)
- The shipped design and payload copies have drifted from the packet: all six diffs against the phase 003 and phase 010 sources are empty (iteration 3, evidence: `.github/workflows/bots-runtime.yml:186-190`)
- `chat_send` reports a refused send as sent: exit 4 is an error and only 0 and 5 reach `ChatOk` (iteration 3, evidence: `cli.rs:521-524` against `runner.ts:134-141`)
- A detached answer leaks a process that outlives the screen: the child leads its own group and finishes on its own, and the doc comment plus the lint allow record the choice (iteration 3, evidence: `cli.rs:425-447`)
- The playbook covers the five shipped surfaces under another scenario name: the owning sections are BOT-020..BOT-021, the channels section, BOT-026..BOT-034 and BOT-043..BOT-045, and none passes the flag or sets the variable (iteration 12, evidence: `manual-testing-playbook.md:26`)
- `channel unlink` is not a shipped verb: `bots.cjs:91-92` documents it and `:337,344-345` route and validate it, and the `unlinkSync` calls in `channel.ts` are the filesystem primitive (iteration 12, evidence: `bots.cjs:91`)
- `--full-access` is a debug-only flag: it is a member of the shared `FLAG_OPTIONS` set and is bound to the `schedule` verb, the same path every documented flag takes (iteration 12, evidence: `bots.cjs:140,184`)
- `trigger-index.json` is inside the declared review scope: it is not among the 380 `reviewScopeFiles` entries and is not under the review target, so the scope gate reports it as `findings-out-of-scope` (iteration 13, evidence: `deep-review-config.json:1`)
- `graph-metadata.json` declares `bots-ui`, making the index stale rather than the declaration missing: a grep of `graph-metadata.json` for `bots-ui` returns zero hits (iteration 13, evidence: `.skilled/skills/system-skilled-bots/graph-metadata.json:1`)

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none remaining
- Frontier node: none; `F-1-002` and `F-1-007` are complete on all four dimensions
- Focus area: none; the loop is ready for the stop gate
- Reason: the scope conformance pass cleared the last failing terminal gate, and every active finding now cites a file inside the declared scope.
- Rotation status: complete.
- Blocked/productive carry-forward: productive — checking the registry against the config's own scope record found the one row the review could not claim.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 380 files in `review-scope-files.txt`, spanning `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/` (runtime lib, scripts, fixtures, docs), `.skilled/crates/bots-tui/`, `.github/workflows/bots-runtime.yml`, and the deep-loop executor-audit seam.
- Behavior claims: `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md` fixes the per-phase block order; `contracts/decisions.md` fixes D1 to D9; phase 015's `spec.md` §4 fixes the five named dimensions and the stop rule.
- Reuse and conventions: the runtime is TypeScript under `.skilled/skills/system-skilled-bots/runtime/lib/`; the screen crate is Rust under `.skilled/crates/bots-tui/`; tests are `node:test` files under `runtime/tests/` and `cargo test` files under `crates/bots-tui/tests/`.
- Review risks and gaps: `resource-map.md` is absent, so the Resource Map Coverage Gate is skipped. The coverage graph starts empty for this lineage. `review/preflight.json` records `suiteBaseline.tests` 800 over 57 files at base commit `e1aecb9f6be`.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | pass | 1 | The nine-block order, the two label sentences, the escape pattern and the 32,000 bound all match `contracts/prompt-sections.md`. |
| `checklist_evidence` | core | partial | 1 | Five of the 24 seeded rows reached and confirmed (F005, F007, F008, F009, F010); 19 not yet reached. |
| `skill_agent` | overlay | pending | - | - |
| `agent_cross_runtime` | overlay | pending | - | - |
| `feature_catalog_code` | overlay | pending | - | - |
| `playbook_capability` | overlay | pending | - | - |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | D1, D3 | 1 | 0 P0, 3 P1, 1 P2 | partial |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | D1, D3 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | D1, D3 | 1 | 0 P0, 1 P1, 0 P2 | partial |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | D1 | 1 | 0 P0, 0 P1, 1 P2 | partial |
| `.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` | D1, D3 | 1 | 0 P0, 1 P1, 0 P2 | partial |
| `.skilled/skills/system-skilled-bots/runtime/lib/posture.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts` | D1, D3 | 1 | 0 P0, 1 P1, 0 P2 | partial |
| `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | D1 | 1 | 0 P0, 0 P1, 0 P2 | partial |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md` | D1, D3 | 1 | 0 P0, 0 P1, 0 P2 | complete |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 24
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-vibe-2-1795942815799-kltu0c, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: spec-folder
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-11-29T09:01:34Z
<!-- MACHINE-OWNED: END -->
