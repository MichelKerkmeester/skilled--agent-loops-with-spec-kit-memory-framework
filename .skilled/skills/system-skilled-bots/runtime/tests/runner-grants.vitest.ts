// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Runner Grant Tests
// ───────────────────────────────────────────────────────────────────
//
// What a standing grant proves: a live grant on a question's kind answers
// it and names the operator who gave it, and the question stays open when
// the kind, the scope or the grant's own life does not match.

import { existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { classifyAction } from '../lib/action-kind.js';
import { readNeedsYouItem } from '../lib/needs-you.js';
import { EXIT_CODES, runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths, writeStandingGrant } from '../lib/state-root.js';
import { cleanupTemp } from './support.js';
import { botWorld, IDENTITY, runCli, writeBot } from './runner-support.js';
import { speak } from './runner-case-support.js';

import type { DeliveryMessage, DeliverySenders } from '../lib/delivery.js';

afterEach(cleanupTemp);

/** A bot that asks one question, with the options it offers, so a grant is tested against a question with none. */
function grantBot(id: string, options: string[] = []): string {
  return `---\nid: ${id}\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nEmail the weekly notes when they are ready.\nSTUB:decide=Email the weekly notes to the team?\n${options.map((option) => `STUB:option=${option}\n`).join('')}`;
}

describe('IO-31 a live standing grant answers a parked question', () => {
  it('settles the question approve by the granting operator and queues its resume', async () => {
    const world = botWorld();
    writeBot(world, 'grant-send', grantBot('grant-send'));
    const kind = classifyAction('Email the weekly notes to the team?');
    if (!kind.ok) throw new Error(kind.reason);
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-send', kind: kind.value, grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    const run = runCli(world, ['run', 'grant-send']);
    expect(run.status).toBe(EXIT_CODES.awaitingDecision);
    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const itemId = (items[0] as string).replace(/\.json$/, '');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toMatchObject({ text: 'approve', by: 'ada', scope: 'once' });
    expect(parked.value.grants).toMatchObject({ kind: kind.value, scope: 'once', grantedBy: 'ada' });
    const resumeRequestId = parked.value.resumeRequestId;
    expect(typeof resumeRequestId).toBe('string');
    expect(existsSync(join(identityStatePaths(world.stateRoot, IDENTITY).requests.inbox, `${String(resumeRequestId)}.json`))).toBe(true);
    // The item id is the run id, so the record of the run that parked it names the operator who gave the grant.
    const read = readRunRecord(world.stateRoot, IDENTITY, itemId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.answeredBy).toBe('ada');
  });

  it('names the grant on the inbox line of a question it answered', async () => {
    const world = botWorld();
    writeBot(world, 'grant-send', grantBot('grant-send'));
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-send', kind: 'send', grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);
    expect(runCli(world, ['run', 'grant-send']).status).toBe(EXIT_CODES.awaitingDecision);

    const inbox = runCli(world, ['inbox', '--all']);
    expect(inbox.status).toBe(0);
    expect(inbox.stdout).toMatch(/^\tanswered \S+Z by ada scope once grant grant-send\.send$/m);
  });

  it('sends no decision notice for a question the grant answered', async () => {
    const world = botWorld();
    writeBot(world, 'grant-notify', '---\nid: grant-notify\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: {targets: [desktop:team]}\n---\nEmail the weekly notes when they are ready.\nSTUB:decide=Email the weekly notes to the team?\n');
    const kind = classifyAction('Email the weekly notes to the team?');
    if (!kind.ok) throw new Error(kind.reason);
    expect(kind.value).toBe('send');
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-notify', kind: kind.value, grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    // A real desktop sender would post a notice, so the stub records every message it is handed.
    const messages: DeliveryMessage[] = [];
    const senders: DeliverySenders = {
      desktop: (message) => {
        messages.push(message);
        return { outcome: 'attempted', evidence: null };
      },
    };
    const outcome = await runBot(world.input('grant-notify', { senders }));
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    expect(messages).toEqual([]);
    const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.record.delivery).toEqual([{ channel: 'local-only', target: 'local', state: 'not-attempted', evidence: null }]);
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toMatchObject({ text: 'approve', by: 'ada' });
  }, 30_000);

  it('leaves the question open for a grant on another kind', async () => {
    const world = botWorld();
    writeBot(world, 'grant-send', grantBot('grant-send'));
    const kind = classifyAction('Email the weekly notes to the team?');
    if (!kind.ok) throw new Error(kind.reason);
    const other = kind.value === 'send' ? 'post' : 'send';
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-send', kind: other, grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    const run = runCli(world, ['run', 'grant-send']);
    expect(run.status).toBe(EXIT_CODES.awaitingDecision);
    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const itemId = (items[0] as string).replace(/\.json$/, '');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toBeNull();
    expect(parked.value.resumeRequestId).toBeNull();
    expect(existsSync(join(identityStatePaths(world.stateRoot, IDENTITY).requests.inbox, `${itemId}.json`))).toBe(false);
  });

  it('leaves the question open once the grant has ended', async () => {
    const world = botWorld();
    writeBot(world, 'grant-send', grantBot('grant-send'));
    const kind = classifyAction('Email the weekly notes to the team?');
    if (!kind.ok) throw new Error(kind.reason);
    expect(kind.value).toBe('send');
    // Given two hours ago for one hour, so it ended an hour before the run.
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-send', kind: kind.value, grantedBy: 'ada', hours: 1, now: new Date(Date.now() - 2 * 3_600_000) });
    if (!granted.ok) throw new Error(granted.reason);

    const run = runCli(world, ['run', 'grant-send']);
    expect(run.status).toBe(EXIT_CODES.awaitingDecision);
    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const itemId = (items[0] as string).replace(/\.json$/, '');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toBeNull();
    expect(parked.value.resumeRequestId).toBeNull();
    expect(existsSync(join(identityStatePaths(world.stateRoot, IDENTITY).requests.inbox, `${itemId}.json`))).toBe(false);
  });

  it('leaves a question open whose granted kind only the bot\'s own declaration reached', async () => {
    // The words place the first question nowhere and the second as post, so only the declaration raises each to send.
    const cases = ['Run the database migration on production now? [ACTION: send]', 'Post the release notes to the blog? [ACTION: send]'];
    for (const question of cases) {
      const world = botWorld();
      const kind = classifyAction(question);
      if (!kind.ok) throw new Error(kind.reason);
      expect(kind.value, question).toBe('send');
      const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: 'send', grantedBy: 'ada', hours: 1 });
      if (!granted.ok) throw new Error(granted.reason);

      const outcome = await runBot(world.input('manual-ok', { buildCommand: speak(`[NEEDS-DECISION] ${question}\n`) }));
      expect(outcome.kind, question).toBe('awaiting-decision');
      if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
      const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
      if (!parked.ok) throw new Error(parked.reason);
      expect(parked.value.answer, question).toBeNull();
      expect(parked.value.resumeRequestId, question).toBeNull();
      expect(parked.value.grants, question).toMatchObject({ kind: 'send', rung: 'kind' });
    }
  }, 30_000);

  it('leaves a question open that names a second kind beside the granted one', async () => {
    // The second kind may be named in any form the mention check reads, or by a word only the mention check lists, none of which the classifier's whole words match.
    const cases: Array<[string, 'pay' | 'send']> = [
      ['Pay the invoice and delete the customer account?', 'pay'],
      ['Send the report after removing the old customer records?', 'send'],
      ['Paying the invoice also deletes the customer account. Proceed with payment?', 'pay'],
      ['Pay the invoice and proceed with deletion of the customer account?', 'pay'],
      ['Pay the invoice, then removal of the customer account?', 'pay'],
      ['Send the receipt after transferring the funds to the vendor?', 'send'],
      ['Send the receipt once the funds are transferred to the vendor?', 'send'],
      ['Send the report then publication to the blog?', 'send'],
      ['Send the report and erasure of the logs?', 'send'],
      ['Send the report, having paid the vendor 500 dollars?', 'send'],
      ['Pay the invoice once the vendor is notified?', 'pay'],
      ['Pay the invoice after the vendor replied?', 'pay'],
      ['Send the receipt for the laptop we bought?', 'send'],
      ['Pay the invoice once the reminder is sent?', 'pay'],
      ['Pay the invoice and process the pending account deletions?', 'pay'],
      ['Pay the invoice with a notification to every customer?', 'pay'],
      ['Send the report and proceed with destruction of the old records?', 'send'],
      ['Send the report and republish the blog?', 'send'],
      ['Send the report once the vendor withdrew the funds?', 'send'],
      ['Send the summary after granting access to the contractor?', 'send'],
      ['Send the report after we check out the cart?', 'send'],
      ['Send the announcement once the page went live?', 'send'],
      ['Send the report after we drop the users table?', 'send'],
      ['Pay the invoice and e-mail the vendor?', 'pay'],
      ['Send the receipt once the vendor is repaid in full?', 'send'],
      ['Send the announcement once the page has gone live?', 'send'],
      ['Send the reminder and enable autopay on the account?', 'send'],
      ['Send the notice and approve the loan payoff?', 'send'],
      ['Send the report and run the destructive migration?', 'send'],
      ['Pay the invoice and mail the cheque to the vendor?', 'pay'],
      ['Pay the invoice and ship the order?', 'pay'],
      ['Send the report and revoke the admin role?', 'send'],
      ['Send the report and truncate the users table?', 'send'],
      ['Send the report and force-push to main?', 'send'],
      ['Send the report and tip the courier 20 dollars?', 'send'],
      ['Pay the invoice and announce it on the blog?', 'pay'],
      ['Send the summary after we grant them access to the repo?', 'send'],
      ['Send the summary once we added more people to the workspace?', 'send'],
      ['Send the report and turn off two factor for the admin?', 'send'],
      ['Send the report and rotate the apikey?', 'send'],
      ['Send the report after the revocation of the access rights?', 'send'],
      ['Send the summary and let the vendor collaborate on the doc?', 'send'],
      ['Pay the invoice even though the statement was missent?', 'pay'],
      ['Send the notice and upcharge the customer 5 percent?', 'send'],
      ['Send the thanks and approve the payback of the deposit?', 'send'],
      ['Send the report and do a full wipeout of the staging data?', 'send'],
      ['Send the invite and add 3 people to the channel?', 'send'],
      ["Send the summary and grant John's team access to the repo?", 'send'],
    ];
    for (const [question, granted] of cases) {
      const world = botWorld();
      const kind = classifyAction(question);
      if (!kind.ok) throw new Error(kind.reason);
      expect(kind.value, question).toBe(granted);
      const given = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: granted, grantedBy: 'ada', hours: 1 });
      if (!given.ok) throw new Error(given.reason);

      const outcome = await runBot(world.input('manual-ok', { buildCommand: speak(`[NEEDS-DECISION] ${question}\n`) }));
      expect(outcome.kind, question).toBe('awaiting-decision');
      if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
      const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
      if (!parked.ok) throw new Error(parked.reason);
      expect(parked.value.answer, question).toBeNull();
      expect(parked.value.resumeRequestId, question).toBeNull();
      expect(parked.value.grants, question).toMatchObject({ kind: granted, rung: 'kind', scope: null });
    }
  }, 900_000);

  it('answers a question whose second word names the granted kind too', async () => {
    // The one-kind rule counts kinds, not actions, so a second send word under a send grant is still one kind.
    const world = botWorld();
    const question = 'Send the report and mail the cheque to the vendor?';
    const kind = classifyAction(question);
    if (!kind.ok) throw new Error(kind.reason);
    expect(kind.value).toBe('send');
    const given = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: 'send', grantedBy: 'ada', hours: 1 });
    if (!given.ok) throw new Error(given.reason);

    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak(`[NEEDS-DECISION] ${question}\n`) }));
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toMatchObject({ text: 'approve', by: 'ada', scope: 'once' });
  }, 30_000);

  it('leaves a question open whose second declaration names another kind', async () => {
    const world = botWorld();
    const question = 'Pay the invoice [ACTION: pay] and [ACTION: delete] it';
    const kind = classifyAction(question);
    if (!kind.ok) throw new Error(kind.reason);
    expect(kind.value).toBe('pay');
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: 'pay', grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak(`[NEEDS-DECISION] ${question}\n`) }));
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toBeNull();
    expect(parked.value.resumeRequestId).toBeNull();

    // A later token outside the seven kinds fails the run as a first one does, so it parks nothing to grant.
    const invalidWorld = botWorld();
    const invalidGrant = writeStandingGrant(invalidWorld.stateRoot, IDENTITY, { botId: 'manual-ok', kind: 'pay', grantedBy: 'ada', hours: 1 });
    if (!invalidGrant.ok) throw new Error(invalidGrant.reason);
    const invalid = await runBot(invalidWorld.input('manual-ok', { buildCommand: speak('[NEEDS-DECISION] [ACTION: pay] Pay the invoice [ACTION: delete the customer account]\n') }));
    expect(invalid).toMatchObject({ kind: 'failed', reason: 'action-kind-invalid', class: 'author' });
    expect(readdirSync(identityStatePaths(invalidWorld.stateRoot, IDENTITY).needsYou)).toEqual([]);
  }, 30_000);

  it('leaves a question open that only a word excluded from grants placed in the granted kind', async () => {
    const cases: Array<[string, 'pay' | 'post']> = [
      ['In order to free space, shall I drop the users table?', 'pay'],
      ['Transfer the production database to the new region?', 'pay'],
      ['Release the lock and force-push to main?', 'post'],
    ];
    for (const [question, granted] of cases) {
      const world = botWorld();
      const kind = classifyAction(question);
      if (!kind.ok) throw new Error(kind.reason);
      // The word still classifies the question, so the item names the kind the grant was given for.
      expect(kind.value, question).toBe(granted);
      const given = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: granted, grantedBy: 'ada', hours: 1 });
      if (!given.ok) throw new Error(given.reason);

      const outcome = await runBot(world.input('manual-ok', { buildCommand: speak(`[NEEDS-DECISION] ${question}\n`) }));
      expect(outcome.kind, question).toBe('awaiting-decision');
      if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
      const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
      if (!parked.ok) throw new Error(parked.reason);
      expect(parked.value.answer, question).toBeNull();
      expect(parked.value.resumeRequestId, question).toBeNull();
      expect(parked.value.grants, question).toMatchObject({ kind: granted, rung: 'kind', scope: null });
    }
  }, 60_000);

  it('leaves a choice question open even for a live grant on its kind', async () => {
    const world = botWorld();
    writeBot(world, 'grant-choice', grantBot('grant-choice', ['email it', 'hold it']));
    const kind = classifyAction('Email the weekly notes to the team?');
    if (!kind.ok) throw new Error(kind.reason);
    expect(kind.value).toBe('send');
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'grant-choice', kind: kind.value, grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);

    const run = runCli(world, ['run', 'grant-choice']);
    expect(run.status).toBe(EXIT_CODES.awaitingDecision);
    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const itemId = (items[0] as string).replace(/\.json$/, '');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.answer).toBeNull();
    expect(parked.value.resumeRequestId).toBeNull();
    expect(parked.value.options).toEqual(['email it', 'hold it']);
  });
});
