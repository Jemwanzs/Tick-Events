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
import { changeLines, recordText } from './audit-page';
import type { ApprovalRequest, PlatformRecord, StaffInvitation } from './queries';
import { requestText } from './words';

const READ = 'platform.staff.read';
const MANAGE = 'platform.staff.manage';

function staff(permissions: string[], roles = ['platform_owner']) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () => Response.json({ roles, permissions });
  answers['GET /api/v1/staff/members'] = () => Response.json({ items: [] });
}

const sent_: StaffInvitation = {
  id: 'i1',
  email: 'kofi@example.test',
  roles: ['support_administrator'],
  status: 'pending',
  invitedBy: 'Grace',
  reason: 'Joins support',
  sentAt: '2026-12-20T09:00:00Z',
  expiresAt: '2026-12-27T09:00:00Z',
  createdAt: '2026-12-20T09:00:00Z',
  allowed: ['resend', 'withdraw'],
};
const waiting: StaffInvitation = {
  id: 'i2',
  email: 'lena@example.test',
  roles: ['security_administrator'],
  status: 'awaiting_approval',
  invitedBy: 'Grace',
  reason: 'Security lead',
  requestId: 'q1',
  createdAt: '2026-12-21T09:00:00Z',
  allowed: [],
};

function invitations(items: StaffInvitation[]) {
  answers['GET /api/v1/staff/invitations'] = () => Response.json({ items, more: false });
}

describe('staff invitations in the console', () => {
  it('lists invitations, and asks before withdrawing one', async () => {
    staff([READ, MANAGE]);
    invitations([waiting, sent_]);
    answers['POST /api/v1/staff/invitations/i1/withdraw'] = () => done();
    open('/console/staff');
    await heading('Staff');
    expect((await screen.findAllByText('kofi@example.test')).length).toBeGreaterThan(0);
    expect(screen.getAllByText('Sent').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Waiting for approval').length).toBeGreaterThan(0);
    expect(screen.getAllByRole('link', { name: 'See the request' })[0]?.getAttribute('href')).toBe(
      '/console/approvals/q1',
    );
    expect(screen.getByRole('link', { name: 'Invite to the staff' }).getAttribute('href')).toBe(
      '/console/staff/invite',
    );

    // The register draws each row as a table row and as a card.
    const [menu] = screen.getAllByRole('button', {
      name: 'Actions for the invitation to kofi@example.test',
    });
    if (!menu) throw new Error('no menu for the invitation');
    fireEvent.click(menu);
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Withdraw' }));
    const dialog = await screen.findByRole('alertdialog');
    expect(within(dialog).getByText(/stops working at once/)).toBeTruthy();
    expect(sent).toEqual([]);
    fireEvent.click(within(dialog).getByRole('button', { name: 'Withdraw' }));
    expect(
      await screen.findByText('The invitation to kofi@example.test was withdrawn'),
    ).toBeTruthy();
    expect(sent.map(({ path }) => path)).toEqual(['/api/v1/staff/invitations/i1/withdraw']);
  });

  it('offers no invitation to readers without the right to manage staff', async () => {
    staff([READ], ['platform_auditor']);
    invitations([sent_]);
    open('/console/staff');
    await heading('Staff');
    await screen.findAllByText('kofi@example.test');
    expect(screen.queryByRole('link', { name: 'Invite to the staff' })).toBeNull();
  });

  it('invites, and sends roles that need approval to the request', async () => {
    staff([READ, MANAGE]);
    let outcome: object = { outcome: 'sent', invitationId: 'i1' };
    answers['POST /api/v1/staff/invitations'] = () => Response.json(outcome, { status: 201 });
    invitations([]);
    const { router } = open('/console/staff/invite');
    await heading('Invite to the staff');
    expect(screen.getByRole('group', { name: 'Sent at once' })).toBeTruthy();
    expect(screen.getByRole('checkbox', { name: 'Platform owner' })).toBeTruthy();

    press('Invite');
    expect((await screen.findAllByText('Choose at least one role.')).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    type('Email', 'kofi@example.test');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Support administrator' }));
    type('Reason', ' Joins support ');
    press('Invite');
    await heading('Staff');
    expect(sent[0]?.body).toEqual({
      email: 'kofi@example.test',
      roles: ['support_administrator'],
      reason: 'Joins support',
    });

    outcome = { outcome: 'requested', invitationId: 'i2', requestId: 'q1' };
    answers['GET /api/v1/staff/approvals/q1'] = () => Response.json(approval);
    await router.navigate('/console/staff/invite');
    await heading('Invite to the staff');
    type('Email', 'lena@example.test');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Security administrator' }));
    type('Reason', 'Security lead');
    press('Invite');
    await heading('Invite lena@example.test to the staff as Security administrator');
  });

  it('keeps the owner role to owners, and shows what the API refuses beside the field', async () => {
    staff([READ, MANAGE], ['super_administrator']);
    answers['POST /api/v1/staff/invitations'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'email', code: 'ALREADY_STAFF' }] });
    open('/console/staff/invite');
    await heading('Invite to the staff');
    expect(screen.queryByRole('checkbox', { name: 'Platform owner' })).toBeNull();
    type('Email', 'grace@example.test');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Auditor' }));
    type('Reason', 'Audit');
    press('Invite');
    expect(
      (await screen.findAllByText('This address belongs to someone on the staff already.')).length,
    ).toBeGreaterThan(0);
  });

  it('refuses the invite page without the right to manage staff', async () => {
    staff([READ], ['platform_auditor']);
    open('/console/staff/invite');
    await heading('Invite to the staff');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
  });
});

const approval = {
  id: 'q1',
  kind: 'staff.invite',
  targetKind: 'staff_invitation',
  targetId: 'i2',
  change: { email: 'lena@example.test', roles: ['security_administrator'] },
  reason: 'Security lead',
  requestedBy: 'Grace',
  mine: true,
  status: 'pending',
  noSecondPerson: false,
  singleApprover: false,
  waitUntil: '2026-12-22T09:00:00Z',
  expiresAt: '2026-12-28T09:00:00Z',
  createdAt: '2026-12-21T09:00:00Z',
  updatedAt: '2026-12-21T09:00:00Z',
  allowed: ['cancel'],
  steps: [{ action: 'requested', by: 'Grace', occurredAt: '2026-12-21T09:00:00Z' }],
} as unknown as ApprovalRequest;

describe('words for invitations', () => {
  it('describes an invitation request and its history', () => {
    expect(requestText(approval)).toBe(
      'Invite lena@example.test to the staff as Security administrator',
    );
    const record = {
      id: 'e1',
      action: 'staff.invited',
      by: 'Grace',
      targetKind: 'staff_invitation',
      targetId: 'i2',
      targetName: 'lena@example.test',
      changes: { roles: { from: [], to: ['security_administrator', 'platform_auditor'] } },
      occurredAt: '2026-12-21T09:00:00Z',
    } as unknown as PlatformRecord;
    expect(recordText(record)).toBe('Grace invited lena@example.test to the platform staff');
    expect(changeLines(record)).toEqual([
      { label: 'Roles', value: 'Security administrator, Auditor' },
    ]);
  });
});

describe('the link of a staff invitation', () => {
  function offer(email = ada.email) {
    answers['POST /api/v1/staff-invitations/open'] = () =>
      Response.json({ email, roles: ['support_administrator'], expiresAt: '2026-12-28T10:00:00Z' });
  }
  function signedIn(secondStep = true) {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    answers['GET /api/v1/account/second-step'] = () =>
      Response.json({ enabled: secondStep, recoveryCodesLeft: secondStep ? 10 : 0 });
  }

  it('takes its secret out of the address, and joins when asked', async () => {
    signedIn();
    offer();
    answers['POST /api/v1/staff-invitations/accept'] = () => done();
    const { router } = open('/staff-invitation#the-secret');
    await heading("Join the Tick'Events staff");
    expect(router.state.location.hash).toBe('');
    expect(screen.getByText(/with these roles: Support administrator/)).toBeTruthy();
    // Afterwards the account is staff, and the console opens.
    answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
    answers['GET /api/v1/staff/access'] = () =>
      Response.json({ roles: ['support_administrator'], permissions: [] });
    press('Join the staff');
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/console');
    });
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff-invitations/accept',
      body: { token: 'the-secret' },
    });
  });

  it('asks for two-step sign-in before joining', async () => {
    signedIn(false);
    offer();
    open('/staff-invitation#the-secret');
    expect(await screen.findByText('Turn on two-step sign-in first')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Join the staff' })).toBeNull();
  });

  it('explains why an account of a workspace cannot join', async () => {
    signedIn();
    offer();
    answers['POST /api/v1/staff-invitations/accept'] = () => problem(409, 'WORKSPACE_ACCOUNT');
    open('/staff-invitation#the-secret');
    await heading("Join the Tick'Events staff");
    press('Join the staff');
    expect(await screen.findByText('This account cannot join the staff')).toBeTruthy();
  });

  it('does not offer to join with another address', async () => {
    signedIn();
    offer('someone.else@example.org');
    open('/staff-invitation#the-secret');
    expect(await screen.findByText('You are signed in as ada@example.org')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Join the staff' })).toBeNull();
  });

  it('says so when the link does not work', async () => {
    answers['POST /api/v1/staff-invitations/open'] = () => problem(422, 'LINK_NOT_VALID');
    open('/staff-invitation#old');
    await heading('This invitation no longer works');
    expect(asked).toContain('/api/v1/account');
  });
});
