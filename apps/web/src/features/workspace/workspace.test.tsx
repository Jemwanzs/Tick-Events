import { readdirSync, readFileSync } from 'node:fs';

import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { knownText } from '../../shared/i18n/workspace';
import { SHOWN_FIELDS, UNSHOWN_FIELDS } from './history';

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

const role = (id: string, permissions: string[], custom?: object) => ({
  id,
  permissions,
  memberCount: 0,
  ...(custom ? { custom } : {}),
});

/** Every permission the API knows. */
const EVERY = [
  'tenant.settings.update',
  'tenant.members.read',
  'tenant.members.invite',
  'tenant.members.suspend',
  'tenant.members.revoke',
  'tenant.roles.read',
  'tenant.roles.create',
  'tenant.roles.update',
  'tenant.roles.assign',
  'tenant.security.read',
  'tenant.security.update',
  'tenant.audit.read',
];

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

describe('the roles of a workspace', () => {
  const custom = (name: string) => ({ name, description: '', archived: false, version: 1 });

  it('makes a role with only what the person may do, and says when its name is taken', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'administrator' });
    workspace('w1', 'Harbour', [...ALL, 'tenant.roles.create']);
    const roles = [role('support', []), role('r1', ['tenant.audit.read'], custom('Historian'))];
    answers[`GET ${base('w1')}/roles`] = () => Response.json({ items: roles, permissions: EVERY });
    let taken = true;
    answers[`POST ${base('w1')}/roles`] = () =>
      taken
        ? problem(422, 'NOT_VALID', { errors: [{ field: 'name', code: 'TAKEN' }] })
        : Response.json({ id: 'r9' }, { status: 201 });
    const { router } = open('/workspaces/w1/roles/new');
    await screen.findByRole('checkbox', { name: 'Invite people' });
    // Seven of the twelve, under the headings of their areas; nothing the person lacks.
    expect(screen.getAllByRole('checkbox')).toHaveLength(7);
    expect(screen.queryByRole('checkbox', { name: 'Read the history' })).toBeNull();
    expect(screen.getByRole('group', { name: 'People' })).toBeTruthy();
    expect(screen.queryByRole('group', { name: 'History' })).toBeNull();
    type('Name', 'Historian');
    fireEvent.click(screen.getByRole('checkbox', { name: 'Invite people' }));
    press('Create role');
    expect(
      await screen.findAllByText('Another role has this name already. Choose another'),
    ).not.toHaveLength(0);
    taken = false;
    roles.push(role('r9', ['tenant.members.invite'], custom('Greeter')));
    type('Name', 'Greeter');
    press('Create role');
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/workspaces/w1/roles/r9');
    });
    expect(sent.at(-1)?.body).toEqual({
      name: 'Greeter',
      description: '',
      permissions: ['tenant.members.invite'],
    });
  });

  it('lists the default roles and the workspace’s own', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'administrator' });
    workspace('w1', 'Harbour');
    answers[`GET ${base('w1')}/roles`] = () =>
      Response.json({
        items: [role('support', []), role('r1', ['tenant.audit.read'], custom('Historian'))],
        permissions: EVERY,
      });
    open('/workspaces/w1/roles');
    expect(await screen.findByRole('link', { name: 'Historian' })).toBeTruthy();
    expect(screen.getByText('Your own')).toBeTruthy();
    expect(screen.getByText('Comes with every workspace')).toBeTruthy();
    // Making a role needs a permission this person lacks.
    expect(screen.queryByRole('link', { name: 'New role' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'New role' })).toBeNull();
  });
});

describe('the access of a member', () => {
  const access = (extra: object = {}) => ({
    membershipId: 'm3',
    name: 'Sam Support',
    status: 'active',
    version: 4,
    roles: [{ role: 'support' }, { role: 'r1', expiresAt: '2030-01-01T00:00:00Z' }],
    permissions: [],
    ...extra,
  });
  const setUp = (own: string, permissions: readonly string[]) => {
    belongsTo({ id: 'w1', name: 'Harbour', role: own });
    workspace('w1', 'Harbour', permissions);
    answers[`GET ${base('w1')}/roles`] = () =>
      Response.json({
        items: [
          role('owner', EVERY),
          role('support', []),
          role('r1', ['tenant.audit.read'], {
            name: 'Historian',
            description: '',
            archived: false,
            version: 1,
          }),
        ],
        permissions: EVERY,
      });
    answers[`GET ${base('w1')}/members/m3/access`] = () => Response.json(access());
    answers[`GET ${base('w1')}/ownership`] = () => Response.json({ offer: null });
  };

  it('ends a role at a time in the person’s own zone, and keeps what they cannot give', async () => {
    setUp('administrator', [...ALL, 'tenant.roles.assign']);
    answers[`PUT ${base('w1')}/members/m3/access`] = () => done();
    open('/workspaces/w1/people/m3');
    await heading('Sam Support');
    // Ada may not read the history, so she can neither give nor take the Historian role.
    expect(await screen.findByText('They also have these, which you cannot change:')).toBeTruthy();
    expect(screen.getByText(/^Historian, until /)).toBeTruthy();
    expect(screen.queryByRole('checkbox', { name: 'Historian' })).toBeNull();
    expect(screen.getByRole('checkbox', { name: 'Support' })).toHaveProperty('checked', true);
    type(/^Ends on\s+Support/, '2030-02-01');
    press('Save');
    expect(
      await screen.findAllByText('Give both a date and a time for when Support ends, or neither'),
    ).not.toHaveLength(0);
    expect(sent).toHaveLength(0);
    type(/^Time\s+Support/, '09:00');
    press('Save');
    expect(await screen.findByText('What Sam Support may do is saved')).toBeTruthy();
    // Nine in the morning in Tokyo, Ada's own zone, is midnight in UTC.
    expect(sent.at(-1)?.body).toEqual({
      version: 4,
      roles: [
        { role: 'support', expiresAt: '2030-02-01T00:00:00Z' },
        { role: 'r1', expiresAt: '2030-01-01T00:00:00Z' },
      ],
      permissions: [],
    });
  });

  it('only shows what a member holds to someone who may not change it', async () => {
    setUp('support', ['tenant.roles.read']);
    open('/workspaces/w1/people/m3');
    await heading('Sam Support');
    expect(await screen.findByText(/^Historian, until /)).toBeTruthy();
    expect(screen.getByText('Support')).toBeTruthy();
    expect(screen.queryByRole('checkbox')).toBeNull();
    expect(screen.queryByRole('button', { name: 'Save' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Offer ownership' })).toBeNull();
  });

  it('says the API refused, rather than that it cannot be reached', async () => {
    setUp('support', []);
    answers[`GET ${base('w1')}/members/m3/access`] = () => problem(403, 'NOT_ALLOWED');
    open('/workspaces/w1/people/m3');
    expect(await screen.findByText('You may not do this')).toBeTruthy();
  });

  it('lets an owner offer ownership, and shows the offer until it is answered', async () => {
    setUp('owner', EVERY);
    const offer = {
      id: 'o1',
      fromName: 'Ada',
      toName: 'Sam Support',
      toMembershipId: 'm3',
      stays: false,
      expiresAt: '2030-01-08T10:00:00Z',
    };
    let offered = false;
    answers[`GET ${base('w1')}/ownership`] = () => Response.json({ offer: offered ? offer : null });
    answers[`POST ${base('w1')}/ownership`] = () => {
      offered = true;
      return Response.json({ id: 'o1' }, { status: 201 });
    };
    open('/workspaces/w1/people/m3');
    await heading('Sam Support');
    fireEvent.click(await screen.findByRole('radio', { name: 'I become an administrator' }));
    press('Offer ownership');
    expect(await screen.findByText('Ownership offered to Sam Support')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ membershipId: 'm3', stay: false });
    expect(
      await screen.findByText(/^Ada offered ownership to Sam Support, until .+\. If Sam Support/),
    ).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Withdraw offer' })).toBeTruthy();
  });

  it('lets the member it was offered to accept it, and then counts them an owner', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'support' });
    workspace('w1', 'Harbour', []);
    answers[`GET ${base('w1')}/ownership`] = () =>
      Response.json({
        offer: {
          id: 'o1',
          fromName: 'Olu',
          toName: 'Ada',
          toMembershipId: 'w1-ada',
          stays: true,
          expiresAt: '2030-01-08T10:00:00Z',
        },
      });
    answers[`POST ${base('w1')}/ownership/o1/accept`] = () => {
      belongsTo({ id: 'w1', name: 'Harbour', role: 'owner' });
      answers[`GET ${base('w1')}/ownership`] = () => Response.json({ offer: null });
      return done();
    };
    open('/workspaces/w1');
    expect(await screen.findByText(/^Olu offers you ownership of this workspace/)).toBeTruthy();
    press('Accept ownership');
    fireEvent.click(inQuestion().getByRole('button', { name: 'Accept ownership' }));
    expect(await screen.findByText('You are an owner now')).toBeTruthy();
    await waitFor(() => {
      expect(screen.queryByRole('button', { name: 'Accept ownership' })).toBeNull();
    });
    expect(asked.filter((path) => path === '/api/v1/workspaces').length).toBeGreaterThan(1);
  });
});

describe('the history of a workspace', () => {
  const record = (id: string, action: string, extra: object = {}) => ({
    id,
    action,
    by: { membershipId: 'w1-ada', name: 'Ada' },
    targetKind: 'membership',
    targetId: 'm3',
    targetName: 'Sam Support',
    changes: {},
    occurredAt: '2026-12-20T09:00:00Z',
    ...extra,
  });

  it('says what happened, what changed and why, and reads older records', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour', [...ALL, 'tenant.audit.read']);
    answers[`GET ${base('w1')}/roles`] = () =>
      Response.json({ items: [role('r1', [], { name: 'Greeter' })], permissions: EVERY });
    answers[`GET ${base('w1')}/audit`] = () =>
      Response.json({
        more: true,
        items: [
          record('a1', 'member.suspended', { reason: 'Lost keys' }),
          record('a2', 'access.changed', {
            changes: {
              access: {
                from: ['role support'],
                to: ['role support', 'role r1 until 2030-02-01T00:00:00Z', 'tenant.audit.read'],
              },
            },
          }),
          record('a3', 'role.changed', {
            targetKind: 'role',
            targetId: 'r1',
            targetName: null,
            changes: { status: { from: 'active', to: 'archived' } },
          }),
          record('a4', 'moon.landed', { by: null }),
        ],
      });
    answers[`GET ${base('w1')}/audit?before=a4`] = () =>
      Response.json({
        more: false,
        items: [
          record('a5', 'workspace.security_changed', {
            targetKind: 'workspace',
            targetName: null,
            changes: { secondStepRequired: { from: false, to: true } },
          }),
        ],
      });
    open('/workspaces/w1/history');
    expect(await screen.findByText('Ada suspended Sam Support')).toBeTruthy();
    expect(screen.getByText('Reason: Lost keys')).toBeTruthy();
    expect(screen.getByText('Ada changed what Sam Support may do')).toBeTruthy();
    // Ada's own zone is Tokyo.
    expect(
      screen.getByText(/^added Greeter, until Feb 1, 2030, 9:00\sAM and Read the history$/),
    ).toBeTruthy();
    expect(screen.getByText('Ada changed the role Greeter')).toBeTruthy();
    expect(screen.getByText('Active → Archived')).toBeTruthy();
    expect(screen.getByText('Something else happened')).toBeTruthy();
    press('Show older');
    expect(await screen.findByText('Ada changed the security settings')).toBeTruthy();
    expect(screen.getByText('Yes')).toBeTruthy();
    await waitFor(() => {
      expect(screen.queryByRole('button', { name: 'Show older' })).toBeNull();
    });
  });

  it('keeps to one member when asked, and leads back to everything', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour', ['tenant.audit.read']);
    answers[`GET ${base('w1')}/audit?member=m3`] = () =>
      Response.json({ more: false, items: [record('a1', 'member.joined', { by: null })] });
    open('/workspaces/w1/history?member=m3');
    expect(await screen.findByText('Sam Support joined')).toBeTruthy();
    expect(screen.getByText('Only what concerns Sam Support.')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Show everything' })).toBeTruthy();
  });

  it('says it may not be read, rather than that it cannot be reached', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'support' });
    workspace('w1', 'Harbour', []);
    answers[`GET ${base('w1')}/audit`] = () => problem(403, 'NOT_ALLOWED');
    open('/workspaces/w1/history');
    expect(await screen.findByText('You may not do this')).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'History' })).toBeNull();
  });

  it('has words for everything the backend records, and every field it changes', () => {
    const folder = '../../backend/crates/workspaces/src';
    const code = readdirSync(folder)
      .filter((file) => file.endsWith('.rs'))
      .map((file) => readFileSync(`${folder}/${file}`, 'utf8'))
      .join('\n');
    const actions = [
      ...code.matchAll(/self\.event\(actor, "([a-z_]+\.[a-z_]+)"/g),
      ...code.matchAll(/\("[a-z]+", "(ownership\.[a-z_]+)"\)/g),
      ...code.matchAll(/=> "(workspace\.[a-z_]+)"/g),
    ].map(([, action = '']) => action);
    expect(new Set(actions).size).toBeGreaterThanOrEqual(22);
    for (const action of actions) {
      const values = { by: 'Ada', target: 'Sam' };
      expect(knownText(`workspace.history.action.${action}`, values), action).toBeDefined();
    }
    const fields = [
      ...code.matchAll(/\.field\(\s*"([a-zA-Z]+)"/g),
      ...code.matchAll(/\("([a-z]+)", old\./g),
    ].map(([, field = '']) => field);
    expect(new Set(fields).size).toBeGreaterThanOrEqual(9);
    const known: readonly string[] = [...SHOWN_FIELDS, ...UNSHOWN_FIELDS];
    for (const field of fields) expect(known, field).toContain(field);
  });
});

describe('the security of a workspace', () => {
  const security = (secondStepRequired = false) => ({
    version: 3,
    secondStepRequired,
    activeMembers: 5,
    withSecondStep: 2,
    suspendedMembers: 1,
  });
  const ownSecondStep = (enabled: boolean) => {
    answers['GET /api/v1/account/second-step'] = () =>
      Response.json({ enabled, recoveryCodesLeft: enabled ? 10 : 0 });
  };

  it('counts who has two-step sign-in, and requires it after saying who cannot open', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour', EVERY);
    ownSecondStep(true);
    answers[`GET ${base('w1')}/security`] = () => Response.json(security());
    answers[`PUT ${base('w1')}/security`] = () => done();
    open('/workspaces/w1/security');
    expect(await screen.findByText('2 of 5')).toBeTruthy();
    expect(screen.getByText('Not required')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'See who has it' })).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Security' })).toBeTruthy();
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Require two-step sign-in' })).toHaveProperty(
        'disabled',
        false,
      );
    });
    press('Require two-step sign-in');
    expect(
      inQuestion().getByText(
        '3 active members do not have it yet, and cannot open this workspace until they turn it on.',
      ),
    ).toBeTruthy();
    fireEvent.click(inQuestion().getByRole('button', { name: 'Require two-step sign-in' }));
    expect(await screen.findByText('Two-step sign-in is required')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ version: 3, secondStepRequired: true });
  });

  it('leads someone without two-step sign-in to turn it on first', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour', EVERY);
    ownSecondStep(false);
    answers[`GET ${base('w1')}/security`] = () => Response.json(security());
    open('/workspaces/w1/security');
    expect(await screen.findByRole('link', { name: 'Turn on two-step sign-in' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Require two-step sign-in' })).toBeNull();
  });

  it('only shows the figures to someone who may not change them', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'auditor' });
    workspace('w1', 'Harbour', ['tenant.security.read']);
    answers[`GET ${base('w1')}/security`] = () => Response.json(security(true));
    open('/workspaces/w1/security');
    expect(await screen.findByText('Required of every member')).toBeTruthy();
    expect(within(screen.getByRole('main')).queryByRole('button')).toBeNull();
    expect(screen.queryByRole('link', { name: 'See who has it' })).toBeNull();
  });
});

describe('the settings of a workspace', () => {
  it('renames it, and the header follows', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    let name = 'Harbour';
    answers[`GET ${base('w1')}`] = () =>
      Response.json({
        id: 'w1',
        name,
        status: 'draft',
        version: 2,
        membershipId: 'w1-ada',
        permissions: EVERY,
      });
    answers[`PUT ${base('w1')}`] = () => {
      name = 'Harbour Lights';
      return done();
    };
    open('/workspaces/w1/settings');
    await heading('Settings');
    type('Workspace name', 'Harbour Lights');
    press('Save name');
    expect(await screen.findByText('Renamed to Harbour Lights')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ name: 'Harbour Lights', version: 2 });
    await waitFor(() => {
      expect(screen.getByRole('banner').textContent).toContain('Harbour Lights');
    });
    // A draft cannot be archived; it can be closed.
    expect(screen.queryByRole('button', { name: 'Archive workspace' })).toBeNull();
    expect(screen.getByRole('button', { name: 'Close workspace' })).toBeTruthy();
  });

  it('archives an active workspace after asking, and then offers to reopen it', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    let status = 'active';
    answers[`GET ${base('w1')}`] = () =>
      Response.json({
        id: 'w1',
        name: 'Harbour',
        status,
        version: 4,
        membershipId: 'w1-ada',
        permissions: EVERY,
      });
    answers[`POST ${base('w1')}/archive`] = () => {
      status = 'archived';
      return done();
    };
    open('/workspaces/w1/settings');
    await screen.findByRole('button', { name: 'Archive workspace' });
    press('Archive workspace');
    fireEvent.click(inQuestion().getByRole('button', { name: 'Archive workspace' }));
    expect(await screen.findByText('Harbour is archived')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ version: 4 });
    expect(await screen.findByRole('button', { name: 'Reopen workspace' })).toBeTruthy();
    expect(screen.queryByLabelText('Workspace name')).toBeNull();
    expect(
      screen.getByText(
        'This workspace is archived: nothing in it can change until an owner reopens it.',
      ),
    ).toBeTruthy();
  });

  it('closes it only once its name is typed, and leaves it', async () => {
    belongsTo({ id: 'w1', name: 'Harbour' });
    workspace('w1', 'Harbour', EVERY);
    answers[`POST ${base('w1')}/close`] = () => {
      belongsTo();
      return done();
    };
    const { router } = open('/workspaces/w1/settings');
    await screen.findByLabelText("Type the workspace's name to close it");
    type("Type the workspace's name to close it", 'harbour');
    press('Close workspace');
    expect(await screen.findAllByText('Type Harbour exactly as it is written')).not.toHaveLength(0);
    expect(sent).toHaveLength(0);
    type("Type the workspace's name to close it", 'Harbour');
    press('Close workspace');
    await waitFor(() => {
      expect(router.state.location.pathname).toBe('/workspaces');
    });
    expect(await screen.findByText('Harbour is closed')).toBeTruthy();
  });

  it('tells someone who is not an owner that only owners change its state', async () => {
    belongsTo({ id: 'w1', name: 'Harbour', role: 'administrator' });
    workspace('w1', 'Harbour', ['tenant.settings.update'], 'active');
    open('/workspaces/w1/settings');
    expect(
      await screen.findByText('Only an owner can archive, reopen or close the workspace.'),
    ).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Archive workspace' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Close workspace' })).toBeNull();
  });
});
