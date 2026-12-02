---
title: "Decision Record: Phase 13: grants-and-skills"
description: "The operator decision on how wide a standing grant is, with the cap and the names the orchestrator chose."
trigger_phrases:
  - "013-grants-and-skills operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-12-01T00:00:00Z"
    last_updated_by: "018-013-worker"
    recent_action: "Recorded ADR-001, the grant scope from Q040"
    next_safe_action: "Build the grant store and verbs"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-013-dr"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---

# Decision Record: Phase 13: grants-and-skills

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: A standing grant covers one bot and one action kind, and it always expires

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-11-29 |
| **Deciders** | The operator chose the scope (Q040). The orchestrator chose the cap and the names |
| **Scope** | One bot and one action kind, for any target. The operator's answer was "Bot + kind, with expiry" (Q040) |
| **Cap** | Every grant carries an expiry of 1 to 24 hours, and there is no grant without one. The 24-hour cap is the orchestrator's default, not the operator's, so it is revisable in this record |
| **Defaults** | `bots answer <item-id> <text> --scope always --expires <hours>` gives a grant. `bots grants list [--json]` lists live grants and `bots grants revoke <grant-id>` revokes one, and both are refused inside a bot run. The refusals are `grant-expiry-required` and `grant-expiry-over-cap`. A grant on the kind `other` is refused `grant-kind-too-wide` (Q057). The screen's grant row asks for one hour, the shortest grant, so `GRANT_HOURS` is 1. The approval prompt offers the grant as row 2 of its numbered list, naming the kind, the bot and the expiry, and row 2 opens a confirm line with no letter key. These are the orchestrator's defaults, revisable in this record |
| **Excluded words** | The words `order`, `transfer`, `charge`, `upgrade` and `release` still classify a question's kind, but they can never be the reason a grant answers. A question placed in its kind only by one of them goes to the operator. The operator ruled "Exclude them from grants (Recommended)" on the Z2 round two finding about common words |
| **One kind only** | A grant answers a question only when the question's own words, with every declaration token stripped, name exactly one kind, and that kind is the granted one. A question that names two kinds goes to the operator as a normal needs-you item, and so does a kind only the bot's `[ACTION: <kind>]` declaration reached. The operator ruled "Exactly one kind (Recommended)" on the Z2 round one finding about mixed questions. The declaration rule is the coordinator's ruling on the finding about declared kinds, which composes with it |
| **Inflected forms** | The one-kind check reads every kind a question mentions, wider than the classifier. A word that starts with a listed word's stem counts, the stem being the word less a final `e` or `y`, so `deletions`, `notification` and `transferring` count, and an optional prefix `re`, `un`, `pre`, `over`, `under`, `auto`, `cross`, `non`, `micro`, `mis` or `co` may come first, as in `resend`, `autopay` and `nonpayment`. Every word of a phrase entry is read the same way, with up to two words between its parts, as in `granting access`, `going live` and `grant them access`. A stem shorter than four letters counts only as its whole word plus an ending, so `pay` never reads `payload`, and the stem alone of a word ending in `e` or `y` never counts, so `wip` and `eras` are not delete words. Irregular and compound forms such as `paid`, `repaid`, `resent`, `withdrew`, `went live`, `gone live`, `payoff` and `buyout` are read exactly as written, so `present` is not `sent`. Words the classifier does not list such as `drop`, `destruct`, `cancel`, `wire` and `e-mail` count as mentions only. A mention never classifies a question and only ever sends it to the operator. The operator ruled "Fix, treat it as P1" on the Z2 round three finding, and the coordinator ruled the prefix match on the round four finding and the vocabulary words on round five, see the **Prefix match** and **Vocabulary** rows |
| **Prefix match** | A coordinator auto-decision, not an operator answer. The Z2 round four review found a further group of forms after each round and asked where the family ends. The operator was asleep and had said not to stop to ask, so the coordinator ruled the prefix match in the **Inflected forms** row. A second action named by a word that is in no list at all is not closed by it and is not accepted. It waits on the operator's ruling, and this unit merges only after that ruling and a full review that passes |
| **Vocabulary** | A coordinator auto-decision, not an operator answer, in the safe direction only. The words `mail`, `ship` and `announce` in send, `tip` in pay, `revoke` in share, `truncate` and `force push` in delete and `two factor`, `two-factor` and `apikey` in credentials count as mention-only words, and a phrase entry also matches with up to two words between its parts, so `grant them access` and `added more people` count. This narrows the class of a second action named by a word in no list and does not close it. The class stays unaccepted and waits on the operator's ruling |

---

<!-- ANCHOR:adr-001-context -->
### Context

The 018 plan opened IO-31 on a recorded operator answer. The earlier approval-grants packet recorded at `006-approval-grants/spec.md:204` that "Bot plus kind is too wide, because one allow on one delete would open every delete that bot makes", and refused standing grants as `grant-scope-unsupported`.

The operator answered the IO-31 question "how wide is a standing grant?" with "Bot + kind, with expiry" through AskUserQuestion on 2026-11-29, recorded as Q040 in the parent decision record. That answer overrides the 006 scope. This phase asks the operator nothing again.

### Constraints

- Every grant expires, and there is no grant without one.
- The cap is 24 hours.
- Both grant verbs and the grant answer are refused inside a bot run.
- A grant never names the kind `other`, which covers every question the word lists cannot place (Q057).
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: a grant for one bot and one action kind, for any target, that always expires within 24 hours.

**How it works**: a grant store under the state root holds each grant. A rung of the approval ladder reads it, so a live grant stops that bot's next item of that kind from asking, and an expired or revoked grant lets it ask again.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Bot plus kind, with expiry (chosen)** | the operator's answer, one grant covers the repeat asks of one bot | it covers every target of that kind for the grant's life | 8/10 |
| Bot plus kind plus target (the 006 scope) | narrowest | a new target asks again, so it saves little | 5/10 |
| No standing grant (the 006 refusal) | no standing risk | every item asks every time | 3/10 |

**Why this one**: the operator chose it, and the expiry and the 24-hour cap bound the risk 006 named.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- Repeat asks of one bot and one kind stop for the grant's life.

**What it costs**:
- A grant covers any target of its kind. Mitigation: the expiry, the cap, list and revoke.
- Some unrelated words read as a mention and send a question to the operator, a refusal in the safe direction: `postal`, `posture`, `postgres`, `postpone`, `archival`, `shareholder`, `commentary`, `replace`, `replay`, `shard`, `sharp` and `dropdown` among them. A mention never classifies, so a wrong mention can only refuse and never hides a kind. The coordinator accepted these refusals on the Z2 round four review.
- The round five additions bring refusals of the same safe kind, such as `Tweet the launch announcement?` under a `post` grant, where `announcement` reads as send, and `Pay the Dropbox invoice?` under a `pay` grant, where `Dropbox` reads as delete. The coordinator accepted refusals in the safe direction on the Z2 round four and round five reviews.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A grant outlives the operator's intent | M | The 24-hour cap, and `bots grants revoke` |
| A question that names a second kind is approved under a grant on the first | H | A grant answers only a question whose own words name exactly one kind, the granted one |
| A second kind named in a form the word lists do not reach, such as a noun, a prefix or an irregular past, evades the one-kind check | H | The prefix match in the **Inflected forms** row reads every word that starts with a listed stem, every word of a phrase and the irregular forms. A second action named by a word in no list at all is open, not accepted: it waits on the operator's ruling, and this unit merges only after that ruling and a full review that passes |
| A common word places an unrelated question in a granted kind, as `In order to free space, shall I drop the users table?` reads as `pay` | H | The five words with a common sense outside their kind never earn a grant |
| A bot's declaration lifts a question the words do not place into a granted kind | H | The words alone must name the granted kind, so a declaration raises the item's kind and never earns a grant |
| The resume chain has no bound: a resumed run that asks the same kind again is answered again, one more run per drain pass | M | The chain ends with the grant, at most 24 hours after it was given, and `bots grants revoke` ends it at once. The Z2 round one review ruled this no finding and asked that it be recorded here |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | IO-31 was open, and an operator who expects a standing allow is refused today |
| 2 | **Beyond Local Maxima?** | PASS | Three scopes were weighed, the 006 scope and its refusal among them |
| 3 | **Sufficient?** | PASS | One grant store, one ladder rung, the answer flag and two verbs |
| 4 | **Fits Goal?** | PASS | The phase's D3 and D4 name the same bot and kind scope |
| 5 | **Open Horizons?** | PASS | The cap is marked revisable, so a longer cap changes here and needs no new record |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- The grant store under the state root.
- The ladder rung that reads it, the answer flag, the two grant verbs and the prompt's grant row.

**How to roll back**: revert the commits that add them, newest first. The grant store is a new folder, so a revert leaves no reader of it.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| ADR-001 | One bot and one action kind for any target, and every grant expires (Q040) | The operator answered "Bot + kind, with expiry" through AskUserQuestion on 2026-11-29 | `006-approval-grants/spec.md:204` and its `grant-scope-unsupported` refusal | D2, D3, D4 and REQ-003 to REQ-009 |
| Q051 | A confirm on a skill proposal whose name already holds a skill refuses `skill-exists` before anything is written. The item stays open, so a reject still settles it. Replacing a skill is not built | The 2026-12-01 pre-review found that a confirm on `Propose skill sk-code?` replaced the hub's SKILL.md with no copy kept, while the question never said replace. The operator ruled "Refuse existing names." The parent record adds Q051 when this unit merges | The install branch that overwrote an existing SKILL.md, an amendment to D1 | D1, REQ-001 and the `skill-exists` refusal in `answer.ts` |
| One kind only | A standing grant answers only a question whose own words name exactly one kind, the granted kind. A question naming two kinds, or a kind only the bot's declaration reached, goes to the operator | The Z2 round one review found that a `pay` grant approved `Pay the invoice and delete the customer account?`, and that a `send` declaration let a `send` grant approve a question the words did not place. The operator ruled "Exactly one kind (Recommended)" for the first, and the coordinator ruled that the second composes with it. The parent record gives it an id when this unit merges | A grant answering every question its kind was classified as, an amendment to D3 | D3 and the runner's grant check |
| Excluded words | `order`, `transfer`, `charge`, `upgrade` and `release` classify a question but never earn it a grant. A question placed only by one of them goes to the operator | The Z2 round two review found that `order` made a question about dropping a table a `pay`, `transfer` made moving a database a `pay` and `release` made releasing a lock a `post`, each approved under a grant on that kind. The operator ruled "Exclude them from grants (Recommended)". The parent record gives it an id when this unit merges | A grant answering through any listed word, an amendment to D3 | D3, `GRANT_EXCLUDED_WORDS` in `action-kind.ts` and the runner's grant check |
| Inflected forms | A second kind named by a noun form, a doubled consonant, a `y` turned to `ies` or `ied` or an irregular past counts toward the one-kind check, so a grant leaves such a question to the operator. This unit merges only after a full round four review passes | The Z2 round three review found that a `pay` grant approved `Pay the invoice and proceed with deletion of the customer account?` and a `send` grant approved `Send the receipt after transferring the funds to the vendor?`, and rated it P2. The operator ruled "Fix, treat it as P1", which makes round three's outcome revise. The parent record gives it an id when this unit merges | The round two inflection pattern, which read only `s`, `es`, `d`, `ed` and `ing`, an amendment to D3 | D3, `inflectedPattern` and `MENTION_ONLY_FORMS` in `action-kind.ts` and the runner's grant check |
| Prefix match (coordinator auto-decision) | The mention check counts any word that starts with a listed stem, with an optional prefix, every word of a phrase entry, and the irregular forms and unlisted action words in `MENTION_ONLY_FORMS` and `MENTION_ONLY_WORDS`. Refusals in the safe direction such as `postal` and `posture` are accepted | The Z2 round four review found plurals of noun forms, nouns whose stem changes, prefixed verbs, more irregular pasts and inflected phrase words still answered under a live grant, and rated it P1 under "Fix, treat it as P1". The operator was asleep and had said not to stop to ask, so the coordinator ruled. This is a coordinator auto-decision, not an operator answer | The round three form list, an amendment to D3 | D3, `mentionPattern`, `MENTION_ONLY_WORDS` and `MENTION_ONLY_FORMS` in `action-kind.ts` and the runner's grant check |
| Vocabulary (coordinator auto-decision) | The round five vocabulary words count as mention-only words in their nearest kind, and a phrase entry matches with up to two words between its parts. It narrows the class of a second action named by a word in no list and does not close it | The Z2 round five review listed second actions named by a word in no list, such as `mail`, `ship`, `revoke`, `truncate`, `force-push`, `tip` and `announce`, and split phrases such as `grant them access`, each answered under a live grant, without a rating. The coordinator ruled them in, in the safe direction only, while the operator was asleep. This is a coordinator auto-decision, not an operator answer, and the class still waits on the operator | Nothing, an addition to the **Prefix match** row | D3, `MENTION_ONLY_WORDS` and the phrase gap in `action-kind.ts` |
| Q057 | A standing grant may not name the kind `other`. `writeStandingGrant` refuses it `grant-kind-too-wide`, the ladder never treats `other` as granted and the screen draws no grant row for it | The 2026-12-01 pre-review found that a grant on `other` approves every question the word lists cannot place. The operator ruled "Refuse grants on 'other' (Recommended)". The parent record adds Q057 when this unit merges | A grant on any of the seven kinds, an amendment to D3 | D3, D4 and the `grant-kind-too-wide` refusal in `state-root.ts` |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision.

### ADR-001
<!-- source: the operator's AskUserQuestion answer of 2026-11-29, recorded by the parent decision-record.md as Q040 and copied here. The question paraphrases the exchange and the full option list was not passed to this record -->

Question:
```text
IO-31: how wide is a standing grant?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Bot + kind, with expiry
```
### Q051
<!-- source: the operator's ruling of 2026-12-01 on the pre-review's second finding, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the finding and the options were not passed to this record -->

Question:
```text
A confirm on a skill proposal whose name already holds a skill replaces that skill. What should such a confirm do?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Refuse existing names.
```
### Q057
<!-- source: the operator's AskUserQuestion answer of 2026-12-01 on the pre-review's finding about the kind other, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the finding and the full option list was not passed to this record -->

Question:
```text
May a standing grant name the fallback kind other, which approves every question the word lists cannot place?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Refuse grants on 'other' (Recommended)
```
### Excluded words
<!-- source: the operator's AskUserQuestion answer of 2026-12-01 on the Z2 round two finding about common list words, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the finding and the full option list was not passed to this record -->

Question:
```text
The words order, transfer, charge, upgrade and release place unrelated questions in a granted kind, such as "In order to free space, shall I drop the users table?" read as pay. What should a grant do with them?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Exclude them from grants (Recommended)
```
### One kind only
<!-- source: the operator's AskUserQuestion answer of 2026-12-01 on the Z2 round one finding about a question that names two kinds, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the finding and the full option list was not passed to this record -->

Question:
```text
A live pay grant approved "Pay the invoice and delete the customer account?". When should a grant answer a question that names more than one kind?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Exactly one kind (Recommended)
```
### Inflected forms
<!-- source: the operator's AskUserQuestion answer of 2026-12-01 on the Z2 round three finding about inflected forms, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the finding and the full option list was not passed to this record -->

Question:
```text
The Z2 round three review rated P2 that a second kind named by a noun form, a doubled consonant, a y turned to ies or ied or an irregular past still evades the one-kind check, so a live grant answers the question. How should it be treated?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Fix, treat it as P1
```
<!-- /ANCHOR:operator-answers-verbatim -->
