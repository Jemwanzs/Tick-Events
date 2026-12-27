import { screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent, type } from '../account/testing';
import type { TenantProfile, TenantSummary } from './queries';
import { mayInviteOwner } from './tenant-create-page';

const READ = 'platform.tenants.read';
const CREATE = 'platform.tenants.create';
const FIRST_PAGE = '/api/v1/staff/tenants?sort=name&page=1';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['super_administrator'], permissions });
}

const harbour: TenantSummary = {
  id: 't1',
  name: 'Harbour Events',
  state: 'draft',
  createdAt: '2026-12-27T09:00:00Z',
  members: 0,
};

const invitation = {
  email: 'a•••@harbour.test',
  sentAt: '2026-12-27T09:00:00Z',
  expiresAt: '2027-01-03T09:00:00Z',
  expired: false,
};

function body(extra: Partial<TenantProfile> = {}, tenant: Partial<TenantSummary> = {}) {
  const profile: TenantProfile = {
    tenant: { ...harbour, ...tenant },
    people: { active: 0, suspended: 0, owners: 0, administrators: 0, invitations: 1 },
    owners: [],
    ...extra,
  };
  return profile;
}

function profile(extra: Partial<TenantProfile> = {}, tenant: Partial<TenantSummary> = {}) {
  answers['GET /api/v1/staff/tenants/t1'] = () => Response.json(body(extra, tenant));
  answers['GET /api/v1/staff/tenants/t1/history'] = () => Response.json({ items: [], more: false });
}

function fill() {
  type('Workspace name', 'Harbour Events');
  type("Owner's email address", 'amara@harbour.test');
  type('Reason', 'Signed up by phone');
}

describe('setting up a workspace', () => {
  it('is offered in the register only to whoever may do it', async () => {
    staff([READ, CREATE]);
    answers[`GET ${FIRST_PAGE}`] = () => Response.json({ items: [], total: 0, size: 50 });
    open('/console/tenants');
    await heading('Organizers and workspaces');
    expect(
      (await screen.findByRole('link', { name: 'Set up a workspace' })).getAttribute('href'),
    ).toBe('/console/tenants/new');
  });

  it('is not offered without the right, and its page says so', async () => {
    staff([READ]);
    answers[`GET ${FIRST_PAGE}`] = () => Response.json({ items: [], total: 0, size: 50 });
    open('/console/tenants');
    await heading('Organizers and workspaces');
    expect(screen.queryByRole('link', { name: 'Set up a workspace' })).toBeNull();
    open('/console/tenants/new');
    await heading('Set up a workspace');
    expect(screen.queryByRole('button', { name: 'Set up workspace' })).toBeNull();
  });

  it('needs a name, an address and a reason, then opens the new workspace', async () => {
    staff([READ, CREATE]);
    profile({ ownerInvitation: invitation });
    answers['POST /api/v1/staff/tenants'] = () => Response.json({ id: 't1' }, { status: 201 });
    open('/console/tenants/new');
    await heading('Set up a workspace');
    press('Set up workspace');
    expect((await screen.findAllByText('Enter a name.')).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    fill();
    press('Set up workspace');
    expect(
      await screen.findByText('Harbour Events is set up, and its owner is invited.'),
    ).toBeTruthy();
    await heading('Harbour Events');
    expect(sent).toHaveLength(1);
    expect(sent[0]).toMatchObject({
      method: 'POST',
      path: '/api/v1/staff/tenants',
      body: { name: 'Harbour Events', email: 'amara@harbour.test', reason: 'Signed up by phone' },
    });
    expect((sent[0]?.body as { key?: unknown }).key).toMatch(/^[0-9a-f-]{36}$/);
  });

  it('sends the same key again after a failure, so a retry makes no second workspace', async () => {
    staff([READ, CREATE]);
    profile({ ownerInvitation: invitation });
    let answer = () => problem(503, 'UNAVAILABLE');
    answers['POST /api/v1/staff/tenants'] = () => answer();
    open('/console/tenants/new');
    await heading('Set up a workspace');
    fill();
    press('Set up workspace');
    expect(await screen.findByRole('alert')).toBeTruthy();
    answer = () => Response.json({ id: 't1' }, { status: 201 });
    press('Set up workspace');
    await heading('Harbour Events');
    const keys = sent.map((request) => (request.body as { key: string }).key);
    expect(keys).toHaveLength(2);
    expect(keys[0]).toBe(keys[1]);
  });

  it('shows a duplicate next to the name', async () => {
    staff([READ, CREATE]);
    answers['POST /api/v1/staff/tenants'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'name', code: 'ALREADY_PENDING' }] });
    open('/console/tenants/new');
    await heading('Set up a workspace');
    fill();
    press('Set up workspace');
    const message = 'This address already has a workspace of this name waiting to be accepted.';
    expect((await screen.findAllByText(message)).length).toBeGreaterThan(0);
  });
});

describe('a workspace waiting for its owner', () => {
  it('offers inviting again only for a draft that waits, to whoever may', () => {
    const all = () => true;
    const none = () => false;
    expect(mayInviteOwner(body({ ownerInvitation: invitation }), all)).toBe(true);
    expect(mayInviteOwner(body({ ownerInvitation: invitation }), none)).toBe(false);
    expect(mayInviteOwner(body(), all)).toBe(false);
    expect(mayInviteOwner(body({ ownerInvitation: invitation }, { state: 'closed' }), all)).toBe(
      false,
    );
  });

  it('shows the masked address and when the invitation ends', async () => {
    staff([READ, CREATE]);
    profile({ ownerInvitation: invitation });
    open('/console/tenants/t1');
    await heading('Harbour Events');
    expect(screen.getByText('Waiting for its owner to accept the invitation')).toBeTruthy();
    expect(screen.getAllByText('a•••@harbour.test').length).toBeGreaterThan(0);
    expect(screen.getByRole('link', { name: 'Invite the owner again' }).getAttribute('href')).toBe(
      '/console/tenants/t1/owner-invitation',
    );
  });

  it('says when the invitation has expired', async () => {
    staff([READ]);
    profile({ ownerInvitation: { ...invitation, expired: true } });
    open('/console/tenants/t1');
    await heading('Harbour Events');
    expect(screen.getByText("The owner's invitation has expired")).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Invite the owner again' })).toBeNull();
  });

  it('invites the owner again with an address and a reason', async () => {
    staff([READ, CREATE]);
    profile({ ownerInvitation: invitation });
    answers['POST /api/v1/staff/tenants/t1/owner-invitation'] = () => done();
    open('/console/tenants/t1/owner-invitation');
    await heading('Invite the owner again');
    await screen.findByLabelText("Owner's email address");
    type("Owner's email address", 'baraka@harbour.test');
    type('Reason', 'Wrong address before');
    press('Send invitation');
    expect(await screen.findByText('The invitation is sent.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      path: '/api/v1/staff/tenants/t1/owner-invitation',
      body: { email: 'baraka@harbour.test', reason: 'Wrong address before' },
    });
  });

  it('does not offer it once the workspace has its owner', async () => {
    staff([READ, CREATE]);
    profile({}, { members: 1 });
    open('/console/tenants/t1/owner-invitation');
    await heading('Invite the owner again');
    expect(await screen.findByText('This workspace is not waiting for an owner')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Send invitation' })).toBeNull();
  });
});
