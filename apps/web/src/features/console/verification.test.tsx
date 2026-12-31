import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, heading, open, press, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { CaseEntry, CaseProfile, OrganizerTypeEntry, RequirementEntry } from './queries';

const REVIEW = 'platform.verification.review';
const APPROVE = 'platform.verification.approve';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['compliance_administrator'], permissions });
}

const company: OrganizerTypeEntry = {
  id: 't1',
  key: 'company',
  name: 'Registered company',
  description: 'A company on a national register',
  group: 'business',
  status: 'active',
  version: 3,
  requirements: 1,
  updatedAt: '2026-12-29T09:00:00Z',
};

const certificate: RequirementEntry = {
  id: 'r1',
  key: 'certificate',
  name: 'Certificate of incorporation',
  description: 'A copy; the name must match the workspace',
  evidence: 'document',
  organizerTypeId: 't1',
  organizerTypeName: 'Registered company',
  appliesTo: 'paid_events',
  status: 'active',
  createdAt: '2026-12-29T09:00:00Z',
};

function setup(
  types: OrganizerTypeEntry[] = [company],
  requirements: RequirementEntry[] = [certificate],
) {
  answers['GET /api/v1/staff/verification'] = () => Response.json({ types, requirements });
  answers['GET /api/v1/staff/verification/cases?page=1'] = () =>
    Response.json({ items: [], total: 0 });
}

/** The cases come first; the types are a tab away. */
async function showTypes() {
  fireEvent.click(await screen.findByRole('tab', { name: 'Organizer types' }));
  await screen.findByText('Registered company');
}

function tab(name: string) {
  fireEvent.click(screen.getByRole('tab', { name }));
}

async function choose(row: string, item: string) {
  fireEvent.click(screen.getByRole('button', { name: `Actions for ${row}` }));
  fireEvent.click(await screen.findByRole('menuitem', { name: item }));
}

function dialog() {
  return screen.findByRole('dialog');
}

describe('verification setup', () => {
  it('appears only to staff who may review verification', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([REVIEW, APPROVE])).toEqual(['X05.home', 'X05.verification']);
    expect(ids(['platform.legal.manage'])).not.toContain('X05.verification');
  });

  it('says it is not regulatory approval and lists types and requirements in words', async () => {
    staff([REVIEW, APPROVE]);
    setup();
    open('/console/verification');
    await heading('Verification');
    expect(screen.getByText("Verification by Tick'Events is not regulatory approval")).toBeTruthy();
    await showTypes();
    expect(screen.getByText('Registered business')).toBeTruthy();
    expect(screen.getByText('Active')).toBeTruthy();
    tab('Requirements');
    expect(await screen.findByText('Certificate of incorporation')).toBeTruthy();
    expect(
      screen.getByText(
        'Registered company, every country, every plan: Only organizers who sell tickets',
      ),
    ).toBeTruthy();
    expect(screen.getByText('A document to upload')).toBeTruthy();
  });

  it('refuses the page to anyone else and asks nothing', async () => {
    staff(['platform.tenants.read']);
    open('/console/verification');
    await heading('Verification');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/verification'))).toBe(false);
  });

  it('offers no changes to someone who may only read', async () => {
    staff([REVIEW]);
    setup();
    open('/console/verification');
    await showTypes();
    expect(screen.queryByRole('button', { name: 'Add a type' })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Actions for Registered company' }));
    expect(await screen.findByRole('menuitem', { name: 'Details and history' })).toBeTruthy();
    expect(screen.queryByRole('menuitem', { name: 'Change' })).toBeNull();
  });

  it('adds a type with its group and a reason', async () => {
    staff([REVIEW, APPROVE]);
    setup();
    answers['POST /api/v1/staff/verification/organizer-types'] = () =>
      Response.json({ id: 't2' }, { status: 201 });
    open('/console/verification');
    await showTypes();
    press('Add a type');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'Add a type' }));
    expect(await within(form).findByText('Give it a key.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Key'), { target: { value: 'Sole_Trader' } });
    fireEvent.change(within(form).getByLabelText('Name'), { target: { value: 'Sole trader' } });
    fireEvent.change(within(form).getByLabelText('Description'), {
      target: { value: 'One person trading alone' },
    });
    fireEvent.click(within(form).getByLabelText('Registered business'));
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'P006 §8' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a type' }));
    expect(await screen.findByText('Type Sole trader added.')).toBeTruthy();
    expect(sent.find(({ path }) => path === '/api/v1/staff/verification/organizer-types')).toEqual({
      method: 'POST',
      path: '/api/v1/staff/verification/organizer-types',
      body: {
        key: 'sole_trader',
        name: 'Sole trader',
        description: 'One person trading alone',
        group: 'business',
        reason: 'P006 §8',
      },
    });
  });

  it('changes only what changed in a type, with its version', async () => {
    staff([REVIEW, APPROVE]);
    setup();
    answers['PUT /api/v1/staff/verification/organizer-types/t1'] = () =>
      new Response(null, { status: 204 });
    open('/console/verification');
    await showTypes();
    await choose('Registered company', 'Change');
    const form = await dialog();
    fireEvent.click(within(form).getByLabelText('Retired'));
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Merged' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Save the type' }));
    expect(await screen.findByText('Type Registered company saved.')).toBeTruthy();
    expect(
      sent.find(({ path }) => path === '/api/v1/staff/verification/organizer-types/t1')?.body,
    ).toEqual({
      version: 3,
      name: null,
      description: null,
      group: null,
      status: 'retired',
      reason: 'Merged',
    });
  });

  it('adds a requirement with its conditions and shows a refused field in words', async () => {
    staff([REVIEW, APPROVE]);
    setup();
    let tries = 0;
    answers['POST /api/v1/staff/verification/requirements'] = () => {
      tries += 1;
      return tries === 1
        ? Response.json(
            {
              code: 'VALIDATION_FAILED',
              title: 'Some values cannot be accepted',
              status: 422,
              errors: [{ field: 'country', code: 'NOT_FOUND' }],
            },
            { status: 422, headers: { 'content-type': 'application/problem+json' } },
          )
        : Response.json({ id: 'r2' }, { status: 201 });
    };
    open('/console/verification');
    await showTypes();
    tab('Requirements');
    press('Add a requirement');
    const form = await dialog();
    expect(within(form).getByText('A requirement never changes once added')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Key'), { target: { value: 'tax_number' } });
    fireEvent.change(within(form).getByLabelText('Name'), { target: { value: 'Tax number' } });
    fireEvent.change(within(form).getByLabelText('What is provided and checked'), {
      target: { value: 'The number issued by the tax authority' },
    });
    fireEvent.click(within(form).getByLabelText('A detail to type, such as a registration number'));
    fireEvent.change(within(form).getByLabelText('Organizer type'), { target: { value: 't1' } });
    fireEvent.change(within(form).getByLabelText('Country code'), { target: { value: 'zz' } });
    fireEvent.click(within(form).getByLabelText('Only organizers who sell tickets'));
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Tax rules' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a requirement' }));
    expect(
      await within(form).findByText('That country is not in the market register.'),
    ).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Country code'), { target: { value: 'gb' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a requirement' }));
    expect(await screen.findByText('Requirement Tax number added.')).toBeTruthy();
    expect(
      sent.filter(({ path }) => path === '/api/v1/staff/verification/requirements').at(-1)?.body,
    ).toEqual({
      key: 'tax_number',
      name: 'Tax number',
      description: 'The number issued by the tax authority',
      evidence: 'detail',
      organizerTypeId: 't1',
      country: 'GB',
      planReference: null,
      appliesTo: 'paid_events',
      reason: 'Tax rules',
    });
  });

  it('retires a requirement for good, with a reason', async () => {
    staff([REVIEW, APPROVE]);
    setup();
    answers['POST /api/v1/staff/verification/requirements/r1/retire'] = () =>
      new Response(null, { status: 204 });
    open('/console/verification');
    await showTypes();
    tab('Requirements');
    await choose('Certificate of incorporation', 'Retire');
    const form = await dialog();
    expect(within(form).getByText(/cannot be brought back/)).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Replaced' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Retire' }));
    expect(
      await screen.findByText('Requirement Certificate of incorporation retired.'),
    ).toBeTruthy();
    expect(
      sent.find(({ path }) => path === '/api/v1/staff/verification/requirements/r1/retire')?.body,
    ).toEqual({ reason: 'Replaced' });
  });

  it('shows what an organizer in given circumstances is asked for', async () => {
    staff([REVIEW]);
    setup();
    answers[
      'GET /api/v1/staff/verification/applicable?organizerType=t1&country=GB&sellsTickets=true'
    ] = () => Response.json({ items: [certificate] });
    open('/console/verification');
    await showTypes();
    tab('What applies');
    const button = await screen.findByRole('button', { name: 'Show what applies' });
    expect(button.hasAttribute('disabled') || button.getAttribute('aria-disabled')).toBeTruthy();
    fireEvent.change(screen.getByLabelText('Organizer type'), { target: { value: 't1' } });
    fireEvent.change(screen.getByLabelText('Country code'), { target: { value: 'gb' } });
    fireEvent.click(screen.getByLabelText('Sells tickets'));
    press('Show what applies');
    expect(await screen.findByText('1 requirement applies:')).toBeTruthy();
    expect(screen.getByText('Certificate of incorporation: A document to upload')).toBeTruthy();
  });

  it('shows the details of a requirement with what was done to it', async () => {
    staff([REVIEW]);
    setup();
    answers['GET /api/v1/staff/verification/history/r1'] = () =>
      Response.json({
        items: [
          {
            id: 'e1',
            action: 'verification_requirement.added',
            by: 'Sample Name',
            targetKind: 'verification_requirement',
            targetId: 'r1',
            targetName: 'certificate',
            reason: 'Company rules',
            changes: {},
            occurredAt: '2026-12-29T09:00:00Z',
          },
        ],
        more: false,
      });
    open('/console/verification');
    await showTypes();
    tab('Requirements');
    await choose('Certificate of incorporation', 'Details and history');
    const details = await dialog();
    expect(within(details).getByText('A copy; the name must match the workspace')).toBeTruthy();
    expect(
      await within(details).findByText(
        'Sample Name added the verification requirement certificate',
      ),
    ).toBeTruthy();
  });
});

const pending: CaseEntry = {
  id: 'c1',
  number: 12,
  tenantId: 'w1',
  tenantName: 'Harbour Events',
  tenantState: 'active',
  organizerTypeId: 't1',
  organizerTypeName: 'Registered company',
  country: 'GB',
  planReference: null,
  sellsTickets: true,
  status: 'pending_review',
  assignedTo: null,
  assignedName: null,
  submittedAt: '2026-12-29T10:00:00Z',
  decidedAt: null,
  expiresAt: null,
  version: 2,
  openedAt: '2026-12-29T09:00:00Z',
  updatedAt: '2026-12-29T10:00:00Z',
};

function profile(change: Partial<CaseEntry> = {}, allowed: string[] = []): CaseProfile {
  return {
    case: { ...pending, ...change },
    requirements: [certificate],
    steps: [
      {
        id: 's1',
        action: 'opened',
        fromStatus: null,
        toStatus: 'not_submitted',
        by: 'Sample Name',
        at: '2026-12-29T09:00:00Z',
        reason: 'Onboarding call',
      },
      {
        id: 's2',
        action: 'received',
        fromStatus: 'not_submitted',
        toStatus: 'pending_review',
        by: 'Sample Name',
        at: '2026-12-29T10:00:00Z',
        evidence: 'Certificate seen on a video call',
      },
    ],
    allowed,
  };
}

describe('verification cases', () => {
  it('lists the queue with each status in words and filters it', async () => {
    staff([REVIEW]);
    setup();
    answers['GET /api/v1/staff/verification/cases?page=1'] = () =>
      Response.json({ items: [pending], total: 1 });
    answers['GET /api/v1/staff/verification/cases?status=verified&assigned=me&page=1'] = () =>
      Response.json({ items: [], total: 0 });
    open('/console/verification');
    const link = await screen.findByRole('link', { name: 'V-12' });
    expect(link.getAttribute('href')).toBe('/console/verification/cases/c1');
    // In the row's badge, and among the status filter's choices.
    expect(screen.getAllByText('Pending review')).toHaveLength(2);
    expect(screen.getByText('Harbour Events')).toBeTruthy();
    expect(screen.getAllByText('Nobody').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Status'), { target: { value: 'verified' } });
    fireEvent.change(screen.getByLabelText('Reviewer'), { target: { value: 'me' } });
    expect(await screen.findByText('No case matches these filters.')).toBeTruthy();
  });

  it('opens a case for a workspace with its circumstances and a reason', async () => {
    staff([REVIEW]);
    setup();
    answers['GET /api/v1/staff/tenants?sort=name&page=1'] = () =>
      Response.json({
        items: [
          {
            id: 'w1',
            name: 'Harbour Events',
            state: 'active',
            members: 2,
            createdAt: '2026-12-01T00:00:00Z',
          },
        ],
        total: 1,
        size: 25,
      });
    answers['POST /api/v1/staff/verification/cases'] = () =>
      Response.json({ id: 'c1' }, { status: 201 });
    answers['GET /api/v1/staff/verification/cases/c1'] = () => Response.json(profile());
    open('/console/verification');
    await screen.findByRole('tab', { name: 'Cases' });
    press('Open a case');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'Open a case' }));
    expect(await within(form).findByText('Choose a workspace.')).toBeTruthy();
    const choice = await within(form).findByRole('option', { name: 'Harbour Events' });
    fireEvent.change(within(form).getByLabelText('Which workspace'), {
      target: { value: choice.getAttribute('value') },
    });
    fireEvent.change(within(form).getByLabelText('Organizer type'), { target: { value: 't1' } });
    fireEvent.change(within(form).getByLabelText('Country code'), { target: { value: 'gb' } });
    fireEvent.click(within(form).getByLabelText('Sells tickets'));
    fireEvent.change(within(form).getByLabelText('Reason'), {
      target: { value: 'Onboarding call' },
    });
    fireEvent.click(within(form).getByRole('button', { name: 'Open a case' }));
    expect(await screen.findByText('Case opened')).toBeTruthy();
    expect(sent.find(({ path }) => path === '/api/v1/staff/verification/cases')?.body).toEqual({
      tenantId: 'w1',
      organizerTypeId: 't1',
      country: 'GB',
      planReference: null,
      sellsTickets: true,
      reason: 'Onboarding call',
    });
    await heading('V-12: Harbour Events');
  });

  it('shows a case with what it asks for and every step, offering only allowed steps', async () => {
    staff([REVIEW]);
    answers['GET /api/v1/staff/verification/cases/c1'] = () =>
      Response.json(profile({}, ['assigned', 'review_started']));
    open('/console/verification/cases/c1');
    await heading('V-12: Harbour Events');
    expect(screen.getByText('Pending review')).toBeTruthy();
    expect(screen.getByText('Certificate of incorporation')).toBeTruthy();
    expect(screen.getByText('Sample Name recorded what was received')).toBeTruthy();
    expect(screen.getByText('Received or checked: Certificate seen on a video call')).toBeTruthy();
    expect(screen.getByText('Reason: Onboarding call')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Start the review' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Verify' })).toBeNull();
  });

  it('verifies with a reason, what was checked and the case version', async () => {
    staff([REVIEW, APPROVE]);
    answers['GET /api/v1/staff/verification/cases/c1'] = () =>
      Response.json(
        profile({ status: 'under_review', version: 4 }, [
          'assigned',
          'information_requested',
          'verified',
          'rejected',
        ]),
      );
    answers['POST /api/v1/staff/verification/cases/c1/steps'] = () =>
      new Response(null, { status: 204 });
    open('/console/verification/cases/c1');
    await heading('V-12: Harbour Events');
    press('Verify');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'Verify' }));
    expect(await within(form).findByText('Write what was received or checked.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('What was checked'), {
      target: { value: 'Register entry matches' },
    });
    fireEvent.click(within(form).getByRole('button', { name: 'Verify' }));
    expect(await within(form).findByText('Say why.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'All checked' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Verify' }));
    expect(await screen.findByText('Verified V-12')).toBeTruthy();
    expect(
      sent.find(({ path }) => path === '/api/v1/staff/verification/cases/c1/steps')?.body,
    ).toEqual({
      version: 4,
      step: 'verified',
      assigneeId: null,
      reason: 'All checked',
      evidence: 'Register entry matches',
      expiresAt: null,
    });
  });

  it('assigns a reviewer chosen from the staff who may review', async () => {
    staff([REVIEW]);
    answers['GET /api/v1/staff/verification/cases/c1'] = () =>
      Response.json(profile({}, ['assigned', 'review_started']));
    answers['GET /api/v1/staff/verification/reviewers'] = () =>
      Response.json({ items: [{ id: 'u9', name: 'Sample Reviewer' }] });
    answers['POST /api/v1/staff/verification/cases/c1/steps'] = () =>
      new Response(null, { status: 204 });
    open('/console/verification/cases/c1');
    await heading('V-12: Harbour Events');
    press('Assign a reviewer');
    const form = await dialog();
    await within(form).findByRole('option', { name: 'Sample Reviewer' });
    fireEvent.change(within(form).getByLabelText('Reviewer'), { target: { value: 'u9' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Assign a reviewer' }));
    expect(await screen.findByText('Changed the reviewer of V-12')).toBeTruthy();
    expect(
      sent.find(({ path }) => path === '/api/v1/staff/verification/cases/c1/steps')?.body,
    ).toMatchObject({ version: 2, step: 'assigned', assigneeId: 'u9' });
  });
});
