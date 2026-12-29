import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, test } from 'vitest';

import {
  ada,
  answers,
  done,
  heading,
  open,
  PASSWORD,
  press,
  problem,
  sent,
  type,
} from '../account/testing';

/** Published legal documents and accepting them (D-326). */

const terms = {
  versionId: 'v2',
  reference: 'terms-of-service',
  kind: 'terms_of_service',
  audience: 'everyone',
  country: null,
  number: 2,
  title: 'Terms of service',
  changeSummary: 'Clearer wording',
  acceptance: 'account',
  effectiveFrom: '2027-01-10T09:00:00Z',
};
const notice = {
  ...terms,
  versionId: 'n1',
  reference: 'privacy-notice',
  kind: 'privacy_notice',
  number: 1,
  title: 'Privacy notice',
  changeSummary: 'First version',
  acceptance: 'none',
};
const kenya = { ...terms, versionId: 'k1', reference: 'terms-ke', country: 'KE' };

function fillRegistration() {
  type('First name', 'Ada');
  type('Email address', 'ada@example.org');
  type('Password', PASSWORD);
  type('Repeat the password', PASSWORD);
}

describe('the public pages', () => {
  test('list the documents in force, or say none is published', async () => {
    answers['GET /api/v1/legal'] = () => Response.json({ items: [terms, notice] });
    open('/legal');
    await heading('Legal documents');
    const links = await screen.findAllByRole('link', { name: /Terms of service|Privacy notice/ });
    expect(links.map((link) => link.getAttribute('href'))).toEqual([
      '/legal/terms-of-service',
      '/legal/privacy-notice',
    ]);
    expect(screen.getAllByText(/in force since/)).toHaveLength(2);
  });

  test('say so when nothing is published', async () => {
    open('/legal');
    expect(await screen.findByText('No legal documents are published yet.')).toBeTruthy();
  });

  test('show the version in force, the next one and those before', async () => {
    answers['GET /api/v1/legal/terms-of-service'] = () =>
      Response.json({
        current: { ...terms, body: 'First paragraph.\n\nSecond paragraph.' },
        upcoming: [{ ...terms, versionId: 'v3', number: 3, changeSummary: 'New fees section' }],
        earlier: [{ ...terms, versionId: 'v1', number: 1 }],
      });
    open('/legal/terms-of-service');
    await heading('Terms of service');
    expect(screen.getByText('Second paragraph.')).toBeTruthy();
    expect(screen.getByText(/Version 3 applies from/)).toBeTruthy();
    expect(screen.getByText('What changed: New fees section')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Read version 3' }).getAttribute('href')).toBe(
      '/legal/terms-of-service/versions/3',
    );
    const earlier = screen.getByRole('region', { name: 'Earlier versions' });
    expect(within(earlier).getByRole('link').getAttribute('href')).toBe(
      '/legal/terms-of-service/versions/1',
    );
  });

  test('answer a document that is not published like a missing page', async () => {
    answers['GET /api/v1/legal/drafted'] = () => problem(404, 'NOT_FOUND');
    open('/legal/drafted');
    await heading('Page not found');
  });

  test('show one version as it was accepted', async () => {
    answers['GET /api/v1/legal/terms-of-service/versions/1'] = () =>
      Response.json({ ...terms, number: 1, body: 'The old words.' });
    open('/legal/terms-of-service/versions/1');
    await heading('Terms of service, version 1');
    expect(screen.getByText('The old words.')).toBeTruthy();
  });
});

describe('creating an account', () => {
  test('shows no box while nothing asks for acceptance', async () => {
    answers['GET /api/v1/legal'] = () => Response.json({ items: [notice, kenya] });
    open('/create-account');
    await heading('Create your account');
    await waitFor(() => {
      expect(screen.queryByLabelText('I have read and accept these documents')).toBeNull();
    });
  });

  test('asks to accept the versions in force and sends exactly those', async () => {
    answers['GET /api/v1/legal'] = () => Response.json({ items: [terms, notice, kenya] });
    answers['POST /api/v1/registrations'] = () => done(202);
    open('/create-account');
    await heading('Create your account');
    const box = await screen.findByLabelText('I have read and accept these documents');
    const link = screen.getByRole('link', { name: /Terms of service \(version 2\)/ });
    expect(link.getAttribute('href')).toBe('/legal/terms-of-service/versions/2');
    expect(link.getAttribute('target')).toBe('_blank');
    expect(screen.queryByRole('link', { name: /Privacy notice/ })).toBeNull();

    fillRegistration();
    press('Create account');
    expect(await screen.findAllByText('Accept the documents to create an account')).toHaveLength(2);
    expect(sent).toEqual([]);

    fireEvent.click(box);
    press('Create account');
    await heading('Check your email');
    expect(sent[0]?.body).toMatchObject({ acceptedVersions: ['v2'] });
  });

  test('shows the new version when one came into force meanwhile', async () => {
    answers['GET /api/v1/legal'] = () => Response.json({ items: [terms] });
    answers['POST /api/v1/registrations'] = () =>
      problem(422, 'NOT_VALID', {
        errors: [{ field: 'acceptedVersions', code: 'OUT_OF_DATE' }],
      });
    open('/create-account');
    await heading('Create your account');
    fireEvent.click(await screen.findByLabelText('I have read and accept these documents'));
    fillRegistration();
    answers['GET /api/v1/legal'] = () =>
      Response.json({ items: [{ ...terms, versionId: 'v3', number: 3 }] });
    press('Create account');
    expect(await screen.findAllByText(/A document changed while you were reading/)).toHaveLength(2);
    expect(await screen.findByRole('link', { name: /version 3/ })).toBeTruthy();
    expect(
      screen.getByLabelText<HTMLInputElement>('I have read and accept these documents').checked,
    ).toBe(false);
  });
});

describe('a signed-in person', () => {
  test('is asked to accept what came into force, and can leave it for later', async () => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    answers['GET /api/v1/account/legal'] = () => Response.json({ pending: [terms], accepted: [] });
    open('/account');
    await heading('Your profile');
    const dialog = await screen.findByRole('dialog', {
      name: 'Please accept the documents in force',
    });
    expect(within(dialog).getByText('What changed: Clearer wording')).toBeTruthy();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Not now' }));
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).toBeNull();
    });
    expect(sent).toEqual([]);
  });

  test('accepts, and is not asked again', async () => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    answers['GET /api/v1/account/legal'] = () => Response.json({ pending: [terms], accepted: [] });
    answers['POST /api/v1/account/legal/acceptances'] = () => {
      answers['GET /api/v1/account/legal'] = () => Response.json({ pending: [], accepted: [] });
      return done();
    };
    open('/account');
    const dialog = await screen.findByRole('dialog');
    fireEvent.click(within(dialog).getByRole('button', { name: 'I accept' }));
    expect(await screen.findByText('Your acceptance was recorded')).toBeTruthy();
    expect(sent).toEqual([
      { method: 'POST', path: '/api/v1/account/legal/acceptances', body: { versions: ['v2'] } },
    ]);
    await waitFor(() => {
      expect(screen.queryByRole('dialog')).toBeNull();
    });
  });
});
