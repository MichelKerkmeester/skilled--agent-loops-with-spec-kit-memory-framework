---
title: "Decision Tests: May This Rule Exist?"
description: "Four tests recovered from the phases that established them, deciding whether a proposed reply rule may exist at all and where its content belongs if it may not. Reproduces the ten refusals the rule set already made."
trigger_phrases:
  - "may this rule exist"
  - "reply rule or action rule"
  - "reply rule scope boundary"
  - "rule refusal test"
  - "where does this content belong"
importance_tier: important
contextType: reference
version: 1.1.4.0
---

# Decision Tests: May This Rule Exist?

Run these before writing anything. They decide **whether** a rule may exist, which is a
different question from how it should read — `rule-anatomy.md` answers that one, and only
matters once these four pass.

---

## 1. OVERVIEW

### Purpose

An admitted proposal becomes a rule file; a refused one moves to the surface that should
carry its content, or is recorded with its reason when no surface should.

### When to Use

- Before drafting a rule, and before refusing a request for one.
- When a proposal reads well but nobody can name what fails today without it.
- When content needs a home and it is unclear whether a rule file is the right one.

Each test is recovered from the phase record that established it, not restated from
memory.

---

## 2. THE REPLY SCOPE TEST

> **A reply rule rides in every session brief as a card and applies to every substantive
> reply. Content that governs a specific action, or that must bind as a hard blocker,
> cannot live in one.**

This is the test that decides most refusals, and it is the least intuitive, because a
rule can be correct, well-written, and still belong somewhere else entirely.

**Ask, in order:**

1. Must it bind as a hard blocker or a gate, whatever else is in context? **Yes** → it
   belongs in `AGENTS.md`. Refuse the rule.
2. Does it govern a specific action, such as a commit, a debugging loop, a dispatch or an
   edit to a skill hub? **Yes** → it belongs in the references of the skill that owns that
   action, added to that skill's `ROUTER.md` load set for the intent that fires it and to
   its `SKILL.md` references list. A reference no router loads is reachable only by a
   link. Refuse the rule.
3. Does it govern how a reply reads, what a turn hands back, or how a reply reports what
   it does not know? **Yes** → continue to test 2.

**Recovered from:** the research phase found 18 row-groups in `AGENTS.md` that could not
move down, and they "reduce to one property: always-loaded force." The adoption phase
applied it to refuse relocating Violation Recovery, whose trigger fires exactly when the
trigger-loaded path may already be broken. Later, seven of the ten rules in this folder
governed an action (scope, proof, restraint, diagnosis, risk, delegation and skill-hub
routing) and moved into the skills that own those actions, leaving only the reply rules.

**The instructive near-miss:** the communication rule moved almost entirely out of
`AGENTS.md` anyway, on an operator decision. It survives only because it fires on *every
substantive reply*, and `AGENTS.md` still keeps the two clauses that must bind
unconditionally. A total move needs a total trigger, or the content goes quiet.

---

## 3. THE SCOPE BOUNDARY TEST

> **The reply-rule set states what it is In and Out for. Out is not advisory.**

**In:** how a reply reads, what a turn hands back to the operator when it ends, and how
confidence and unknowns are reported, including the ask surface a question goes through.

**Out:** skill routing, workflow selection, spec-folder mechanics, the *mechanics* of
agent and CLI dispatch (which agent, which command, which model, which flags), and every
posture that governs an action, which test 1 already sent to its owning skill.

**Ask:** is the proposal routing, or is it reply posture?

- **Routing** → refuse. `AGENTS.md` §2 and the skills it routes to own it.
- **Reply posture** → continue to test 3.

**The line:** *which route to take is theirs; how the reply about it reads is ours.*

**Recovered from:** the scope statement the rule set has always carried, widened exactly
four times and every time deliberately: to admit delegation posture, then delivery, then
a narrow routing carve-out, then the ask-surface carve-out. The third admitted *verifying
wiring you changed* as an evidence obligation while still refusing *selecting* a route;
that obligation now lives with the evidence rule in its owning skill. A widening that
admitted selection would dissolve the boundary the set exists to hold.

**So the test did not get weaker.** A rule about which skill, command, model or flags to
pick is still refused here.

---

## 4. THE FOUR-PART REFUSAL TEST

A proposal must pass **all four** to become a rule file.

| # | Condition | Fails when |
|---|-----------|-----------|
| 1 | It is a **trigger-shaped cluster** | It is a single row, not a cluster. One row is a section in an existing rule |
| 2 | It has **no existing home** | Another rule already carries it, and the proposal is duplication |
| 3 | It is **not design-excluded** | Test 2 already refused it |
| 4 | It has a **Gate 6 anchor** | It does not fire on a substantive reply, so the gate that applies reply rules never reaches it |

**Recovered from:** the adoption phase used exactly this to refuse ten candidates —
gate-discipline, git/PR, communication-format, testing, security, memory, spec-folder,
skill-routing, delegation-mechanics, and collaboration.

**Reproduction check.** These four must still refuse all ten, for the same reasons. If a
candidate now passes, either the test has drifted or the set has changed and the change
must be deliberate.

---

## 5. THE RESTRAINT TEST

> **The rule set is subject to the restraint it asks of everything else.**

A set that grows because more rules feel thorough has failed the restraint it asks for.
Every reply rule rides in every session brief, so each one costs context on every turn.

**Ask:** what fails today without this rule?

- **Nothing concrete** → refuse. "Might need it", "best practice", and "for completeness"
  are the vocabulary that rule guards against.
- **A named failure** → the proposal is admissible; write it.

**Recovered from:** the research phase returned zero new rule files across five
iterations, and its single most valuable output was a **subtraction** — a duplicated
restraint ladder whose rung numbering contradicted the authoritative one.

**A review of a rule set that only adds has not reviewed it.**

---

## 6. WHERE IT GOES IF IT IS NOT A RULE

Refusing is not the end of the decision. Every refusal routes somewhere:

| Refused by | Belongs in |
|------------|-----------|
| Test 1, hard blocker | `AGENTS.md`, as a compressed row |
| Test 1, action rule | The references of the skill that owns the action, added to that skill's `ROUTER.md` load set and its `SKILL.md` references list |
| Test 2, routing | `AGENTS.md` §2, or the skill its router resolves |
| Test 3 part 1, single row | A section, not a file |
| Test 3 part 2, has a home | A new section inside the rule that already owns it |
| Test 4, restraint | Nowhere. Record the refusal with its reason so it is not re-proposed |

**Where the record lives:** the decision record of the spec packet that owns the rule
set for that repository. Spec folders are where this repository keeps refusal history,
diffed and archived with the work, and the rule files and their cards stay free of it.

**Record every refusal with the test it failed.** A declined proposal with a written
reason is what stops the same suggestion arriving next quarter with nobody remembering
why it was refused.

---

## 7. SELF-CHECK

- [ ] The proposal was tested against all four gates, in order, before any drafting.
- [ ] Test 1 was answered by asking whether the content is a hard blocker, an action rule or a reply rule.
- [ ] The scope boundary was quoted, not paraphrased, when it decided a refusal.
- [ ] The four-part test still refuses the ten candidates the set already declined.
- [ ] The restraint test was answered with a failure that happens today.
- [ ] A refusal names the test it failed and where the content goes instead.
