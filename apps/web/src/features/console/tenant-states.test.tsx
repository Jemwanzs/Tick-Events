import { fireEvent, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, done, heading, open, press, problem, sent, type } from '../account/testing';
import type { ApprovalRequest, TenantProfile, TenantSummary } from './queries';
import { tenantSteps } from './tenant-change-page';
import { requestText } from './words';

const READ = 'platform.tenants.read';
const SUSPEND = 'platform.tenants.suspend';
const RESTORE = 'platform.tenants.restore';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['super_administrator'], permissions });
}

const harbour: TenantSummary = {
  id: 't1',
  name: 'Harbour Events',
  state: 'active',
  createdAt: '2026-12-20T09:00:00Z',
  members: 4,
};

function profile(extra: Partial<TenantProfile> = {}, tenant: Partial<TenantSummary> = {}) {
  const body: TenantProfile = {
    tenant: { ...harbour, ...tenant },
    people: { active: 4, suspended: 0, owners: 1, administrators: 0, invitations: 0 },
    owners: [],
    ...extra,
  };
  answers['GET /api/v1/staff/tenants/t1'] = () => Response.json(body);
  answers['GET /api/v1/staff/tenants/t1/history'] = () => Response.json({ items: [], more: false });
}

describe('states set by staff', () => {
  it('offers suspending an active or restricted workspace, and lifting a suspension', () => {
    const all = () => true;
    const only = (permission: string) => (asked: string) => asked === permission;
    expect(tenantSteps(harbour, all)).toEqual(['suspend']);
    expect(tenantSteps({ ...harbour, state: 'restricted' }, all)).toEqual(['suspend']);
    expect(tenantSteps({ ...harbour, state: 'suspended' }, all)).toEqual(['restore']);
    for (const state of ['draft', 'pending_verification', 'archived', 'closed']) {
      expect(tenantSteps({ ...harbour, state }, all)).toEqual([]);
    }
    expect(tenantSteps(harbour, only(RESTORE))).toEqual([]);
    expect(tenantSteps({ ...harbour, state: 'suspended' }, only(SUSPEND))).toEqual([]);
  });

  it('shows why and since when a workspace is suspended, and a request that waits', async () => {
    staff([READ, RESTORE]);
    profile(
      { suspension: { kind: 'security', since: '2026-12-27T08:00:00Z' }, requestId: 'r1' },
      { state: 'suspended' },
    );
    open('/console/tenants/t1');
    await heading('Harbour Events');
    expect(screen.getByText('Suspended for')).toBeTruthy();
    expect(screen.getByText('security')).toBeTruthy();
    expect(screen.getByText('Suspended since')).toBeTruthy();
    expect(screen.getByText('A request about this workspace waits for a decision')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Open the request' }).getAttribute('href')).toBe(
      '/console/approvals/r1',
    );
    expect(screen.getByRole('link', { name: 'Lift suspension' }).getAttribute('href')).toBe(
      '/console/tenants/t1/restore',
    );
  });

  it('offers no change without the right', async () => {
    staff([READ]);
    profile();
    open('/console/tenants/t1');
    await heading('Harbour Events');
    expect(screen.queryByRole('link', { name: 'Suspend workspace' })).toBeNull();
  });

  it('suspends only with a kind and a reason, and follows a request to its page', async () => {
    staff([READ, SUSPEND]);
    profile();
    answers['POST /api/v1/staff/tenants/t1/suspend'] = () =>
      Response.json({ outcome: 'requested', requestId: 'r1' });
    answers['GET /api/v1/staff/approvals/r1'] = () => problem(404, 'NOT_FOUND');
    open('/console/tenants/t1/suspend');
    await heading('Suspend workspace');
    expect(await screen.findByText(/nobody in Harbour Events can open it/)).toBeTruthy();
    press('Suspend workspace');
    expect((await screen.findAllByText('Choose why.')).length).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    fireEvent.click(screen.getByRole('radio', { name: /Administrative/ }));
    type('Reason', 'Events that never take place');
    press('Suspend workspace');
    expect(
      await screen.findByText('The suspension of Harbour Events waits for approval.'),
    ).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/tenants/t1/suspend',
        body: { kind: 'administrative', reason: 'Events that never take place' },
      },
    ]);
  });

  it('suspends for security at once, and says why the API refused', async () => {
    staff([READ, SUSPEND]);
    profile();
    let answer = () => problem(409, 'STALE_VERSION');
    answers['POST /api/v1/staff/tenants/t1/suspend'] = () => answer();
    open('/console/tenants/t1/suspend');
    await heading('Suspend workspace');
    fireEvent.click(await screen.findByRole('radio', { name: /Security/ }));
    type('Reason', 'Account taken over');
    press('Suspend workspace');
    expect(await screen.findByRole('alert')).toBeTruthy();

    answer = () => Response.json({ outcome: 'done' });
    press('Suspend workspace');
    expect(await screen.findByText('Harbour Events is suspended.')).toBeTruthy();
    await heading('Harbour Events');
  });

  it('lifts a suspension with a reason', async () => {
    staff([READ, RESTORE]);
    profile({}, { state: 'suspended' });
    answers['POST /api/v1/staff/tenants/t1/restore'] = () => done();
    open('/console/tenants/t1/restore');
    await heading('Lift suspension');
    expect(await screen.findByText(/becomes active again/)).toBeTruthy();
    type('Reason', 'The owner secured their account');
    press('Lift suspension');
    expect(await screen.findByText('Harbour Events is active again.')).toBeTruthy();
    expect(sent.at(-1)).toMatchObject({
      path: '/api/v1/staff/tenants/t1/restore',
      body: { reason: 'The owner secured their account' },
    });
  });

  it('does not offer a change that does not apply to the workspace', async () => {
    staff([READ, SUSPEND]);
    profile({}, { state: 'draft' });
    open('/console/tenants/t1/suspend');
    await heading('Suspend workspace');
    expect(await screen.findByText('This change is not offered for this workspace')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Suspend workspace' })).toBeNull();
  });

  it('describes a request to suspend in words', () => {
    expect(
      requestText({
        kind: 'tenant.suspend',
        change: {
          state: { from: 'active', to: 'suspended' },
          kind: 'administrative',
          name: 'Harbour Events',
        },
      } as unknown as ApprovalRequest),
    ).toBe('Suspend the workspace Harbour Events for administrative reasons');
  });
});
