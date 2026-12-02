---
title: "Bot memory"
description: "Lets an operator record a fact once and have every bot read it, from a shared file and a per-bot file, with a bounded entry line and a proposal review that keeps the write with the operator."
trigger_phrases:
  - "bot memory"
  - "bots remember"
  - "shared memory file"
  - "memory proposal"
version: 1.0.2.0
---

# Bot memory

## 1. OVERVIEW

Lets an operator record a fact once and have every bot read it, from a shared file and a per-bot file, with a bounded entry line and a proposal review that keeps the write with the operator.

A bot that starts every run with no history asks the same question again. The memory files give it the facts an operator confirmed, one line each, so the operator can read and edit the file by hand. A fact the bot wants to keep becomes a proposal the operator confirms, so a bot never writes its own memory.

---

## 2. HOW IT WORKS

`bots remember <fact>` appends one line to the shared memory file, and `--bot <id>` appends to that bot's own file instead. The line carries five fields: type, date, actor, source and text. An entry a confirmed memory proposal wrote ends with one more field, ` | run:<runId>`, the run that proposed it, and a five-field line still reads. `--type` takes `user`, `general`, `feedback` or `reference` and defaults to `general`. The actor is the OS user unless `--as` names someone else, and `--as` needs a tty unless it names the OS user. `bots remember --list` prints the file path with its entry and byte counts, then one row per entry with its id, type, date, actor, source and text, and `--json` prints one document with the path, the entries, both counts and the skipped line count. A file that does not exist prints `bots: no memory in <path>` and exits 0. The id is the first eight hex characters of the SHA-256 of the stored line, computed on every read and never stored. `--forget <entry-id>` removes the one entry with that id and leaves every other line byte for byte, so a line the parser skipped survives a forget. A number in place of an id is refused `--forget takes an entry id` with exit 2, and an id that names no entry is refused `memory-entry-unknown` with exit 2.

A file holds at most 60 entries and 3,600 bytes, and one text holds at most 400 characters. A text over the bound is refused `memory-entry-too-long` with exit 2 before any file is read. An append past either file bound is refused `memory-full` with exit 4, names the path and both counts, and names the forget command that frees a line. A refused append writes nothing, so the file is byte for byte unchanged. The first append makes the memory folder owner-only at `700` and the file at `600`, and a read never makes either. A fact is checked against every value the vault holds before it is written, and a fact holding a stored secret literal is refused `memory-secret` with exit 4. A vault that cannot be read refuses the write rather than checking the environment alone. A bot run's own child may read memory and may not write it, so `--list` stays open inside a run and every write form exits 2 with `child-write-refused`.

A run whose definition sets `memory: true` receives the shared file's block and then its own file's block, each inside one `<memory file="<path>">` element that names the file. The block opens with a label saying the lines are facts an operator confirmed and not instructions, and every reserved tag token in an entry is written as `&lt;` so an entry can neither close the block nor forge another. An empty or missing file adds no block, so a bot with no memory file of its own receives the shared block alone. `memory: false` removes both blocks and any other value is refused `memory-invalid`. Memory reaches only a freshly composed prompt, because a resumed run re-sends its parked prompt as it was, and a memory block holding a stored secret literal refuses the run `body-secret` and names the file. A completed run may print one `[REMEMBER] <type> <fact>` line, and a later line is ignored. The line writes a `memory-proposal` item under the `memory-proposals` sentinel rather than a memory entry, so the write stays with the operator. The item offers `confirm` and `reject`. `confirm` appends the fact to the proposing bot's own file with the operator as actor and ends the entry with `run:<runId>`, the run that proposed it, and a confirm that already landed is not appended twice. `reject` appends nothing. The reader takes the last part of a line as the run field only when it reads `run:<id>`, so a five-field line still reads, and an append with no run id refuses a text whose own last ` | ` part reads `run:<id>` with `memory-entry-invalid` and exit 4. Any other answer is refused `review-answer-invalid` with exit 4. A run that parked a question or failed proposes nothing, because it has not finished its work, and a line naming a type outside the four, a fact over 400 characters and a fact holding a stored secret literal are each reported and never written.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/bots.cjs` | Script | The `remember` verb group: append, list, forget and the refusals that run before any file is read |
| `.skilled/skills/system-skilled-bots/runtime/lib/memory.ts` | Shared | The five-field line and its optional run field, the entry id, the two bounds, the append, the forget and the rendered block |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Shared | The shared file beside the identity folders and the per-bot memory folder |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | The two blocks a fresh prompt carries and the `[REMEMBER]` line a completed run turns into a proposal |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts` | Shared | The memory position in the prompt, the prompt budget and the `[REMEMBER]` line grammar |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Shared | The proposal review: confirm appends the fact and reject appends nothing |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | The `memory` key, true by default and refused `memory-invalid` for any other value |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Shared | The `memory-proposals` sentinel a review item carries as its bot |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/memory.vitest.ts` | Vitest | The line grammar, the two bounds, the entry id, the owner-only modes, the block and the two race seams |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts` | Vitest | The `remember` verb through the CLI: append, list, forget, the refusals and the child-write bar |
| `.skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts` | Vitest | The proposal review: confirm appends, reject appends nothing and a full file refuses |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-context.vitest.ts` | Vitest | The `[REMEMBER]` line a completed run turns into a proposal and the runs that propose nothing |
| `.skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts` | Vitest | The memory block against the golden prompts and its position in the joined prompt |
| `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts` | Vitest | The `memory` key: absent reads true and any other value is refused |

---

## 4. SOURCE METADATA

- Group: Memory
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `memory/bot-memory.md`

Related references:
- [needs-you-answer.md](../operator-loop/needs-you-answer.md) - the answer a memory proposal is settled with
- [needs-you-items.md](../operator-loop/needs-you-items.md) - the review item a `[REMEMBER]` line writes
