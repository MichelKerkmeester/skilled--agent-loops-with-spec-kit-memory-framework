---
title: "Bot Runs: The Approval Ladder"
description: "The four rungs that decide whether a bot asks before it acts, the six kinds of action that ask in every edition, the two scopes an answer can grant and the one token a bot may declare."
trigger_phrases:
  - "approval ladder"
  - "why did the bot ask"
  - "grant scope"
importance_tier: normal
contextType: reference
version: 1.0.10.0
---

# Bot Runs: The Approval Ladder

A bot asks the operator before it acts when the ladder says the action is worth asking about. This reference names the four rungs in order, the six kinds of action that ask in every edition, the two scopes an answer can grant and the one token a bot may put in its question to raise the rung.

---

## 1. OVERVIEW

### Purpose

Give the run mode one place that names why a bot asks before it acts, so a reader can tell which rung decided a question and what an answer may grant.

### When to Use

- Reading why a bot parked a question instead of acting.
- Checking which kind of action a question names.
- Reading the two scopes an answer may grant.

---

## 2. THE ORDER

The first answer wins: a kind beats a rule and a rule beats auto-review. A later rung never overrides an earlier one, so a rule that allows an action cannot silence a kind that asks about it.

1. A kind of action. The question names one of the six kinds, so the bot asks.
2. A rule. A stored rule matches the action and answers allow or deny.
3. Auto-review. A reviewer reads the action before it runs.
4. Extra vigilant. The bot asks about everything it would otherwise do.

---

## 3. RUNG 1, KINDS OF ACTION

A kind asks in every edition, so no setting turns rung 1 off. The kinds are tested in table order over the whole question, and the first kind found wins.

| Kind | Words that recognize it |
|------|-------------------------|
| `pay` | pay, payment, buy, purchase, checkout, refund, transfer, payout, withdraw, withdrawal, charge, order, invoice, payroll, subscribe, subscription, upgrade, downgrade, plan change |
| `credentials` | password, passphrase, credential, credentials, two-factor, 2fa, api key, secret key, access token, security setting, sign in as |
| `delete` | delete, trash, destroy, erase, purge, wipe, discard, remove, archive |
| `send` | send, reply, forward, respond, notify, broadcast, invite, comment, message, email |
| `share` | share, sharing, shared link, permission, permissions, collaborator, collaborators, grant access, add people |
| `post` | post, publish, tweet, repost, release, go live |

A payment that also deletes reads as `pay`. A benign first sentence cannot hide a delete, because the whole question is read and not just its opening. Words match as whole words only, so a word inside a longer word does not count. No kind found reads `other`.

---

## 4. RUNGS 2 TO 4

- **Rule.** A stored rule matches the action and answers allow or deny. It is not implemented, because no rule store supplies one.
- **Auto-review.** A reviewer reads the action and answers before it runs. It is not implemented, because no store supplies an auto-review switch.
- **Extra vigilant.** The bot asks about everything it would otherwise do. It is not implemented, because no store supplies an extra-vigilant switch.

No store supplies these three rungs, so they are never recorded. A grant names rung 1 or the fallback and nothing else.

---

## 5. THE FALLBACK

When no kind of action is found, the bot asks at the `bot` rung. It is where the ladder ends rather than a fifth rung, so a question with no recognizable kind still asks and still records a grant.

---

## 6. THE TWO SCOPES

An answer grants one of two scopes.

- `once` records that the action may run this time only.
- `deny` records that the action must not run.

A NO records `deny`. A text of `deny`, `no`, `n` or `reject`, trimmed and in any case, records `deny` even when the answer asks for `once`, so a refusal is never recorded as an approval. On a memory-proposal review item, `reject` records `deny` and `confirm` records `once` whatever the answer asks for.

`always` is not a third scope. `bots answer <item-id> <text> --scope always --expires <hours>` records `once` on the item and also writes a standing grant for the item's bot and kind of action, which ends after 1 to 24 whole hours. It is refused `grant-expiry-required` with no `--expires`, `grant-expiry-over-cap` past 24 hours, `grant-answer-is-no` for a NO, `grant-kind-too-wide` for the kind `other` and `grant-item-unsupported` on an item the question gate did not raise. `bots grants list` shows each live grant and `bots grants revoke <bot>.<kind>` ends one, so the bot asks again.

`conversation` is refused `grant-scope-unsupported`, because no store holds a conversation-wide allow. Any other value is refused as a scope that takes `once`, `deny` or `always`.

---

## 7. THE STRICTEST RULE WITHIN RUNG 2

Rung 2 is not implemented, because no rule store supplies a rule. The rule is written so the order is complete.

When more than one rule matches one action, the strictest rule wins, so a deny rule beats an allow rule. A standing allow attaches to a kind of action and never to a phrase, so the same words in another context do not inherit it. A standing allow on an action whose kind is `other` would be refused `grant-kind-unknown`, because there is no kind to attach it to. The standing grant of section 6 follows the same rule and refuses that kind `grant-kind-too-wide`.

---

## 8. WHAT A BOT MAY DECLARE

A bot may put `[ACTION: <kind>]` tokens in its question, each naming one of the seven kinds. The seven are the six kinds of action and `other`. Every token is checked, and the strictest one is the floor.

The token is a floor and never an override. The grant records the stricter of the declared kind and the kind the word lists find, where stricter means earlier in the order. `[ACTION: other]` on a question naming a delete records `delete`, so a declaration cannot lower a kind.

Any token naming a kind outside the seven fails the run `action-kind-invalid` and writes no item, a later token as well as the first.

A live standing grant for the bot and the question's kind answers at this rung for the operator, so the bot does not wait: the item is written answered `approve` by the operator who gave the grant, it names the grant in `grantId` and its resume is queued. Only a question with no options takes it, and only when its own words name exactly one kind, counting any word that names a kind in any form: a word that starts with a listed word's stem, with or without a prefix such as `re` or `auto`, any word of a listed phrase with up to two words between them and the mention-only words and forms no classifier list holds, such as `drop`, `cancel`, `paid` and `went live`, and that is the granted kind, and every `[ACTION: <kind>]` token it carries names that kind too. The words `order`, `transfer`, `charge`, `upgrade` and `release` still classify a question, but a question placed in its kind only by one of them, such as `Transfer the production database to the new region?` under a `pay` grant, goes to the operator. A kind the bot's `[ACTION: <kind>]` declaration alone reached, or a question that also names a second kind, such as `Pay the invoice and delete the customer account?` under a `pay` grant, goes to the operator. The kind `other` never takes a grant. So a granted question can still ask when one of its words only looks like another kind: under a `pay` grant `Pay the cancellation fee?` asks because `cancellation` reads as delete, and under a `send` grant `Send the Postgres backup report to the team?` asks because `Postgres` reads as post. A mention never classifies a question, so such a word can only send it to the operator. Section 6 gives how a grant is given.

A second action named by a word outside the lists can still be answered under a grant, which the operator accepted as a documented residual. `USER-GUIDE.md` section 4.3 tells operators to give a grant only for a bot and a kind where that is acceptable.
