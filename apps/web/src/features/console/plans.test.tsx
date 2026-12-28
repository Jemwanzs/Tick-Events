import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { ApprovalRequest, PlanCatalogue, PlanProfile, PlanVersion } from './queries';
import { requestText } from './words';

const READ = 'platform.plans.read';
const CREATE = 'platform.plans.create';
const PUBLISH = 'platform.plans.publish';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['super_administrator'], permissions });
}

const catalogue: PlanCatalogue = {
  billing: ['free', 'monthly', 'contract'],
  entitlements: [
    { key: 'active_events', kind: 'limit' },
    { key: 'design_studio', kind: 'switch' },
    { key: 'api_access', kind: 'switch' },
  ],
};

/** A draft priced in currencies of 0, 2 and 3 decimal places. */
function version(extra: Partial<PlanVersion> = {}): PlanVersion {
  const body: PlanVersion = {
    id: 'v1',
    planId: 'p1',
    reference: 'growth',
    number: 1,
    state: 'draft',
    revision: 3,
    terms: {
      name: 'Growth',
      description: null,
      billing: 'monthly',
      trialDays: 14,
      graceDays: 7,
      markets: ['UG', 'GH'],
      note: null,
      prices: [
        { currency: 'UGX', baseAmount: 150000, feeBasisPoints: 250, ticketFeeAmount: 0 },
        { currency: 'GHS', baseAmount: 25050, feeBasisPoints: 1000, ticketFeeAmount: 150 },
        { currency: 'BHD', baseAmount: 1250, feeBasisPoints: 5, ticketFeeAmount: 0 },
      ],
      entitlements: [
        { key: 'active_events', included: true, quantity: 5 },
        { key: 'design_studio', included: true, quantity: null },
      ],
    },
    updatedAt: '2026-12-28T09:00:00Z',
    catalogue,
    ...extra,
  };
  answers['GET /api/v1/staff/plans/p1/versions/v1'] = () => Response.json(body);
  return body;
}

function plan(extra: Partial<PlanProfile> = {}): PlanProfile {
  const body: PlanProfile = {
    plan: {
      id: 'p1',
      reference: 'growth',
      name: 'Growth',
      createdAt: '2026-12-28T09:00:00Z',
      draft: 1,
      published: null,
    },
    versions: [
      {
        id: 'v1',
        number: 1,
        state: 'draft',
        name: 'Growth',
        billing: 'monthly',
        updatedAt: '2026-12-28T09:00:00Z',
      },
    ],
    ...extra,
  };
  answers['GET /api/v1/staff/plans/p1'] = () => Response.json(body);
  answers['GET /api/v1/staff/plans/p1/history'] = () => Response.json({ items: [], more: false });
  answers['GET /api/v1/staff/plans'] = () => Response.json({ items: [body.plan], catalogue });
  return body;
}

describe('plans', () => {
  it('appear only to staff who may read plans', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([READ])).toEqual(['X05.home', 'X05.plans']);
    expect(ids(['platform.markets.manage'])).not.toContain('X05.plans');
  });

  it('lists plans, says nothing is charged, and shows an unpublished plan in words', async () => {
    staff([READ]);
    plan();
    open('/console/plans');
    await heading('Plans');
    expect(screen.getByText('Nothing is charged yet')).toBeTruthy();
    expect((await screen.findByRole('link', { name: 'Growth' })).getAttribute('href')).toBe(
      '/console/plans/p1',
    );
    expect(screen.getByText('Not published')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Add a plan' })).toBeNull();
  });

  it('refuses the page to anyone else', async () => {
    staff(['platform.tenants.read']);
    open('/console/plans');
    await heading('Plans');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
  });

  it('adds a plan as an empty draft and opens it for editing', async () => {
    staff([READ, CREATE]);
    plan();
    version();
    answers['POST /api/v1/staff/plans'] = () =>
      Response.json({ id: 'p1', versionId: 'v1' }, { status: 201 });
    open('/console/plans');
    await screen.findByRole('link', { name: 'Growth' });
    press('Add a plan');
    const adding = await screen.findByRole('dialog');
    const change = (label: string, value: string) => {
      fireEvent.change(within(adding).getByLabelText(new RegExp(`^${label}`)), {
        target: { value },
      });
    };
    change('Reference', 'Growth');
    change('Name', 'Growth');
    change('Reason', 'Proposed tier');
    fireEvent.click(within(adding).getByRole('button', { name: 'Add a plan' }));
    await heading('Change the draft');
    expect(sent.find(({ path }) => path === '/api/v1/staff/plans')).toMatchObject({
      method: 'POST',
      body: {
        reference: 'growth',
        terms: { name: 'Growth', billing: 'monthly', markets: [], prices: [], entitlements: [] },
        reason: 'Proposed tier',
      },
    });
  });

  it('shows each price in its currency’s own decimal places, and rates as percentages', async () => {
    staff([READ]);
    version();
    open('/console/plans/p1/versions/v1');
    await heading('Growth, version 1');
    const prices = screen.getByRole('region', { name: 'Prices' });
    expect(within(prices).getByText(/150,000/)).toBeTruthy();
    expect(within(prices).getByText(/250\.50/)).toBeTruthy();
    expect(within(prices).getByText(/1\.250/)).toBeTruthy();
    expect(within(prices).getByText('2.5%')).toBeTruthy();
    expect(within(prices).getByText('0.05%')).toBeTruthy();
    const included = screen.getByRole('region', { name: 'What it includes' });
    expect(within(included).getByText('Up to 5')).toBeTruthy();
    expect(within(included).getByText('Included')).toBeTruthy();
    expect(within(included).getByText('Not included')).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Change the draft' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ask to publish' })).toBeNull();
  });

  it('saves a draft in minor units and basis points, and checks decimals first', async () => {
    staff([READ, CREATE]);
    version();
    answers['PUT /api/v1/staff/plans/p1/versions/v1'] = () => done();
    open('/console/plans/p1/versions/v1/edit');
    await screen.findByRole('button', { name: 'Save the draft' });
    const base = screen.getByLabelText<HTMLInputElement>('Base amount', {
      selector: '#price-0-base',
    });
    expect(base.value).toBe('150,000');
    expect(
      screen.getByLabelText<HTMLInputElement>('Base amount', { selector: '#price-2-base' }).value,
    ).toBe('1.250');
    fireEvent.change(base, { target: { value: '150000.5' } });
    press('Save the draft');
    expect(
      await screen.findByText(/UGX · Base amount: this currency has fewer decimal places/),
    ).toBeTruthy();
    expect(sent.some(({ method }) => method === 'PUT')).toBe(false);

    fireEvent.change(base, { target: { value: '200000' } });
    fireEvent.change(screen.getByLabelText('Fee on each ticket', { selector: '#price-1-fee' }), {
      target: { value: '7.25' },
    });
    fireEvent.click(screen.getByLabelText('API access'));
    fireEvent.change(screen.getByLabelText('Limit for Active events'), { target: { value: '' } });
    press('Save the draft');
    expect(await screen.findByText('Draft 1 was saved')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'PUT',
      path: '/api/v1/staff/plans/p1/versions/v1',
      body: {
        revision: 3,
        reason: null,
        terms: {
          markets: ['UG', 'GH'],
          prices: [
            { currency: 'UGX', baseAmount: 200000, feeBasisPoints: 250, ticketFeeAmount: 0 },
            { currency: 'GHS', baseAmount: 25050, feeBasisPoints: 725, ticketFeeAmount: 150 },
            { currency: 'BHD', baseAmount: 1250, feeBasisPoints: 5, ticketFeeAmount: 0 },
          ],
          entitlements: [
            { key: 'active_events', included: true, quantity: null },
            { key: 'design_studio', included: true, quantity: null },
            { key: 'api_access', included: true, quantity: null },
          ],
        },
      },
    });
  });

  it('shows what the API refused in words', async () => {
    staff([READ, CREATE]);
    version();
    answers['PUT /api/v1/staff/plans/p1/versions/v1'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'markets', code: 'UNKNOWN' }] });
    open('/console/plans/p1/versions/v1/edit');
    await screen.findByRole('button', { name: 'Save the draft' });
    press('Save the draft');
    expect(
      await screen.findByText('One of the countries is not a known two-letter code.'),
    ).toBeTruthy();
  });

  it('asks a second person to publish, with the revision it was read at', async () => {
    staff([READ, CREATE, PUBLISH]);
    version();
    answers['POST /api/v1/staff/plans/p1/versions/v1/publish'] = () =>
      Response.json({ outcome: 'requested', requestId: 'r1' });
    answers['GET /api/v1/staff/approvals/r1'] = () => problem(404, 'NOT_FOUND');
    open('/console/plans/p1/versions/v1');
    await heading('Growth, version 1');
    expect(screen.getByRole('link', { name: 'Change the draft' })).toBeTruthy();
    press('Ask to publish');
    const form = await screen.findByRole('dialog');
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Ready' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Ask a second person' }));
    expect(
      await screen.findByText('Publishing Growth, version 1, waits for a second person'),
    ).toBeTruthy();
    expect(
      sent.find(({ path }) => path === '/api/v1/staff/plans/p1/versions/v1/publish'),
    ).toMatchObject({ method: 'POST', body: { revision: 3, reason: 'Ready' } });
  });

  it('offers no editing while a request to publish is open', async () => {
    staff([READ, CREATE, PUBLISH]);
    version({ requestId: 'r1' });
    open('/console/plans/p1/versions/v1');
    await heading('Growth, version 1');
    expect(
      screen.getByText("A request to publish this plan's draft is waiting for a second person"),
    ).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Change the draft' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ask to publish' })).toBeNull();
  });

  it('retires a published version with a reason', async () => {
    staff([READ, PUBLISH]);
    version({ state: 'published', effectiveFrom: '2026-12-28T10:00:00Z' });
    answers['POST /api/v1/staff/plans/p1/versions/v1/retire'] = () => done();
    open('/console/plans/p1/versions/v1');
    await heading('Growth, version 1');
    press('Retire');
    const form = await screen.findByRole('dialog');
    fireEvent.click(within(form).getByRole('button', { name: 'Retire this version' }));
    expect(await within(form).findByText('Say why.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText(/^Reason/), { target: { value: 'Replaced' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Retire this version' }));
    expect(await screen.findByText('Growth, version 1 was retired')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/plans/p1/versions/v1/retire',
      body: { reason: 'Replaced' },
    });
  });

  it('describes a request to publish', () => {
    expect(
      requestText({
        kind: 'plan.publish',
        change: { reference: 'growth', name: 'Growth', version: 2, versionId: 'v2', revision: 1 },
      } as unknown as ApprovalRequest),
    ).toBe('Publish version 2 of the plan Growth (growth)');
  });
});
