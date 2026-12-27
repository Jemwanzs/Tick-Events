import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, heading, open, press, problem, sent, type } from '../account/testing';
import { consoleMenu } from './console-area';
import type { TenantProfile, TenantSummary } from './queries';

const READ = 'platform.tenants.read';
const REVEAL = 'platform.users.reveal';
const FIRST_PAGE = '/api/v1/staff/tenants?sort=name&page=1';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['support_administrator'], permissions });
}

const harbour: TenantSummary = {
  id: 't1',
  name: 'Harbour Events',
  state: 'active',
  createdAt: '2026-12-20T09:00:00Z',
  lastActiveAt: '2026-12-26T09:00:00Z',
  members: 4,
  owner: { name: 'Amara', email: 'a•••@harbour.test' },
};
const empty: TenantSummary = {
  id: 't2',
  name: 'Quiet Hall',
  state: 'draft',
  createdAt: '2026-12-21T09:00:00Z',
  members: 0,
};

const profile: TenantProfile = {
  tenant: harbour,
  people: { active: 4, suspended: 1, owners: 1, administrators: 2, invitations: 3 },
  owners: [{ id: 'u1', name: 'Amara', email: 'a•••@harbour.test', since: '2026-12-20T09:00:00Z' }],
};

function page(items: TenantSummary[], total = items.length) {
  return () => Response.json({ items, total, size: 50 });
}

describe('the tenant register', () => {
  it('appears in the menu for every staff role, which all may read it', () => {
    const ids = consoleMenu([READ]).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids).toEqual(['X05.home', 'X05.tenants']);
  });

  it('lists workspaces with masked owners, and filters and pages through them', async () => {
    staff([READ]);
    answers[`GET ${FIRST_PAGE}`] = page([harbour, empty], 120);
    answers['GET /api/v1/staff/tenants?state=suspended&sort=name&page=1'] = page([]);
    answers['GET /api/v1/staff/tenants?sort=name&page=2'] = page([empty], 120);
    open('/console/tenants');
    await heading('Organizers and workspaces');
    expect(
      (await screen.findAllByRole('link', { name: 'Harbour Events' }))[0]?.getAttribute('href'),
    ).toBe('/console/tenants/t1');
    expect(screen.getAllByText('a•••@harbour.test').length).toBeGreaterThan(0);
    expect(screen.getAllByText('No active owner').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Never').length).toBeGreaterThan(0);
    expect(screen.getByText(/1.+50.+120/)).toBeTruthy();

    press('Next');
    await waitFor(() => {
      expect(asked).toContain('/api/v1/staff/tenants?sort=name&page=2');
    });

    // Another filter starts again at the first page.
    fireEvent.change(screen.getByLabelText('State'), { target: { value: 'suspended' } });
    expect(await screen.findByText('No workspace matches these filters.')).toBeTruthy();
    const filters = screen.getByRole('group', { name: 'Filters' });
    fireEvent.click(within(filters).getByRole('button', { name: 'Clear filters' }));
    await waitFor(() => {
      expect(asked.at(-1)).toBe(FIRST_PAGE);
    });
  });

  it('searches once typing pauses', async () => {
    staff([READ]);
    answers[`GET ${FIRST_PAGE}`] = page([harbour, empty]);
    answers['GET /api/v1/staff/tenants?search=harb&sort=name&page=1'] = page([harbour]);
    open('/console/tenants');
    await heading('Organizers and workspaces');
    type('Search by workspace or owner', 'harb');
    await waitFor(() => {
      expect(asked).toContain('/api/v1/staff/tenants?search=harb&sort=name&page=1');
    });
  });

  it('refuses without asking the API when the roles do not reach it', async () => {
    staff(['platform.audit.read']);
    open('/console/tenants');
    await heading('Organizers and workspaces');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/tenants'))).toBe(false);
  });
});

describe('Organizer 360', () => {
  function withProfile() {
    answers['GET /api/v1/staff/tenants/t1'] = () => Response.json(profile);
    answers['GET /api/v1/staff/tenants/t1/history'] = () =>
      Response.json({ items: [], more: false });
  }

  it('shows the workspace and who belongs, with no way to the full address without the right', async () => {
    staff([READ]);
    withProfile();
    open('/console/tenants/t1');
    await heading('Harbour Events');
    expect(screen.getByText('t1')).toBeTruthy();
    fireEvent.click(await screen.findByRole('tab', { name: 'People and access' }));
    expect(await screen.findByText('Open invitations')).toBeTruthy();
    expect(screen.getByText('a•••@harbour.test')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Show full address' })).toBeNull();
  });

  it('shows a full address only for a reason, and only on this page', async () => {
    staff([READ, REVEAL]);
    withProfile();
    answers['POST /api/v1/staff/tenants/t1/owner-email'] = () =>
      Response.json({ email: 'amara@harbour.test' });
    open('/console/tenants/t1');
    await heading('Harbour Events');
    fireEvent.click(await screen.findByRole('tab', { name: 'People and access' }));
    press('Show full address');
    const dialog = await screen.findByRole('dialog');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Show address' }));
    expect(
      (await within(dialog).findAllByText('Say why you need the full address.')).length,
    ).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    fireEvent.change(within(dialog).getByLabelText('Reason'), {
      target: { value: 'The owner asked for help by phone' },
    });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Show address' }));
    expect(await screen.findByText('amara@harbour.test')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/tenants/t1/owner-email',
        body: { owner: 'u1', reason: 'The owner asked for help by phone' },
      },
    ]);
    expect(screen.queryByRole('button', { name: 'Show full address' })).toBeNull();
  });

  it('says so when the daily number of addresses is used up', async () => {
    staff([READ, REVEAL]);
    withProfile();
    answers['POST /api/v1/staff/tenants/t1/owner-email'] = () =>
      problem(429, 'TOO_MANY_ATTEMPTS', {}, { 'Retry-After': '3600' });
    open('/console/tenants/t1');
    await heading('Harbour Events');
    fireEvent.click(await screen.findByRole('tab', { name: 'People and access' }));
    press('Show full address');
    const dialog = await screen.findByRole('dialog');
    fireEvent.change(within(dialog).getByLabelText('Reason'), {
      target: { value: 'Checking a complaint' },
    });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Show address' }));
    expect(await within(dialog).findByRole('alert')).toBeTruthy();
    expect(screen.queryByText('amara@harbour.test')).toBeNull();
  });

  it('answers like a missing page for a workspace that does not exist', async () => {
    staff([READ]);
    answers['GET /api/v1/staff/tenants/x'] = () => problem(404, 'NOT_FOUND');
    open('/console/tenants/x');
    await heading('Page not found');
  });
});
