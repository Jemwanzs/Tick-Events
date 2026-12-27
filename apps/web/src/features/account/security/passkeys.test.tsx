import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';

import {
  answerJson,
  canUsePasskeys,
  creationOptions,
  fromBase64url,
  requestOptions,
  toBase64url,
} from '../passkey';
import { ada, answers, done, heading, open, press, problem, sent, type } from '../testing';

/** What the browser's own `toJSON()` writes; the API takes it as it is. */
const ANSWER = { id: 'a2V5', rawId: 'a2V5', type: 'public-key', response: {} };

class FakeCredential {
  toJSON() {
    return ANSWER;
  }
}

const credentials = { create: vi.fn(), get: vi.fn() };
const ceremony = (
  options: object = { publicKey: { challenge: 'AQID', user: { id: 'BAU', name: 'ada' } } },
) => Response.json({ ceremony: 'c'.repeat(64), options });

function withPasskeys() {
  vi.stubGlobal('PublicKeyCredential', FakeCredential);
  Object.defineProperty(navigator, 'credentials', { value: credentials, configurable: true });
  credentials.create.mockResolvedValue(new FakeCredential());
  credentials.get.mockResolvedValue(new FakeCredential());
}

beforeEach(() => {
  credentials.create.mockReset();
  credentials.get.mockReset();
});

afterEach(() => {
  Reflect.deleteProperty(navigator, 'credentials');
});

const passkey = {
  id: 'passkey-1',
  name: 'Phone',
  createdAt: '2026-12-20T09:00:00Z',
  lastUsedAt: '2026-12-21T09:00:00Z',
  synced: true,
};

describe('the browser side of a ceremony', () => {
  test('a browser with PublicKeyCredential but no navigator.credentials cannot use passkeys', () => {
    withPasskeys();
    expect(canUsePasskeys()).toBe(true);
    Reflect.deleteProperty(navigator, 'credentials');
    expect(canUsePasskeys()).toBe(false);
  });

  test('base64url survives the trip, without padding', () => {
    const bytes = new Uint8Array([0, 250, 251, 252, 253, 254, 255]);
    const text = toBase64url(bytes);
    expect(text).toBe('APr7_P3-_w');
    expect(new Uint8Array(fromBase64url(text))).toEqual(bytes);
  });

  test('binary values in the options become bytes, and the rest stays', () => {
    const made = creationOptions({
      publicKey: {
        challenge: 'AQID',
        rp: { id: 'example.test', name: "Tick'Events" },
        user: { id: 'BAU', name: 'ada@example.org', displayName: 'Ada' },
        excludeCredentials: [{ type: 'public-key', id: 'Bgc' }],
        authenticatorSelection: { residentKey: 'required', userVerification: 'required' },
      },
    });
    expect(new Uint8Array(made.challenge as ArrayBuffer)).toEqual(new Uint8Array([1, 2, 3]));
    expect(new Uint8Array(made.user.id as ArrayBuffer)).toEqual(new Uint8Array([4, 5]));
    const excluded = made.excludeCredentials?.[0]?.id as ArrayBuffer;
    expect(new Uint8Array(excluded)).toEqual(new Uint8Array([6, 7]));
    expect(made.authenticatorSelection?.residentKey).toBe('required');
    const asked = requestOptions({
      publicKey: { challenge: 'AQID', userVerification: 'required' },
    });
    expect(asked.userVerification).toBe('required');
    expect(asked.allowCredentials).toBeUndefined();
  });

  test('an answer is written out where the browser cannot', () => {
    const bytes = (...values: number[]) => new Uint8Array(values).buffer;
    const signed = {
      id: 'Bgc',
      rawId: bytes(6, 7),
      type: 'public-key',
      getClientExtensionResults: () => ({}),
      response: {
        clientDataJSON: bytes(1),
        authenticatorData: bytes(2),
        signature: bytes(3),
        userHandle: bytes(4),
      },
    } as unknown as PublicKeyCredential;
    expect(answerJson(signed)).toEqual({
      id: 'Bgc',
      rawId: 'Bgc',
      type: 'public-key',
      clientExtensionResults: {},
      response: {
        clientDataJSON: 'AQ',
        authenticatorData: 'Ag',
        signature: 'Aw',
        userHandle: 'BA',
      },
    });
  });
});

describe('signing in with a passkey', () => {
  test('needs no address or code, and keeps the choice to stay signed in', async () => {
    withPasskeys();
    answers['POST /api/v1/passkey-sign-ins'] = () => ceremony();
    answers['POST /api/v1/passkey-sign-ins/confirm'] = () => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      return done();
    };
    open('/sign-in');
    await heading('Welcome back.');
    fireEvent.click(screen.getByLabelText('Keep me signed in'));
    press('Sign in with a passkey');
    await heading('Your profile');
    expect(credentials.get).toHaveBeenCalledOnce();
    expect(sent[1]?.body).toEqual({
      ceremony: 'c'.repeat(64),
      credential: ANSWER,
      staySignedIn: true,
    });
  });

  test('a closed request says so quietly, and a refusal plainly', async () => {
    withPasskeys();
    answers['POST /api/v1/passkey-sign-ins'] = () => ceremony();
    credentials.get.mockRejectedValueOnce(new DOMException('closed', 'NotAllowedError'));
    open('/sign-in');
    await heading('Welcome back.');
    press('Sign in with a passkey');
    expect((await screen.findByRole('status')).textContent).toContain('No passkey was used');

    answers['POST /api/v1/passkey-sign-ins/confirm'] = () => problem(401, 'PASSKEY_REFUSED');
    press('Sign in with a passkey');
    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('That passkey was not accepted');
  });

  test('is not offered where the browser cannot use one', async () => {
    open('/sign-in');
    await heading('Welcome back.');
    expect(screen.queryByRole('button', { name: 'Sign in with a passkey' })).toBeNull();
  });
});

describe('keeping passkeys', () => {
  beforeEach(() => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
    answers['GET /api/v1/account/second-step'] = () =>
      Response.json({ enabled: true, recoveryCodesLeft: 10 });
    answers['GET /api/v1/account/passkeys'] = () => Response.json({ items: [passkey] });
  });

  test('the security page counts them', async () => {
    open('/account/security');
    await heading('Security');
    expect(await screen.findByText('1 passkey')).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Manage passkeys' }).getAttribute('href')).toBe(
      '/account/security/passkeys',
    );
  });

  test('adding one asks who it is first, then the device', async () => {
    withPasskeys();
    let confirmed = false;
    answers['POST /api/v1/account/passkeys'] = () =>
      confirmed ? ceremony() : problem(403, 'NOT_CONFIRMED');
    answers['POST /api/v1/sessions/current/confirm'] = () => {
      confirmed = true;
      return done();
    };
    answers['POST /api/v1/account/passkeys/confirm'] = () =>
      Response.json({ id: 'passkey-2' }, { status: 201 });
    open('/account/security/passkeys');
    await heading('Passkeys');
    expect(await screen.findByRole('heading', { name: 'Phone' })).toBeTruthy();
    expect(screen.getByText('Synced')).toBeTruthy();

    press('Add a passkey');
    expect((await screen.findAllByText('Give the passkey a name')).length).toBeGreaterThan(0);
    type('Name', 'Laptop');
    press('Add a passkey');
    const dialog = await screen.findByRole('dialog', { name: 'Confirm that it is you' });
    fireEvent.change(within(dialog).getByLabelText('Current password'), {
      target: { value: 'harbour lamp seven kites' },
    });
    fireEvent.change(await within(dialog).findByLabelText('Code'), {
      target: { value: '123456' },
    });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Confirm' }));
    await screen.findByText('Laptop is added. You can sign in with it now.');
    expect(credentials.create).toHaveBeenCalledOnce();
    expect(sent.at(-1)?.body).toEqual({
      ceremony: 'c'.repeat(64),
      credential: ANSWER,
      name: 'Laptop',
    });
  });

  test('a device that has one already is told so', async () => {
    withPasskeys();
    answers['POST /api/v1/account/passkeys'] = () => ceremony();
    credentials.create.mockRejectedValueOnce(new DOMException('known', 'InvalidStateError'));
    open('/account/security/passkeys');
    await heading('Passkeys');
    await screen.findByRole('heading', { name: 'Phone' });
    type('Name', 'Phone again');
    press('Add a passkey');
    expect((await screen.findByRole('status')).textContent).toContain(
      'This device already has a passkey for your account',
    );
    expect(sent.some(({ path }) => path.endsWith('/confirm'))).toBe(false);
  });

  test('removing one asks first', async () => {
    answers['DELETE /api/v1/account/passkeys/passkey-1'] = () => {
      answers['GET /api/v1/account/passkeys'] = () => Response.json({ items: [] });
      return done();
    };
    open('/account/security/passkeys');
    await heading('Passkeys');
    fireEvent.click(await screen.findByRole('button', { name: 'Remove Phone' }));
    const dialog = await screen.findByRole('alertdialog', { name: 'Remove Phone?' });
    fireEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));
    await screen.findByText('You have no passkeys yet.');
    await waitFor(() => {
      expect(sent.at(-1)?.method).toBe('DELETE');
    });
  });

  test('without passkey support, the list stays and adding does not', async () => {
    open('/account/security/passkeys');
    await heading('Passkeys');
    expect(await screen.findByText('This browser cannot use passkeys')).toBeTruthy();
    await screen.findByRole('heading', { name: 'Phone' });
    expect(screen.queryByRole('heading', { name: 'Add a passkey' })).toBeNull();
  });
});
