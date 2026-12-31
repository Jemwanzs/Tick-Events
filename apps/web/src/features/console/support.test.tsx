import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { SupportCaseEntry, SupportProfile } from './queries';

const MANAGE = 'platform.support.manage';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['support_administrator'], permissions });
}

const login: SupportCaseEntry = {
  id: 'c1',
  number: 7,
  requesterId: 'p2',
  requesterName: 'Sample Name',
  category: 'account_access',
  subject: 'Cannot sign in on my phone',
  priority: 'normal',
  status: 'open',
  version: 2,
  workspaceId: 'w1',
  workspaceName: 'Harbour Events',
  workspaceState: 'suspended',
  assignedTo: null,
  assignedName: null,
  resolution: null,
  resolvedAt: null,
  closedAt: null,
  openedAt: '2026-12-30T09:00:00Z',
  updatedAt: '2026-12-30T10:00:00Z',
};

function profile(one: SupportCaseEntry = login, allowed: string[] = []): SupportProfile {
  return {
    case: one,
    allowed,
    messages: [
      {
        id: 'm1',
        fromStaff: false,
        authorName: 'Sample Name',
        body: 'The code never arrives.',
        sentAt: '2026-12-30T09:00:00Z',
      },
    ],
    notes: [
      {
        id: 'n1',
        authorName: 'Ada',
        body: 'Checked the mail log.',
        writtenAt: '2026-12-30T09:30:00Z',
      },
    ],
    events: [
      {
        id: 'e1',
        action: 'opened',
        toStatus: 'open',
        fromStatus: null,
        by: 'Sample Name',
        at: '2026-12-30T09:00:00Z',
        assignedTo: null,
        assignedName: null,
        fromPriority: null,
        toPriority: null,
        reason: null,
      },
    ],
  };
}

function hasCase(body: SupportProfile) {
  answers[`GET /api/v1/staff/support/cases/${body.case.id}`] = () => Response.json(body);
}

describe('the support queue', () => {
  it('appears only to staff who handle support, in the Operations group', () => {
    const menu = consoleMenu([MANAGE]);
    expect(menu.map(({ id }) => id)).toEqual(['overview', 'operations']);
    expect(menu[1]?.items.map(({ id }) => id)).toEqual(['X05.support']);
    expect(consoleMenu(['platform.legal.manage']).map(({ id }) => id)).not.toContain('operations');
  });

  it('refuses the page to anyone else and asks nothing', async () => {
    staff(['platform.tenants.read']);
    open('/console/support');
    await heading('Support');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/support'))).toBe(false);
  });

  it('shows the cases still needing work first, and filters by words and priority', async () => {
    staff([MANAGE]);
    answers['GET /api/v1/staff/support/cases?status=active&page=1'] = () =>
      Response.json({ items: [login], total: 1 });
    answers['GET /api/v1/staff/support/cases?status=active&priority=urgent&q=S-7&page=1'] = () =>
      Response.json({ items: [], total: 0 });
    open('/console/support');
    await heading('Support');
    expect(await screen.findByRole('link', { name: 'S-7' })).toBeTruthy();
    expect(screen.getAllByText('Sample Name').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Normal').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Priority'), { target: { value: 'urgent' } });
    fireEvent.change(screen.getByLabelText('Subject or reference'), { target: { value: 'S-7' } });
    expect(await screen.findByText('No case matches these filters.')).toBeTruthy();
  });
});

describe('a support case in the console', () => {
  it('shows who opened it, the workspace state, messages and notes kept apart', async () => {
    staff([MANAGE]);
    hasCase(profile());
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    expect(screen.getByText('Harbour Events (Suspended)')).toBeTruthy();
    expect(screen.getByText('The code never arrives.')).toBeTruthy();
    expect(
      screen.getByText('Only staff read these notes. The person never sees them.'),
    ).toBeTruthy();
    expect(screen.getByText('Checked the mail log.')).toBeTruthy();
    expect(screen.getByText('Sample Name opened the case')).toBeTruthy();
  });

  it('offers only the steps the API allows, and takes one with the version', async () => {
    staff([MANAGE]);
    hasCase(profile(login, ['started', 'closed']));
    answers['POST /api/v1/staff/support/cases/c1/steps'] = () => done();
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    expect(screen.queryByRole('button', { name: 'Resolve' })).toBeNull();
    press('Start work');
    const form = await screen.findByRole('dialog');
    fireEvent.click(within(form).getByRole('button', { name: 'Start work' }));
    expect(await screen.findByText('Work on S-7 started')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/support/cases/c1/steps',
        body: {
          version: 2,
          step: 'started',
          assigneeId: null,
          priority: null,
          resolution: null,
          reason: null,
        },
      },
    ]);
  });

  it('asks why before closing, and what the person reads before resolving', async () => {
    staff([MANAGE]);
    hasCase(profile(login, ['resolved', 'closed']));
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    press('Close the case');
    let form = await screen.findByRole('dialog');
    fireEvent.click(within(form).getByRole('button', { name: 'Close the case' }));
    expect(await within(form).findByText('Say why.')).toBeTruthy();
    fireEvent.click(within(form).getByRole('button', { name: 'Cancel' }));
    press('Resolve');
    form = await screen.findByRole('dialog');
    fireEvent.click(within(form).getByRole('button', { name: 'Resolve' }));
    expect(await within(form).findByText('Say how the case was resolved.')).toBeTruthy();
    expect(sent).toEqual([]);
  });

  it('replies to the person and waits for their answer unless told not to', async () => {
    staff([MANAGE]);
    hasCase(profile());
    answers['POST /api/v1/staff/support/cases/c1/replies'] = () => done();
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    fireEvent.change(screen.getByLabelText('Reply to the person'), {
      target: { value: 'Which browser do you use?' },
    });
    press('Send the reply');
    expect(await screen.findByText('Reply on S-7 sent')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/support/cases/c1/replies',
        body: { version: 2, body: 'Which browser do you use?', awaitCustomer: true },
      },
    ]);
  });

  it('adds an internal note', async () => {
    staff([MANAGE]);
    hasCase(profile());
    answers['POST /api/v1/staff/support/cases/c1/notes'] = () => done();
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    fireEvent.change(screen.getByLabelText('New note'), {
      target: { value: 'Mail provider slow.' },
    });
    press('Add the note');
    expect(await screen.findByText('Note on S-7 added')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/staff/support/cases/c1/notes',
        body: { body: 'Mail provider slow.' },
      },
    ]);
  });

  it('keeps the reply and says so when the case was closed meanwhile', async () => {
    staff([MANAGE]);
    hasCase(profile());
    answers['POST /api/v1/staff/support/cases/c1/replies'] = () =>
      problem(422, 'VALIDATION_FAILED', { errors: [{ field: 'status', code: 'CLOSED' }] });
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    fireEvent.change(screen.getByLabelText('Reply to the person'), {
      target: { value: 'Hello' },
    });
    press('Send the reply');
    expect(await screen.findByText('The case was closed in the meantime.')).toBeTruthy();
    expect(screen.getByLabelText<HTMLTextAreaElement>('Reply to the person').value).toBe('Hello');
  });

  it('takes no reply on a closed case', async () => {
    staff([MANAGE]);
    hasCase(profile({ ...login, status: 'closed', closedAt: '2026-12-30T12:00:00Z' }));
    open('/console/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    expect(screen.getByText('The case is closed, so it takes no more messages.')).toBeTruthy();
    expect(screen.queryByLabelText('Reply to the person')).toBeNull();
  });
});
