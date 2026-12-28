import { readdirSync, readFileSync } from 'node:fs';

import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { knownText } from '../../shared/i18n/console';
import { knownText as workspaceText } from '../../shared/i18n/workspace';
import { ada, answers, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { SubscriptionRecord, WorkspacePlan } from './queries';

const MANAGE = 'platform.subscriptions.manage';
const NOW = '2027-03-01T09:00:00Z';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['finance_administrator'], permissions });
}

function row(extra: Partial<SubscriptionRecord> = {}): SubscriptionRecord {
  return {
    id: 's1',
    planId: 'p1',
    planVersionId: 'v1',
    reference: 'growth',
    versionNumber: 2,
    planName: 'Growth',
    billing: 'monthly',
    currency: 'UGX',
    status: 'trial',
    startsAt: '2027-02-20T06:00:00Z',
    trialEndsAt: '2027-03-06T06:00:00Z',
    version: 4,
    createdAt: '2027-02-20T06:00:00Z',
    ...extra,
  };
}

const items: WorkspacePlan['entitlements']['items'] = [
  { key: 'active_events', kind: 'limit', included: true, quantity: 5 },
  { key: 'organizer_users', kind: 'limit', included: true },
  { key: 'scanner_agents', kind: 'limit', included: false },
  { key: 'design_studio', kind: 'switch', included: true },
  { key: 'api_access', kind: 'switch', included: false },
];

function workspace(extra: Partial<WorkspacePlan> = {}): WorkspacePlan {
  const body: WorkspacePlan = {
    tenantId: 't1',
    tenantName: 'Harbour Events',
    tenantState: 'active',
    subscriptions: [row()],
    entitlements: { subscriptionId: 's1', trialEnded: false, items },
    offers: [
      {
        planId: 'p1',
        versionId: 'v1',
        reference: 'growth',
        number: 2,
        name: 'Growth',
        billing: 'monthly',
        trialDays: 14,
        currencies: ['BHD', 'GHS', 'UGX'],
      },
      {
        planId: 'p2',
        versionId: 'v9',
        reference: 'enterprise',
        number: 1,
        name: 'Enterprise',
        billing: 'contract',
        trialDays: 0,
        currencies: [],
      },
    ],
    at: NOW,
    ...extra,
  };
  answers['GET /api/v1/staff/subscriptions/t1'] = () => Response.json(body);
  return body;
}

describe('subscriptions', () => {
  it('appear only to staff who manage subscriptions', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items: links }) => links.map(({ id }) => id));
    expect(ids([MANAGE])).toEqual(['X05.home', 'X05.subscriptions']);
    expect(ids(['platform.plans.read'])).not.toContain('X05.subscriptions');
  });

  it('lists each workspace with its plan, and one without a plan in words', async () => {
    staff([MANAGE]);
    answers['GET /api/v1/staff/subscriptions'] = () =>
      Response.json({
        items: [
          {
            tenantId: 't1',
            tenantName: 'Harbour Events',
            tenantState: 'active',
            scheduled: true,
            inForce: {
              id: 's1',
              reference: 'growth',
              version: 2,
              planName: 'Growth',
              status: 'trial',
              startsAt: '2027-02-20T06:00:00Z',
              trialEndsAt: '2027-03-06T06:00:00Z',
            },
          },
          { tenantId: 't2', tenantName: 'Coast Events', tenantState: 'draft', scheduled: false },
        ],
      });
    open('/console/subscriptions');
    await heading('Subscriptions');
    expect(screen.getByText('Nothing is charged or renewed')).toBeTruthy();
    expect((await screen.findByRole('link', { name: 'Harbour Events' })).getAttribute('href')).toBe(
      '/console/subscriptions/t1',
    );
    expect(screen.getAllByText('Growth, version 2').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Trial').length).toBeGreaterThan(0);
    expect(screen.getAllByText('No plan').length).toBeGreaterThan(0);
  });

  it('refuses the page to anyone else', async () => {
    staff(['platform.plans.read']);
    open('/console/subscriptions');
    await heading('Subscriptions');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
  });

  it('shows what the plan includes as the entitlement service answers it', async () => {
    staff([MANAGE]);
    workspace();
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    const includes = screen.getByRole('region', { name: 'What the plan includes' });
    expect(within(includes).getByText('Up to 5')).toBeTruthy();
    expect(within(includes).getByText('Included, no limit')).toBeTruthy();
    expect(within(includes).getAllByText('Not included')).toHaveLength(2);
    expect(within(includes).getByText('Included')).toBeTruthy();
    const every = screen.getByRole('region', { name: 'Every subscription' });
    expect(within(every).getByRole('button', { name: 'Extend the trial' })).toBeTruthy();
    expect(within(every).getByRole('button', { name: 'End the trial' })).toBeTruthy();
    expect(within(every).getByRole('button', { name: 'Cancel' })).toBeTruthy();
  });

  it('says plainly when no plan is assigned, and that nothing is limited', async () => {
    staff([MANAGE]);
    workspace({
      subscriptions: [],
      entitlements: {
        trialEnded: false,
        items: items.map((item) => ({ ...item, included: true, quantity: null })),
      },
    });
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    expect(screen.getByText('No plan is assigned')).toBeTruthy();
    expect(screen.getAllByText('Not limited: no plan')).toHaveLength(items.length);
    expect(screen.getByText('This workspace has never been on a plan')).toBeTruthy();
  });

  it('warns when a trial has ended without a decision', async () => {
    staff([MANAGE]);
    workspace({ entitlements: { subscriptionId: 's1', trialEnded: true, items } });
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    expect(screen.getByText('The trial has ended')).toBeTruthy();
  });

  it('puts a workspace on a plan in a chosen currency, with a reason', async () => {
    staff([MANAGE]);
    workspace({ subscriptions: [], entitlements: { trialEnded: false, items } });
    answers['POST /api/v1/staff/subscriptions/t1'] = () =>
      Response.json({ id: 's2' }, { status: 201 });
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    press('Put on a plan');
    const form = await screen.findByRole('dialog');
    expect(within(form).getByText('It starts with a trial of 14 days.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Currency'), { target: { value: 'GHS' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Put on this plan' }));
    expect(await within(form).findByText('Say why.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Pilot' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Put on this plan' }));
    expect(await screen.findByText('The plan of Harbour Events was changed')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/subscriptions/t1',
      body: {
        planVersionId: 'v1',
        currency: 'GHS',
        startsAt: null,
        renewsAt: null,
        reason: 'Pilot',
      },
    });
  });

  it('sends no currency for contract terms, and shows a refusal in words', async () => {
    staff([MANAGE]);
    workspace();
    answers['POST /api/v1/staff/subscriptions/t1'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'scheduled', code: 'EXISTS' }] });
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    press('Put on a plan');
    const form = await screen.findByRole('dialog');
    fireEvent.change(within(form).getByLabelText('Plan version'), { target: { value: 'v9' } });
    expect(within(form).getByText('Contract terms, no listed price')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Contract' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Put on this plan' }));
    expect(
      await within(form).findByText('A change of plan is already scheduled. Cancel it first.'),
    ).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({ body: { planVersionId: 'v9', currency: null } });
  });

  it('extends a trial by whole days, checked before sending', async () => {
    staff([MANAGE]);
    workspace();
    answers['POST /api/v1/staff/subscriptions/t1/s1/extend-trial'] = () => done();
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    press('Extend the trial');
    const form = await screen.findByRole('dialog');
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Late start' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Extend the trial' }));
    expect(await within(form).findByText('Add from 1 to 90 days.')).toBeTruthy();
    expect(sent.some(({ path }) => path.endsWith('/extend-trial'))).toBe(false);
    fireEvent.change(within(form).getByLabelText('Days to add'), { target: { value: '10' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Extend the trial' }));
    expect(await screen.findByText('The trial of Growth, version 2 was extended')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/subscriptions/t1/s1/extend-trial',
      body: { version: 4, days: 10, reason: 'Late start' },
    });
  });

  it('cancels at once when no day is chosen', async () => {
    staff([MANAGE]);
    workspace({ subscriptions: [row({ status: 'active', trialEndsAt: null })] });
    answers['POST /api/v1/staff/subscriptions/t1/s1/cancel'] = () => done();
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    expect(screen.queryByRole('button', { name: 'Extend the trial' })).toBeNull();
    press('Cancel');
    const form = await screen.findByRole('dialog');
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Closed down' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Cancel the subscription' }));
    expect(await screen.findByText('Growth, version 2 was cancelled')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      path: '/api/v1/staff/subscriptions/t1/s1/cancel',
      body: { version: 4, endsAt: null, reason: 'Closed down' },
    });
  });

  it('offers no change to a subscription that has ended', async () => {
    staff([MANAGE]);
    workspace({
      subscriptions: [
        row({ status: 'cancelled', trialEndsAt: null, endsAt: '2027-02-25T00:00:00Z' }),
      ],
      entitlements: { trialEnded: false, items },
    });
    open('/console/subscriptions/t1');
    await heading('Plan of Harbour Events');
    expect(screen.queryByRole('button', { name: 'Cancel' })).toBeNull();
  });

  it('has words for every plan and subscription change the backend records', () => {
    const staffCode = readdirSync('../../backend/crates/staff/src')
      .filter((file) => file.endsWith('.rs'))
      .map((file) => readFileSync(`../../backend/crates/staff/src/${file}`, 'utf8'))
      .join('\n');
    const migration = readFileSync('../../backend/migrations/0024_subscriptions.sql', 'utf8');
    const actions = new Set([
      ...[...staffCode.matchAll(/"(plan\.[a-z_]+)"/g)].map(([, action = '']) => action),
      ...[...migration.matchAll(/'(subscription\.[a-z_]+)'/g)].map(([, action = '']) => action),
    ]);
    // plan.publish names a kind of request, which has words of its own.
    actions.delete('plan.publish');
    expect(actions.size).toBe(10);
    for (const action of actions) {
      const values = { by: 'Ada', target: 'growth' };
      expect(knownText(`console.audit.action.${action}`, values), action).toBeDefined();
      if (action.startsWith('subscription.')) {
        expect(workspaceText(`workspace.history.action.${action}`, values), action).toBeDefined();
      }
    }
  });
});
