import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, heading, open, problem, sent } from '../account/testing';
import type { PlanVersion } from './queries';

const QUOTE = 'POST /api/v1/staff/plans/p1/versions/v1/quote';

function staff() {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['support_administrator'], permissions: ['platform.plans.read'] });
}

function version() {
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
      prices: [
        { currency: 'GHS', baseAmount: 25000, feeBasisPoints: 250, ticketFeeAmount: 0 },
        { currency: 'BHD', baseAmount: 25000, feeBasisPoints: 250, ticketFeeAmount: 100 },
      ],
      entitlements: [],
    },
    updatedAt: '2026-12-29T09:00:00Z',
    catalogue: { billing: ['monthly'], entitlements: [] },
  };
  answers['GET /api/v1/staff/plans/p1/versions/v1'] = () => Response.json(body);
}

async function section() {
  open('/console/plans/p1/versions/v1');
  await heading('Growth, version 1');
  return screen.getByRole('region', { name: 'Work out a quote' });
}

describe('quotes', () => {
  it('asks for a rounding rule and offers none of its own', async () => {
    staff();
    version();
    const quote = await section();
    expect(within(quote).getByLabelText<HTMLSelectElement>('Rounding rule').value).toBe('');
    fireEvent.click(within(quote).getByRole('button', { name: 'Work it out' }));
    expect(await within(quote).findByText('Choose a rounding rule.')).toBeTruthy();
    expect(sent).toHaveLength(0);
  });

  it('sends amounts in minor units and shows every line of the answer', async () => {
    staff();
    version();
    answers[QUOTE] = () =>
      Response.json({
        currency: 'BHD',
        rounding: 'half_even',
        subscription: {
          start: 25000,
          lines: [{ reference: 'launch', amount: 2500 }],
          leftOut: ['loyal'],
          total: 22500,
        },
        ticket: {
          price: 1250,
          percentagePart: 31,
          fixedPart: 100,
          fee: { start: 131, lines: [], leftOut: [], total: 131 },
        },
      });
    const quote = await section();
    fireEvent.change(within(quote).getByLabelText('Currency'), { target: { value: 'BHD' } });
    fireEvent.change(within(quote).getByLabelText('Rounding rule'), {
      target: { value: 'half_even' },
    });
    fireEvent.change(within(quote).getByLabelText(/^Ticket price/), {
      target: { value: '1.250' },
    });
    fireEvent.click(within(quote).getByRole('button', { name: 'Add a discount' }));
    fireEvent.change(within(quote).getByLabelText('Name'), { target: { value: 'launch' } });
    fireEvent.change(within(quote).getByLabelText('Percentage'), { target: { value: '10' } });
    fireEvent.change(within(quote).getByLabelText(/^Priority/), { target: { value: '5' } });
    fireEvent.click(within(quote).getByRole('button', { name: 'Work it out' }));
    expect(await within(quote).findByText('The quote, with Halves to even')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff/plans/p1/versions/v1/quote',
      body: {
        currency: 'BHD',
        rounding: 'half_even',
        ticketPrice: 1250,
        discounts: [
          {
            reference: 'launch',
            applies: 'subscription',
            kind: 'percent',
            value: 1000,
            priority: 5,
            stacks: false,
          },
        ],
      },
    });
    expect(within(quote).getByText('Discount launch')).toBeTruthy();
    expect(within(quote).getByText(/22\.500/)).toBeTruthy();
    expect(within(quote).getByText('loyal')).toBeTruthy();
    expect(within(quote).getByText(/0\.131/)).toBeTruthy();
    expect(within(quote).getByText('A preview. Nothing is charged, sent or kept.')).toBeTruthy();
  });

  it('says plainly when a discount would go below zero', async () => {
    staff();
    version();
    answers[QUOTE] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'discounts', code: 'BELOW_ZERO' }] });
    const quote = await section();
    fireEvent.change(within(quote).getByLabelText('Rounding rule'), { target: { value: 'up' } });
    fireEvent.click(within(quote).getByRole('button', { name: 'Work it out' }));
    expect(
      await within(quote).findByText(
        'A discount is larger than what is left. Nothing goes below zero.',
      ),
    ).toBeTruthy();
  });
});
