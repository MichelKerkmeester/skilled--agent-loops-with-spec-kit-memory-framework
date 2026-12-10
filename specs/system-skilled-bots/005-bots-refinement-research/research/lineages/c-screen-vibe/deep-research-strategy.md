# Deep Research Strategy - Lineage C (screen, chat and architecture)

## 1. OVERVIEW

### Purpose

Persistent brain for the `c-screen-vibe` research lineage: what to investigate, what worked, what failed, and where to focus next. Read by the iteration executor before any research action.

### Usage

- **Init:** this file holds Topic, Key Questions, Known Context, Non-Goals, Stop Conditions and Research Boundaries.
- **Per iteration:** the iteration executor reads Next Focus, writes `iterations/iteration-NNN.md`, records one record through the append gateway, and the reducer rewrites the machine-owned sections.
- **Mutability:** machine-owned sections are rewritten by `reduce-state.cjs`; prose sections above the fence are analyst-owned.

### Question Injection Surface

`inbox.jsonl` in this lineage directory carries the frontier rows dealt to this lineage. The reducer reads it on every reduce step.

---

## 2. TOPIC

Find where the system-skilled-bots skill (bot runtime, queue and drain, launchd and systemd scheduling, event intake, the bots CLI, the four /bots commands, the Rust terminal screen and chat) needs refining, upgrading or expanding, from repo evidence only. Each recommendation must name a concrete failure, cite path:line, say why the current design is not enough and give the smallest change. Do not reopen decisions in the 001, 003 and 004 decision records or re-propose fixes the 004 cycles shipped, unless new evidence contradicts them. Reject overengineering.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] Which chat-turn outcomes and screen-CLI contract cases (version skew, failed reads, daily tasks) does the Rust screen show wrongly, not at all, or force to the shell? Covers plan Q4, Q11 and Q12.
- [x] Do module boundaries still hold: is the CLI thin, have the four channel transports drifted, and which deep-loop imports could break bots with no failing bots test? Covers plan Q5, Q13 and Q14.
- [x] Does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin?
- [x] After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- Implementing any fix; this run reports findings only.
- Re-litigating decisions in `specs/system-skilled-bots/001-headless-bots-first-build/decision-record.md`, `003-openbot-parity-build/decision-record.md` and `004-continuous-improvement/decision-record.md`.
- Re-proposing work the `004-chat-ux-redesign` cycles already shipped (chat look, stop-and-progress line, own window and font, open-items fixes).
- Parity with every CLI verb. Only gaps that force a daily operator task back to the shell.
- Style, taste and naming preferences with no failure behind them.

---

## 5. STOP CONDITIONS

- The iteration cap (9) is reached: `stopPolicy` is `max-iterations`, so the loop stops there.
- Three trailing failed iterations.
- A focus whose every candidate direction is already listed under Exhausted Approaches.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- After a chat turn parks, which screen-side key reaches the answer flow and does the drawn notice name it?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the CLI's drain-line handling beside the screen's exit-code map put the two contracts side by side, which is what exposed the `retry` and `lost-claim` conflation. The `deferred` branch was the control that proved the CLI already knows the difference. (iteration 1)
- following one datum across the language seam (the progress line) and one policy across it (the outcome map) found both defects. Walking the seam rather than the file is what made the two copies visible. (iteration 2)
- reading the rejection predicate rather than its doc comment found the asymmetry, because the comment describes only the too-new case and the code agrees with it exactly. Reading the constant beside the spawn argv is what connected the bound to interpreter start-up. (iteration 3)
- searching for the consumer of a flag rather than for the flag found the shared retry policy. Each transport sets `retryable`, and the module that acts on it is the queue, so reading the transports alone would have suggested four policies. (iteration 4)
- following one keystroke instead of one file found the conflict. The screen's accept path had to be read to see whether the `@` survives, and that detail decides whether the collision is fatal or cosmetic. (iteration 5)
- starting from `is_notice` rather than from the reducer was faster, because one predicate decides the drawing of every chat line and its two cases are the whole taxonomy. (iteration 6)
- reading the key table rather than the notice code found the answer, because the capability and the discovery of it live in different files and only the key table shows both label and footer line. (iteration 7)
- asking which layer *draws real frames from a real exit code* collapsed four test files into one question, and the pty shim's hard-coded `'ok'` answered it in one read. Fetching the fixture list first showed the parked row is covered, which corrected iteration 1 instead of repeating it. (iteration 8)
- grepping for the one field that carries text between visits (`answer_drafts`) showed every writer at once, and two writers where four flows exist is what exposed the Esc loss. That is the same move as iteration 4's search for a flag's consumer. (iteration 9)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- nothing failed; `grep` on `keys/` for the answer flow needed a second pass because the action is named `NextNeedsYou`, not `answer`. (iteration 1)
- the first glob for step words failed on zsh option parsing, so the vocabulary search had to be re-run with `rg`. Q14's premise cost one workflow read to disprove, which was worth it because the plan presented it as an open gap. (iteration 2)
- two `rg` invocations used `-r`, which is `--replace`, so the matched token was rewritten in the output and looked like a different symbol. The lesson is to keep `rg` to `-n` and never `-r`. (iteration 3)
- a first attempt to list the files that mention `retryable` ran with a zsh glob that did not expand, so the command aborted and produced no list. Re-running against the directory fixed it. (iteration 4)
- the first reading of `parseAddress` suggested every `@` was an address, and only the pattern constant at `definition.ts:130` showed that a path-shaped token is refused rather than ignored. (iteration 5)
- an initial search for a `NoticeKey::Resend` handler in `update/chat.rs` found nothing, because the key is dispatched through a generic key event in `update/mod.rs`; the indirection had to be followed. (iteration 6)
- an initial search for a per-item answer key in the transcript assumed an action-bearing row and found none; the transcript really is text. (iteration 7)
- grepping the CLI vitest file for numeric exit-code literals returned nothing, because the codes are not written as literals anywhere in that file. The search was the wrong shape for the question, and the layer descriptions in finding 1 are what carry the coverage claim instead. (iteration 8)
- the first pass expected the decision records to hold a row about the notice and found none, which briefly read as a failed search. Reading the silence as evidence, then checking ADR-001 for the sentence's origin, turned it into finding 3 instead. (iteration 9)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send.

### A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap.

### A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability.

### A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642]. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642].

### A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029]. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029].

### Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch.

### Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`.

### Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean.

### Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI.

### Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding.

### None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved.

### Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it.

### Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred.

### Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35]. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35].

### Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable.

### Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here.

### Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034]. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034].

### Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533]. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533].

### Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope.

### Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608]. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608].
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608].

### Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only.

### Searching for a shared fixture for the progress line: none exists under the runtime test tree. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Searching for a shared fixture for the progress line: none exists under the runtime test tree.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching for a shared fixture for the progress line: none exists under the runtime test tree.

### The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands.

### The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it.

### The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item.

### Transport drift on dedupe: none. All four use the seen record keyed by the platform message id. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Transport drift on dedupe: none. All four use the seen record keyed by the platform message id.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Transport drift on dedupe: none. All four use the seen record keyed by the platform message id.

### Transport drift on retry: none. The queue is the only retry policy. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Transport drift on retry: none. The queue is the only retry policy.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Transport drift on retry: none. The queue is the only retry policy.

### Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position.

### Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal.

### Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it.

### Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement.

### Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- None definitively eliminated this iteration; the exit-code taxonomy is unfinished, not disproved. (iteration 1)
- Reading `screens/chat.rs` first: it draws rows from the state the reducer builds, so the outcome taxonomy had to be settled before drawing behaviour could be judged. Deferred. (iteration 1)
- Treating every non-zero exit as correct-by-design: the `deferred` branch proves the CLI already distinguishes "saved and queued" from "failed", so the conflated outcomes are a gap rather than a design position. (iteration 1)
- Looking for a second copy of the echo-off secret prompt: the CLI's raw-mode reader is injected into `channel-setup.ts` through its `promptSecret` seam, so one implementation serves both paths [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:80-88] [SOURCE: .skilled/bin/bots.cjs:2853-2854]. No finding. (iteration 2)
- Q14's premise that a deep-loop change reaches main without the bots suite: it does not. The workflow comment names the imports and the path filters cover the deep-loop runtime libraries the bots runtime imports [SOURCE: .github/workflows/bots-runtime.yml:1-13] [SOURCE: .github/workflows/bots-runtime.yml:20-24]. Reported here as a negative so a later iteration does not re-open it. (iteration 2)
- Searching for a shared fixture for the progress line: none exists under the runtime test tree. (iteration 2)
- The `deferredNotice` sentences as a boundary defect: the screen keys its waiting state on exit code 6, not on the sentence, so a reworded sentence cannot flip the drawn state [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:980-996]. Good as it stands. (iteration 2)
- A missing payload version on the CLI side: every payload carries `version: 1` [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/status.ts:642]. (iteration 3)
- Searching for a screen-side skew test that pairs a synthesized old payload with a new contract: none exists; the version tests cover the too-new direction only. (iteration 3)
- The hypothesis that the screen has no version handshake at all: it does. A payload version above the build's contract is refused with the two numbers, on every JSON surface [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:39-57]. Recorded as a negative so a later iteration does not re-open it. (iteration 3)
- Tuning the bound to a larger constant as a fix: that moves the failure without giving the operator a second attempt, so it is not the smallest change. (iteration 3)
- A loopback-port collision across identities as a defect: the WhatsApp listener port is one fixed constant [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:52], and the installer already treats that port as a host-wide resource it must hold [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/installer.ts:131]. Single-listener-per-host is the design, not a gap. (iteration 4)
- Looking for a per-transport retry loop to compare: there is none to compare, which is why the drift audit came back clean. (iteration 4)
- Reading a zero-delay retry into the back-off table: the first row is zero, but attempts are incremented before the send [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts:810-812], so the first failure reads the 5,000 ms row and the zero row is unreachable. (iteration 4)
- Transport drift on dedupe: none. All four use the seen record keyed by the platform message id. (iteration 4)
- Transport drift on retry: none. The queue is the only retry policy. (iteration 4)
- Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI. (iteration 5)
- Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here. (iteration 5)
- Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it. (iteration 5)
- A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send. (iteration 6)
- Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch. (iteration 6)
- Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034]. (iteration 6)
- A missing answer path in the screen: it is complete, from the key through the overlay's approve, deny and grant actions [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:5-8]. The gap is discovery and return, not capability. (iteration 7)
- Looking for a per-item answer key inside the transcript: the chat transcript is text, and no row carries an action. Every answer starts from the Inbox or from `Alt+N`. (iteration 7)
- Reading the help footer as an adequate notice: it is drawn on the help line, not the standing footer, so it is visible only while the help line shows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:533]. (iteration 7)
- Reading `tests/fixtures/payloads/README.md` as evidence of a non-success send path. It documents the payload knobs and the frames that consume them, and lists no exit-code coverage [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/README.md:28-35]. (iteration 8)
- Searching `tests/chat.rs` for an outcome-driven parked case. The file builds `Err(ChatError…)` only, so it pins error paths and never an `Ok` result carrying a failure code [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs:608]. (iteration 8)
- The pty layer as the cheapest place to close the gap: a case would need shim plumbing for the scenario plus a wait for a non-ok fixture, which is more machinery than the reducer test table in the next item. (iteration 8)
- Treating the golden frames as sufficient coverage of failure wording. They pin rendering, not the reducer's composition, and finding 3 shows the wording is a free-floating literal. (iteration 8)
- A screen-side gap in the answer routing itself. The key is bound, the action dispatches and the prompt opens [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:1029]. (iteration 9)
- Reopening 001 ADR-001's answer-by-CLI design. The sentence the screen copies is that decision's own wording, so only the screen-side naming is in scope. (iteration 9)
- Treating the shared Inbox landing as a defect. The doc comment names the shared landing as the goal, so proposing a chat-local answer prompt is redesign, not a refinement. (iteration 9)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

### Bounded Context Snapshot

- Frontier share: F-1-003 (chat-turn outcomes plus screen-CLI contract: version skew, failed reads, daily tasks; covers plan Q4, Q11, Q12) and F-1-006 (module boundaries: thin CLI, channel transports, deep-loop imports; covers plan Q5, Q13, Q14).
- The screen is a Rust crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui/` (`src/` for logic, `tests/` for pty and end-to-end). The CLI is one CommonJS file, `.skilled/bin/bots.cjs`. Shared runtime modules live in `.skilled/skills/system-skilled-bots/runtime/lib/`.
- Read-first list from the plan: `bots-tui/src/update/chat.rs`, `bots-tui/src/cli/write.rs`, `bots-tui/src/screens/chat.rs`, `bots-tui/src/cli/argv.rs`, `bots-tui/src/cli/read.rs`, `bots-tui/src/cli/parse.rs`, `runtime/lib/conversation.ts`, `runtime/lib/channel.ts` and its four transports, `runtime/tests/cli-chat.vitest.ts`, `runtime/tests/payload-contract.vitest.ts`, `runtime/tests/channel-conformance.vitest.ts`, `runtime/tests/import-closure.vitest.ts`.
- Already shipped by `004-chat-ux-redesign`: chat look closer to Claude Code and Warp, a stop-and-progress line, an own window with JetBrains Mono Nerd Font, and the 004 open-items fixes. Findings must not re-propose those.
- Recommendation bar (five parts): a concrete failure, a `path:line` citation, why the current design is not enough, the smallest change, and no overengineering.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 9
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- `research.md` ownership: this lineage writes its own `research.md`; the fan-out merge reads it
- Lifecycle branch: `new`
- Machine-owned sections: the reducer controls Sections 3, 6, 7-11A
- Question injection surface: `inbox.jsonl` in this lineage directory
- Canonical pause sentinel: `research/.deep-research-pause`
- Current generation: 1
- Started: 2026-12-09T21:41:01Z
