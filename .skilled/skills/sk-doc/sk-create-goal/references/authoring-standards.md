---
title: "Goal Authoring Standards"
description: "Reader checks for goal objectives, decisions, completion criteria, logs, voice and frontmatter."
trigger_phrases:
  - "goal authoring standards"
  - "goal objective check"
  - "goal criteria checkability"
  - "goal log and voice"
importance_tier: important
contextType: implementation
version: 1.0.4.0
---

# Goal Authoring Standards

Open this while a goal is being drafted or reviewed: each rule names the failure it prevents and the question that settles it.

---

## 1. OVERVIEW

### Purpose

The goal template defines the structure. These checks ask whether an authored goal states its purpose and records fixed choices. They also give a reader a way to judge completion. The [Human Voice Rules](../../sk-create-with-human-voice/references/hvr-rules.md) govern the prose.

### When to Use

- Writing or revising a packet `goal.md`.
- Deciding whether a completion criterion is self-contained.
- Reviewing a goal before it is handed to an operator.

---

## 2. OBJECTIVE

Rule: Write one sentence that says what the packet exists to accomplish. State its purpose. Leave methods and progress out.

Failure it prevents: A template placeholder or work update does not tell the reader what the packet is for.

Reader check: Can you tell what the packet exists to accomplish from this sentence alone, without reading a method or progress report? Yes or no.

Example: "Produce ten iterations of evidence-cited research on a numbered, searchable commit grammar for sk-git, on how a per-commit identifier is minted without collisions across branches, and on how 9,106 commits are rewritten and their citations remapped safely." (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:43`)

---

## 3. DECISIONS

Rule: Record the frozen choices that later work must honor. State each so a reader can test work against it. Changing a choice requires an amendment.

Failure it prevents: Unstated or movable choices let later work drift without a visible decision to change.

Reader check: Can you test later work against each listed choice, and would changing one require an amendment? Yes or no.

Example: "This phase produces findings only. No file outside research/ changes." (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:53`)

A Decisions row whose text contains `Loop:` followed by `list`, `rotation` or `graph` declares a loop. The row names the shape, a round cap (a number in digits or words such as `three` or `twenty-one`, immediately before `rounds`, `rotations`, `cycles`, `passes`, `generations`, `re-runs` or `re-reviews`, optionally preceded by `review`, with an optional bound phrase such as `at most` or `up to` before it, or the form `round 3 is the last`) and a no-progress exit. Write the cap after a `Cap:` or `Round cap:` key: the first key's count is the cap whatever else the row says, and a first key with no readable count refuses the row. Without a key, a round-type count wins over a count in `passes`, `re-runs` or `re-reviews`, and a row that names a round-type unit but no round-type count the grammar reads, or an unreadable round-type count before a readable one, is refused. The runner and the lint read the cap with the same grammar. Goal lint treats the row as a loop, so a goal with no cap or no exit anywhere in its Decisions and Completion Criteria is a blocking `loop_cap` finding. The runner is stricter: it refuses a Loop row that does not carry both itself. The loop's items live in `loop.md` beside `goal.md`, as documented in the [Loop Contract](../../../system-deep-loop/deep-loop/references/loop-contract.md). Example: `| D3 | Loop: rotation. Round cap: at most 3 rotations. No-progress exit: one full rotation with no fix stops and reports. |`

---

## 4. COMPLETION CRITERIA

Rule: Write three to seven criteria. Each criterion resolves to one observable result. It may state a command's exit code or a count. It may instead name an artifact. Keep every criterion checkable without opening another file, then copy the criteria verbatim into the objective.

Failure it prevents: A vague criterion or a check that depends on another file leaves completion open. A count that conflicts with the declared scope gives two different completion targets.

Reader check: Does the goal contain three to seven self-contained criteria with an explicit result, and does the objective repeat them verbatim? Yes or no.

Example: "research/lineages/deepseek/deep-research-state.jsonl holds 10 iteration records" (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:75`). This criterion names an artifact and a count.

### Review loops

Rule: When a decision or criterion repeats a review or a fix-and-review pass until no P0 or P1 is left, cap it in rounds or generations and give it an exit for a round that makes no progress. The exit keeps the unresolved findings as follow-ups. An iteration count does not cap the loop: it limits one review run, not how often the run repeats. The cap and the exit may sit in another decision or criterion of the same goal. A `/deep:loop` goal is the exception: keep both in its `Loop:` row, because the runner reads them only there.

Failure it prevents: An uncapped "review again until clean" ran one packet for 25 rounds. Each round reviewed the records of the round before it and found new P1s in them, so the loop never reached zero.

Reader check: Does every loop that runs until zero P0 or P1 name its round cap and its no-progress exit? Yes or no. `lint-goal-criteria.cjs` reads the Decisions and Completion Criteria sections, prints a `loop_cap` row for a loop that misses either and exits 1. Quoted or backticked wording and the log are not read.

Example: "The review runs again after each fix until a round reports 0 active P0 and 0 active P1, at most 3 rounds. When the P1 count does not fall the review stops and asks, and the remaining findings are recorded as follow-ups."

---

## 5. LOG

Rule: Record progress, evidence, deviations and findings only in the volatile log below the durable slice. Keep temporary status out of the objective, decisions and criteria.

Failure it prevents: Progress in the durable directive becomes stale as the work changes and can mislead a later reader about the packet's purpose or completion.

Reader check: Are all progress updates, evidence, deviations and findings below the log heading, with none in the durable directive? Yes or no.

Example: The progress row "| Phase opened | Pending | |" appears in the log (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:94`).

---

## 6. VOICE

Rule: Apply the Human Voice Rules to every sentence you author. Use plain, direct wording and support claims with specific evidence. Link to the voice standard instead of copying it here.

Failure it prevents: Vague or inflated prose hides what the packet requires and weakens the reader's ability to test its claims.

Reader check: Does each authored sentence read plainly under the Human Voice Rules, with claims backed by specific evidence? Yes or no.

Example: "This phase produces findings only. No file outside research/ changes." (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:53`)

---

## 7. FRONTMATTER

Rule: Keep the frontmatter to key-value lines between its opening and closing `---` fences, with no other `---` line inside it.

Failure it prevents: The frontmatter closes at its first `---` line after the opener. An inner one ends it early, and the keys after it reach the durable slice and the chat slice as goal text, where they count against the 4,000-character budget.

Reader check: Does the file hold exactly two `---` lines above its first heading, the opener and the closer? Yes or no. `check-goal.cjs` reports a break as a `frontmatter-fence` finding.

Example: The frontmatter opens at line 1 and closes at line 27, with no fence line between them (`specs/sk-git/commit-standards/001-crawlable-commit-history/001-research/goal.md:1-27`).
