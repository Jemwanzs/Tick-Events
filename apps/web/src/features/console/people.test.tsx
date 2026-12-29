import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  ada,
  answers,
  asked,
  done,
  heading,
  open,
  press,
  problem,
  sent,
  type,
} from '../account/testing';
import { consoleMenu } from './console-area';
import { personSteps } from './person-change-page';
import type { PersonProfile, PersonSummary } from './queries';

const READ = 'platform.users.read';
const RESTRICT = 'platform.users.restrict';
const REVEAL = 'platform.users.reveal';
const TENANTS = 'platform.tenants.read';
const FIRST_PAGE = '/api/v1/staff/people?sort=name&page=1';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['security_administrator'], permissions });
}

const amara: PersonSummary = {
  id: 'u1',
  name: 'Amara',
  email: 'a•••@harbour.test',
  verified: true,
  state: 'active',
  staff: false,
  secondStep: false,
  memberships: 1,
  registeredAt: '2026-12-20T09:00:00Z',
  lastActiveAt: '2026-12-26T09:00:00Z',
};
const grace: PersonSummary = {
  ...amara,
  id: 'u2',
  name: 'Grace',
  email: 'g•••@tickevents.test',
  staff: true,
  secondStep: true,
  memberships: 0,
  lastActiveAt: null,
};

function page(items: PersonSummary[], total = items.length) {
  return () => Response.json({ items, total, size: 50 });
}

function profile(person: Partial<PersonSummary> = {}, extra: Partial<PersonProfile> = {}) {
  const body: PersonProfile = {
    person: { ...amara, ...person },
    sessions: 2,
    passkeys: 1,
    workspaces: [
      {
        id: 't1',
        name: 'Harbour Events',
        state: 'active',
        membership: 'suspended',
        owner: true,
        administrator: false,
        joinedAt: '2026-12-20T09:00:00Z',
      },
    ],
    acceptances: [
      {
        reference: 'terms-of-service',
        number: 1,
        title: 'Terms of service',
        way: 'registration',
        acceptedAt: '2026-12-20T09:00:00Z',
      },
    ],
    ...extra,
  };
  answers['GET /api/v1/staff/people/u1'] = () => Response.json(body);
  answers['GET /api/v1/staff/people/u1/history'] = () => Response.json({ items: [], more: false });
}

describe('the register of people', () => {
  it('appears in the menu only for roles that may read accounts', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([READ])).toEqual(['X05.home', 'X05.people']);
    expect(ids([TENANTS, READ])).toEqual(['X05.home', 'X05.tenants', 'X05.people']);
    expect(ids([TENANTS])).not.toContain('X05.people');
  });

  it('lists accounts masked, and filters and pages through them', async () => {
    staff([READ]);
    answers[`GET ${FIRST_PAGE}`] = page([amara, grace], 120);
    answers['GET /api/v1/staff/people?state=restricted&sort=name&page=1'] = page([]);
    answers['GET /api/v1/staff/people?staff=true&sort=name&page=1'] = page([grace]);
    answers['GET /api/v1/staff/people?sort=name&page=2'] = page([grace], 120);
    open('/console/people');
    await heading('Platform users');
    expect((await screen.findAllByRole('link', { name: 'Amara' }))[0]?.getAttribute('href')).toBe(
      '/console/people/u1',
    );
    expect(screen.getAllByText('a•••@harbour.test').length).toBeGreaterThan(0);
    expect(screen.getAllByText("Tick'Events staff").length).toBeGreaterThan(0);
    expect(screen.getAllByText('Never').length).toBeGreaterThan(0);

    press('Next');
    await waitFor(() => {
      expect(asked).toContain('/api/v1/staff/people?sort=name&page=2');
    });

    fireEvent.change(screen.getByLabelText('Kind'), { target: { value: 'true' } });
    await waitFor(() => {
      expect(asked.at(-1)).toBe('/api/v1/staff/people?staff=true&sort=name&page=1');
    });
    fireEvent.change(screen.getByLabelText('Account'), { target: { value: 'restricted' } });
    fireEvent.change(screen.getByLabelText('Kind'), { target: { value: '' } });
    expect(await screen.findByText('No account matches these filters.')).toBeTruthy();
    const filters = screen.getByRole('group', { name: 'Filters' });
    fireEvent.click(within(filters).getByRole('button', { name: 'Clear filters' }));
    await waitFor(() => {
      expect(asked.at(-1)).toBe(FIRST_PAGE);
    });
  });

  it('searches once typing pauses', async () => {
    staff([READ]);
    answers[`GET ${FIRST_PAGE}`] = page([amara]);
    answers['GET /api/v1/staff/people?search=amara%40harbour.test&sort=name&page=1'] = page([
      amara,
    ]);
    open('/console/people');
    await heading('Platform users');
    type('Search by name, or a whole email address', 'amara@harbour.test');
    await waitFor(() => {
      expect(asked).toContain('/api/v1/staff/people?search=amara%40harbour.test&sort=name&page=1');
    });
  });

  it('refuses without asking the API when the roles do not reach it', async () => {
    staff([TENANTS]);
    open('/console/people');
    await heading('Platform users');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/people'))).toBe(false);
  });
});

describe('one account', () => {
  it('keeps the account state apart from each workspace membership', async () => {
    staff([READ, TENANTS]);
    profile();
    open('/console/people/u1');
    await heading('Amara');
    expect(screen.getByText("Tick'Events account")).toBeTruthy();
    expect(screen.getByText(/Each workspace membership has a state of its own/)).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Show full address' })).toBeNull();
    expect(screen.queryByRole('link', { name: 'Restrict account' })).toBeNull();
    fireEvent.click(await screen.findByRole('tab', { name: 'Workspaces' }));
    expect(
      (await screen.findAllByRole('link', { name: 'Harbour Events' }))[0]?.getAttribute('href'),
    ).toBe('/console/tenants/t1');
    expect(screen.getAllByText('Suspended').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Owner').length).toBeGreaterThan(0);
  });

  it('names a workspace without a link for someone who may not open workspaces', async () => {
    staff([READ]);
    profile();
    open('/console/people/u1');
    await heading('Amara');
    fireEvent.click(await screen.findByRole('tab', { name: 'Workspaces' }));
    expect((await screen.findAllByText('Harbour Events')).length).toBeGreaterThan(0);
    expect(screen.queryByRole('link', { name: 'Harbour Events' })).toBeNull();
  });

  it('lists the legal versions the account accepted, and how', async () => {
    staff([READ]);
    profile();
    open('/console/people/u1');
    await heading('Amara');
    fireEvent.click(await screen.findByRole('tab', { name: 'Legal acceptances' }));
    expect((await screen.findAllByText('Terms of service, version 1')).length).toBeGreaterThan(0);
    expect(screen.getAllByText('When creating the account').length).toBeGreaterThan(0);
  });

  it('shows a full address only for a reason, and only on this page', async () => {
    staff([READ, REVEAL]);
    profile();
    answers['POST /api/v1/staff/people/u1/email'] = () =>
      Response.json({ email: 'amara@harbour.test' });
    open('/console/people/u1');
    await heading('Amara');
    press('Show full address');
    const dialog = await screen.findByRole('dialog');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Show address' }));
    expect(
      (await within(dialog).findAllByText('Say why you need the full address.')).length,
    ).toBeGreaterThan(0);
    expect(sent).toEqual([]);
    fireEvent.change(within(dialog).getByLabelText('Reason'), {
      target: { value: 'The person asked for help by phone' },
    });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Show address' }));
    expect(await screen.findByText('amara@harbour.test')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/people/u1/email',
        body: { reason: 'The person asked for help by phone' },
      },
    ]);
  });

  it('answers like a missing page for an account that does not exist', async () => {
    staff([READ]);
    answers['GET /api/v1/staff/people/x'] = () => problem(404, 'NOT_FOUND');
    open('/console/people/x');
    await heading('Page not found');
  });
});

describe('changing an account', () => {
  it('offers restricting or signing out an active account, restoring a restricted one, and nothing for staff', () => {
    const all = () => true;
    expect(personSteps(amara, all)).toEqual(['restrict', 'signOut']);
    expect(personSteps({ ...amara, state: 'restricted' }, all)).toEqual(['restore']);
    expect(personSteps(grace, all)).toEqual([]);
    expect(personSteps(amara, (asked) => asked === READ)).toEqual([]);
  });

  it('restricts only with a reason, and goes back to the account', async () => {
    staff([READ, RESTRICT]);
    profile();
    answers['POST /api/v1/staff/people/u1/restrict'] = () => Response.json({ sessions: 2 });
    open('/console/people/u1');
    await heading('Amara');
    expect(screen.getByRole('link', { name: 'Restrict account' }).getAttribute('href')).toBe(
      '/console/people/u1/restrict',
    );
    expect(screen.getByRole('link', { name: 'Sign out everywhere' }).getAttribute('href')).toBe(
      '/console/people/u1/sign-out',
    );

    fireEvent.click(screen.getByRole('link', { name: 'Restrict account' }));
    await heading('Restrict account');
    expect(await screen.findByText(/memberships and tickets do not change/)).toBeTruthy();
    press('Restrict account');
    expect((await screen.findAllByText('Say why.')).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);
    type('Reason', 'The account was taken over');
    press('Restrict account');
    expect(await screen.findByText('The account of Amara is restricted.')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/people/u1/restrict',
        body: { reason: 'The account was taken over' },
      },
    ]);
    await heading('Amara');
  });

  it('says why the API refused', async () => {
    staff([READ, RESTRICT]);
    profile();
    answers['POST /api/v1/staff/people/u1/sign-out'] = () => problem(409, 'STAFF_ACCOUNT');
    open('/console/people/u1/sign-out');
    await heading('Sign out everywhere');
    await screen.findByLabelText('Reason');
    type('Reason', 'Lost phone');
    press('Sign out everywhere');
    expect(await screen.findByText('This is a staff account')).toBeTruthy();
  });

  it('restores a restricted account with a reason', async () => {
    staff([READ, RESTRICT]);
    profile({ state: 'restricted' }, { restrictedSince: '2026-12-27T08:00:00Z' });
    answers['POST /api/v1/staff/people/u1/restore'] = () => done();
    open('/console/people/u1/restore');
    await heading('Restore account');
    await screen.findByLabelText('Reason');
    type('Reason', 'The person secured their email');
    press('Restore account');
    expect(await screen.findByText('The account of Amara works again.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      path: '/api/v1/staff/people/u1/restore',
      body: { reason: 'The person secured their email' },
    });
  });

  it('does not offer a change to a staff account', async () => {
    staff([READ, RESTRICT]);
    profile({ staff: true });
    open('/console/people/u1/restrict');
    await heading('Restrict account');
    expect(await screen.findByText('This change is not offered for this account')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Restrict account' })).toBeNull();
  });
});
