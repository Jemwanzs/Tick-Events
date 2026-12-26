import { screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, heading, open } from '../account/testing';
import { consoleMenu } from './console-area';
import type { StaffMember } from './queries';

const READ = 'platform.staff.read';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['platform_owner'], permissions });
  answers['GET /api/v1/staff/invitations'] = () => Response.json({ items: [], more: false });
}

const grace: StaffMember = {
  id: 'u1',
  name: 'Grace',
  email: 'grace@example.test',
  roles: ['platform_owner', 'security_administrator'],
  active: true,
  suspended: false,
};
const former: StaffMember = {
  id: 'u2',
  name: 'Kofi',
  email: 'kofi@example.test',
  roles: [],
  active: true,
  suspended: false,
};
const disabled: StaffMember = {
  id: 'u3',
  name: 'Lena',
  email: 'lena@example.test',
  roles: ['platform_auditor'],
  active: false,
  suspended: false,
};

describe('the staff register', () => {
  it('appears in the menu only for those who may read it', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([READ])).toEqual(['X05.home', 'X05.staff']);
    expect(ids(['platform.audit.read'])).not.toContain('X05.staff');
  });

  it('lists each staff member with their roles and state', async () => {
    staff([READ]);
    answers['GET /api/v1/staff/members'] = () =>
      Response.json({ items: [grace, former, disabled] });
    open('/console/staff');
    await heading('Staff');
    expect((await screen.findAllByRole('link', { name: 'Grace' }))[0]?.getAttribute('href')).toBe(
      '/console/staff/u1',
    );
    expect(screen.getAllByText('Platform owner, Security administrator').length).toBeGreaterThan(0);
    expect(screen.getAllByText('None left').length).toBeGreaterThan(0);
    expect(screen.getAllByText('No role').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Account disabled').length).toBeGreaterThan(0);
  });

  it('refuses without asking the API when the roles do not reach it', async () => {
    staff(['platform.approvals.review']);
    open('/console/staff');
    await heading('Staff');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
    expect(asked).not.toContain('/api/v1/staff/members');
  });
});

describe('one staff member', () => {
  it('shows their roles and what was done to their access', async () => {
    staff([READ]);
    answers['GET /api/v1/staff/members/u1'] = () => Response.json(grace);
    answers['GET /api/v1/staff/members/u1/history'] = () =>
      Response.json({
        items: [
          {
            id: 'e1',
            action: 'staff.appointed',
            targetKind: 'user',
            targetId: 'u1',
            targetName: 'Grace',
            changes: { role: { from: null, to: 'platform_owner' } },
            occurredAt: '2026-12-20T09:00:00Z',
          },
        ],
        more: false,
      });
    open('/console/staff/u1');
    await heading('Grace');
    expect(screen.getByText('grace@example.test')).toBeTruthy();
    expect(await screen.findByRole('heading', { name: 'Access history' })).toBeTruthy();
    expect(await screen.findByText(/appointed Grace to the platform staff/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'All staff' }).getAttribute('href')).toBe(
      '/console/staff',
    );
  });

  it('answers like a missing page for someone who is not staff', async () => {
    staff([READ]);
    answers['GET /api/v1/staff/members/x'] = () =>
      Response.json({ code: 'NOT_FOUND', title: 'Not found', status: 404 }, { status: 404 });
    open('/console/staff/x');
    await heading('Page not found');
  });
});
