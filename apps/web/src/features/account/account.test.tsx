import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  cleanup,
  configure,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import { readFileSync } from 'node:fs';
import { createMemoryRouter, RouterProvider } from 'react-router';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';

import { routes } from '../../app/routes';
import { countries } from '../../shared/forms/countries';

interface Sent {
  method: string;
  path: string;
  body: unknown;
}

const PASSWORD = 'harbour lamp seven kites';
const ada = {
  id: 'person-1',
  email: 'ada@example.org',
  details: { firstName: 'Ada', language: 'en', timeZone: 'Asia/Tokyo' },
};

// The first visit to a page loads its code, which is slow on a busy computer.
configure({ asyncUtilTimeout: 10_000 });
vi.setConfig({ testTimeout: 20_000 });

let sent: Sent[];
let asked: number;
/** What the API answers, by method and path. Nobody is signed in unless a test says so. */
let answers: Record<string, () => Response | Promise<Response>>;

const done = (status = 204) => new Response(null, { status });
const problem = (
  status: number,
  code: string,
  extra: object = {},
  headers: Record<string, string> = {},
) => Response.json({ title: 'x', status, code, requestId: 'ref-1', ...extra }, { status, headers });

beforeEach(() => {
  sent = [];
  asked = 0;
  answers = { 'GET /api/v1/account': () => problem(401, 'NOT_SIGNED_IN') };
  vi.stubGlobal('scrollTo', vi.fn());
  vi.stubGlobal('fetch', async (path: string, options: RequestInit = {}) => {
    const method = options.method ?? 'GET';
    const body =
      typeof options.body === 'string' ? (JSON.parse(options.body) as unknown) : undefined;
    if (method === 'GET') asked += 1;
    else sent.push({ method, path, body });
    const answer = answers[`${method} ${path}`];
    if (!answer) throw new Error(`no answer for ${method} ${path}`);
    return await answer();
  });
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open(path: string) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  const client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return { router, client };
}

const heading = (name: string) => screen.findByRole('heading', { level: 1, name });
const field = (label: string | RegExp) => screen.getByLabelText<HTMLInputElement>(label);
const type = (label: string, value: string) => {
  fireEvent.change(field(label), { target: { value } });
};
const press = (name: string) => {
  fireEvent.click(within(screen.getByRole('main')).getByRole('button', { name }));
};

/** Focus moves just after a step appears. */
const focusOn = (element: () => HTMLElement) =>
  waitFor(() => {
    expect(document.activeElement).toBe(element());
  });

async function fillRegistration() {
  await heading('Create your account');
  type('First name', ' Ada ');
  type('Email address', 'ada@example.org');
  type('Password', PASSWORD);
  type('Repeat the password', PASSWORD);
}

describe('creating an account', () => {
  test('sends the details, then says where the message went', async () => {
    answers['POST /api/v1/registrations'] = () => done(202);
    answers['POST /api/v1/email-verifications'] = () => done(202);
    open('/create-account');
    await fillRegistration();
    press('Create account');

    await heading('Check your email');
    expect(screen.getByText(/We sent a message to ada@example\.org/)).toBeTruthy();
    expect(sent[0]?.body).toEqual({
      firstName: 'Ada',
      lastName: null,
      email: 'ada@example.org',
      password: PASSWORD,
    });
    // The button that was pressed is gone, so focus goes to the new step.
    await focusOn(() => screen.getByRole('main'));

    press('Send it again');
    expect(await screen.findByText(/Asked for another message/)).toBeTruthy();
    expect(sent[1]).toEqual({
      method: 'POST',
      path: '/api/v1/email-verifications',
      body: { email: 'ada@example.org' },
    });

    press('Use another address');
    await heading('Create your account');
    expect(field('First name').value).toBe(' Ada ');
    expect(field('Password').value).toBe('');
  });

  test('sends nothing while something is wrong', async () => {
    open('/create-account');
    await heading('Create your account');
    type('Password', 'short');
    type('Repeat the password', 'other');
    press('Create account');
    const summary = await screen.findByRole('group', { name: 'There is a problem' });
    expect(
      within(summary)
        .getAllByRole('link')
        .map((link) => link.textContent),
    ).toEqual([
      'Enter your first name',
      'Enter an email address, like name@example.com',
      'Use 15 characters or more',
      'The two passwords are not the same',
    ]);
    expect(sent).toEqual([]);
  });

  test('counts what is missing as the API counts', async () => {
    open('/create-account');
    await heading('Create your account');
    expect(screen.getByText(/15 more to go/)).toBeTruthy();
    // An accent typed as two characters counts once, and an emoji counts once.
    type('Password', 'e\u0301'.repeat(7) + '\u{1F600}'.repeat(7));
    expect(await screen.findByText(/1 more to go/)).toBeTruthy();
    type('Password', 'e\u0301'.repeat(7) + '\u{1F600}'.repeat(8));
    expect(await screen.findByText(/Long enough/)).toBeTruthy();
  });

  test('shows a refusal next to its field', async () => {
    answers['POST /api/v1/registrations'] = () =>
      problem(422, 'NOT_VALID', { errors: [{ field: 'password', code: 'TOO_COMMON' }] });
    open('/create-account');
    await fillRegistration();
    press('Create account');
    const refusal = await screen.findByRole('link', { name: /Many people use this password/ });
    fireEvent.click(refusal);
    expect(document.activeElement).toBe(field('Password'));
    expect(field('Password').getAttribute('aria-invalid')).toBe('true');
  });

  test('does not claim success when the API cannot be reached', async () => {
    answers['POST /api/v1/registrations'] = () => Promise.reject(new TypeError('offline'));
    open('/create-account');
    await fillRegistration();
    press('Create account');
    expect((await screen.findByRole('alert')).textContent).toContain(
      "We could not reach Tick'Events",
    );
    expect(screen.queryByText('Check your email')).toBeNull();
    expect(field('Password').value).toBe(PASSWORD);
  });

  test('a success that is not the expected one counts as a failure', async () => {
    answers['POST /api/v1/registrations'] = () => new Response('<html>', { status: 200 });
    open('/create-account');
    await fillRegistration();
    press('Create account');
    expect((await screen.findByRole('alert')).textContent).toContain('That did not work');
  });
});

describe('the password field', () => {
  test('shows and hides what was typed, and can be pasted into', async () => {
    open('/sign-in');
    await heading('Welcome back.');
    const input = field('Password');
    expect(input.type).toBe('password');
    expect(input.autocomplete).toBe('current-password');
    press('Show Password');
    expect(input.type).toBe('text');
    press('Hide Password');
    expect(input.type).toBe('password');
    // Nothing on the page stops a paste.
    expect(fireEvent.paste(input)).toBe(true);
  });
});

async function fillSignIn() {
  await heading('Welcome back.');
  type('Email address', 'ada@example.org');
  type('Password', PASSWORD);
}

describe('signing in', () => {
  test('opens the account, and the page that asked for it', async () => {
    answers['POST /api/v1/sessions'] = () => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      return done();
    };
    const { router } = open('/account');
    await fillSignIn();
    fireEvent.click(field('Keep me signed in'));
    press('Sign in');
    await heading('Your profile');
    expect(router.state.location.pathname).toBe('/account');
    expect(sent[0]?.body).toEqual({
      email: 'ada@example.org',
      password: PASSWORD,
      staySignedIn: true,
    });
  });

  test.each(['//evil.example', '/\\evil.example', 'https://evil.example', 7])(
    'leads only to pages of this app: %s',
    async (from) => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      const { router } = open('/');
      await router.navigate('/sign-in', { state: { from } });
      await heading('Your profile');
      expect(router.state.location.pathname).toBe('/account');
    },
  );

  test('one message covers every reason for a refusal', async () => {
    answers['POST /api/v1/sessions'] = () => problem(401, 'WRONG_CREDENTIALS');
    open('/sign-in');
    await fillSignIn();
    press('Sign in');
    const alert = await screen.findByRole('alert');
    expect(alert.textContent).toContain('The email address or password is wrong');
    expect(alert.textContent).toContain('confirm your address first');
    expect(
      within(alert).getByRole('link', { name: 'Send the link again' }).getAttribute('href'),
    ).toBe('/confirm-email');
  });

  test('asks for the code, and keeps the password out of the page', async () => {
    answers['POST /api/v1/sessions'] = () => problem(401, 'SECOND_STEP_NEEDED');
    open('/sign-in');
    await fillSignIn();
    press('Sign in');
    await heading('Enter your code');
    const code = field('Code');
    await focusOn(() => code);
    expect(code.autocomplete).toBe('one-time-code');
    expect(document.body.innerHTML).not.toContain(PASSWORD);

    answers['POST /api/v1/sessions'] = () => problem(422, 'WRONG_CODE');
    type('Code', '000000');
    press('Sign in');
    expect((await screen.findByRole('alert')).textContent).toContain('The code is wrong');

    answers['POST /api/v1/sessions'] = () => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      return done();
    };
    type('Code', ' 123456 ');
    press('Sign in');
    await heading('Your profile');
    expect(sent.at(-1)?.body).toEqual({
      email: 'ada@example.org',
      password: PASSWORD,
      staySignedIn: false,
      code: '123456',
    });
  });

  test('goes back to the password when it changed in between', async () => {
    answers['POST /api/v1/sessions'] = () => problem(401, 'SECOND_STEP_NEEDED');
    open('/sign-in');
    await fillSignIn();
    press('Sign in');
    await heading('Enter your code');
    answers['POST /api/v1/sessions'] = () => problem(401, 'WRONG_CREDENTIALS');
    type('Code', '123456');
    press('Sign in');
    await heading('Welcome back.');
    expect(screen.getByRole('alert').textContent).toContain('password is wrong');
  });

  test.each([
    ['30', 'Try again in 30 seconds.'],
    ['61', 'Try again in 2 minutes.'],
  ])('says how long to wait: %s', async (seconds, text) => {
    answers['POST /api/v1/sessions'] = () =>
      problem(429, 'TOO_MANY_ATTEMPTS', {}, { 'retry-after': seconds });
    open('/sign-in');
    await fillSignIn();
    press('Sign in');
    expect((await screen.findByRole('alert')).textContent).toContain(text);
  });
});

describe('links from emails', () => {
  test('confirming takes the secret out of the address, then signs in', async () => {
    answers['POST /api/v1/email-verifications/confirm'] = () => {
      answers['GET /api/v1/account'] = () => Response.json(ada);
      return done();
    };
    const { router } = open('/confirm-email#the-secret');
    await heading('Confirm your email address');
    await waitFor(() => {
      expect(router.state.location.hash).toBe('');
    });
    type('Password', PASSWORD);
    press('Confirm and sign in');
    await heading('Your profile');
    await focusOn(() => screen.getByRole('main'));
    expect(sent[0]?.body).toEqual({ token: 'the-secret', password: PASSWORD });
  });

  test('a wrong password is told apart from a link that does not work', async () => {
    answers['POST /api/v1/email-verifications/confirm'] = () => problem(401, 'WRONG_CREDENTIALS');
    open('/confirm-email#the-secret');
    await heading('Confirm your email address');
    type('Password', PASSWORD);
    press('Confirm and sign in');
    expect(await screen.findByRole('link', { name: /not the password you chose/ })).toBeTruthy();

    answers['POST /api/v1/email-verifications/confirm'] = () => problem(422, 'LINK_NOT_VALID');
    type('Password', `${PASSWORD}!`);
    press('Confirm and sign in');
    await heading('Get a new link');
    expect(screen.getByText('This link does not work')).toBeTruthy();
  });

  test('without a link, a new one can be asked for', async () => {
    answers['POST /api/v1/password-resets'] = () => done(202);
    open('/reset-password');
    await heading('Forgot your password?');
    type('Email address', ' ada@example.org ');
    press('Send link');
    await heading('Check your email');
    // Does not say whether there is an account.
    expect(screen.getByText(/^If ada@example\.org has an account/)).toBeTruthy();
    expect(sent[0]?.body).toEqual({ email: 'ada@example.org' });
  });

  test('a new password does not sign in', async () => {
    answers['POST /api/v1/password-resets/confirm'] = () => done();
    open('/reset-password#the-secret');
    await heading('Set a new password');
    type('New password', PASSWORD);
    type('Repeat the password', PASSWORD);
    press('Set new password');
    await heading('Your password is changed');
    await focusOn(() => screen.getByRole('main'));
    const main = within(screen.getByRole('main'));
    expect(main.getByRole('link', { name: 'Sign in' }).getAttribute('href')).toBe('/sign-in');
    expect(sent).toHaveLength(1);
  });

  test('a newer link replaces the one that did not work', async () => {
    answers['POST /api/v1/password-resets/confirm'] = () => problem(422, 'LINK_NOT_VALID');
    const { router } = open('/reset-password#old');
    await heading('Set a new password');
    type('New password', PASSWORD);
    type('Repeat the password', PASSWORD);
    press('Set new password');
    await heading('Forgot your password?');
    await router.navigate('/reset-password#new');
    await heading('Set a new password');
  });
});

describe('the profile', () => {
  beforeEach(() => {
    answers['GET /api/v1/account'] = () => Response.json(ada);
  });

  test('saves every field, keeping the ones it does not show', async () => {
    answers['PUT /api/v1/account'] = () => done();
    open('/account');
    await heading('Your profile');
    expect(screen.getByText('You sign in with ada@example.org.')).toBeTruthy();
    expect(screen.getByText('Nothing to save')).toBeTruthy();
    type('Last name (optional)', 'Okafor');
    fireEvent.change(field(/Country or region/), { target: { value: 'JP' } });
    press('Save changes');
    expect(await screen.findByText('All changes saved')).toBeTruthy();
    expect(sent[0]?.body).toEqual({
      firstName: 'Ada',
      lastName: 'Okafor',
      displayName: null,
      country: 'JP',
      timeZone: 'Asia/Tokyo',
      language: 'en',
    });
  });

  test('keeps the changes when saving fails', async () => {
    answers['PUT /api/v1/account'] = () => problem(503, 'UNAVAILABLE');
    open('/account');
    await heading('Your profile');
    type('First name', 'Adaeze');
    press('Save changes');
    expect(await screen.findByText('Your changes were not saved')).toBeTruthy();
    expect(field('First name').value).toBe('Adaeze');
    expect(screen.queryByText('All changes saved')).toBeNull();
  });

  test('keeps a time zone that the browser does not know', async () => {
    const details = { ...ada.details, timeZone: 'Mars/Olympus_Mons' };
    answers['GET /api/v1/account'] = () => Response.json({ ...ada, details });
    open('/account');
    await heading('Your profile');
    expect(field('Time zone').value).toBe('Mars/Olympus_Mons');
  });

  test('shows nothing of the last person once someone else has signed in', async () => {
    const { client } = open('/account');
    await heading('Your profile');
    type('First name', 'Typed by Ada');
    const ben = { id: 'person-2', email: 'ben@example.org', details: { firstName: 'Ben' } };
    answers['GET /api/v1/account'] = () => Response.json(ben);
    await client.invalidateQueries({ queryKey: ['account'] });
    await waitFor(() => {
      expect(field('First name').value).toBe('Ben');
    });
    expect(document.body.innerHTML).not.toContain('ada@example.org');
  });

  test('leads to signing in when the session is over', async () => {
    const { client, router } = open('/account');
    await heading('Your profile');
    answers['GET /api/v1/account'] = () => problem(401, 'NOT_SIGNED_IN');
    await client.invalidateQueries({ queryKey: ['account'] });
    await heading('Welcome back.');
    expect(router.state.location.state).toEqual({ from: '/account' });
    // At first, when the session had ended, and for the sign-in page: no more.
    expect(asked).toBeLessThanOrEqual(3);
  });

  test('does not say signed out when the API did not answer', async () => {
    answers['DELETE /api/v1/sessions/current'] = () => Promise.reject(new TypeError('offline'));
    open('/account');
    await heading('Your profile');
    press('Sign out');
    expect((await screen.findByRole('alert')).textContent).toContain('You are still signed in');
  });

  test('explains when the API cannot be reached, and tries again', async () => {
    answers['GET /api/v1/account'] = () => problem(400, 'MALFORMED');
    open('/account');
    await heading('Something went wrong');
    answers['GET /api/v1/account'] = () => Response.json(ada);
    press('Try again');
    await heading('Your profile');
  });
});

test('the countries are the ones the API accepts', () => {
  const rust = readFileSync('../../backend/crates/accounts/src/profile.rs', 'utf8');
  const accepted = /const COUNTRIES: &str = "([^"]*)"/.exec(rust)?.[1]?.match(/[A-Z]{2}/g) ?? [];
  const offered = countries('en').map(({ code }) => code);
  expect(accepted.length).toBeGreaterThan(200);
  expect(offered.sort()).toEqual(accepted.sort());
  expect(countries('en').find(({ code }) => code === 'JP')?.name).toBe('Japan');
});
