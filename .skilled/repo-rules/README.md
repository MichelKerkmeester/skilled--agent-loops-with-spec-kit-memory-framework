---
title: "Repo Rules: Reply Rules and Their Cards"
description: "The reply rules AGENTS.md Gate 6 applies to every substantive reply, the cards the session brief carries for them and how to add or change one."
trigger_phrases:
  - "repo rules folder"
  - "repo rule files"
  - "how a repo rule loads"
---

# Repo Rules: Reply Rules and Their Cards

> The reply rules every session applies, delivered as generated cards in the session brief and kept here in full.

---

## 1. OVERVIEW

This folder holds the repository's reply rules: how a reply reads, what a turn hands back when it ends, and how to report what you do not know. Each file is one rule. They fire on every substantive reply, not on one action, so they live here instead of inside a skill.

A rule that governs a specific action, such as a commit, a debugging loop or a delegation, lives in the references of the skill that owns that action. It loads when that skill does.

The rules sit below `AGENTS.md`. A rule may tighten what `AGENTS.md` says, but it never relaxes a hard blocker. Where the two disagree, `AGENTS.md` wins and the rule file is wrong.

---

## 2. HOW A RULE LOADS

Gate 6 in `AGENTS.md` applies the reply rules before every substantive reply, read-only turns included. The session-prime hook injects each rule's card into the session brief under a `## Reply Rules` heading, so a session carries them without a read. When no such section is in context, the agent loads the three full rules from this folder instead. A card that does not settle a question points at its full rule.

Each card lives in [`cards/`](./cards/) and is generated from its rule, never edited by hand. It copies the rule's **Fires when**, **The rule** and self-check sections byte for byte.

Every rule file has the same shape:

- **Frontmatter** with a title, a description, trigger phrases, an importance tier, a context type and a version.
- **Fires when**, a list of the moments the rule applies.
- **The rule**, the rule itself in a few lines.
- **Numbered sections** that expand it, closing with a self-check.

---

## 3. FILES

The folder is flat apart from `cards/`. The table below says what each rule covers.

| File | Covers |
|---|---|
| [`communication.md`](./communication.md) | How a reply reads, from answer first to plain sentences |
| [`communication-handoff.md`](./communication-handoff.md) | What a turn hands back to the operator when it ends |
| [`uncertainty-and-honesty.md`](./uncertainty-and-honesty.md) | Confidence, unknowns and halting on a contradiction |
| [`cards/`](./cards/) | One generated card per rule, injected into the session brief |

---

## 4. ADDING OR CHANGING A RULE

Create, revise or retire a reply rule with `/create:repo-rule`. It writes the rule file and rebuilds its card in one pass.

> [!WARNING]
> A rule edited by hand reaches sessions only through its card. Rebuild the cards after any change, or the brief keeps carrying the old text and the checker fails on the stale card.

```bash
node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/build-rule-cards.cjs
node .skilled/skills/sk-doc/sk-create-repo-rule/scripts/check-repo-rules.cjs
```

Expected last line of the checker: `[repo-rules-check] RESULT: PASSED (7/7 checks)`. Its checks cover trigger phrases, frontmatter, links, section shape and card freshness. This README is not a rule, so the checker skips it.

---

## 5. RELATED RESOURCES

| Resource | Purpose |
|---|---|
| [`AGENTS.md`](../../AGENTS.md) | The hard blockers and gates every rule sits below, Gate 6 among them |
| [`sk-create-repo-rule`](../skills/sk-doc/sk-create-repo-rule/SKILL.md) | How a reply rule is written, carded and checked |
