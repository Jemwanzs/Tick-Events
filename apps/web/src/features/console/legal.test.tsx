import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ada, answers, asked, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { ApprovalRequest, LegalEntry, LegalVersion } from './queries';
import { requestText } from './words';

const MANAGE = 'platform.legal.manage';

const catalogue = {
  kinds: [
    'terms_of_service',
    'privacy_notice',
    'organizer_agreement',
    'acceptable_use',
    'cookie_policy',
    'refund_policy',
    'data_processing',
    'country_terms',
  ] as LegalVersion['catalogue']['kinds'],
  audiences: ['everyone', 'organizers', 'attendees'] as LegalVersion['catalogue']['audiences'],
  acceptance: ['none', 'account', 'workspace'] as LegalVersion['catalogue']['acceptance'],
};

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['compliance_administrator'], permissions });
}

function documents(extra: Partial<LegalEntry> = {}) {
  const entry: LegalEntry = {
    id: 'l1',
    reference: 'terms-of-service',
    kind: 'terms_of_service',
    audience: 'everyone',
    title: 'Terms of service',
    draft: 1,
    createdAt: '2026-12-29T09:00:00Z',
    ...extra,
  };
  answers['GET /api/v1/staff/legal'] = () => Response.json({ items: [entry], catalogue });
  return entry;
}

function version(extra: Partial<LegalVersion> = {}) {
  const body: LegalVersion = {
    id: 'v1',
    documentId: 'l1',
    reference: 'terms-of-service',
    number: 1,
    state: 'draft',
    words: {
      title: 'Terms of service',
      body: 'First paragraph.\nSecond line.\n\nSecond paragraph.',
      changeSummary: 'First version',
      acceptance: 'account',
    },
    revision: 2,
    updatedAt: '2026-12-29T09:00:00Z',
    acceptances: 0,
    catalogue,
    ...extra,
  };
  answers['GET /api/v1/staff/legal/l1/versions/v1'] = () => Response.json(body);
  return body;
}

function dialog() {
  return screen.findByRole('dialog');
}

function fill(form: HTMLElement, label: string, value: string) {
  fireEvent.change(within(form).getByLabelText(label), { target: { value } });
}

describe('legal documents', () => {
  it('appear only to staff who may manage them', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([MANAGE])).toContain('X05.legal');
    expect(ids(['platform.plans.read'])).not.toContain('X05.legal');
  });

  it('lists documents with what they are for and whether one is in force, in words', async () => {
    staff([MANAGE]);
    documents({ country: 'GB', kind: 'country_terms', audience: 'organizers' });
    open('/console/legal');
    await heading('Legal documents');
    expect(screen.getByText('Nothing is published unreviewed')).toBeTruthy();
    const link = await screen.findByRole('link', { name: 'Terms of service' });
    expect(link.getAttribute('href')).toBe('/console/legal/l1');
    expect(screen.getByText('Not in force')).toBeTruthy();
    expect(screen.getByText('Country-specific terms')).toBeTruthy();
    expect(screen.getByText('Organizers')).toBeTruthy();
    expect(screen.getByText('draft 1')).toBeTruthy();
  });

  it('refuses the pages to anyone else', async () => {
    staff(['platform.plans.read']);
    open('/console/legal/l1/versions/v1');
    await heading('Legal documents');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/legal'))).toBe(false);
  });

  it('adds a document as a draft and opens it', async () => {
    staff([MANAGE]);
    documents();
    version();
    answers['POST /api/v1/staff/legal'] = () =>
      Response.json({ id: 'l1', versionId: 'v1' }, { status: 201 });
    open('/console/legal/new');
    await heading('Add a document');
    await screen.findByLabelText('Kind');
    const form = document.body;
    const submit = () => {
      fireEvent.click(within(form).getByRole('button', { name: 'Add a document' }));
    };
    fill(form, 'Kind', 'country_terms');
    submit();
    expect(await screen.findByText('Give the document a reference.')).toBeTruthy();
    expect(screen.getByText('Country terms name a country.')).toBeTruthy();
    expect(screen.getByText('Give it a title.')).toBeTruthy();
    fill(form, 'Kind', 'terms_of_service');
    fill(form, 'Reference', 'Terms-Of-Service');
    fill(form, 'Title', 'Terms of service');
    fill(form, 'Text', 'These terms apply.');
    fireEvent.click(within(form).getByLabelText('When an account is made'));
    fill(form, 'Reason', 'Preparing registration');
    submit();
    expect(await screen.findByText('Terms of service was added as a draft')).toBeTruthy();
    await heading('Terms of service, version 1');
    expect(sent.find(({ path }) => path === '/api/v1/staff/legal')?.body).toEqual({
      reference: 'terms-of-service',
      kind: 'terms_of_service',
      audience: 'everyone',
      country: null,
      words: {
        title: 'Terms of service',
        body: 'These terms apply.',
        changeSummary: 'First version',
        acceptance: 'account',
      },
      reason: 'Preparing registration',
    });
  });

  it('says why the API refused a document', async () => {
    staff([MANAGE]);
    documents();
    answers['POST /api/v1/staff/legal'] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'kind', code: 'ALREADY_EXISTS' }] });
    open('/console/legal/new');
    await heading('Add a document');
    await screen.findByLabelText('Kind');
    const form = document.body;
    fill(form, 'Reference', 'terms-again');
    fill(form, 'Title', 'Terms');
    fill(form, 'Text', 'Words.');
    fill(form, 'Reason', 'Trying');
    fireEvent.click(within(form).getByRole('button', { name: 'Add a document' }));
    expect(
      await screen.findByText(
        'A document of this kind already exists for this audience and place. Add a version to it instead.',
      ),
    ).toBeTruthy();
  });

  it('asks for a review of an unreviewed draft before it can be published', async () => {
    staff([MANAGE]);
    version();
    answers['POST /api/v1/staff/legal/l1/versions/v1/review'] = () => done();
    open('/console/legal/l1/versions/v1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('This draft has not been reviewed')).toBeTruthy();
    expect(screen.getByText('Nobody has been recorded as reviewing this version.')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Ask to publish' })).toBeNull();
    // The words as typed: two paragraphs, the first with a line end kept.
    expect(screen.getByText('Second paragraph.')).toBeTruthy();
    expect(screen.getByText('Second line.')).toBeTruthy();
    press('Record the review');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'Record the review' }));
    expect(await within(form).findByText('Name who reviewed it.')).toBeTruthy();
    fill(form, 'Who reviewed it', 'Reviewed by Sample Name, counsel');
    fireEvent.click(within(form).getByRole('button', { name: 'Record the review' }));
    expect(await screen.findByText('The review of version 1 was recorded')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff/legal/l1/versions/v1/review',
      body: { revision: 2, statement: 'Reviewed by Sample Name, counsel' },
    });
  });

  it('says when a draft changed after its review', async () => {
    staff([MANAGE]);
    version({
      reviewStatement: 'Reviewed by Sample Name, counsel',
      reviewedRevision: 1,
      reviewedBy: 'Sample Name',
      reviewedAt: '2026-12-29T09:00:00Z',
    });
    open('/console/legal/l1/versions/v1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('This draft changed after it was reviewed')).toBeTruthy();
    expect(screen.getByText('An earlier revision of this draft')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Record the review' })).toBeTruthy();
  });

  it('asks a second person to publish a reviewed draft from a later day', async () => {
    staff([MANAGE]);
    version({
      reviewStatement: 'Reviewed by Sample Name, counsel',
      reviewedRevision: 2,
      reviewedBy: 'Sample Name',
      reviewedAt: '2026-12-29T09:00:00Z',
    });
    answers['POST /api/v1/staff/legal/l1/versions/v1/publish'] = () =>
      Response.json({ outcome: 'requested', requestId: 'a1' });
    open('/console/legal/l1/versions/v1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('These words')).toBeTruthy();
    press('Ask to publish');
    const form = await dialog();
    fireEvent.click(within(form).getByLabelText('The start of a later day'));
    fill(form, 'Day', '2027-03-01');
    fill(form, 'Reason', 'Ready for registration');
    fireEvent.click(within(form).getByRole('button', { name: 'Ask a second person' }));
    expect(await screen.findByText('Version 1 waits for a second person')).toBeTruthy();
    const body = sent.find(({ path }) => path.endsWith('/publish'))?.body as Record<
      string,
      unknown
    >;
    expect(body.revision).toBe(2);
    expect(body.reason).toBe('Ready for registration');
    expect(typeof body.effectiveFrom).toBe('string');
    expect(String(body.effectiveFrom).startsWith('2027-0')).toBe(true);
  });

  it('offers nothing to change on a published version', async () => {
    staff([MANAGE]);
    version({
      state: 'in_force',
      reviewStatement: 'Reviewed by Sample Name, counsel',
      reviewedRevision: 2,
      effectiveFrom: '2026-12-29T10:00:00Z',
      publishedBy: 'Sample Name',
    });
    open('/console/legal/l1/versions/v1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('In force')).toBeTruthy();
    expect(screen.queryByRole('link', { name: 'Edit the draft' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ask to publish' })).toBeNull();
    expect(screen.queryByText('Nothing is published unreviewed')).toBeNull();
  });

  it('counts the accounts that accepted a published version', async () => {
    staff([MANAGE]);
    version({
      state: 'in_force',
      reviewStatement: 'Reviewed by Sample Name, counsel',
      reviewedRevision: 2,
      effectiveFrom: '2026-12-29T10:00:00Z',
      publishedBy: 'Sample Name',
      acceptances: 1204,
    });
    open('/console/legal/l1/versions/v1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('Accounts that accepted it')).toBeTruthy();
    expect(screen.getByText('1,204')).toBeTruthy();
  });

  it('warns that saving a reviewed draft needs a new review', async () => {
    staff([MANAGE]);
    version({
      reviewStatement: 'Reviewed by Sample Name, counsel',
      reviewedRevision: 2,
    });
    answers['PUT /api/v1/staff/legal/l1/versions/v1'] = () => done();
    open('/console/legal/l1/versions/v1/edit');
    await heading('Edit the draft');
    expect(
      await screen.findByText(
        'This draft has been reviewed. Saving a change means it must be reviewed again before it can be published.',
      ),
    ).toBeTruthy();
    fill(document.body, 'What changed', 'Clearer wording');
    press('Save the draft');
    expect(await screen.findByText('Draft 1 was saved')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'PUT',
      path: '/api/v1/staff/legal/l1/versions/v1',
      body: {
        revision: 2,
        words: {
          title: 'Terms of service',
          body: 'First paragraph.\nSecond line.\n\nSecond paragraph.',
          changeSummary: 'Clearer wording',
          acceptance: 'account',
        },
        reason: null,
      },
    });
  });

  it('names what a request to publish a legal document would do', () => {
    expect(
      requestText({
        kind: 'legal.publish',
        change: { title: 'Terms of service', reference: 'terms-of-service', version: 2 },
      } as unknown as ApprovalRequest),
    ).toBe('Publish version 2 of Terms of service (terms-of-service)');
  });
});
