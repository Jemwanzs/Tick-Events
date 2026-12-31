import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, done, heading, open, press, problem, sent } from '../account/testing';
import type { OwnCase, OwnMessage } from './queries';

const login = {
  id: 'c1',
  number: 7,
  category: 'account_access',
  subject: 'Cannot sign in on my phone',
  status: 'awaiting_customer',
  version: 3,
  workspaceId: 'w1',
  workspaceName: 'Harbour Events',
  resolution: null,
  resolvedAt: null,
  closedAt: null,
  openedAt: '2026-12-30T09:00:00Z',
  updatedAt: '2026-12-30T10:00:00Z',
} satisfies OwnCase;

const messages: OwnMessage[] = [
  {
    id: 'm1',
    fromStaff: false,
    body: 'The code never arrives.\nI tried twice.',
    sentAt: '2026-12-30T09:00:00Z',
  },
  { id: 'm2', fromStaff: true, body: 'Which browser do you use?', sentAt: '2026-12-30T10:00:00Z' },
];

function signedIn() {
  answers['GET /api/v1/account'] = () => Response.json(ada);
  answers['GET /api/v1/workspaces'] = () =>
    Response.json({
      items: [{ id: 'w1', name: 'Harbour Events', status: 'suspended', roles: [{ id: 'owner' }] }],
    });
}

function hasCase(one: OwnCase = login) {
  answers[`GET /api/v1/support/cases/${one.id}`] = () => Response.json({ case: one, messages });
}

describe('support cases of my own', () => {
  it('lists my cases with their status in words, and says who sees them', async () => {
    signedIn();
    answers['GET /api/v1/support/cases?page=1'] = () => Response.json({ items: [login], total: 1 });
    open('/account/support');
    await heading('Support');
    expect(await screen.findByRole('link', { name: /S-7/ })).toBeTruthy();
    expect(screen.getByText('Waiting for you')).toBeTruthy();
    expect(screen.getByText(/the other members of your workspaces do not/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Support' }).getAttribute('href')).toBe(
      '/account/support',
    );
  });

  it('says how to start when there is no case yet', async () => {
    signedIn();
    answers['GET /api/v1/support/cases?page=1'] = () => Response.json({ items: [], total: 0 });
    open('/account/support');
    expect(await screen.findByText('No support cases yet')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'New case' }).getAttribute('href')).toBe(
      '/account/support/new',
    );
  });

  it('opens a case about a suspended workspace of mine, after asking for what is missing', async () => {
    signedIn();
    hasCase({ ...login, status: 'open' });
    answers['POST /api/v1/support/cases'] = () => Response.json({ id: 'c1' }, { status: 201 });
    open('/account/support/new');
    await heading('New support case');
    press('Open the case');
    expect((await screen.findAllByText('Choose what the case is about.')).length).toBeGreaterThan(
      0,
    );
    expect(screen.getAllByText('Write a subject.').length).toBeGreaterThan(0);
    expect(screen.getAllByText('Write a message.').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('What it is about'), {
      target: { value: 'account_access' },
    });
    fireEvent.change(screen.getByLabelText('Subject'), {
      target: { value: 'Cannot sign in on my phone' },
    });
    fireEvent.change(screen.getByLabelText('Your message'), {
      target: { value: 'The code never arrives.' },
    });
    await screen.findByRole('option', { name: 'Harbour Events' });
    fireEvent.change(screen.getByLabelText(/^Workspace/), { target: { value: 'w1' } });
    press('Open the case');
    expect(await screen.findByText('Your case was opened')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/support/cases',
        body: {
          category: 'account_access',
          subject: 'Cannot sign in on my phone',
          body: 'The code never arrives.',
          workspaceId: 'w1',
        },
      },
    ]);
    await heading('S-7: Cannot sign in on my phone');
  });

  it('explains a workspace I no longer belong to, and keeps what I wrote', async () => {
    signedIn();
    answers['POST /api/v1/support/cases'] = () =>
      problem(422, 'VALIDATION_FAILED', {
        errors: [{ field: 'workspaceId', code: 'NOT_FOUND' }],
      });
    open('/account/support/new');
    await heading('New support case');
    fireEvent.change(screen.getByLabelText('What it is about'), { target: { value: 'general' } });
    fireEvent.change(screen.getByLabelText('Subject'), { target: { value: 'A question' } });
    fireEvent.change(screen.getByLabelText('Your message'), { target: { value: 'Hello' } });
    await screen.findByRole('option', { name: 'Harbour Events' });
    fireEvent.change(screen.getByLabelText(/^Workspace/), { target: { value: 'w1' } });
    press('Open the case');
    expect(
      (
        await screen.findAllByText(
          'You are not a member of that workspace now. Choose another, or none.',
        )
      ).length,
    ).toBeGreaterThan(0);
    expect(screen.getByLabelText<HTMLInputElement>('Subject').value).toBe('A question');
  });

  it('shows the messages signed by support, never by a name, and sends a reply', async () => {
    signedIn();
    hasCase();
    answers['POST /api/v1/support/cases/c1/messages'] = () => done();
    open('/account/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    const list = screen.getByRole('region', { name: 'Messages' });
    expect(within(list).getByText('You')).toBeTruthy();
    expect(within(list).getByText("Tick'Events support")).toBeTruthy();
    expect(within(list).getByText(/I tried twice/)).toBeTruthy();
    press('Send');
    expect((await screen.findAllByText('Write a message.')).length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Your reply'), { target: { value: 'Firefox.' } });
    press('Send');
    expect(await screen.findByText('Your message was sent')).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'POST',
        path: '/api/v1/support/cases/c1/messages',
        body: { version: 3, body: 'Firefox.' },
      },
    ]);
  });

  it('keeps my reply and says why when the case changed meanwhile', async () => {
    signedIn();
    hasCase();
    answers['POST /api/v1/support/cases/c1/messages'] = () => problem(409, 'STALE_VERSION');
    open('/account/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    fireEvent.change(screen.getByLabelText('Your reply'), { target: { value: 'Firefox.' } });
    press('Send');
    expect(await screen.findByText(/The case changed while you were writing/)).toBeTruthy();
    expect(screen.getByLabelText<HTMLTextAreaElement>('Your reply').value).toBe('Firefox.');
  });

  it('shows the resolution and lets me answer to open the case again', async () => {
    signedIn();
    hasCase({
      ...login,
      status: 'resolved',
      resolution: 'A new code was sent.',
      resolvedAt: '2026-12-30T11:00:00Z',
    });
    open('/account/support/c1');
    expect(await screen.findByText("Tick'Events support resolved this case")).toBeTruthy();
    expect(screen.getByText('A new code was sent.')).toBeTruthy();
    expect(screen.getByLabelText('Your reply')).toBeTruthy();
  });

  it('closes the case after asking, and offers no reply once closed', async () => {
    signedIn();
    hasCase();
    answers['POST /api/v1/support/cases/c1/close'] = () => done();
    open('/account/support/c1');
    await heading('S-7: Cannot sign in on my phone');
    press('Close this case');
    const dialog = await screen.findByRole('dialog');
    fireEvent.click(within(dialog).getByRole('button', { name: 'Close this case' }));
    expect(await screen.findByText('Case S-7 closed')).toBeTruthy();
    expect(sent).toEqual([
      { method: 'POST', path: '/api/v1/support/cases/c1/close', body: { version: 3 } },
    ]);
  });

  it('shows a closed case without a reply or a close button', async () => {
    signedIn();
    hasCase({ ...login, status: 'closed', closedAt: '2026-12-30T12:00:00Z' });
    open('/account/support/c1');
    expect(await screen.findByText('This case is closed')).toBeTruthy();
    expect(screen.queryByLabelText('Your reply')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Close this case' })).toBeNull();
  });

  it('answers a case that is not mine like a missing page', async () => {
    signedIn();
    answers['GET /api/v1/support/cases/c9'] = () => problem(404, 'NOT_FOUND');
    open('/account/support/c9');
    expect(await screen.findByRole('heading', { level: 1, name: /not found/i })).toBeTruthy();
    expect(asked).toContain('/api/v1/support/cases/c9');
  });
});
