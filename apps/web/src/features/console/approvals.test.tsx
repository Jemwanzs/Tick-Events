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
import { consoleMenu } from './console-area';
import type { ApprovalRequest, PlatformRecord, PlatformSetting } from './queries';
import { requestText } from './words';

const REVIEW = 'platform.approvals.review';
const SETTINGS = 'platform.settings.manage';
const IDLE = 'security.staff_idle_minutes';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['platform_owner'], permissions });
}

const idle: PlatformSetting = {
  key: IDLE,
  value: 30,
  version: 1,
  unit: 'minutes',
  min: 5,
  max: 60,
  loosensWhen: 'higher',
  updatedAt: '2026-12-20T09:00:00Z',
};

const waitHours: PlatformSetting = {
  key: 'approvals.single_approver_hours',
  value: 24,
  version: 1,
  unit: 'hours',
  min: 24,
  max: 72,
  loosensWhen: 'lower',
  updatedAt: '2026-12-20T09:00:00Z',
};

function settings(items: PlatformSetting[] = [idle, waitHours]) {
  answers['GET /api/v1/staff/settings'] = () => Response.json({ items });
  answers[`GET /api/v1/staff/settings/${IDLE}/history`] = () =>
    Response.json({ items: [], more: false });
}

// The schema says nothing of what `change` holds, so a sample has to be cast.
const request = (extra: Partial<ApprovalRequest> = {}) =>
  ({
    id: 'q1',
    kind: 'setting.change',
    targetKind: 'setting',
    targetId: 's1',
    change: { key: IDLE, from: 30, to: 45 },
    reason: 'Longer for the launch',
    requestedBy: 'Grace',
    mine: false,
    status: 'pending',
    noSecondPerson: false,
    singleApprover: false,
    waitUntil: '2026-12-21T09:00:00Z',
    expiresAt: '2026-12-27T09:00:00Z',
    createdAt: '2026-12-20T09:00:00Z',
    updatedAt: '2026-12-20T09:00:00Z',
    allowed: ['approve', 'reject', 'return'],
    steps: [{ action: 'requested', by: 'Grace', occurredAt: '2026-12-20T09:00:00Z' }],
    ...extra,
  }) as unknown as ApprovalRequest;

describe('the console menu for approvals and settings', () => {
  it('adds each area for the permission it needs', () => {
    expect(consoleMenu([REVIEW]).map(({ id }) => id)).toEqual(['overview', 'governance']);
    expect(consoleMenu([SETTINGS]).flatMap(({ items }) => items.map(({ id }) => id))).toEqual([
      'X05.home',
      'X05.configuration',
    ]);
  });
});

describe('platform settings', () => {
  it('lists each setting with its value, limits and the way that needs approval', async () => {
    staff([SETTINGS]);
    settings();
    open('/console/settings');
    await heading('General settings');
    expect(await screen.findByRole('heading', { name: 'Sign-out after no use' })).toBeTruthy();
    expect(screen.getByText('30 minutes')).toBeTruthy();
    expect(screen.getByText('5 minutes to 60 minutes')).toBeTruthy();
    expect(screen.getAllByText('Not changed since it was set up')).toHaveLength(2);
    expect(
      screen.getByRole('link', { name: 'Change Sign-out after no use' }).getAttribute('href'),
    ).toBe(`/console/settings/${IDLE}`);
  });

  it('refuses without asking the API when the roles do not reach it', async () => {
    staff([REVIEW]);
    open('/console/settings');
    await heading('General settings');
    expect(screen.getByText('Your roles do not include this')).toBeTruthy();
    expect(asked).not.toContain('/api/v1/staff/settings');
  });

  it('checks a change before sending it, and says when it went for approval', async () => {
    staff([SETTINGS]);
    settings();
    answers[`PUT /api/v1/staff/settings/${IDLE}`] = () =>
      Response.json({ outcome: 'requested', requestId: 'q1' });
    open(`/console/settings/${IDLE}`);
    await heading('Sign-out after no use');
    expect(screen.getByText(/A higher value loosens this rule/)).toBeTruthy();
    expect(await screen.findByText('No changes yet.')).toBeTruthy();

    type('New value, in minutes', '61');
    press('Save change');
    expect(
      (await screen.findAllByText('Enter a whole number from 5 to 60.')).length,
    ).toBeGreaterThan(0);
    expect(screen.getAllByText('Say why, in at most 1000 characters.').length).toBeGreaterThan(0);
    type('New value, in minutes', '30');
    press('Save change');
    expect(
      (await screen.findAllByText('Enter a value different from the one now.')).length,
    ).toBeGreaterThan(0);
    expect(sent).toEqual([]);

    type('New value, in minutes', '45');
    type('Why', ' Longer for the launch ');
    press('Save change');
    expect(await screen.findByText(/Sent for approval/)).toBeTruthy();
    expect(sent[0]?.body).toEqual({ version: 1, value: 45, reason: 'Longer for the launch' });
  });

  it('shows what the API refuses beside the field', async () => {
    staff([SETTINGS]);
    settings();
    answers[`PUT /api/v1/staff/settings/${IDLE}`] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'value', code: 'OUT_OF_RANGE' }] });
    open(`/console/settings/${IDLE}`);
    await heading('Sign-out after no use');
    type('New value, in minutes', '20');
    type('Why', 'Safer');
    press('Save change');
    expect(
      (await screen.findAllByText('Enter a whole number from 5 to 60.')).length,
    ).toBeGreaterThan(0);
  });

  it('says so when another request for the setting is open', async () => {
    staff([SETTINGS]);
    settings([{ ...idle, openRequest: 'q1' }]);
    answers[`PUT /api/v1/staff/settings/${IDLE}`] = () => problem(409, 'REQUEST_OPEN');
    open(`/console/settings/${IDLE}`);
    await heading('Sign-out after no use');
    expect(screen.getByRole('link', { name: 'See the request' }).getAttribute('href')).toBe(
      '/console/approvals/q1',
    );
    type('New value, in minutes', '50');
    type('Why', 'More');
    press('Save change');
    expect(await screen.findByText('A request to change this is open already')).toBeTruthy();
  });

  it('asks who it is first when the API wants that', async () => {
    staff([SETTINGS]);
    settings();
    let confirmed = false;
    answers[`PUT /api/v1/staff/settings/${IDLE}`] = () =>
      confirmed ? Response.json({ outcome: 'changed' }) : problem(403, 'NOT_CONFIRMED');
    answers['GET /api/v1/account/second-step'] = () =>
      Response.json({ enabled: true, recoveryCodesLeft: 8 });
    answers['POST /api/v1/sessions/current/confirm'] = () => {
      confirmed = true;
      return done();
    };
    open(`/console/settings/${IDLE}`);
    await heading('Sign-out after no use');
    type('New value, in minutes', '20');
    type('Why', 'Safer');
    press('Save change');
    const dialog = within(await screen.findByRole('dialog'));
    fireEvent.change(dialog.getByLabelText('Current password'), { target: { value: 'secret' } });
    fireEvent.change(await dialog.findByLabelText(/code/i), { target: { value: '123456' } });
    fireEvent.click(dialog.getByRole('button', { name: 'Confirm' }));
    expect(await screen.findByText('Setting changed')).toBeTruthy();
  });

  it('shows a missing page for a setting that does not exist', async () => {
    staff([SETTINGS]);
    settings();
    open('/console/settings/a.b');
    await heading('Page not found');
  });
});

describe('approvals', () => {
  it('lists waiting requests, and finished ones on request', async () => {
    staff([REVIEW]);
    answers['GET /api/v1/staff/approvals?status=open'] = () =>
      Response.json({ items: [request()], more: false });
    answers['GET /api/v1/staff/approvals?status=closed'] = () =>
      Response.json({ items: [], more: false });
    open('/console/approvals');
    await heading('Approvals');
    const link = await screen.findByRole('link', {
      name: 'Change Sign-out after no use from 30 minutes to 45 minutes',
    });
    expect(link.getAttribute('href')).toBe('/console/approvals/q1');
    expect(screen.getAllByText('Waiting for a decision').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Show'), { target: { value: 'closed' } });
    expect(await screen.findByText('No request has finished yet.')).toBeTruthy();
  });

  it('approves with an optional note, and offers to carry it out', async () => {
    staff([REVIEW, SETTINGS]);
    let current = request();
    answers['GET /api/v1/staff/approvals/q1'] = () => Response.json(current);
    answers['POST /api/v1/staff/approvals/q1/approve'] = () => {
      current = request({ status: 'approved', decidedBy: 'Ada', allowed: ['carry_out'] });
      return Response.json(current);
    };
    answers['POST /api/v1/staff/approvals/q1/carry-out'] = () => {
      current = request({ status: 'carried_out', allowed: [] });
      return Response.json(current);
    };
    open('/console/approvals/q1');
    await heading('Change Sign-out after no use from 30 minutes to 45 minutes');
    expect(screen.getByText('Longer for the launch')).toBeTruthy();
    expect(screen.getByText('Grace asked for it')).toBeTruthy();
    press('Approve');
    expect(await screen.findByText(/Request approved/)).toBeTruthy();
    expect(sent[0]?.body).toEqual({ note: null });
    press('Carry out');
    expect(await screen.findByText('Change carried out')).toBeTruthy();
    expect(sent[1]?.path).toBe('/api/v1/staff/approvals/q1/carry-out');
    await waitFor(() => {
      expect(screen.getAllByText('Carried out').length).toBeGreaterThan(0);
    });
  });

  it('needs a note to reject or send back', async () => {
    staff([REVIEW, SETTINGS]);
    answers['GET /api/v1/staff/approvals/q1'] = () => Response.json(request());
    answers['POST /api/v1/staff/approvals/q1/return'] = () =>
      Response.json(request({ status: 'returned', allowed: [] }));
    open('/console/approvals/q1');
    await heading('Change Sign-out after no use from 30 minutes to 45 minutes');
    press('Reject');
    expect(await screen.findByText('Write a note first, saying why.')).toBeTruthy();
    expect(sent).toEqual([]);
    type('Note', 'Try 40');
    press('Send back');
    expect(await screen.findByText('Request sent back')).toBeTruthy();
    expect(sent[0]?.body).toEqual({ note: 'Try 40' });
  });

  it('explains the wait when nobody else may approve', async () => {
    staff([REVIEW, SETTINGS]);
    answers['GET /api/v1/staff/approvals/q1'] = () =>
      Response.json(request({ mine: true, singleApprover: true, allowed: ['cancel'] }));
    open('/console/approvals/q1');
    await heading('Change Sign-out after no use from 30 minutes to 45 minutes');
    expect(screen.getByText(/Nobody else may approve your request yet/)).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Approve' })).toBeNull();
    expect(screen.getByRole('button', { name: 'Take back' })).toBeTruthy();
  });

  it('says why a step was refused, and reads the request again', async () => {
    staff([REVIEW, SETTINGS]);
    answers['GET /api/v1/staff/approvals/q1'] = () => Response.json(request());
    answers['POST /api/v1/staff/approvals/q1/approve'] = () => problem(409, 'WRONG_REQUEST_STATE');
    open('/console/approvals/q1');
    await heading('Change Sign-out after no use from 30 minutes to 45 minutes');
    const before = asked.length;
    press('Approve');
    expect(await screen.findByText('This request has moved on')).toBeTruthy();
    await waitFor(() => {
      expect(asked.length).toBeGreaterThan(before);
    });
  });

  it('shows a missing page for a request it cannot see', async () => {
    staff([]);
    answers['GET /api/v1/staff/approvals/q9'] = () => problem(404, 'NOT_FOUND');
    open('/console/approvals/q9');
    await heading('Page not found');
  });
});

describe('words for requests and records', () => {
  it('names what a request would change, and stays general for the rest', () => {
    expect(requestText(request())).toBe(
      'Change Sign-out after no use from 30 minutes to 45 minutes',
    );
    expect(requestText(request({ kind: 'market.open' }))).toBe('Another kind of change');
  });

  it('words setting and approval records', () => {
    const record = {
      id: 'r1',
      action: 'setting.changed',
      by: 'Ada',
      targetKind: 'setting',
      targetId: 's1',
      targetName: IDLE,
      changes: { value: { from: 30, to: 20 } },
      occurredAt: '2026-12-20T09:00:00Z',
    } as unknown as PlatformRecord;
    expect(recordText(record)).toBe('Ada changed the setting Sign-out after no use');
    expect(changeLines(record)).toEqual([{ label: 'Value', value: '30 minutes → 20 minutes' }]);
    const approved = {
      ...record,
      action: 'approval.approved',
      targetKind: 'approval',
      targetName: undefined,
      changes: { noSecondPerson: { from: false, to: true } },
    } as unknown as PlatformRecord;
    expect(recordText(approved)).toBe('Ada approved a request');
    expect(changeLines(approved)).toEqual([
      { label: 'Approved without a second person', value: 'Yes' },
    ]);
  });
});
