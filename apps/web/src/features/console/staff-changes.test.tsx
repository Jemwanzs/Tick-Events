import { fireEvent, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent, type } from '../account/testing';
import { changeLines, recordText } from './audit-page';
import { memberSteps } from './member-change-page';
import type { ApprovalRequest, PlatformRecord, StaffMember } from './queries';
import { requestText } from './words';

const READ = 'platform.staff.read';
const MANAGE = 'platform.staff.manage';

const kofi: StaffMember = {
  id: 'u2',
  name: 'Kofi',
  email: 'kofi@example.test',
  roles: ['support_administrator'],
  active: true,
  suspended: false,
};

function staff(permissions: string[], roles = ['platform_owner']) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () => Response.json({ roles, permissions });
}

function member(shown: StaffMember) {
  answers[`GET /api/v1/staff/members/${shown.id}`] = () => Response.json(shown);
  answers[`GET /api/v1/staff/members/${shown.id}/history`] = () =>
    Response.json({ items: [], more: false });
}

describe('changing staff access in the console', () => {
  it('offers each change only where the API would make it', () => {
    const owner = { person: 'person-1', owner: true };
    const admin = { person: 'person-1', owner: false };
    expect(memberSteps(kofi, owner)).toEqual(['roles', 'suspend', 'end-sessions']);
    expect(memberSteps({ ...kofi, suspended: true }, owner)).toEqual([
      'roles',
      'restore',
      'end-sessions',
    ]);
    // Nobody changes their own access.
    expect(memberSteps({ ...kofi, id: 'person-1' }, owner)).toEqual([]);
    // Only an owner suspends or restores another owner.
    const grace = { ...kofi, roles: ['platform_owner'] };
    expect(memberSteps(grace, admin)).toEqual(['roles', 'end-sessions']);
  });

  it('shows the changes on a member', async () => {
    staff([READ, MANAGE]);
    member(kofi);
    open('/console/staff/u2');
    await heading('Kofi');
    expect(screen.getByRole('link', { name: 'Change roles' }).getAttribute('href')).toBe(
      '/console/staff/u2/roles',
    );
    expect(screen.getByRole('link', { name: 'Suspend' }).getAttribute('href')).toBe(
      '/console/staff/u2/suspend',
    );
    expect(screen.getByRole('link', { name: 'Sign out everywhere' })).toBeTruthy();
  });

  it('shows a suspension, and no changes to readers', async () => {
    staff([READ], ['platform_auditor']);
    member({ ...kofi, id: 'u3', suspended: true });
    open('/console/staff/u3');
    await heading('Kofi');
    expect((await screen.findAllByText('Suspended')).length).toBeGreaterThan(0);
    expect(screen.queryByRole('link', { name: 'Change roles' })).toBeNull();
  });

  it('changes roles at once, or sends them to a request', async () => {
    staff([READ, MANAGE]);
    member(kofi);
    let outcome: object = { outcome: 'done' };
    answers['POST /api/v1/staff/members/u2/roles'] = () => Response.json(outcome);
    const { router } = open('/console/staff/u2/roles');
    await heading('Change roles');
    expect(await screen.findByText('Roles now: Support administrator.')).toBeTruthy();
    const support = screen.getByRole('checkbox', { name: 'Support administrator' });
    expect((support as HTMLInputElement).checked).toBe(true);

    press('Change roles');
    expect((await screen.findAllByText('Say why.')).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    fireEvent.click(screen.getByRole('checkbox', { name: 'Auditor' }));
    type('Reason', ' Covers audits ');
    press('Change roles');
    await heading('Kofi');
    expect(sent[0]?.body).toEqual({
      roles: ['support_administrator', 'platform_auditor'],
      reason: 'Covers audits',
    });
    expect(await screen.findByText('The roles of Kofi changed.')).toBeTruthy();

    outcome = { outcome: 'requested', requestId: 'q1' };
    answers['GET /api/v1/staff/approvals/q1'] = () =>
      Response.json({
        id: 'q1',
        kind: 'staff.roles',
        targetKind: 'user',
        targetId: 'u2',
        change: { from: ['support_administrator'], to: ['security_administrator'] },
        reason: 'Security lead',
        requestedBy: 'Ada',
        mine: true,
        status: 'pending',
        noSecondPerson: false,
        singleApprover: false,
        waitUntil: '2026-12-27T09:00:00Z',
        expiresAt: '2027-01-02T09:00:00Z',
        createdAt: '2026-12-26T09:00:00Z',
        updatedAt: '2026-12-26T09:00:00Z',
        allowed: ['cancel'],
        steps: [],
      });
    await router.navigate('/console/staff/u2/roles');
    await screen.findByText('Roles now: Support administrator.');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Security administrator' }));
    type('Reason', 'Security lead');
    press('Change roles');
    await heading(
      "Change a staff member's roles from Support administrator to Security administrator",
    );
  });

  it('keeps the owner role for whoever may not change it', async () => {
    staff([READ, MANAGE], ['super_administrator']);
    member({ ...kofi, roles: ['platform_owner', 'support_administrator'] });
    answers['POST /api/v1/staff/members/u2/roles'] = () => Response.json({ outcome: 'done' });
    open('/console/staff/u2/roles');
    await heading('Change roles');
    expect(await screen.findByText(/stays as it is/)).toBeTruthy();
    expect(screen.queryByRole('checkbox', { name: 'Platform owner' })).toBeNull();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Auditor' }));
    type('Reason', 'Covers audits');
    press('Change roles');
    await screen.findByText('The roles of Kofi changed.');
    expect(sent[0]?.body).toEqual({
      roles: ['platform_owner', 'support_administrator', 'platform_auditor'],
      reason: 'Covers audits',
    });
  });

  it('suspends with a reason, and says why the API refused', async () => {
    staff([READ, MANAGE]);
    member(kofi);
    let answer = () => problem(409, 'LAST_OWNER');
    answers['POST /api/v1/staff/members/u2/suspend'] = () => answer();
    open('/console/staff/u2/suspend');
    await heading('Suspend');
    expect(await screen.findByText(/loses all staff access at once/)).toBeTruthy();
    type('Reason', 'Laptop stolen');
    press('Suspend');
    expect(await screen.findByText('The last platform owner keeps the role')).toBeTruthy();

    answer = () => done();
    press('Suspend');
    await heading('Kofi');
    expect(await screen.findByText('Kofi is suspended.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      path: '/api/v1/staff/members/u2/suspend',
      body: { reason: 'Laptop stolen' },
    });
  });

  it('restores, and signs someone out everywhere', async () => {
    staff([READ, MANAGE]);
    member({ ...kofi, suspended: true });
    answers['POST /api/v1/staff/members/u2/restore'] = () => Response.json({ outcome: 'done' });
    answers['POST /api/v1/staff/members/u2/end-sessions'] = () => done();
    const { router } = open('/console/staff/u2/restore');
    await heading('Restore access');
    await screen.findByText(/gets back the roles/);
    type('Reason', 'Back from leave');
    press('Restore access');
    expect(await screen.findByText('The access of Kofi is restored.')).toBeTruthy();

    await router.navigate('/console/staff/u2/end-sessions');
    await heading('Sign out everywhere');
    await screen.findByText(/signed out on every device/);
    type('Reason', 'Shared computer');
    press('Sign out everywhere');
    expect(await screen.findByText('Kofi is signed out everywhere.')).toBeTruthy();
  });

  it('does not offer a change on someone it does not apply to', async () => {
    staff([READ, MANAGE]);
    member({ ...kofi, id: 'person-1', name: 'Ada' });
    open('/console/staff/person-1/suspend');
    await heading('Suspend');
    expect(await screen.findByText('This change is not offered for this person')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Suspend' })).toBeNull();
  });

  it('describes requests and history in words', () => {
    expect(
      requestText({
        kind: 'staff.roles',
        change: { from: ['super_administrator'], to: [] },
      } as unknown as ApprovalRequest),
    ).toBe("Change a staff member's roles from Super administrator to None left");
    expect(
      requestText({
        kind: 'staff.restore',
        change: { suspended: { from: true, to: false }, roles: ['security_administrator'] },
      } as unknown as ApprovalRequest),
    ).toBe('Restore the staff access of a member with these roles: Security administrator');
    const record = (action: string, changes: object): PlatformRecord =>
      ({
        id: 'r1',
        action,
        by: 'Ada',
        targetKind: 'user',
        targetId: 'u2',
        targetName: 'Kofi',
        reason: 'Laptop stolen',
        changes,
        occurredAt: '2026-12-26T09:00:00Z',
      }) as unknown as PlatformRecord;
    const suspended = record('staff.suspended', { suspended: { from: false, to: true } });
    expect(recordText(suspended)).toBe('Ada suspended Kofi');
    expect(changeLines(suspended)).toEqual([{ label: 'Staff access', value: 'Suspended' }]);
    const ended = record('staff.sessions_ended', { sessions: { from: 2, to: 0 } });
    expect(recordText(ended)).toBe('Ada signed Kofi out everywhere');
    expect(changeLines(ended)).toEqual([{ label: 'Sessions', value: '2 ended' }]);
    const lost = record('approval.cancelled', { rightLost: { from: false, to: true } });
    expect(changeLines(lost)).toEqual([
      { label: 'Why', value: 'The person who started it lost the right to it' },
    ]);
  });
});
