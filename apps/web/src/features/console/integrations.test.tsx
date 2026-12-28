import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { ApprovalRequest, IntegrationProfile } from './queries';
import { requestText } from './words';

const CONFIGURE = 'platform.integrations.configure';
const SECRET = 'typed-once-secret';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['super_administrator'], permissions });
}

function integration(extra: Partial<IntegrationProfile> = {}): IntegrationProfile {
  const body: IntegrationProfile = {
    integration: {
      id: 'i1',
      provider: 'Paystack',
      category: 'payments',
      environment: 'sandbox',
      status: 'available',
      settings: { markets: ['GH'], currencies: ['GHS'], note: null },
      version: 2,
      createdAt: '2026-12-28T09:00:00Z',
      updatedAt: '2026-12-28T09:00:00Z',
    },
    ...extra,
  };
  answers['GET /api/v1/staff/integrations/i1'] = () => Response.json(body);
  answers['GET /api/v1/staff/integrations/i1/history'] = () =>
    Response.json({ items: [], more: false });
  answers['GET /api/v1/staff/integrations'] = () =>
    Response.json({
      items: [body.integration],
      categories: [
        { key: 'payments', group: 'payments' },
        { key: 'sms', group: 'communication' },
      ],
      environments: ['sandbox', 'production'],
    });
  return body;
}

describe('the integration registry', () => {
  it('appears only to staff who configure integrations', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([CONFIGURE])).toEqual(['X05.home', 'X05.integrations']);
    expect(ids(['platform.markets.manage'])).not.toContain('X05.integrations');
  });

  it('lists entries, says nothing is connected, and never shows green', async () => {
    staff([CONFIGURE]);
    integration({ integration: { ...integration().integration, status: 'configured' } });
    open('/console/integrations');
    await heading('Integrations');
    expect(screen.getByText('Nothing here is connected or checked yet')).toBeTruthy();
    expect((await screen.findByRole('link', { name: 'Paystack' })).getAttribute('href')).toBe(
      '/console/integrations/i1',
    );
    const badge = screen.getByText('Credentials in place');
    expect(badge.closest('[data-tone]')?.getAttribute('data-tone')).toBe('info');
  });

  it('refuses the page to anyone else', async () => {
    staff(['platform.tenants.read']);
    open('/console/integrations');
    await heading('Integrations');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
  });

  it('adds an entry with its environment and codes', async () => {
    staff([CONFIGURE]);
    integration();
    answers['POST /api/v1/staff/integrations'] = () => Response.json({ id: 'i2' }, { status: 201 });
    open('/console/integrations');
    await heading('Integrations');
    await screen.findByRole('link', { name: 'Paystack' });
    press('Add an integration');
    const adding = await screen.findByRole('dialog');
    const change = (label: string, value: string) => {
      fireEvent.change(within(adding).getByLabelText(new RegExp(`^${label}`)), {
        target: { value },
      });
    };
    change('Provider', 'Africa SMS');
    change('Category', 'sms');
    fireEvent.click(within(adding).getByRole('radio', { name: 'Production' }));
    change('Countries it works in', 'gh, ng ng');
    change('Reason', 'Messaging for P11');
    fireEvent.click(within(adding).getByRole('button', { name: 'Add an integration' }));
    expect(
      await screen.findByText('Africa SMS was added. It has no credentials yet.'),
    ).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/integrations',
      body: {
        provider: 'Africa SMS',
        category: 'sms',
        environment: 'production',
        settings: { markets: ['GH', 'NG'], currencies: [], note: null },
        reason: 'Messaging for P11',
      },
    });
  });

  it('shows credentials by their names only, and asks for new ones through a request', async () => {
    staff([CONFIGURE]);
    integration({
      integration: { ...integration().integration, status: 'configured' },
      credential: {
        id: 'k1',
        fields: ['publicKey', 'secretKey'],
        setBy: 'Ada Lovelace',
        activatedAt: '2026-12-28T09:00:00Z',
      },
    });
    answers['POST /api/v1/staff/integrations/i1/credentials'] = () =>
      Response.json({ outcome: 'requested', requestId: 'r1' });
    answers['GET /api/v1/staff/approvals/r1'] = () => problem(404, 'NOT_FOUND');
    open('/console/integrations/i1');
    await heading('Paystack (Sandbox)');
    expect(screen.getByText('Not checked: no connection to this provider exists yet')).toBeTruthy();
    fireEvent.click(screen.getByRole('tab', { name: 'Credentials' }));
    expect(await screen.findByText('publicKey, secretKey')).toBeTruthy();
    expect(screen.getByText('Sealed. Never shown.')).toBeTruthy();

    press('Replace credentials');
    const form = await screen.findByRole('dialog');
    const values = within(form).getAllByLabelText('Value');
    const [first, second] = values;
    if (!first || !second) throw new Error('two values expected');
    expect(values.map((input) => input.getAttribute('type'))).toEqual(['password', 'password']);
    expect(
      within(form)
        .getAllByLabelText(/^Name/)
        .map((input) => (input as HTMLInputElement).value),
    ).toEqual(['publicKey', 'secretKey']);
    fireEvent.change(first, { target: { value: 'typed-public-value' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Send for approval' }));
    expect(await within(form).findByText('Give every value a name and enter it.')).toBeTruthy();
    expect(sent).toEqual([]);

    fireEvent.change(second, { target: { value: SECRET } });
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Rotation' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Send for approval' }));
    expect(
      await screen.findByText('The credentials for Paystack were sealed and wait for approval.'),
    ).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff/integrations/i1/credentials',
      body: {
        fields: [
          { name: 'publicKey', value: 'typed-public-value' },
          { name: 'secretKey', value: SECRET },
        ],
        version: 2,
        reason: 'Rotation',
      },
    });
    expect(document.body.textContent).not.toContain(SECRET);
  });

  it('revokes at once, and says why when there is nothing to revoke', async () => {
    staff([CONFIGURE]);
    integration({
      credential: {
        id: 'k1',
        fields: ['secretKey'],
        setBy: null,
        activatedAt: '2026-12-28T09:00:00Z',
      },
    });
    answers['POST /api/v1/staff/integrations/i1/credentials/revoke'] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'credentials', code: 'NONE' }] });
    open('/console/integrations/i1');
    await heading('Paystack (Sandbox)');
    press('Revoke credentials');
    const form = await screen.findByRole('dialog');
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Leaked' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Revoke credentials' }));
    expect(
      await within(form).findByText('There are no credentials in use to revoke.'),
    ).toBeTruthy();
    expect(screen.queryByText(/were revoked/)).toBeNull();

    answers['POST /api/v1/staff/integrations/i1/credentials/revoke'] = () => done();
    fireEvent.click(within(form).getByRole('button', { name: 'Revoke credentials' }));
    expect(
      await screen.findByText('The credentials of Paystack were revoked and erased.'),
    ).toBeTruthy();
  });

  it('describes a credentials request without any value', () => {
    const request = {
      kind: 'integration.credentials',
      change: {
        provider: 'Paystack',
        environment: 'production',
        fields: ['publicKey', 'secretKey'],
        credential: 'k2',
        replaces: null,
      },
    } as unknown as ApprovalRequest;
    expect(requestText(request)).toBe(
      'New credentials for Paystack (Production): publicKey, secretKey',
    );
  });
});
