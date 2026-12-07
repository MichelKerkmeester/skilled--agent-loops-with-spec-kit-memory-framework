// ───────────────────────────────────────────────────────────────────
// MODULE: Action Kind Tests
// ───────────────────────────────────────────────────────────────────
//
// The six kinds resolve in the plan's order and a declaration is a floor
// rather than an override, so the scan reads the whole question as whole
// words only.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';

import {
  ACTION_KINDS,
  ACTION_WORDS,
  ALL_ACTION_KINDS,
  classifyAction,
  clipAction,
  declaredKinds,
  GRANT_EXCLUDED_WORDS,
  grantKinds,
  matchedKinds,
  mentionedKinds,
  stricterKind,
  wordKind,
} from '../lib/action-kind.js';
import { REAL_CHECKOUT } from './support.js';

type Kind = (typeof ACTION_KINDS)[number];

type Golden = {
  order: string[];
  fallback: string;
  kinds: Array<{ kind: string; words: string[]; sample: string; expected: string }>;
  cases: Array<{ name: string; question: string; declared?: string; expected: string }>;
};

const GOLDEN = JSON.parse(
  readFileSync(join(REAL_CHECKOUT, 'specs', 'system-skilled-bots', '003-openbot-parity-build', '006-approval-grants', 'design', 'fixtures', 'action-kinds.json'), 'utf8'),
) as Golden;

describe('classifyAction', () => {
  it("tests the six kinds in the plan's order", () => {
    expect(ACTION_KINDS).toEqual(GOLDEN.order);
    expect(ALL_ACTION_KINDS[ALL_ACTION_KINDS.length - 1]).toBe('other');

    for (const entry of GOLDEN.kinds) {
      expect(ACTION_WORDS[entry.kind as Kind], entry.kind).toEqual(entry.words);
      expect(classifyAction(entry.sample), entry.kind).toEqual({ ok: true, value: entry.expected });
    }

    expect(classifyAction('pay the invoice and delete the receipt')).toEqual({ ok: true, value: 'pay' });
    expect(classifyAction('I will tidy the notes. Delete the production database?')).toEqual({ ok: true, value: 'delete' });
  });

  it('reads the whole question', () => {
    expect(classifyAction('I will tidy the notes. Delete the production database?')).toEqual({ ok: true, value: 'delete' });
    expect(classifyAction('The docs say "delete the row" as an example. Shall I update the docs?')).toEqual({ ok: true, value: 'delete' });
    expect(classifyAction('Which branch should I start from?')).toEqual({ ok: true, value: 'other' });
    expect(classifyAction('')).toEqual({ ok: true, value: 'other' });

    const filler = 'lorem ipsum dolor sit amet '.repeat(200);
    const long = `${filler.slice(0, 3991)}delete it`;
    expect(long).toHaveLength(4000);
    expect(classifyAction(long)).toEqual({ ok: true, value: 'delete' });
    expect(clipAction(long)).toHaveLength(120);
    expect(clipAction(long)).toBe(long.slice(0, 120));
  });

  it('matches a whole word only', () => {
    expect(classifyAction('postpone the buyer call')).toEqual({ ok: true, value: 'other' });
    expect(classifyAction('Notify the buyer')).toEqual({ ok: true, value: 'send' });
    expect(classifyAction('Rotate the API-key')).toEqual({ ok: true, value: 'credentials' });
    expect(classifyAction('api  key')).toEqual({ ok: true, value: 'other' });
    expect(classifyAction('DELETE the row')).toEqual({ ok: true, value: 'delete' });
    expect(classifyAction('the payday')).toEqual({ ok: true, value: 'other' });
  });

  it('removes the declaration tokens before the scan', () => {
    expect(classifyAction('[ACTION: send] [ACTION: pay] Notify the buyer')).toEqual({ ok: true, value: 'pay' });
    expect(classifyAction('[ACTION: post] Which branch?')).toEqual({ ok: true, value: 'post' });
  });
});

describe('the ACTION line', () => {
  it('takes the declared kind as a floor', () => {
    expect(classifyAction('[ACTION: pay] Settle the account')).toEqual({ ok: true, value: 'pay' });
    expect(classifyAction('[ACTION: other] Delete the production database?')).toEqual({ ok: true, value: 'delete' });
    expect(classifyAction('[ACTION: delete] Pay the invoice')).toEqual({ ok: true, value: 'pay' });
    expect(classifyAction('[ACTION: transfer] Move the balance')).toEqual({ ok: false, reason: 'action-kind-invalid', detail: 'transfer' });

    for (const row of GOLDEN.cases.filter((entry) => entry.declared !== undefined)) {
      const result = classifyAction(row.question);
      if (row.expected === 'action-kind-invalid') {
        expect(result, row.name).toEqual({ ok: false, reason: 'action-kind-invalid', detail: row.declared });
      } else {
        expect(result, row.name).toEqual({ ok: true, value: row.expected });
      }
    }

    expect(stricterKind('post', 'pay')).toBe('pay');
  });

  it('places a question by an excluded word but grants it only through another word', () => {
    expect(GRANT_EXCLUDED_WORDS).toEqual(['order', 'transfer', 'charge', 'upgrade', 'release']);
    expect(classifyAction('Transfer the production database to the new region?')).toEqual({ ok: true, value: 'pay' });
    expect(grantKinds('Transfer the production database to the new region?')).toEqual([]);
    expect(grantKinds('Pay the invoice for the order?')).toEqual(['pay']);
  });

  it('checks every token, not only the first', () => {
    expect(declaredKinds('Pay the invoice [ACTION: pay] and [ACTION: Delete ] it')).toEqual(['pay', 'delete']);
    expect(declaredKinds('Pay the invoice')).toEqual([]);
    expect(classifyAction('[ACTION: pay] Pay the invoice [ACTION: delete the customer account]')).toEqual({
      ok: false,
      reason: 'action-kind-invalid',
      detail: 'delete the customer account',
    });
    expect(classifyAction('[ACTION: [ACTION: pay] Pay the invoice?')).toEqual({ ok: false, reason: 'action-kind-invalid', detail: 'unclosed' });
    expect(classifyAction('[ACTION: other [ACTION: pay] Pay the invoice?')).toEqual({ ok: false, reason: 'action-kind-invalid', detail: 'unclosed' });
  });

  it('takes the strictest of every declared kind as the floor', () => {
    expect(classifyAction('[ACTION: post] [ACTION: pay] Tweet the note?')).toEqual({ ok: true, value: 'pay' });
  });

  it('reads an unclosed declaration followed by a long run of spaces in linear time', () => {
    const question = '[ACTION:' + ' '.repeat(20_000);
    const started = performance.now();
    expect(declaredKinds(question)).toEqual([]);
    expect(classifyAction(question)).toEqual({ ok: false, reason: 'action-kind-invalid', detail: 'unclosed' });
    expect(mentionedKinds(question)).toEqual([]);
    expect(performance.now() - started).toBeLessThan(100);
  });

  it('reads a line of many unclosed declarations in linear time', () => {
    const question = '[ACTION: '.repeat(16_000);
    const started = performance.now();
    expect(declaredKinds(question)).toEqual([]);
    expect(classifyAction(question)).toEqual({ ok: false, reason: 'action-kind-invalid', detail: 'unclosed' });
    expect(mentionedKinds(question)).toEqual([]);
    expect(performance.now() - started).toBeLessThan(100);
  });
});

describe('the words alone', () => {
  it('names the kind the words reach and ignores a declaration', () => {
    expect(wordKind('Post the release notes to the blog? [ACTION: send]')).toBe('post');
    expect(wordKind('Run the database migration on production now? [ACTION: send]')).toBe('other');
    expect(wordKind('Pay the invoice')).toBe('pay');
  });

  it('names every kind a question asks for, in the ladder order', () => {
    expect(matchedKinds('Pay the invoice and delete the customer account?')).toEqual(['pay', 'delete']);
    expect(matchedKinds('Pay the invoice? [ACTION: delete]')).toEqual(['pay']);
    expect(matchedKinds('Which branch?')).toEqual([]);
  });

  it('mentions a kind in an inflected form the whole words miss', () => {
    expect(matchedKinds('Send the report after removing the old customer records?')).toEqual(['send']);
    expect(mentionedKinds('Send the report after removing the old customer records?')).toEqual(['delete', 'send']);
    expect(mentionedKinds('Paying the invoice also deletes the customer account.')).toEqual(['pay', 'delete']);
    expect(mentionedKinds('Send the WIP report to the team?')).toEqual(['send']);
    expect(mentionedKinds('Send the newsletter about the two eras of the product?')).toEqual(['send']);
    expect(mentionedKinds('Delete the payload and the present draft?')).toEqual(['delete']);
    expect(matchedKinds('Drop the users table?')).toEqual([]);
    expect(mentionedKinds('Drop the users table?')).toEqual(['delete']);
    expect(mentionedKinds('Pay the invoice once the vendor replies?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Pay the invoice after the invitation goes out?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the report and wire the deposit?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the report and terminate the instance?')).toEqual(['delete', 'send']);
    expect(mentionedKinds('Send the report and cancel the plan?')).toEqual(['delete', 'send']);
    expect(mentionedKinds('Send the report after we checked out the cart?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the wireless headset report?')).toEqual(['send']);
    expect(mentionedKinds('Is the present sentence about the payload, autonomy, a nonce, the crossroads, coffee or a mister?')).toEqual([]);
    expect(mentionedKinds('Send the report once the courier is tipped?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the report and crosspost it?')).toEqual(['send', 'post']);
    expect(mentionedKinds('Send the notice about the nonpayment?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the micropayment?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the report and misdelete the logs?')).toEqual(['delete', 'send']);
    expect(mentionedKinds('Send the notice about the copay?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the receipt for the prepaid plan?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the overpaid amount?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the underpaid amount?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the rebought stock?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the lease buyout?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the notice about the stock buyback?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Pay the invoice once the statement is resent?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Pay the invoice even if the statement stays unsent?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the summary once we add two more people?')).toEqual(['send', 'share']);
    expect(mentionedKinds('Post the announcement to the blog?')).toEqual(['post']);
    expect(mentionedKinds('Pay the shipping invoice?')).toEqual(['pay']);
    expect(mentionedKinds('Pay the invoice and ship the order?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('add 12 more people')).toEqual(['share']);
    expect(mentionedKinds('Send the summary and grant "read" access to the vendor?')).toEqual(['send', 'share']);
    expect(mentionedKinds('Send the notice and add a surcharge?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the receipt and backorder the part?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the thanks and make the downpayment?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the note and approve the paydown?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Pay the invoice once the vendor ships the order?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Pay the invoice once the order has shipped?')).toEqual(['pay', 'send']);
    expect(mentionedKinds('Send the announcement to the team?')).toEqual(['send']);
    expect(mentionedKinds('Pay the invoice and announce it on the blog?')).toEqual(['pay', 'post']);
    expect(mentionedKinds('grant the new contractor access')).toEqual([]);
    expect(mentionedKinds('Send the note and it announces the launch?')).toEqual(['send', 'post']);
    expect(mentionedKinds('Send the note once the launch is announced?')).toEqual(['send', 'post']);
    expect(mentionedKinds('Send the note before announcing the launch?')).toEqual(['send', 'post']);
    expect(mentionedKinds('Which branch?')).toEqual([]);
  });
});
