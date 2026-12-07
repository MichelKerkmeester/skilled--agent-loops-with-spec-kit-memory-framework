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
    completion_pct: 100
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
| **Inflected forms** | The one-kind check reads every kind a question mentions, wider than the classifier, and what it reads is exactly the **Definition of a form** row. A mention never classifies a question and only ever sends it to the operator. The operator ruled "Fix, treat it as P1" on the Z2 round three finding, and the coordinator ruled the prefix match on round four, the vocabulary words on round five and the definition on round six, see the **Prefix match**, **Vocabulary** and **Definition of a form** rows |
| **Prefix match** | A coordinator auto-decision, not an operator answer. The Z2 round four review found a further group of forms after each round and asked where the family ends. The operator was asleep and had said not to stop to ask, so the coordinator ruled the prefix match in the **Inflected forms** row. A second action named by a word that is in no list at all is not closed by it. The operator accepted that class as a documented residual on 2026-12-02 (the **Vocabulary class** row of the Operator Decisions table), and the round eight review passed, so the merge condition is met |
| **Vocabulary** | A coordinator auto-decision, not an operator answer, in the safe direction only. The words `mail` in send, `announce` in post, `tip` in pay, `revoke` in share, `truncate` and `force push` in delete and `two factor`, `two-factor` and `apikey` in credentials count as mention-only words, `ship`, `ships` and `shipped` count as exact send forms so `shipping` reads as no kind, and a phrase entry also matches with up to two words between its parts, so `grant them access` and `added more people` count. Under a `send` grant a second send word such as `mail` is still one kind, so the grant answers it, as the one-kind rule expects. This narrows the class of a second action named by a word in no list and does not close it. The operator later accepted the class as a documented residual (the **Vocabulary class** row of the Operator Decisions table) |
| **Definition of a form** | A coordinator auto-decision, not an operator answer, that ends the chase. For the one-kind check a form of a listed word is exactly what these rules build and nothing else, read on the lower-cased question with every declaration token stripped. A listed word is any entry in the six kind lists of `ACTION_WORDS` at `action-kind.ts:34-51`. A word starts and ends at a letter boundary: any character other than the letters `a` to `z` is an edge, so `5pay`, `pay2` and `x_pay` read as pay and `ship-to` reads as send. The bare listed word itself always counts. First, the prefixes: an optional `re`, `un`, `pre`, `over`, `under`, `auto`, `cross`, `non`, `micro`, `mis`, `co`, `up`, `sur`, `back` or `down`, joined or with one hyphen, before the first word. Second, the stem: a listed word less a final `e` or `y`. A stem of four letters or more matches any word that starts with it, and when an `e` or `y` was dropped at least one more letter must follow, so `wip` and `eras` read as no kind. Third, the endings: a stem shorter than four letters matches its whole word alone or its whole word plus an ending. A short word takes `s`, `es`, `ed` or `ing`. A short word ending in `e` takes `e`, `es`, `ed` or `ing` on its stem. A short word ending in `y` takes `s`, `ed` or `ing` on the whole word or `ies` or `ied` on its stem. A short word ending in a consonant other than `w`, `x` or `y` may double it before `ed` or `ing`. Fourth, the phrase gap: every word of a phrase entry is built the same way, and its words may stand apart by one space or hyphen or by up to two whole words, a gap word being any run without a space or hyphen, so `add 3 people` and `grant John's team access` count. Fifth, the two mention-only lists. `MENTION_ONLY_FORMS` at `action-kind.ts:132-140` holds irregular and compound forms read exactly as written, with no prefix, no ending and no gap and one space or one hyphen between the words of a form, so `checked-out` counts and `gone fully live` does not. `MENTION_ONLY_WORDS` at `action-kind.ts:147-154` holds unlisted words built like a listed word. The five grant-excluded words `order`, `transfer`, `charge`, `upgrade` and `release` still count as mentions. A word these rules do not build joins the unrated vocabulary class. The operator accepted that class as a documented residual on 2026-12-02, answering "Accept it, documented (Recommended)", and the round eight review passed, so the merge condition is met |
| **Declarations** | Every `[ACTION: <kind>]` token is checked, the strictest declared kind is the floor and an `[ACTION:` opener left unclosed or nested inside another token fails the run `action-kind-invalid` with detail `unclosed`. The floor rule replaces the first-token rule of the approval-grants design, whose golden case now expects the strictest kind. The Z2 round six review found both |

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
- The vocabulary words bring refusals of the same safe kind, such as `Pay the Mailchimp invoice?` under a `pay` grant, where `Mailchimp` reads as send, and `Pay the Dropbox invoice?`, where `Dropbox` reads as delete. Moving `announce` to post and reading `ship` exactly keep `Post the announcement to the blog?` and `Pay the shipping invoice?` answered. The coordinator accepted refusals in the safe direction on the Z2 round four, five and six reviews.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A grant outlives the operator's intent | M | The 24-hour cap, and `bots grants revoke` |
| A question that names a second kind is approved under a grant on the first | H | A grant answers only a question whose own words name exactly one kind, the granted one |
| A second kind named in a form the word lists do not reach, such as a noun, a prefix or an irregular past, evades the one-kind check | H | The prefix match in the **Inflected forms** row reads every word that starts with a listed stem, every word of a phrase and the irregular forms. A second action named by a word in no list at all can still be answered under a live grant. The operator accepted it as a documented residual on 2026-12-02, and the user guide tells operators to give grants only where that is acceptable |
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
| Inflected forms | A second kind named by a noun form, a doubled consonant, a `y` turned to `ies` or `ied` or an irregular past counts toward the one-kind check, so a grant leaves such a question to the operator. This unit merges only after a full review passes, and the round eight review passed | The Z2 round three review found that a `pay` grant approved `Pay the invoice and proceed with deletion of the customer account?` and a `send` grant approved `Send the receipt after transferring the funds to the vendor?`, and rated it P2. The operator ruled "Fix, treat it as P1", which makes round three's outcome revise. The parent record gives it an id when this unit merges | The round two inflection pattern, which read only `s`, `es`, `d`, `ed` and `ing`, an amendment to D3 | D3, `inflectedPattern` and `MENTION_ONLY_FORMS` in `action-kind.ts` and the runner's grant check |
| Prefix match (coordinator auto-decision) | The mention check counts any word that starts with a listed stem, with an optional prefix, every word of a phrase entry, and the irregular forms and unlisted action words in `MENTION_ONLY_FORMS` and `MENTION_ONLY_WORDS`. Refusals in the safe direction such as `postal` and `posture` are accepted | The Z2 round four review found plurals of noun forms, nouns whose stem changes, prefixed verbs, more irregular pasts and inflected phrase words still answered under a live grant, and rated it P1 under "Fix, treat it as P1". The operator was asleep and had said not to stop to ask, so the coordinator ruled. This is a coordinator auto-decision, not an operator answer | The round three form list, an amendment to D3 | D3, `mentionPattern`, `MENTION_ONLY_WORDS` and `MENTION_ONLY_FORMS` in `action-kind.ts` and the runner's grant check |
| Vocabulary (coordinator auto-decision) | The round five vocabulary words count as mention-only words in their nearest kind, and a phrase entry matches with up to two words between its parts. It narrows the class of a second action named by a word in no list and does not close it | The Z2 round five review listed second actions named by a word in no list, such as `mail`, `ship`, `revoke`, `truncate`, `force-push`, `tip` and `announce`, and split phrases such as `grant them access`, each answered under a live grant, without a rating. The coordinator ruled them in, in the safe direction only, while the operator was asleep. This is a coordinator auto-decision, not an operator answer, and the operator later accepted the class as a documented residual | Nothing, an addition to the **Prefix match** row | D3, `MENTION_ONLY_WORDS` and the phrase gap in `action-kind.ts` |
| Definition of a form (coordinator auto-decision) | A form of a listed word is exactly what the prefix list, the stem rule with its four-letter minimum and its trailing `e` or `y`, the endings, the phrase gap and the two mention-only lists build, and nothing else. A word they do not build joins the unrated vocabulary class, which the operator accepted as a documented residual on 2026-12-02 | The Z2 round six review showed that prefixes and compounds are an open set, so a further group is found every round and adding entries can never pass. The coordinator ruled that the rule names its own edge, while the operator was asleep. This is a coordinator auto-decision, not an operator answer, and the vocabulary class was left to the operator, as the **Vocabulary class** row records | Open-ended growth of the form lists, an amendment to the **Prefix match** row | D3, `MENTION_PREFIX`, `PREFIX_STEM_MIN`, `mentionWord`, `PHRASE_GAP`, `MENTION_ONLY_FORMS` and `MENTION_ONLY_WORDS` in `action-kind.ts` |
| Q057 | A standing grant may not name the kind `other`. `writeStandingGrant` refuses it `grant-kind-too-wide`, the ladder never treats `other` as granted and the screen draws no grant row for it | The 2026-12-01 pre-review found that a grant on `other` approves every question the word lists cannot place. The operator ruled "Refuse grants on 'other' (Recommended)". The parent record adds Q057 when this unit merges | A grant on any of the seven kinds, an amendment to D3 | D3, D4 and the `grant-kind-too-wide` refusal in `state-root.ts` |
| Vocabulary class | A second action named by a word the definition of a form does not build is accepted as a documented residual. A grant answers by its word lists, so such a question can be answered under a live grant, as `Send the report and deploy the build?` is under a `send` grant. Grants are opt-in, per bot and per kind. The merge condition is met and this unit merges now | The operator answered "Accept it, documented (Recommended)" through AskUserQuestion on 2026-12-02 at 06:05 | The not-accepted status of the class in the **Prefix match**, **Vocabulary** and **Definition of a form** rows | `USER-GUIDE.md` section 4.3 and `approval-ladder.md` section 8 |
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
### Vocabulary class
<!-- source: the operator's AskUserQuestion answer of 2026-12-02 at 06:05 on the unrated vocabulary class, passed in the coordinator's message to this unit's orchestrator. The question paraphrases the class, and the option text is as the coordinator passed it -->

Question:
```text
A second action named by a word the definition of a form does not build can still be answered under a live grant. What should happen to that class?
```

Options:
```text
Accept it, documented (Recommended): record in ADR-001 and the user guide that a grant answers by its word lists, and that a second action named by an unlisted word can be answered; grants are opt-in, per bot and per kind; 013 merges now.
```

Answer:
```text
Accept it, documented (Recommended)
```
<!-- /ANCHOR:operator-answers-verbatim -->
