import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { ApprovalRequest, DiscountEntry, PlanVersion } from './queries';
import { requestText } from './words';

const REQUEST = 'platform.discounts.request';
const APPROVE = 'platform.discounts.approve';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['finance_administrator'], permissions });
}

function discount(extra: Partial<DiscountEntry> = {}) {
  const entry: DiscountEntry = {
    id: 'd1',
    reference: 'LAUNCH-2027',
    description: 'Offer for the first organizers',
    applies: 'subscription',
    basisPoints: 1000,
    priority: 5,
    stacks: false,
    planReference: 'growth',
    startsAt: '2026-12-29T09:00:00Z',
    reason: 'Launch',
    state: 'in_force',
    requestId: 'a1',
    approvedAt: '2026-12-29T10:00:00Z',
    version: 2,
    createdBy: 'Sample Name',
    createdAt: '2026-12-29T09:00:00Z',
    updatedAt: '2026-12-29T10:00:00Z',
    ...extra,
  };
  answers['GET /api/v1/staff/discounts'] = () => Response.json({ items: [entry] });
  answers['GET /api/v1/staff/discounts/d1'] = () => Response.json(entry);
  answers['GET /api/v1/staff/discounts/d1/history'] = () =>
    Response.json({ items: [], more: false });
  return entry;
}

function plans() {
  answers['GET /api/v1/staff/plans'] = () =>
    Response.json({
      items: [
        {
          id: 'p1',
          reference: 'growth',
          name: 'Growth',
          published: null,
          createdAt: '2026-12-29T09:00:00Z',
        },
      ],
      catalogue: { billing: ['monthly'], entitlements: [] },
    });
}

function dialog() {
  return screen.findByRole('dialog');
}

function fill(form: HTMLElement, label: string, value: string) {
  fireEvent.change(within(form).getByLabelText(label), { target: { value } });
}

describe('discounts', () => {
  it('appear only to staff who may ask for them', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([REQUEST])).toContain('X05.discounts');
    expect(ids(['platform.plans.read'])).not.toContain('X05.discounts');
  });

  it('lists discounts with their state, value and whom they are for, in words', async () => {
    staff([REQUEST, APPROVE]);
    discount({ state: 'pending', tenantName: 'Harbour Events', tenantId: 't1' });
    open('/console/discounts');
    await heading('Discounts');
    expect(screen.getByText('Every discount needs a second person')).toBeTruthy();
    const link = await screen.findByRole('link', { name: 'LAUNCH-2027' });
    expect(link.getAttribute('href')).toBe('/console/discounts/d1');
    expect(screen.getByText('Waiting for approval')).toBeTruthy();
    expect(screen.getByText('10%')).toBeTruthy();
    expect(screen.getByText('Harbour Events, on growth')).toBeTruthy();
  });

  it('refuses the pages to anyone else', async () => {
    staff(['platform.plans.read']);
    open('/console/discounts/d1');
    await heading('Discounts');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/discounts'))).toBe(false);
  });

  it('asks a second person for a discount, in minor units, and opens it', async () => {
    staff([REQUEST]);
    discount({ state: 'pending' });
    plans();
    answers['POST /api/v1/staff/discounts'] = () =>
      Response.json({ id: 'd1', requestId: 'a1' }, { status: 201 });
    open('/console/discounts');
    await screen.findByRole('link', { name: 'LAUNCH-2027' });
    press('Ask for a discount');
    const form = await dialog();
    const submit = () => {
      fireEvent.click(within(form).getByRole('button', { name: 'Ask a second person' }));
    };
    submit();
    expect(await within(form).findByText('Give the discount a reference.')).toBeTruthy();
    fill(form, 'Reference', 'loyal-ghs');
    fill(form, 'Description', 'For loyal organizers');
    fireEvent.click(within(form).getByLabelText('A fixed amount'));
    fill(form, 'Amount', '10.50');
    submit();
    expect(
      await within(form).findByText('Give the currency of the amount, such as GHS.'),
    ).toBeTruthy();
    fill(form, 'Currency', 'ghs');
    await within(form).findByRole('option', { name: /growth/ });
    fill(form, 'Plan', 'growth');
    fireEvent.click(within(form).getByLabelText('Stacks with other discounts'));
    fill(form, 'Reason', 'Kept prices for loyal organizers');
    submit();
    expect(await screen.findByText('LOYAL-GHS waits for a second person')).toBeTruthy();
    await heading('Discount LAUNCH-2027');
    expect(sent.find(({ path }) => path === '/api/v1/staff/discounts')?.body).toEqual({
      reference: 'LOYAL-GHS',
      description: 'For loyal organizers',
      applies: 'subscription',
      kind: 'amount',
      value: 1050,
      currency: 'GHS',
      priority: 0,
      stacks: true,
      planReference: 'growth',
      country: null,
      tenantId: null,
      startsAt: null,
      endsAt: null,
      usesLimit: null,
      reason: 'Kept prices for loyal organizers',
    });
  });

  it('says why the API refused a discount', async () => {
    staff([REQUEST]);
    discount();
    plans();
    answers['POST /api/v1/staff/discounts'] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'value', code: 'ABOVE_PRICE' }] });
    open('/console/discounts');
    await screen.findByRole('link', { name: 'LAUNCH-2027' });
    press('Ask for a discount');
    const form = await dialog();
    fill(form, 'Reference', 'BIG');
    fill(form, 'Description', 'Too much');
    fill(form, 'Percentage', '10');
    await within(form).findByRole('option', { name: /growth/ });
    fill(form, 'Plan', 'growth');
    fill(form, 'Reason', 'Trying');
    fireEvent.click(within(form).getByRole('button', { name: 'Ask a second person' }));
    expect(
      await within(form).findByText(
        "This is more than the plan's published price in that currency.",
      ),
    ).toBeTruthy();
  });

  it('shows a pending discount with its request, and no way to end it', async () => {
    staff([REQUEST]);
    discount({ state: 'pending', approvedAt: null, version: 1 });
    open('/console/discounts/d1');
    await heading('Discount LAUNCH-2027');
    expect(screen.getByText(/applies once a second person approves/)).toBeTruthy();
    const link = screen.getByRole('link', { name: 'Open the request' });
    expect(link.getAttribute('href')).toBe('/console/approvals/a1');
    expect(screen.queryByRole('button', { name: 'End the discount' })).toBeNull();
    expect(
      screen.getByText('These never change. To change a discount, end it and ask for another.'),
    ).toBeTruthy();
  });

  it('ends a discount in force, with a reason', async () => {
    staff([REQUEST]);
    discount();
    answers['POST /api/v1/staff/discounts/d1/end'] = () => done();
    open('/console/discounts/d1');
    await heading('Discount LAUNCH-2027');
    press('End the discount');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'End the discount' }));
    expect(await within(form).findByText(/reason/i)).toBeTruthy();
    fill(form, 'Reason', 'Campaign over');
    fireEvent.click(within(form).getByRole('button', { name: 'End the discount' }));
    expect(await screen.findByText('LAUNCH-2027 ended')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff/discounts/d1/end',
      body: { version: 2, reason: 'Campaign over' },
    });
  });

  it('names what a request to approve a discount would do', () => {
    expect(
      requestText({
        kind: 'discount.grant',
        change: { reference: 'LAUNCH-2027', basisPoints: 1000, applies: 'subscription' },
      } as unknown as ApprovalRequest),
    ).toBe('Put the discount LAUNCH-2027 into force: 10% off the subscription');
  });

  it('includes approved discounts in a quote for those who may read them', async () => {
    staff(['platform.plans.read', REQUEST]);
    const body: PlanVersion = {
      id: 'v1',
      planId: 'p1',
      reference: 'growth',
      number: 1,
      state: 'published',
      revision: 1,
      terms: {
        name: 'Growth',
        description: null,
        billing: 'monthly',
        trialDays: 0,
        graceDays: 0,
        markets: [],
        note: null,
        prices: [{ currency: 'GHS', baseAmount: 25000, feeBasisPoints: 250, ticketFeeAmount: 0 }],
        entitlements: [],
      },
      updatedAt: '2026-12-29T09:00:00Z',
      catalogue: { billing: ['monthly'], entitlements: [] },
    };
    answers['GET /api/v1/staff/plans/p1/versions/v1'] = () => Response.json(body);
    answers['POST /api/v1/staff/plans/p1/versions/v1/quote'] = () =>
      Response.json({
        currency: 'GHS',
        rounding: 'half_up',
        subscription: {
          start: 25000,
          lines: [{ reference: 'LAUNCH-2027', amount: 2500 }],
          leftOut: [],
          total: 22500,
        },
        recorded: ['LAUNCH-2027'],
      });
    open('/console/plans/p1/versions/v1');
    await heading('Growth, version 1');
    const quote = screen.getByRole('region', { name: 'Work out a quote' });
    fireEvent.change(within(quote).getByLabelText('Rounding rule'), {
      target: { value: 'half_up' },
    });
    fireEvent.click(within(quote).getByLabelText('Include the approved discounts in force now'));
    fireEvent.click(within(quote).getByRole('button', { name: 'Work it out' }));
    expect(
      await within(quote).findByText('Approved discounts considered: LAUNCH-2027'),
    ).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({
      currency: 'GHS',
      rounding: 'half_up',
      ticketPrice: null,
      discounts: [],
      recorded: true,
      tenantId: null,
      country: null,
    });
  });
});
