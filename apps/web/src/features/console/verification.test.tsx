import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, heading, open, press, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { OrganizerTypeEntry, RequirementEntry } from './queries';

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
    expect(await screen.findByText('Registered company')).toBeTruthy();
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
    await screen.findByText('Registered company');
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
