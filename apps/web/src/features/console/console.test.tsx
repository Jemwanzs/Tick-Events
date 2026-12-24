import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, heading, open, problem } from '../account/testing';
import { changeLines, recordText } from './audit-page';
import { consoleMenu } from './console-area';
import type { PlatformRecord } from './queries';

const AUDIT = 'platform.audit.read';

function staff(roles: string[], permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () => Response.json({ roles, permissions });
}

/** The console's menu, as the sidebar of a wide screen. */
async function menu() {
  return within(await screen.findByRole('navigation', { name: 'Platform console' }));
}

// The schema says nothing of what `changes` holds, so a sample has to be cast.
const record = (id: string, extra: object = {}) =>
  ({
    id,
    action: 'staff.appointed',
    targetKind: 'user',
    targetId: 'person-9',
    targetName: 'Grace',
    changes: { role: { to: 'platform_owner' } },
    occurredAt: '2026-12-20T09:00:00Z',
    ...extra,
  }) as unknown as PlatformRecord;

describe('the console boundary', () => {
  it('shows everyone else the page of an address that does not exist', async () => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    answers['GET /api/v1/staff/access'] = () => problem(404, 'NOT_FOUND');
    open('/console/audit');
    await heading('Page not found');
    expect(screen.queryByText('Platform console')).toBeNull();
    expect(asked).not.toContain('/api/v1/staff/audit');
  });

  it('leaves the console out of the account menu of everyone else', async () => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    open('/account');
    await heading('Your profile');
    expect(screen.queryByRole('link', { name: 'Platform console' })).toBeNull();
  });

  it('offers the console in the account menu to staff', async () => {
    staff(['platform_owner'], [AUDIT]);
    open('/account');
    await heading('Your profile');
    expect(
      (await screen.findAllByRole('link', { name: 'Platform console' }))[0]?.getAttribute('href'),
    ).toBe('/console');
  });

  it('asks someone who is not signed in to sign in, and comes back', async () => {
    const { router } = open('/console');
    await heading('Welcome back.');
    expect(router.state.location.state).toEqual({ from: '/console' });
  });
});

describe('the console menu', () => {
  it('shows each role only the areas it allows', async () => {
    staff(['platform_owner'], [AUDIT]);
    open('/console');
    await heading('Platform console');
    expect(screen.getByText('Platform owner')).toBeTruthy();
    const owner = await menu();
    expect(owner.getByRole('link', { name: 'Home' })).toBeTruthy();
    expect(owner.getByRole('link', { name: 'Audit log' }).getAttribute('href')).toBe(
      '/console/audit',
    );
  });

  it('says plainly when nothing is built for a role yet', async () => {
    staff(['finance_administrator'], []);
    open('/console');
    await heading('Platform console');
    expect(screen.getByText('Finance administrator')).toBeTruthy();
    expect(screen.getByText(/Nothing in the console needs your roles yet/)).toBeTruthy();
    const finance = await menu();
    expect(finance.queryByRole('link', { name: 'Audit log' })).toBeNull();
    expect(finance.queryByText('Security and governance')).toBeNull();
  });

  it('keeps groups in order and leaves out empty ones', () => {
    expect(consoleMenu([]).map(({ id }) => id)).toEqual(['overview']);
    expect(consoleMenu([AUDIT, 'platform.unknown']).map(({ id }) => id)).toEqual([
      'overview',
      'governance',
    ]);
  });

  it('shows a missing page inside the console for an unknown address', async () => {
    staff(['platform_owner'], [AUDIT]);
    open('/console/nothing');
    await heading('Page not found');
    expect((await menu()).getByRole('link', { name: 'Home' })).toBeTruthy();
  });
});

describe('the audit log', () => {
  it('lists what was done, and reads older records after the last one shown', async () => {
    staff(['platform_auditor'], [AUDIT]);
    answers['GET /api/v1/staff/audit'] = () =>
      Response.json({ items: [record('r2', { by: 'Ada' })], more: true });
    answers['GET /api/v1/staff/audit?before=r2'] = () =>
      Response.json({ items: [record('r1')], more: false });
    open('/console/audit');
    await heading('Audit log');
    expect(await screen.findByText('Ada appointed Grace to the platform staff')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Show older' }));
    expect(
      await screen.findByText('The server appointed Grace to the platform staff'),
    ).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Show older' })).toBeNull();
  });

  it('refuses without asking the API when the roles do not reach it', async () => {
    staff(['support_administrator'], []);
    open('/console/audit');
    await heading('Audit log');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
    expect(asked).not.toContain('/api/v1/staff/audit');
  });

  it('says why when a right was lost since the console opened', async () => {
    staff(['security_administrator'], [AUDIT]);
    answers['GET /api/v1/staff/audit'] = () => problem(403, 'NOT_ALLOWED');
    open('/console/audit');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
  });

  it('words records it knows, and stays general for the rest', () => {
    expect(recordText(record('r1', { action: 'staff.something_new' }))).toBe(
      'Something was changed on the platform',
    );
    expect(recordText(record('r1', { targetName: undefined }))).toBe(
      'The server appointed someone to the platform staff',
    );
    expect(changeLines(record('r1'))).toEqual([{ label: 'Role', value: 'Platform owner' }]);
    expect(changeLines(record('r1', { changes: { role: { to: 'new_role' } } }))).toEqual([
      { label: 'Role', value: 'Another role' },
    ]);
    expect(changeLines(record('r1', { changes: { id: { to: 'x' } } }))).toEqual([]);
  });
});
