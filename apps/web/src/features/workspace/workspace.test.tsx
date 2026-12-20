import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  ada,
  answers,
  asked,
  done,
  focusOn,
  heading,
  open,
  press,
  problem,
  sent,
  type,
} from '../account/testing';

const ALL = [
  'tenant.members.read',
  'tenant.members.invite',
  'tenant.members.suspend',
  'tenant.members.revoke',
  'tenant.roles.read',
  'tenant.security.read',
];
const base = (id: string) => `/api/v1/workspaces/${id}`;

/** A workspace that Ada belongs to, and that opens. */
function workspace(
  id: string,
  name: string,
  permissions: readonly string[] = ALL,
  status = 'active',
) {
  answers[`GET ${base(id)}`] = () =>
    Response.json({ id, name, status, version: 1, membershipId: `${id}-ada`, permissions });
}

function belongsTo(...items: { id: string; name: string; role?: string; status?: string }[]) {
  answers['GET /api/v1/account'] = () => Response.json(ada);
  answers['GET /api/v1/workspaces'] = () =>
    Response.json({
      items: items.map(({ role = 'owner', status = 'active', ...item }) => ({
        ...item,
        status,
        roles: [{ id: role }],
      })),
    });
}

const member = (id: string, name: string, role: string, status = 'active') => ({
  membershipId: id,
  name,
  email: `${id}@example.org`,
  status,
  roles: [{ id: role }],
  joinedAt: '2026-12-01T10:00:00Z',
});

function people(id: string, items: object[], more = false) {
  answers[`GET ${base(id)}/members?sort=name`] = () => Response.json({ items, more });
  answers[`GET ${base(id)}/roles`] = () => Response.json({ items: [], permissions: [] });
}

const choose = (menu: string, action: string) => {
  fireEvent.click(screen.getByRole('button', { name: menu }));
  fireEvent.click(screen.getByRole('menuitem', { name: action }));
};
const inQuestion = () => within(screen.getByRole('alertdialog'));

describe('the list of workspaces', () => {
  it('asks someone who is not signed in to sign in, and comes back', async () => {
    const { router } = open('/workspaces/w1/people');
    await heading('Welcome back.');
    expect(router.state.location.state).toEqual({ from: '/workspaces/w1/people' });
  });

  it('offers to create one when there is none', async () => {
    belongsTo();
    open('/workspaces');
    expect(await screen.findByText('You have no workspace yet')).toBeTruthy();
    expect(screen.getAllByRole('link', { name: 'Create a workspace' })).toHaveLength(1);
  });

  it('lists a suspended workspace without a link to it', async () => {
    belongsTo(
      { id: 'w1', name: 'Harbour' },
      { id: 'w2', name: 'Night Market', status: 'suspended' },
    );
    open('/workspaces');
    expect(await screen.findByRole('link', { name: 'Harbour' })).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Night Market' })).toBeNull();
    expect(screen.getByText(/This workspace is suspended/)).toBeTruthy();
  });

  it('creates a workspace and opens it', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    answers['POST /api/v1/workspaces'] = () => Response.json({ id: 'w1' }, { status: 201 });
    const { router } = open('/workspaces/new');
    await heading('Create a workspace');
    press('Create workspace');
    expect(await screen.findAllByText('Enter a name')).not.toHaveLength(0);
    expect(sent).toEqual([]);
    type('Workspace name', ' Harbour ');
    press('Create workspace');
    await heading('Overview');
    expect(sent[0]?.body).toEqual({ name: 'Harbour' });
    expect(router.state.location.pathname).toBe('/workspaces/w1');
  });
});

describe('opening a workspace', () => {
  it('leaves nothing of one workspace behind in another', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' }, { id: 'w2', name: 'Night Market' });
    workspace('w1', 'Harbour');
    workspace('w2', 'Night Market');
    people('w1', [member('m1', 'Bela Harbour', 'support')]);
    // The other one takes its time, and what it waits with must not be the first one's.
    let answer: (response: Response) => void = () => undefined;
    people('w2', []);
    answers[`GET ${base('w2')}/members?sort=name`] = () =>
      new Promise((resolve) => {
        answer = resolve;
      });
    const { router } = open('/workspaces/w1/people');
    expect(await screen.findByText('Bela Harbour')).toBeTruthy();
    fireEvent.change(screen.getByLabelText('Name or email address'), { target: { value: 'Bela' } });

    await act(() => router.navigate('/workspaces/w2/people'));
    await screen.findByText('Night Market');
    await waitFor(() => {
      expect(asked).toContain(`${base('w2')}/members?sort=name`);
    });
    expect(screen.queryByText('Bela Harbour')).toBeNull();
    expect(screen.queryByText('Harbour')).toBeNull();
    expect(screen.getByLabelText<HTMLInputElement>('Name or email address').value).toBe('');
    answer(Response.json({ items: [member('m2', 'Chidi Market', 'support')], more: false }));
    expect(await screen.findByText('Chidi Market')).toBeTruthy();
  });

  it('changes workspace from the header, without the suspended ones', async () => {
    belongsTo(
      { id: 'w1', name: 'Harbour' },
      { id: 'w2', name: 'Night Market' },
      { id: 'w3', name: 'Closed Hall', status: 'suspended' },
    );
    workspace('w1', 'Harbour');
    workspace('w2', 'Night Market');
    const { router } = open('/workspaces/w1');
    await heading('Overview');
    await screen.findByText('Owner');
    fireEvent.click(screen.getByRole('button', { name: 'Change workspace' }));
    expect(screen.getAllByRole('menuitem').map((item) => item.textContent)).toEqual([
      'Night Market',
      'All your workspaces',
    ]);
    fireEvent.click(screen.getByRole('menuitem', { name: 'Night Market' }));
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/workspaces/w2');
    });
    // The page that said the workspace was opening is gone, and focus is not lost with it.
    await heading('Overview');
    await focusOn(() => screen.getByRole('main'));
  });

  it('stops showing a workspace as soon as the person is let out', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    people('w1', [member('m1', 'Bela Harbour', 'support')]);
    const { client } = open('/workspaces/w1/people');
    await screen.findByText('Bela Harbour');
    answers[`GET ${base('w1')}`] = () => problem(404, 'NOT_FOUND');
    await act(() => client.invalidateQueries({ queryKey: ['workspace'] }));
    await heading('You cannot open this workspace');
    expect(screen.queryByText('Bela Harbour')).toBeNull();
  });

  it('leads to two-step sign-in where the workspace asks for it', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    answers[`GET ${base('w1')}`] = () => problem(403, 'SECOND_STEP_REQUIRED');
    open('/workspaces/w1');
    await heading('This workspace asks for two-step sign-in');
    expect(screen.getByRole('link', { name: 'Set up two-step sign-in' }).getAttribute('href')).toBe(
      '/account/security/two-step',
    );
  });

  it('asks for the password after being signed out of the workspace', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    answers[`GET ${base('w1')}`] = () => problem(403, 'NOT_CONFIRMED');
    answers['GET /api/v1/account/second-step'] = () =>
      Response.json({ enabled: false, recoveryCodesLeft: 0 });
    answers['POST /api/v1/sessions/current/confirm'] = () => {
      workspace('w1', 'Harbour');
      return done();
    };
    open('/workspaces/w1');
    await heading('Show that it is you');
    press('Enter password');
    const dialog = within(await screen.findByRole('dialog'));
    fireEvent.change(dialog.getByLabelText('Current password'), { target: { value: 'secret' } });
    fireEvent.click(dialog.getByRole('button', { name: 'Confirm' }));
    await heading('Overview');
  });

  it('offers only what the person may do', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'support' });
    workspace('w1', 'Harbour', []);
    open('/workspaces/w1');
    await heading('Overview');
    expect(screen.queryByRole('link', { name: 'Users' })).toBeNull();
    expect(screen.queryByRole('link', { name: 'Invitations' })).toBeNull();
  });

  it('keeps the only owner, and says why', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    answers[`POST ${base('w1')}/leave`] = () => problem(409, 'LAST_OWNER');
    open('/workspaces/w1');
    await heading('Overview');
    press('Leave workspace');
    fireEvent.click(inQuestion().getByRole('button', { name: 'Leave workspace' }));
    expect(await screen.findByText('You are the only owner')).toBeTruthy();
  });
});

describe('the people of a workspace', () => {
  it('offers no action on oneself, an owner, or an administrator unless one owns it', async () => {
    const everybody = [
      member('w1-ada', 'Ada', 'administrator'),
      member('m1', 'Olu Owner', 'owner'),
      member('m2', 'Aiko Admin', 'administrator'),
      member('m3', 'Sam Support', 'support'),
    ];
    belongsTo({ id: 'w1', name: 'Harbour', role: 'administrator' });
    workspace('w1', 'Harbour');
    people('w1', everybody);
    open('/workspaces/w1/people');
    await screen.findByText('Ada (you)');
    expect(
      screen.getAllByRole('button', { name: /^Actions for/ }).map((one) => one.ariaLabel),
    ).toEqual(['Actions for Sam Support']);
  });

  it('suspends someone after asking, with the reason, and only then says so', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    people('w1', [member('m3', 'Sam Support', 'support')]);
    let refuse = true;
    answers[`POST ${base('w1')}/members/m3/suspend`] = () =>
      refuse ? problem(403, 'NOT_ALLOWED') : done();
    open('/workspaces/w1/people');
    await screen.findByText('Sam Support');
    const suspend = () => {
      choose('Actions for Sam Support', 'Suspend');
      fireEvent.change(inQuestion().getByLabelText(/^Reason/), {
        target: { value: ' Left keys ' },
      });
      fireEvent.click(inQuestion().getByRole('button', { name: 'Suspend' }));
    };
    suspend();
    expect(await screen.findByText('You may not do this')).toBeTruthy();
    expect(screen.queryByText('Sam Support is suspended.')).toBeNull();
    refuse = false;
    suspend();
    expect(await screen.findByText('Sam Support is suspended.')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ reason: 'Left keys' });
  });

  it('reads the next people after the last one shown', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    people('w1', [member('m1', 'Bela', 'support')], true);
    answers[`GET ${base('w1')}/members?sort=name&after=m1`] = () =>
      Response.json({ items: [member('m2', 'Chidi', 'support')], more: false });
    open('/workspaces/w1/people');
    await screen.findByText('Bela');
    press('Show more');
    expect(await screen.findByText('Chidi')).toBeTruthy();
    expect(screen.getByText('Bela')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Show more' })).toBeNull();
  });
});

describe('inviting', () => {
  const role = (id: string, permissions: string[], custom?: object) => ({
    id,
    permissions,
    memberCount: 0,
    ...(custom ? { custom } : {}),
  });

  it('offers only roles the person could give, and shows what is refused', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'administrator' });
    workspace('w1', 'Harbour');
    answers[`GET ${base('w1')}/roles`] = () =>
      Response.json({
        permissions: [],
        items: [
          role('owner', ALL),
          role('administrator', ALL),
          role('support', []),
          role('r1', ['tenant.audit.read'], { name: 'Historian', archived: false }),
          role('r2', [], { name: 'Old role', archived: true }),
          role('r3', ['tenant.members.read'], { name: 'Greeter', archived: false }),
        ],
      });
    answers[`POST ${base('w1')}/invitations`] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'email', code: 'ALREADY_INVITED' }] });
    open('/workspaces/w1/invitations/new');
    await screen.findByRole('checkbox', { name: 'Support' });
    expect(screen.getAllByRole('checkbox')).toHaveLength(2);
    type('Email address', 'sam@example.org');
    press('Send invitation');
    expect(await screen.findAllByText('Choose at least one role')).not.toHaveLength(0);
    fireEvent.click(screen.getByRole('checkbox', { name: 'Greeter' }));
    press('Send invitation');
    expect(await screen.findAllByText(/has an open invitation already/)).not.toHaveLength(0);
    expect(sent[0]?.body).toEqual({ email: 'sam@example.org', roles: ['r3'] });
  });

  it('withdraws an open invitation, and offers nothing on an accepted one', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour');
    const invitation = (id: string, status: string) => ({
      id,
      email: `${id}@example.org`,
      status,
      roles: [{ id: 'support' }],
      invitedBy: 'Ada',
      sentAt: '2026-12-01T10:00:00Z',
      expiresAt: '2026-12-08T10:00:00Z',
    });
    answers[`GET ${base('w1')}/invitations`] = () =>
      Response.json({
        items: [invitation('i1', 'pending'), invitation('i2', 'accepted')],
        more: false,
      });
    answers[`DELETE ${base('w1')}/invitations/i1`] = () => done();
    open('/workspaces/w1/invitations');
    await screen.findByText('i2@example.org');
    expect(screen.queryByRole('button', { name: 'Actions for i2@example.org' })).toBeNull();
    choose('Actions for i1@example.org', 'Withdraw');
    fireEvent.click(inQuestion().getByRole('button', { name: 'Withdraw' }));
    expect(await screen.findByText('The invitation to i1@example.org is withdrawn.')).toBeTruthy();
  });
});

describe('the link of an invitation', () => {
  const offer = (email = ada.email) => {
    answers['POST /api/v1/invitations/open'] = () =>
      Response.json({ workspaceName: 'Harbour', email, expiresAt: '2026-12-28T10:00:00Z' });
  };

  it('takes its secret out of the address, and joins when asked', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'support' });
    workspace('w1', 'Harbour', []);
    offer();
    answers['POST /api/v1/invitations/accept'] = () => Response.json({ workspaceId: 'w1' });
    const { router } = open('/invitation#the-secret');
    await heading('Join Harbour');
    expect(router.state.location.hash).toBe('');
    expect(sent.map(({ path }) => path)).toEqual(['/api/v1/invitations/open']);
    press('Join workspace');
    await heading('Overview');
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/invitations/accept',
      body: { token: 'the-secret' },
    });
  });

  it('brings someone who signs in back to the invitation', async () => {
    offer();
    const { router } = open('/invitation#the-secret');
    await heading('Join Harbour');
    fireEvent.click(screen.getByRole('link', { name: 'Sign in to join' }));
    await heading('Welcome back.');
    expect(router.state.location.state).toEqual({ from: '/invitation#the-secret' });
  });

  it('does not offer to join with another address', async () => {
    belongsTo();
    offer('someone.else@example.org');
    open('/invitation#the-secret');
    expect(await screen.findByText('You are signed in as ada@example.org')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Join workspace' })).toBeNull();
  });

  it('says so when the link does not work', async () => {
    answers['POST /api/v1/invitations/open'] = () => problem(422, 'LINK_NOT_VALID');
    open('/invitation#old');
    await heading('This invitation does not work');
  });
});
