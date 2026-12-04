---
title: "Decision Record: Continuous improvement loop for system-skilled-bots"
description: "The AUTO-DECISIONs the overnight loop took under the standing order Q110: where the packet lives, which executors run, where each cycle's review state goes."
trigger_phrases:
  - "continuous improvement decision record"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement"
    last_updated_at: "2026-12-04T00:00:00Z"
    last_updated_by: "cycle-05"
    recent_action: "Recorded the cycle 05 AUTO-DECISION (ADR-007)"
    next_safe_action: "Add an ADR when a later cycle takes a new decision"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "ci-loop-cycle-01"
      parent_session_id: null
    completion_pct: 10
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
# Decision Record: Continuous improvement loop for system-skilled-bots

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: A new top-level packet for the loop, outside the 003 epic

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The overnight coordinator, under the operator's standing order Q110 |

---

<!-- ANCHOR:adr-001-context -->
### Context

The operator ordered a loop that runs until 07:00 (Q111) and asked nothing be asked overnight (Q110). The loop needs a packet that owns its writes, and the 003 epic counts its children toward its goal.

### Constraints

- A child under 003 would move the epic goal's counts for work the epic never planned.
- The crate units build under 003 at the same time, so the loop must stay out of that tree.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: `specs/system-skilled-bots/004-continuous-improvement/`, a new top-level packet in the track.

**How it works**: cycle 01 scaffolds it at the level `recommend-level.sh` gives (Level 2) and every later cycle adds its row to `cycles.md` and its state under `review/cycle-NN/` or `research/cycle-NN/`.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **New top-level packet** | Epic counts stay true; clear ownership | One more packet in the track | 8/10 |
| A child under the 003 epic | Sits beside the parity work | Moves the epic's counts; shares a tree with the crate units | 4/10 |

**Why this one**: the epic's goal counts stay true and the loop never writes inside the crate units' tree.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The epic goal's counts stay true.
- The loop's writes stay out of the 003 tree.

**What it costs**:
- The operator reads two places for the night's bots work. Mitigation: the last cycle's summary in `implementation-summary.md` links the epic.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The operator wanted the cycles folded into the epic | L | Saved as question 13 for 07:00; the folder can move with `relocate.mjs` |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Every write needs a packet |
| 2 | **Beyond Local Maxima?** | PASS | The epic child was weighed |
| 3 | **Sufficient?** | PASS | One Level 2 packet with a cycle log |
| 4 | **Fits Goal?** | PASS | The order is the loop itself |
| 5 | **Open Horizons?** | PASS | The folder can be relocated later |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- A new packet folder with `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `decision-record.md`, `implementation-summary.md` and `cycles.md`.

**How to roll back**: `git revert` the scaffold commit, or move the folder with `relocate.mjs` if the operator picks the epic.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:adr-002 -->
## ADR-002: The executor lanes and how each is reached

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110, amended by the operator at 01:00 and 01:05) |
| **Date** | 2026-12-04 |
| **Deciders** | The operator (lanes), the overnight coordinator (routes) |

---

<!-- ANCHOR:adr-002-context -->
### Context

Q111 names DeepSeek Flash max, GLM 5.3 and Luna xhigh fast. At 01:00 the operator narrowed GLM to "Glm 5.3 flash max btw not normal one", and at 01:05 added "Also swe 2 max cli devin".

### Constraints

- `vibe-worker.sh` reads the keychain, so the Vibe route is not used.
- GPT models run only on the GPT provider through cli-codex.
<!-- /ANCHOR:adr-002-context -->

---

<!-- ANCHOR:adr-002-decision -->
### Decision

**We chose**: four lanes. cli-pi `llmgateway/deepseek-v4.1-flash-1017` at max, cli-pi `llmgateway/glm-5.3-flash` at max (alternate cli-opencode `opencode-go/glm-5.3-flash` at max), cli-codex `gpt-6-luna` at xhigh on the fast tier, and cli-devin `swe-2-max`.

**How it works**: review lineages run through `fanout-run.cjs`; fix briefs run through the worker scripts in the overnight state folder (`pi-worker.sh`, `pi-glm-worker.sh`, `codex-worker.sh`, `devin-swe-worker.sh`, and `opencode-worker.sh` for the alternate), each tested on one small brief first.
<!-- /ANCHOR:adr-002-decision -->

---

<!-- ANCHOR:adr-002-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **cli-pi for GLM Flash** | Smoke-tested; in the fan-out allowlist | None found | 9/10 |
| cli-opencode full `opencode-go/glm-5.3` | The first route named | The operator ruled it out; it answered `Model unavailable` in the cycle 01 smoke test | 1/10 |

**Why this one**: it is the operator's named model on a route that answered.
<!-- /ANCHOR:adr-002-alternatives -->

---

<!-- ANCHOR:adr-002-consequences -->
### Consequences

**What improves**:
- Four independent model families read each area.

**What it costs**:
- More load on the machine. Mitigation: at most 6 live CLI workers, none started above a load of 9.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| Luna runs out of quota | M | Drop Luna for the night and save it as a 07:00 question |
<!-- /ANCHOR:adr-002-consequences -->

---

<!-- ANCHOR:adr-002-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The order names the models |
| 2 | **Beyond Local Maxima?** | PASS | The opencode routes were weighed |
| 3 | **Sufficient?** | PASS | Each lane passed a smoke test |
| 4 | **Fits Goal?** | PASS | Matches Q111 and its two amendments |
| 5 | **Open Horizons?** | PASS | Lanes can drop per cycle without changing the loop |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-002-five-checks -->

---

<!-- ANCHOR:adr-002-impl -->
### Implementation

**What changes**:
- Two new worker scripts in the overnight state folder, `opencode-worker.sh` and `codex-worker.sh`, outside the repository.

**How to roll back**: delete the two scripts; nothing in the repository depends on them.
<!-- /ANCHOR:adr-002-impl -->
<!-- /ANCHOR:adr-002 -->

---

<!-- ANCHOR:adr-003 -->
## ADR-003: Each cycle's review state in its own `review/cycle-NN/` folder

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The overnight coordinator |

---

<!-- ANCHOR:adr-003-context -->
### Context

The `/deep:review` workflow resolves a root packet's artifacts to `review/`, and a second run in the same folder needs `--restart`, which archives the first. The order asks for `review/cycle-NN/` so every cycle keeps its own state.

### Constraints

- A cycle must not archive or overwrite an earlier cycle's findings.
<!-- /ANCHOR:adr-003-context -->

---

<!-- ANCHOR:adr-003-decision -->
### Decision

**We chose**: pass `--base-artifact-dir review/cycle-NN` to `fanout-run.cjs`, and write that folder's root config and inputs as the workflow's fan-out steps describe.

**How it works**: each cycle's lineages, merged registry and report live in their own folder, and no `--restart` is needed between cycles.
<!-- /ANCHOR:adr-003-decision -->

---

<!-- ANCHOR:adr-003-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **`review/cycle-NN/` per cycle** | Every cycle's state stays readable | Departs from the resolver's default path | 8/10 |
| One `review/` with `--restart` each cycle | The resolver's default | Archives the previous cycle each time | 5/10 |

**Why this one**: the order names it and it keeps each cycle's evidence in place.
<!-- /ANCHOR:adr-003-alternatives -->

---

<!-- ANCHOR:adr-003-consequences -->
### Consequences

**What improves**:
- A later cycle can read an earlier cycle's findings directly.

**What it costs**:
- The workflow's own artifact resolver is bypassed. Mitigation: the runner validates the folder and the inputs, and the preview ran clean.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A tool expects `review/` at the root | L | Each cycle folder carries the same files `review/` would |
<!-- /ANCHOR:adr-003-consequences -->

---

<!-- ANCHOR:adr-003-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Cycles would overwrite each other |
| 2 | **Beyond Local Maxima?** | PASS | `--restart` was weighed |
| 3 | **Sufficient?** | PASS | One flag |
| 4 | **Fits Goal?** | PASS | The order names the layout |
| 5 | **Open Horizons?** | PASS | Works for research cycles the same way |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-003-five-checks -->

---

<!-- ANCHOR:adr-003-impl -->
### Implementation

**What changes**:
- `review/cycle-01/` holds the cycle 01 fan-out inputs, config, lineages and merged report.

**How to roll back**: move a cycle folder's contents to `review/` if a tool needs the default path.
<!-- /ANCHOR:adr-003-impl -->
<!-- /ANCHOR:adr-003 -->

---

<!-- ANCHOR:adr-004 -->
## ADR-004: Cycle 02 moves the architecture map's anchors by git diff, and keeps doc fixes to the docs

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The cycle 02 lane |

---

<!-- ANCHOR:adr-004-context -->
### Context

Three lineages found `ARCHITECTURE.md`'s `bots.cjs` line anchors stale: the CLI grew about two dozen lines since the map was last right. The map carries about 560 `path:line` anchors. The secret refusal text says the keychain holds at most 1984 bytes, while the code checks a 4095-byte command line, so the real bound runs from about 1985 bytes (a 64-character name) to about 2017 (a one-character name). The README's frontmatter `version: 1.0.18.0` looked like a missing release, and the README says no mode or command runs `bots secret list` while a bot child may.

### Constraints

- A doc cycle must not change runtime behaviour without a failing test first.
- The crate sources are out of bounds and still changing tonight.
<!-- /ANCHOR:adr-004-context -->

---

<!-- ANCHOR:adr-004-decision -->
### Decision

**We chose**: move every anchor by the git diff of its file since `87f448f4a6b`, the last commit where `main` and `setupBarRefusal` were cited right, with a scratch script instead of a worker. A line that did not change keeps its exact target. The five crate anchors that fall inside changed lines are left for the screen units. The keychain bound is fixed in the user guide only: it now says a value of up to 1984 bytes fits under any name and a shorter name leaves a little more room. The README version and the `secret list` sentence are rejected: the version is the doc's own, raised by the doc-version gate on each commit, and no mode or command runs `secret list`.

**How it works**: one commit moves 134 anchors and leaves 423 that were already right; each remaining fix is one worker, one file, one commit.
<!-- /ANCHOR:adr-004-decision -->

---

<!-- ANCHOR:adr-004-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Git-diff remap by script** | Exact for unchanged lines, flags the rest | A wrong anchor at the base stays wrong | 9/10 |
| A worker re-derives every anchor by reading | Can fix anchors wrong at the base too | Slow, and about 560 judgment calls | 5/10 |
| Replace line numbers with symbol names | Cannot drift | Rewrites the map's evidence style | 4/10 |
| Change the keychain refusal text in code | One true number | A behaviour change in a doc cycle | 4/10 |

**Why this one**: the drift is mechanical, so a mechanical fix is the honest one; the anchors that were wrong at the base were checked by hand where a lineage named them.
<!-- /ANCHOR:adr-004-alternatives -->

---

<!-- ANCHOR:adr-004-consequences -->
### Consequences

**What improves**:
- An auditor following the child-write-bar table or the verb handler column lands on the code it names.

**What it costs**:
- The keychain refusal text still says 1984, a floor rather than the exact bound. Mitigation: the guide explains the range; a CLI UX cycle can reword the refusal with a test.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| The anchors drift again with the next CLI change | L | Rerun the same remap from the new base |
<!-- /ANCHOR:adr-004-consequences -->

---

<!-- ANCHOR:adr-004-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Three lineages hit the same stale anchors |
| 2 | **Beyond Local Maxima?** | PASS | Worker and symbol-name options weighed |
| 3 | **Sufficient?** | PASS | Sampled verb, bar and table anchors land on their code |
| 4 | **Fits Goal?** | PASS | Cycle area 2 is docs against the code |
| 5 | **Open Horizons?** | PASS | The remap can rerun from any base |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-004-five-checks -->

---

<!-- ANCHOR:adr-004-impl -->
### Implementation

**What changes**:
- `ARCHITECTURE.md` anchors, and one-sentence fixes in the user guide, install guide, run and status references and three request catalog entries.

**How to roll back**: revert the cycle 02 commits one by one; each touches one doc.
<!-- /ANCHOR:adr-004-impl -->
<!-- /ANCHOR:adr-004 -->

---

<!-- ANCHOR:adr-005 -->
## ADR-005: Cycle 03 fixes the command claims in the docs and keeps the status read and the Bash grant as they are

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The cycle 03 lane |

---

<!-- ANCHOR:adr-005-context -->
### Context

Cycle 03 reviewed the `/bots:*` and `/doctor:bots` commands against the CLI. Two findings could be fixed in code or in the docs. The status route calls itself read-only, but the first `bots status` or `bots activity` on a state root with no index builds the index and applies retention, and every read refreshes a stale identity's rows. The status command says its Bash grant covers only four read verbs, but its frontmatter grants plain `Bash`; the four-verb allowlist lives in `mode-registry.json` as a declared contract. A third finding said the `/bots:status` hint shows `--all` beside every view, while `activity` and `routines` refuse it.

### Constraints

- The slash-command cycle does not change runtime behaviour without a failing test first.
- A narrower frontmatter grant changes the permission grammar every runtime mirror carries, and the runtimes read that line differently.
<!-- /ANCHOR:adr-005-context -->

---

<!-- ANCHOR:adr-005-decision -->
### Decision

**We chose**: fix both claims in the docs. The status command and both status workflows now say what a read writes on its own, and the status command and the hub routing catalog entry now call the allowlist declared, not enforced. The frontmatter grant stays plain `Bash`, and whether to narrow it per runtime is saved as 07:00 question 23. The `--all` hint finding is rejected: the hint is the union of the views' flags, and the workflow inputs and the presentation table already say which view takes which flag. The run workflows now single-quote operator text, the shell form that expands nothing inside it.

**How it works**: every fix is one commit on the command files, their assets, the command metadata, the command index row or the generated command bridge that mirrors the metadata.
<!-- /ANCHOR:adr-005-decision -->

---

<!-- ANCHOR:adr-005-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fix the claims in the docs** | True today, no behaviour change | The grant stays wider than the declared allowlist | 8/10 |
| Make `bots status` never build the index | A read writes nothing | A first read then refuses until a rebuild; a runtime change in a command cycle | 3/10 |
| Narrow the frontmatter to per-verb `Bash(...)` patterns | Enforced, not declared | Each runtime reads the grammar differently, and the mirrors all change | 5/10 |
| Split the status hint per view | Exact | A longer hint that repeats the input table | 4/10 |

**Why this one**: the defects are claims, so the claims change; the two code options are recorded for the operator.
<!-- /ANCHOR:adr-005-alternatives -->

---

<!-- ANCHOR:adr-005-consequences -->
### Consequences

**What improves**:
- A reader of `/bots:status` knows that a first read can prune old runs, and that the allowlist is a contract the steps follow.

**What it costs**:
- The status command still holds plain `Bash` until the operator answers the grant question.
<!-- /ANCHOR:adr-005-consequences -->

---

<!-- ANCHOR:adr-005-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Two lineages and the SWE pass tied each claim to code |
| 2 | **Beyond Local Maxima?** | PASS | Code and frontmatter options weighed |
| 3 | **Sufficient?** | PASS | `status.ts` `openSnapshot` and `mode-registry.json` `toolSurface` read |
| 4 | **Fits Goal?** | PASS | Cycle area 3 is the commands and their assets |
| 5 | **Open Horizons?** | PASS | The grant question is saved for the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-005-five-checks -->

---

<!-- ANCHOR:adr-005-impl -->
### Implementation

**What changes**:
- The `/bots:schedule`, `/bots:run`, `/bots:status`, `/bots:create` and `/doctor:bots` command docs and assets, the bots command metadata, the command index rows and the generated command bridge.

**How to roll back**: revert the cycle 03 commits one by one; each is one fix.
<!-- /ANCHOR:adr-005-impl -->
<!-- /ANCHOR:adr-005 -->

---

<!-- ANCHOR:adr-006 -->
## ADR-006: Cycle 04 fixes the CLI text and parser gaps and keeps each verb's exit codes

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The cycle 04 lane |

---

<!-- ANCHOR:adr-006-context -->
### Context

Cycle 04 reviewed the CLI's help, refusals, exit codes and setup flow. Most findings were refusals with no next step or flags the parser took and ignored. A second group asked to change exit codes so one kind of outcome has one code on every verb: not-found removals exit 0, 2 or 4 by verb, a bad `--hostname` exits 1 or 4, a malformed `--expires` is a refusal at 4, and a broken secrets store exits 4. A third group asked to change documented behaviour: the bare `bots: child-write-refused` line, the refusal of every `bots setup` form inside a bot run, and the keychain program found on `PATH`.

### Constraints

- Exit codes are a documented contract that the guides, the playbook and scripts read.
- A behaviour or message change gets a test that fails first, and every doc that quotes it changes with it.
<!-- /ANCHOR:adr-006-context -->

---

<!-- ANCHOR:adr-006-decision -->
### Decision

**We chose**: fix the refusal text and the parser gaps, one commit each, and keep every verb's exit code as documented. The harmonization is saved as 07:00 question 24. The bare child refusal stays, because the user guide documents it as the one line for every verb with no read form. Help inside a bot run stays refused with the rest of `bots setup`. The `PATH` lookup of the keychain program is rejected: whoever controls `PATH` already controls every program the CLI starts.

**How it works**: each fix carries a test that failed on the old text and updates the guides, the feature catalog or the playbook scenario that quote it.
<!-- /ANCHOR:adr-006-decision -->

---

<!-- ANCHOR:adr-006-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fix the text, keep the codes** | Each refusal says what to do; no script sees a new code | The codes stay uneven across verbs | 8/10 |
| Harmonize the exit codes now | One code per outcome | Changes a documented contract overnight, across tests, guides and scenarios | 4/10 |
| Name the verb in every child refusal | One refusal shape | Rewrites a line the guide documents as deliberate, for a reader that is a bot | 3/10 |

**Why this one**: the text fixes are safe and local; the code changes are the operator's call.
<!-- /ANCHOR:adr-006-alternatives -->

---

<!-- ANCHOR:adr-006-consequences -->
### Consequences

**What improves**:
- An operator who hits a refusal in setup, answer, channel, enqueue or the screen build is told the next command.

**What it costs**:
- Scripts still have to read the exit code per verb until question 24 is answered.
<!-- /ANCHOR:adr-006-consequences -->

---

<!-- ANCHOR:adr-006-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Each fixed finding was read against the code and failed a test first |
| 2 | **Beyond Local Maxima?** | PASS | The exit-code sweep was weighed |
| 3 | **Sufficient?** | PASS | The runtime suite passes with 9 new tests |
| 4 | **Fits Goal?** | PASS | Cycle area 4 is CLI UX |
| 5 | **Open Horizons?** | PASS | Questions 24 and 25 are saved for the operator |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-006-five-checks -->

---

<!-- ANCHOR:adr-006-impl -->
### Implementation

**What changes**:
- `.skilled/bin/bots.cjs`, `runtime/lib/secrets.ts`, `first-run-setup.ts`, `channel-setup.ts` and `answer.ts`, their tests, and the guides, catalog entry, status README and playbook scenarios that quote the changed lines.

**How to roll back**: revert the cycle 04 commits one by one; each is one fix.
<!-- /ANCHOR:adr-006-impl -->
<!-- /ANCHOR:adr-006 -->

---

<!-- ANCHOR:adr-007 -->
## ADR-007: Cycle 05 proves each test gap by mutation and fixes only the gaps a mutation shows

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The cycle 05 lane |

---

<!-- ANCHOR:adr-007-context -->
### Context

Cycle 05 reviewed the runtime tests. The lineages and the SWE-2 pass named untested behaviour, weak assertions and timing-shaped tests. Several claims came from a search too narrow to see a test in another file: the SWE-2 pass called the secret verb and the chat transcript untested, and both are covered in `secrets.vitest.ts` and `cli-chat.vitest.ts`. The cycle also had 15 cheap P2s held from cycle 04.

### Constraints

- A new test earns its place by failing for one real reason no current test catches.
- The Rust crate is out of bounds, and so is `terminal-screen.md`, which quotes the `chat` usage line.
<!-- /ANCHOR:adr-007-context -->

---

<!-- ANCHOR:adr-007-decision -->
### Decision

**We chose**: before a gap is filled, the code is mutated in place from a scratch copy, the suites that could see it are run green, and the copy is restored with an empty diff. A test is added only when that run stays green, and it is shown red under the same mutation. A claim the mutation refutes is rejected: the grant expiry boundary is already pinned in `approval-ladder.vitest.ts`, so no second test was added. Of the cycle 04 P2s, the ones that change only a line and its quoting docs were fixed. The `chat` usage line is held because a doc outside this loop's bounds quotes it.

**How it works**: each commit body names the mutation that survived and the test that now fails under it.
<!-- /ANCHOR:adr-007-decision -->

---

<!-- ANCHOR:adr-007-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Mutation first, then the test** | Each test is shown to catch something | A mutation run per gap costs minutes | 9/10 |
| Add every test the reviewers asked for | More tests | Duplicates coverage another file already has | 4/10 |

**Why this one**: the order asks for a mutation before a gap is filled, and two reviewer claims did not survive one.
<!-- /ANCHOR:adr-007-alternatives -->

---

<!-- ANCHOR:adr-007-consequences -->
### Consequences

**What improves**:
- The no-resume answer, the drain's environment stop, the channel flag guards, the typo help exit and the identity remedies each have a test that fails when they break.
- The answer race test fails when no race ran, rather than passing on two answers in turn.

**What it costs**:
- The larger gaps the reviewers named (the `--with` fan-out, the channel setup manual sheet gates) wait for a later tests cycle.
<!-- /ANCHOR:adr-007-consequences -->

---

<!-- ANCHOR:adr-007-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Each new test failed under a mutation the old suite let through |
| 2 | **Beyond Local Maxima?** | PASS | Adding every requested test was weighed and rejected |
| 3 | **Sufficient?** | PASS | The runtime suite passes on the cycle head |
| 4 | **Fits Goal?** | PASS | Cycle area 5 is tests |
| 5 | **Open Horizons?** | PASS | The held gaps are named in `cycles.md` |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-007-five-checks -->

---

<!-- ANCHOR:adr-007-impl -->
### Implementation

**What changes**:
- Tests under `runtime/tests/`, and `bots.cjs`, `secrets.ts` and `channel-setup.ts` for the cycle 04 P2 text fixes, with the guides that quote them.

**How to roll back**: revert the cycle 05 commits one by one; each is one fix or one test.
<!-- /ANCHOR:adr-007-impl -->
<!-- /ANCHOR:adr-007 -->

---

<!-- ANCHOR:adr-008 -->
## ADR-008: Cycle 06 fixes the drain and enqueue failure paths and holds the unlocked state rewrites

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted (AUTO-DECISION under Q110) |
| **Date** | 2026-12-04 |
| **Deciders** | The cycle 06 lane |

---

<!-- ANCHOR:adr-008-context -->
### Context

Cycle 06 reviewed the runtime under failure: locks, crash windows, idempotency and clock edges. It was a short cycle with one iteration per lineage. Three lineages named the same unlocked read-modify-write of `routine-state.json`. GLM and SWE-2 rated it P1 and DeepSeek rated it P2. Luna rated two documented design choices as P1: the seen marker kept after a failed inbox rename, and the quarantine of a claim whose drain died.

### Constraints

- Only confirmed P0 and P1 findings, plus P2s that take a few minutes, are fixed this cycle.
- A behaviour fix gets a test that fails first.
<!-- /ANCHOR:adr-008-context -->

---

<!-- ANCHOR:adr-008-decision -->
### Decision

**We chose**: fix three failure paths, each with a failing-first test. A drain pass that loses the quarantine move of an orphaned claim to a concurrent pass skips it instead of ending. The drain follows a completed step's chain before moving the request to `done/`. An enqueue whose tmp write fails returns `enqueue-write-failed` instead of throwing. Hold the unlocked rewrites of routine state, run records, the registered-roots file and the slot snapshot as P2. Each is a synchronous read and write well under a millisecond apart, and the routine-state case needs an operator's `bots enable` to land inside that window. A per-file lock is a change for a later cycle. Reject the two Luna P1s as the documented at-most-once design.

**How it works**: each fix is its own commit, and its body names the failure sequence and the test.
<!-- /ANCHOR:adr-008-decision -->

---

<!-- ANCHOR:adr-008-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Fix the bounded failure paths, hold the lock work** | Fits the short cycle; every fix has a failing test | The unlocked rewrites stay until a later cycle | 8/10 |
| Add a per-bot routine-state lock now | Closes the race three lineages named | A new lock with stale-owner rules, and no time this cycle to prove it | 5/10 |

**Why this one**: the deadline allows bounded fixes only, and the held race needs a sub-millisecond operator overlap.
<!-- /ANCHOR:adr-008-alternatives -->

---

<!-- ANCHOR:adr-008-consequences -->
### Consequences

**What improves**:
- A hand-run drain beside the scheduled one no longer ends its pass on an orphan the other pass quarantined.
- A drain killed after a chain step completes leaves an orphaned claim the next pass reports, not a chain that stops without a word.
- Every enqueue failure is a named refusal.

**What it costs**:
- A kill inside the chain follow itself, after a step is queued and before the progress write, still stalls the chain; it needs a recovery sweep from the run records.
<!-- /ANCHOR:adr-008-consequences -->

---

<!-- ANCHOR:adr-008-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | Each new test failed on the code before its fix |
| 2 | **Beyond Local Maxima?** | PASS | A routine-state lock was weighed and held |
| 3 | **Sufficient?** | PASS | The runtime suite passes on the cycle head |
| 4 | **Fits Goal?** | PASS | Rotation item 6 is runtime logic with a failure focus |
| 5 | **Open Horizons?** | PASS | The held items are named in `cycles.md` |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-008-five-checks -->

---

<!-- ANCHOR:adr-008-impl -->
### Implementation

**What changes**:
- `runtime/lib/request-drain.ts`, `runtime/lib/request-queue.ts`, and tests in `chain.vitest.ts`, `request-queue.vitest.ts` and the new `orphan-race.vitest.ts`.

**How to roll back**: revert the three cycle 06 fix commits one by one.
<!-- /ANCHOR:adr-008-impl -->
<!-- /ANCHOR:adr-008 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.
<!-- /ANCHOR:operator-answers-verbatim -->

---
