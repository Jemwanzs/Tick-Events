import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { readdirSync, readFileSync } from 'node:fs';
import { beforeEach, describe, expect, test, vi } from 'vitest';

import { activityText } from '../../../shared/i18n/account';
import {
  ada,
  answers,
  asked,
  done,
  field,
  focusOn,
  heading,
  open,
  PASSWORD,
  press,
  problem,
  sent,
  type,
} from '../testing';
import { appAddress } from './app-address';

const NEW = 'violet engine under rain';

const laptop = {
  id: 'device-1',
  current: true,
  browser: 'Firefox',
  system: 'Windows',
  sessionCount: 1,
  firstSignedInAt: '2026-12-01T09:00:00Z',
  lastSignedInAt: '2026-12-20T09:00:00Z',
};
const phone = { ...laptop, id: 'device-2', current: false, browser: 'Chrome', system: 'Android' };
const here = {
  id: 'session-1',
  current: true,
  browser: 'Firefox',
  system: 'Windows',
  deviceId: 'device-1',
  createdAt: '2026-12-20T09:00:00Z',
  lastUsedAt: '2026-12-20T10:00:00Z',
};
const onPhone = {
  ...here,
  id: 'session-2',
  current: false,
  browser: 'Chrome',
  system: 'Android',
  deviceId: 'device-2',
};

const list = (...items: object[]) => Response.json({ items });
const twoStep = (enabled: boolean, recoveryCodesLeft = enabled ? 10 : 0) => {
  answers['GET /api/v1/account/second-step'] = () => Response.json({ enabled, recoveryCodesLeft });
};

beforeEach(() => {
  answers['GET /api/v1/account'] = () => Response.json(ada);
  answers['GET /api/v1/account/devices'] = () => list(laptop, phone);
  answers['GET /api/v1/sessions'] = () => list(here, onPhone);
  twoStep(false);
});

const dialog = (name: string, role = 'dialog') => screen.findByRole(role, { name });
const pressIn = (box: HTMLElement, name: string | RegExp) => {
  fireEvent.click(within(box).getByRole('button', { name }));
};
const typeIn = (box: HTMLElement, label: string, value: string) => {
  fireEvent.change(within(box).getByLabelText(label), { target: { value } });
};

/** Refuses a request until the person has confirmed who they are. */
function needsConfirming(request: string, answer: () => Response) {
  let confirmed = false;
  answers[request] = () => (confirmed ? answer() : problem(403, 'NOT_CONFIRMED'));
  answers['POST /api/v1/sessions/current/confirm'] = () => {
    confirmed = true;
    return done();
  };
}

describe('changing the password', () => {
  const fill = async (password = NEW) => {
    await heading('Change password');
    type('Current password', PASSWORD);
    type('New password', password);
    type('Repeat the password', password);
  };

  test('sends both passwords, and says so once it is done', async () => {
    answers['PUT /api/v1/account/password'] = () => done();
    open('/account/security/password');
    await fill();
    press('Change password');
    await heading('Security');
    expect(await screen.findByText(/Your password is changed/)).toBeTruthy();
    expect(sent).toEqual([
      {
        method: 'PUT',
        path: '/api/v1/account/password',
        body: { currentPassword: PASSWORD, newPassword: NEW },
      },
    ]);
  });

  test('shows each refusal next to its field', async () => {
    answers['PUT /api/v1/account/password'] = () => problem(401, 'WRONG_CREDENTIALS');
    open('/account/security/password');
    await fill();
    press('Change password');
    expect(
      await screen.findByRole('link', { name: 'This is not your current password' }),
    ).toBeTruthy();
    expect(field('Current password').getAttribute('aria-invalid')).toBe('true');

    answers['PUT /api/v1/account/password'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'newPassword', code: 'TOO_LONG' }] });
    await fill();
    press('Change password');
    expect(await screen.findByRole('link', { name: 'Use 128 characters or fewer' })).toBeTruthy();
    expect(field('New password').getAttribute('aria-invalid')).toBe('true');
  });

  test('asks for a code from people with two-step sign-in', async () => {
    twoStep(true);
    answers['PUT /api/v1/account/password'] = () => problem(422, 'WRONG_CODE');
    open('/account/security/password');
    await fill();
    await screen.findByLabelText('Code');
    press('Change password');
    expect(await screen.findByRole('link', { name: 'Enter the code' })).toBeTruthy();
    expect(sent).toEqual([]);
    type('Code', '123456');
    press('Change password');
    expect(await screen.findByRole('link', { name: /The code is wrong/ })).toBeTruthy();
    expect(sent[0]?.body).toEqual({ currentPassword: PASSWORD, newPassword: NEW, code: '123456' });
  });

  test('finds out that two-step sign-in was turned on meanwhile', async () => {
    answers['PUT /api/v1/account/password'] = () => problem(401, 'SECOND_STEP_NEEDED');
    open('/account/security/password');
    await fill();
    await waitFor(() => {
      expect(asked).toContain('/api/v1/account/second-step');
    });
    twoStep(true);
    press('Change password');
    expect(await screen.findByLabelText('Code')).toBeTruthy();
    expect(field('New password').value).toBe(NEW);
  });

  test('leads to signing in when the session is over', async () => {
    answers['PUT /api/v1/account/password'] = () => {
      answers['GET /api/v1/account'] = () => problem(401, 'NOT_SIGNED_IN');
      return problem(401, 'NOT_SIGNED_IN');
    };
    const { router } = open('/account/security/password');
    await fill();
    press('Change password');
    await heading('Welcome back.');
    expect(router.state.location.state).toEqual({ from: '/account/security/password' });
  });
});

describe('changing the email address', () => {
  test('asks who it is, then asks again for the same change', async () => {
    needsConfirming('POST /api/v1/account/email', () => done(202));
    open('/account/security/email');
    await heading('Change email address');
    type('New email address', ' ben@example.org ');
    press('Send link');
    const box = await dialog('Confirm that it is you');
    typeIn(box, 'Current password', PASSWORD);
    pressIn(box, 'Confirm');
    await heading('Check your email');
    await focusOn(() => screen.getByRole('main'));
    // It does not say whether the address has another account.
    expect(screen.getByText(/^If ben@example\.org can be used/)).toBeTruthy();
    expect(sent.map(({ path }) => path)).toEqual([
      '/api/v1/account/email',
      '/api/v1/sessions/current/confirm',
      '/api/v1/account/email',
    ]);
    expect(sent[1]?.body).toEqual({ password: PASSWORD });
    expect(sent[2]?.body).toEqual({ email: 'ben@example.org' });
  });

  test('closing the question changes nothing, and is not an error', async () => {
    needsConfirming('POST /api/v1/account/email', () => done(202));
    open('/account/security/email');
    await heading('Change email address');
    type('New email address', 'ben@example.org');
    press('Send link');
    pressIn(await dialog('Confirm that it is you'), 'Close');
    expect(await screen.findByRole('button', { name: 'Send link' })).toBeTruthy();
    expect(screen.queryByRole('alert')).toBeNull();
    expect(field('New email address').value).toBe('ben@example.org');
    expect(sent).toHaveLength(1);
  });

  test('a wrong password keeps the question open', async () => {
    needsConfirming('POST /api/v1/account/email', () => done(202));
    answers['POST /api/v1/sessions/current/confirm'] = () => problem(401, 'WRONG_CREDENTIALS');
    open('/account/security/email');
    await heading('Change email address');
    type('New email address', 'ben@example.org');
    press('Send link');
    const box = await dialog('Confirm that it is you');
    typeIn(box, 'Current password', 'something else');
    pressIn(box, 'Confirm');
    expect(await within(box).findByRole('link', { name: /not your current/ })).toBeTruthy();
    expect(sent).toHaveLength(2);
  });

  test('says that the address is the present one', async () => {
    answers['POST /api/v1/account/email'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'email', code: 'UNCHANGED' }] });
    open('/account/security/email');
    await heading('Change email address');
    type('New email address', ada.email);
    press('Send link');
    expect(
      await screen.findByRole('link', { name: 'This is your email address already' }),
    ).toBeTruthy();
  });
});

describe('the link to a new address', () => {
  test('takes the secret out of the address and shows the new one', async () => {
    answers['POST /api/v1/account/email/confirm'] = () => {
      answers['GET /api/v1/account'] = () => Response.json({ ...ada, email: 'ben@example.org' });
      return done();
    };
    const { router } = open('/confirm-new-email#the-secret');
    await heading('Confirm your new address');
    await waitFor(() => {
      expect(router.state.location.hash).toBe('');
    });
    // Opening the page alone changes nothing.
    expect(sent).toEqual([]);
    press('Use the new address');
    await heading('Your email address is changed');
    expect(screen.getByText('From now on, sign in with ben@example.org.')).toBeTruthy();
    expect(sent[0]?.body).toEqual({ token: 'the-secret' });
  });

  test('survives signing in first', async () => {
    answers['GET /api/v1/account'] = () => problem(401, 'NOT_SIGNED_IN');
    answers['POST /api/v1/sessions'] = () => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      return done();
    };
    const { router } = open('/confirm-new-email#the-secret');
    await heading('Welcome back.');
    expect(router.state.location.hash).toBe('');
    type('Email address', ada.email);
    type('Password', PASSWORD);
    press('Sign in');
    await heading('Confirm your new address');
  });

  test.each(['/confirm-new-email', '/confirm-new-email#old'])(
    'offers another link when it does not work: %s',
    async (path) => {
      answers['POST /api/v1/account/email/confirm'] = () => problem(422, 'LINK_NOT_VALID');
      open(path);
      if (path.includes('#')) {
        await heading('Confirm your new address');
        press('Use the new address');
      }
      await heading('This link does not work');
      const link = screen.getByRole('link', { name: 'Ask for a new link' });
      expect(link.getAttribute('href')).toBe('/account/security/email');
    },
  );
});

describe('two-step sign-in', () => {
  const codes = ['aaaa-bbbb-cccc-dddd', 'eeee-ffff-gggg-hhhh'];
  const secret = 'abcdefghijklmnopqrstuvwxyz234567';

  test('is turned on with a code from the app, then shows the recovery codes once', async () => {
    const copied = vi.fn(() => Promise.resolve());
    vi.stubGlobal('navigator', { clipboard: { writeText: copied } });
    needsConfirming('POST /api/v1/account/second-step', () => Response.json({ secret }));
    const { client, router } = open('/account/security/two-step');
    await heading('Two-step sign-in');
    fireEvent.click(await screen.findByRole('button', { name: 'Set up' }));
    const box = await dialog('Confirm that it is you');
    typeIn(box, 'Current password', PASSWORD);
    pressIn(box, 'Confirm');

    await heading("Add Tick'Events to your app");
    expect(screen.getByRole('img', { name: /^QR code/ })).toBeTruthy();
    expect(screen.getByText('ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567')).toBeTruthy();
    press('Copy key');
    expect(copied).toHaveBeenLastCalledWith(secret.toUpperCase());

    answers['POST /api/v1/account/second-step/confirm'] = () => problem(422, 'WRONG_CODE');
    type('Code', '000000');
    press('Turn on');
    expect(await screen.findByRole('link', { name: /not the code the app shows/ })).toBeTruthy();

    answers['POST /api/v1/account/second-step/confirm'] = () => Response.json({ codes });
    type('Code', '123456');
    twoStep(true, 2);
    press('Turn on');
    await heading('Save your recovery codes');
    await focusOn(() => screen.getByRole('main'));
    for (const code of codes) expect(screen.getByText(code)).toBeTruthy();
    press('Copy codes');
    expect(copied).toHaveBeenLastCalledWith(codes.join('\n'));
    // Neither the secret nor the codes are kept anywhere but on the page.
    const kept = JSON.stringify([
      client
        .getQueryCache()
        .getAll()
        .map(({ state }) => state.data),
      router.state.location,
      Object.entries(localStorage),
      Object.entries(sessionStorage),
    ]);
    expect(kept).not.toContain(codes[0]);
    expect(kept).not.toContain(secret);

    press('I have saved them');
    await heading('Two-step sign-in');
    expect(await screen.findByText(/You have 2 recovery codes left/)).toBeTruthy();
    expect(document.body.innerHTML).not.toContain(codes[0]);
  });

  test('is turned off only after a question', async () => {
    twoStep(true);
    answers['DELETE /api/v1/account/second-step'] = () => {
      twoStep(false);
      return done();
    };
    open('/account/security/two-step');
    await heading('Two-step sign-in');
    fireEvent.click(await screen.findByRole('button', { name: 'Turn off two-step sign-in' }));
    const box = await dialog('Turn off two-step sign-in?', 'alertdialog');
    expect(sent).toEqual([]);
    pressIn(box, 'Turn off two-step sign-in');
    expect(await screen.findByRole('button', { name: 'Set up' })).toBeTruthy();
    expect(sent).toHaveLength(1);
  });

  test('stays on for staff, with the reason', async () => {
    twoStep(true);
    answers['DELETE /api/v1/account/second-step'] = () => problem(409, 'STAFF_ACCOUNT');
    open('/account/security/two-step');
    fireEvent.click(await screen.findByRole('button', { name: 'Turn off two-step sign-in' }));
    pressIn(await dialog('Turn off two-step sign-in?', 'alertdialog'), 'Turn off two-step sign-in');
    expect((await screen.findByRole('alert')).textContent).toContain('must keep two-step sign-in');
  });

  test('an answer without codes is not taken for success', async () => {
    twoStep(true);
    answers['POST /api/v1/account/recovery-codes'] = () => Response.json({ codes: [] });
    open('/account/security/two-step');
    fireEvent.click(await screen.findByRole('button', { name: 'Make new codes' }));
    expect((await screen.findByRole('alert')).textContent).toContain('That did not work');
  });

  test('gives the app an address it can read', () => {
    const address = new URL(appAddress('a+b@example.org', 'ABC234'));
    expect(address.href).not.toContain("'");
    expect(decodeURIComponent(address.pathname)).toMatch(/Tick'Events:a\+b@example\.org$/);
    expect(address.searchParams.get('secret')).toBe('ABC234');
    expect(address.searchParams.get('issuer')).toBe("Tick'Events");
  });
});

describe('browsers and sessions', () => {
  const card = async (name: string) => {
    const title = await screen.findByRole('heading', { level: 3, name });
    return title.closest('li') ?? title;
  };

  test('shows where the person is signed in, in their time zone', async () => {
    open('/account/security');
    const own = await card('Firefox on Windows');
    expect(within(own).getByText('This browser')).toBeTruthy();
    // 09:00 in UTC is 18:00 in Tokyo.
    expect(own.querySelector('time')?.textContent).toMatch(/6:00\sPM/);
    expect(within(own).queryByRole('button', { name: /^Sign out/ })).toBeNull();
    const other = await card('Chrome on Android');
    expect(within(other).getByRole('button', { name: /^Sign out Chrome on Android/ })).toBeTruthy();
  });

  test('shows a session whose browser is not known, and a browser without a session', async () => {
    const old = { ...onPhone, id: 'session-3', browser: null, system: null, deviceId: null };
    answers['GET /api/v1/sessions'] = () => list(here, old);
    open('/account/security');
    expect(
      within(await card('Unknown browser')).getByRole('button', { name: /^Sign out/ }),
    ).toBeTruthy();
    expect(within(await card('Chrome on Android')).getByText('Signed out')).toBeTruthy();
  });

  test('ends one session, after a question', async () => {
    answers['DELETE /api/v1/sessions/session-2'] = () => {
      answers['GET /api/v1/sessions'] = () => list(here);
      return done();
    };
    open('/account/security');
    pressIn(
      await card('Chrome on Android'),
      /^Sign out Chrome on Android, signed in Dec 20, 2026, 6:00\sPM$/,
    );
    const box = await dialog('Sign out Chrome on Android?', 'alertdialog');
    expect(sent).toEqual([]);
    pressIn(box, 'Sign out');
    expect(await screen.findByText('Chrome on Android is signed out.')).toBeTruthy();
    expect(within(await card('Chrome on Android')).getByText('Signed out')).toBeTruthy();
    await focusOn(() => screen.getByRole('heading', { name: 'Your browsers' }));
  });

  test('one that has ended already is no error, but a failure is', async () => {
    answers['DELETE /api/v1/account/devices/device-2'] = () => problem(503, 'UNAVAILABLE');
    open('/account/security');
    pressIn(await card('Chrome on Android'), 'Remove Chrome on Android');
    pressIn(await dialog('Remove Chrome on Android?', 'alertdialog'), 'Remove');
    expect(await screen.findByRole('alert')).toBeTruthy();
    expect(screen.queryByText('Chrome on Android is removed.')).toBeNull();

    answers['DELETE /api/v1/account/devices/device-2'] = () => problem(404, 'NOT_FOUND');
    answers['GET /api/v1/account/devices'] = () => list(laptop);
    answers['GET /api/v1/sessions'] = () => list(here);
    pressIn(await card('Chrome on Android'), 'Remove Chrome on Android');
    pressIn(await dialog('Remove Chrome on Android?', 'alertdialog'), 'Remove');
    expect(await screen.findByText('Chrome on Android is removed.')).toBeTruthy();
    expect(screen.queryByRole('heading', { name: 'Chrome on Android' })).toBeNull();
  });

  test('ends all others, and offers it only when there are any', async () => {
    answers['DELETE /api/v1/sessions/others'] = () => {
      answers['GET /api/v1/sessions'] = () => list(here);
      return done();
    };
    open('/account/security');
    fireEvent.click(await screen.findByRole('button', { name: 'Sign out everywhere else' }));
    const box = await dialog('Sign out everywhere else?', 'alertdialog');
    expect(within(box).getByText(/^1 other session ends/)).toBeTruthy();
    pressIn(box, 'Sign out the others');
    await waitFor(() => {
      expect(screen.queryByRole('button', { name: 'Sign out everywhere else' })).toBeNull();
    });
  });

  test('gives a browser a name', async () => {
    answers['PUT /api/v1/account/devices/device-2'] = () => {
      answers['GET /api/v1/account/devices'] = () => list(laptop, { ...phone, name: 'My phone' });
      return done();
    };
    open('/account/security');
    pressIn(await card('Chrome on Android'), 'Rename Chrome on Android');
    const box = await dialog('Rename this browser');
    typeIn(box, 'Name (optional)', 'x'.repeat(61));
    pressIn(box, 'Save name');
    expect(await within(box).findByRole('link', { name: /60/ })).toBeTruthy();
    typeIn(box, 'Name (optional)', ' My phone ');
    pressIn(box, 'Save name');
    const named = await card('My phone');
    expect(within(named).getByText('Chrome on Android')).toBeTruthy();
    expect(sent).toEqual([
      { method: 'PUT', path: '/api/v1/account/devices/device-2', body: { name: 'My phone' } },
    ]);
  });

  test('says so when the lists cannot be read', async () => {
    answers['GET /api/v1/sessions'] = () => new Response('<html>');
    const { client } = open('/account/security');
    client.setDefaultOptions({ queries: { retry: false } });
    expect(await screen.findByRole('button', { name: 'Try again' })).toBeTruthy();
    expect(screen.queryByRole('heading', { level: 3 })).toBeNull();
  });

  test('shows nothing of the last person once someone else has signed in', async () => {
    const { client } = open('/account/security');
    await card('Chrome on Android');
    answers['GET /api/v1/account'] = () => Response.json({ ...ada, id: 'person-2' });
    // The answer for the new person is still on its way.
    answers['GET /api/v1/account/devices'] = () => new Promise(() => undefined);
    answers['GET /api/v1/sessions'] = () => new Promise(() => undefined);
    await client.invalidateQueries({ queryKey: ['account'] });
    await waitFor(() => {
      expect(screen.queryByText('Chrome on Android')).toBeNull();
    });
  });
});

describe('recent activity', () => {
  const event = (action: string) => ({
    action,
    occurredAt: '2026-12-20T09:00:00Z',
    browser: 'Firefox',
  });

  test('shows older entries when asked, and kinds it does not know', async () => {
    answers['GET /api/v1/account/activity'] = () =>
      Response.json({ items: [event('session.started'), event('moon.landed')], next: 'event-2' });
    answers['GET /api/v1/account/activity?before=event-2'] = () =>
      list(event('account.registered'));
    open('/account/activity');
    await heading('Recent activity');
    expect(await screen.findByText('Signed in')).toBeTruthy();
    expect(screen.getByText('Something else changed')).toBeTruthy();
    press('Show older');
    expect(await screen.findByText('Account created')).toBeTruthy();
    expect(screen.getAllByRole('listitem').length).toBeGreaterThanOrEqual(3);
    await waitFor(() => {
      expect(screen.queryByRole('button', { name: 'Show older' })).toBeNull();
    });
  });

  test('has words for everything the backend records', () => {
    const recorded = ['accounts', 'staff'].flatMap((crate) => {
      const folder = `../../backend/crates/${crate}/src`;
      return readdirSync(folder)
        .filter((file) => file.endsWith('.rs'))
        .flatMap((file) => {
          const code = readFileSync(`${folder}/${file}`, 'utf8');
          // As an argument, as part of a choice between two, or as a field of a record.
          return [
            ...code.matchAll(/note(?:_alone|_changes)?\([^;"]*"([a-z_]+\.[a-z_]+)"/g),
            ...code.matchAll(/\("([a-z_]+\.[a-z_]+)", Notice::/g),
            ...code.matchAll(/action: "(account\.[a-z_]+)"/g),
          ].map(([, action = '']) => action);
        });
    });
    expect(new Set(recorded).size).toBeGreaterThanOrEqual(21);
    for (const action of recorded) {
      expect(activityText(action), action).not.toBe('Something else changed');
    }
  });
});
