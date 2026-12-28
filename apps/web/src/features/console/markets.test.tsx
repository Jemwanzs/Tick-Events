import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent, type } from '../account/testing';
import { consoleMenu } from './console-area';
import type { ApprovalRequest, CurrencyEntry, LanguageEntry, MarketProfile } from './queries';
import { requestText } from './words';

const MANAGE = 'platform.markets.manage';
const ACTIVATE = 'platform.markets.activate';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['super_administrator'], permissions });
}

const shilling: CurrencyEntry = {
  id: 'c1',
  code: 'UGX',
  decimals: 0,
  status: 'enabled',
  version: 1,
  markets: 1,
  updatedAt: '2026-12-28T09:00:00Z',
};
const english: LanguageEntry = {
  id: 'l1',
  tag: 'en',
  direction: 'ltr',
  translation: 'reviewed',
  status: 'enabled',
  version: 1,
  markets: 1,
  updatedAt: '2026-12-28T09:00:00Z',
};

function registers() {
  answers['GET /api/v1/staff/currencies'] = () =>
    Response.json({ items: [shilling], known: ['UGX', 'USD', 'EUR'] });
  answers['GET /api/v1/staff/languages'] = () => Response.json({ items: [english] });
}

function market(extra: Partial<MarketProfile> = {}): MarketProfile {
  const body: MarketProfile = {
    market: {
      id: 'm1',
      country: 'UG',
      status: 'planned',
      organizerRegistration: false,
      eventPublishing: false,
      paidEvents: false,
      settings: {
        currencies: ['UGX'],
        defaultCurrency: 'UGX',
        languages: ['en'],
        defaultLanguage: 'en',
        timezones: ['Africa/Kampala'],
        defaultTimezone: 'Africa/Kampala',
        callingCode: '+256',
      },
      version: 3,
      createdAt: '2026-12-28T09:00:00Z',
      updatedAt: '2026-12-28T09:00:00Z',
    },
    prerequisites: [
      { item: 'payment_providers', met: false },
      { item: 'support', met: true, note: 'Shared desk', updatedAt: '2026-12-28T09:00:00Z' },
    ],
    moves: ['internal_testing'],
    ...extra,
  };
  answers['GET /api/v1/staff/markets/m1'] = () => Response.json(body);
  answers['GET /api/v1/staff/markets/m1/history'] = () => Response.json({ items: [], more: false });
  answers['GET /api/v1/staff/markets'] = () => Response.json({ items: [body.market] });
  return body;
}

describe('countries, currencies and languages', () => {
  it('shows the registers only to staff who manage markets', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([MANAGE])).toEqual(['X05.home', 'X05.markets', 'X05.currencies', 'X05.languages']);
    expect(ids([])).toEqual(['X05.home']);
  });

  it('lists markets and says they limit nothing yet', async () => {
    staff([MANAGE]);
    market();
    open('/console/markets');
    await heading('Countries and markets');
    expect(screen.getByText('Markets do not limit anything yet')).toBeTruthy();
    expect((await screen.findByRole('link', { name: 'Uganda (UG)' })).getAttribute('href')).toBe(
      '/console/markets/m1',
    );
    expect(screen.getByText('Planned')).toBeTruthy();
  });

  it('refuses the page to anyone else', async () => {
    staff(['platform.tenants.read']);
    open('/console/markets');
    await heading('Countries and markets');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
  });

  it('shows a market, its checklist, and the moves the API allows', async () => {
    staff([MANAGE]);
    market({ requestId: 'r1' });
    open('/console/markets/m1');
    await heading('Uganda');
    expect(screen.getByText('UGX · Ugandan Shilling (default)')).toBeTruthy();
    expect(
      screen.getByText('A request to open this market further waits for approval'),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole('tab', { name: 'Checklist (1 open)' }));
    expect(await screen.findByText('Payment providers')).toBeTruthy();
    expect(screen.getByText('Shared desk')).toBeTruthy();
  });

  it('opens a market further only through a request', async () => {
    staff([MANAGE, ACTIVATE]);
    market({
      market: { ...market().market, status: 'internal_testing' },
      moves: ['planned', 'pilot'],
    });
    answers['POST /api/v1/staff/markets/m1/state'] = () =>
      Response.json({ outcome: 'requested', requestId: 'r1' });
    answers['GET /api/v1/staff/approvals/r1'] = () => problem(404, 'NOT_FOUND');
    open('/console/markets/m1/state');
    await heading('Change state');
    const states = await screen.findAllByRole('radio');
    expect(states.map((radio) => radio.getAttribute('value'))).toEqual([
      'internal_testing',
      'planned',
      'pilot',
    ]);
    fireEvent.click(screen.getByRole('switch', { name: 'Paid events' }));
    type('Reason', 'Pilot with two organizers');
    press('Change state');
    expect((await screen.findAllByText('Paid events need event publishing on.')).length).toBe(2);
    expect(sent).toEqual([]);

    fireEvent.click(screen.getByRole('radio', { name: 'Pilot' }));
    fireEvent.click(screen.getByRole('switch', { name: 'Event publishing' }));
    press('Change state');
    expect(await screen.findByText('Opening Uganda further waits for approval.')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/markets/m1/state',
        body: {
          status: 'pilot',
          organizerRegistration: false,
          eventPublishing: true,
          paidEvents: true,
          reason: 'Pilot with two organizers',
          version: 3,
        },
      },
    ]);
  });

  it('tells staff without the activate permission that they may only close', async () => {
    staff([MANAGE]);
    market();
    open('/console/markets/m1/state');
    await heading('Change state');
    expect(await screen.findByText('You may close this market, not open it')).toBeTruthy();
  });

  it('prepares a country with the calling code filled in', async () => {
    staff([MANAGE]);
    registers();
    market();
    answers['GET /api/v1/staff/markets'] = () => Response.json({ items: [] });
    answers['POST /api/v1/staff/markets'] = () => Response.json({ id: 'm1' }, { status: 201 });
    open('/console/markets/new');
    await heading('Prepare a country');
    fireEvent.change(await screen.findByLabelText('Country'), { target: { value: 'UG' } });
    expect(await screen.findByDisplayValue('+256')).toBeTruthy();
    fireEvent.click(screen.getByRole('checkbox', { name: 'UGX · Ugandan Shilling' }));
    fireEvent.change(screen.getByLabelText('Default currency'), { target: { value: 'UGX' } });
    fireEvent.click(screen.getByRole('checkbox', { name: 'English (en)' }));
    fireEvent.change(screen.getByLabelText('Default language'), { target: { value: 'en' } });
    fireEvent.change(screen.getByLabelText('Add time zone'), {
      target: { value: 'Africa/Kampala' },
    });
    press('Add time zone');
    fireEvent.change(await screen.findByLabelText('Default time zone'), {
      target: { value: 'Africa/Kampala' },
    });
    type('Reason', 'Partner launch next year');
    press('Prepare the country');
    expect(await screen.findByText('Uganda is prepared as a planned market.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/markets',
      body: {
        country: 'UG',
        settings: {
          currencies: ['UGX'],
          defaultCurrency: 'UGX',
          languages: ['en'],
          defaultLanguage: 'en',
          timezones: ['Africa/Kampala'],
          defaultTimezone: 'Africa/Kampala',
          callingCode: '+256',
        },
        reason: 'Partner launch next year',
      },
    });
  });

  it('lists currencies, adds one, and explains one in use', async () => {
    staff([MANAGE]);
    registers();
    answers['POST /api/v1/staff/currencies'] = () => Response.json({ id: 'c2' }, { status: 201 });
    answers['POST /api/v1/staff/currencies/c1/status'] = () => problem(409, 'IN_USE');
    answers['GET /api/v1/staff/currencies/c1/history'] = () =>
      Response.json({ items: [], more: false });
    open('/console/currencies');
    await heading('Currencies');
    expect(await screen.findByText('UGX · Ugandan Shilling')).toBeTruthy();

    press('Add a currency');
    const adding = await screen.findByRole('dialog');
    const choices = within(adding)
      .getAllByRole('option')
      .map((option) => option.getAttribute('value'));
    expect(choices).toEqual(['', 'USD', 'EUR']);
    fireEvent.change(within(adding).getByLabelText('Currency'), { target: { value: 'USD' } });
    fireEvent.change(within(adding).getByLabelText('Reason'), { target: { value: 'Pilot' } });
    fireEvent.click(within(adding).getByRole('button', { name: 'Add a currency' }));
    expect(await screen.findByText('USD is added.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({ body: { code: 'USD', reason: 'Pilot' } });

    press('Manage UGX');
    const managing = await screen.findByRole('dialog');
    fireEvent.change(within(managing).getByLabelText('Reason'), { target: { value: 'Unused' } });
    fireEvent.click(within(managing).getByRole('button', { name: 'Disable' }));
    expect(await screen.findByText('A market uses this')).toBeTruthy();
  });

  it('records a language without claiming the interface is translated', async () => {
    staff([MANAGE]);
    registers();
    answers['POST /api/v1/staff/languages'] = () => Response.json({ id: 'l2' }, { status: 201 });
    open('/console/languages');
    await heading('Languages');
    expect(screen.getByText('Listing a language does not translate the interface')).toBeTruthy();
    expect(await screen.findByText('English (en)')).toBeTruthy();
    expect(screen.getByText('Available')).toBeTruthy();

    press('Add a language');
    const adding = await screen.findByRole('dialog');
    fireEvent.change(within(adding).getByLabelText('Language tag'), { target: { value: 'ar' } });
    fireEvent.change(within(adding).getByLabelText('Writing direction'), {
      target: { value: 'rtl' },
    });
    fireEvent.change(within(adding).getByLabelText('Reason'), { target: { value: 'Gulf pilot' } });
    fireEvent.click(within(adding).getByRole('button', { name: 'Add a language' }));
    expect(await screen.findByText('ar is added.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      body: { tag: 'ar', direction: 'rtl', translation: 'planned', reason: 'Gulf pilot' },
    });
  });

  it('describes a request to open a market in words', () => {
    expect(
      requestText({
        kind: 'market.open',
        change: {
          country: 'UG',
          from: {
            status: 'internal_testing',
            organizerRegistration: false,
            eventPublishing: false,
            paidEvents: false,
          },
          to: {
            status: 'pilot',
            organizerRegistration: true,
            eventPublishing: true,
            paidEvents: false,
          },
          outstanding: [],
        },
      } as unknown as ApprovalRequest),
    ).toBe('Open Uganda: Pilot, with Organizer registration, Event publishing switched on');
  });

  it('saves a checklist item', async () => {
    staff([MANAGE]);
    market();
    answers['PUT /api/v1/staff/markets/m1/prerequisites/payment_providers'] = () => done();
    open('/console/markets/m1');
    await heading('Uganda');
    fireEvent.click(screen.getByRole('tab', { name: 'Checklist (1 open)' }));
    press('Update Payment providers');
    const dialog = await screen.findByRole('dialog');
    fireEvent.click(within(dialog).getByRole('switch', { name: 'Met' }));
    fireEvent.click(within(dialog).getByRole('button', { name: 'Save' }));
    expect(await screen.findByText('The checklist is updated.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'PUT',
      path: '/api/v1/staff/markets/m1/prerequisites/payment_providers',
      body: { met: true },
    });
  });
});
