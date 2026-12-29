import { readFileSync } from 'node:fs';

import { fireEvent, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { knownText } from '../../shared/i18n/console';
import { knownText as workspaceText } from '../../shared/i18n/workspace';
import { ada, answers, asked, done, heading, open, press, problem, sent } from '../account/testing';
import { consoleMenu } from './console-area';
import type { FeatureEntry, FeatureProfile } from './queries';

const MANAGE = 'platform.features.manage';

function staff(permissions: string[]) {
  answers['GET /api/v1/account'] = () => Response.json({ ...ada, staff: true });
  answers['GET /api/v1/staff/access'] = () =>
    Response.json({ roles: ['operations_administrator'], permissions });
}

function feature(extra: Partial<FeatureEntry> = {}, rules: FeatureProfile['rules'] = []) {
  const entry: FeatureEntry = {
    id: 'f1',
    key: 'checkout.walk_in',
    description: 'Selling tickets at a desk on the day',
    enabled: false,
    status: 'active',
    version: 2,
    rules: rules.length,
    read: false,
    updatedAt: '2026-12-29T09:00:00Z',
    ...extra,
  };
  answers['GET /api/v1/staff/features'] = () => Response.json({ items: [entry] });
  answers['GET /api/v1/staff/features/f1'] = () => Response.json({ feature: entry, rules });
  answers['GET /api/v1/staff/features/f1/history'] = () =>
    Response.json({ items: [], more: false });
  return entry;
}

const planRule = {
  id: 'r2',
  target: 'plan',
  planReference: 'growth',
  enabled: true,
  effectiveFrom: '2026-12-29T09:00:00Z',
  createdAt: '2026-12-29T09:00:00Z',
};

const workspaceRule = {
  id: 'r1',
  target: 'workspace',
  tenantId: 't1',
  tenantName: 'Harbour Events',
  tenantState: 'active',
  enabled: false,
  effectiveFrom: '2026-12-29T09:00:00Z',
  createdAt: '2026-12-29T09:00:00Z',
};

function dialog() {
  return screen.findByRole('dialog');
}

describe('feature flags', () => {
  it('appear only to staff who may manage them', () => {
    const ids = (permissions: string[]) =>
      consoleMenu(permissions).flatMap(({ items }) => items.map(({ id }) => id));
    expect(ids([MANAGE])).toEqual(['X05.home', 'X05.features']);
    expect(ids(['platform.plans.read'])).not.toContain('X05.features');
  });

  it('lists flags, says what a flag can do, and shows status and setting in words', async () => {
    staff([MANAGE]);
    feature({ status: 'stopped' });
    open('/console/features');
    await heading('Feature flags');
    expect(screen.getByText("No part of Tick'Events reads a flag yet")).toBeTruthy();
    const link = await screen.findByRole('link', { name: 'checkout.walk_in' });
    expect(link.getAttribute('href')).toBe('/console/features/f1');
    expect(screen.getByText('Stopped')).toBeTruthy();
    expect(screen.getByText('Off')).toBeTruthy();
    expect(screen.getByText('Nothing yet')).toBeTruthy();
  });

  it('refuses the pages to anyone else', async () => {
    staff(['platform.tenants.read']);
    open('/console/features/f1');
    await heading('Feature flags');
    expect(await screen.findByText('Your roles do not include this')).toBeTruthy();
    expect(asked.some((path) => path.startsWith('/api/v1/staff/features'))).toBe(false);
  });

  it('adds a flag with a key, description and reason, and opens it', async () => {
    staff([MANAGE]);
    feature();
    answers['POST /api/v1/staff/features'] = () => Response.json({ id: 'f1' }, { status: 201 });
    open('/console/features');
    await screen.findByRole('link', { name: 'checkout.walk_in' });
    press('Add a flag');
    const form = await dialog();
    fireEvent.click(within(form).getByRole('button', { name: 'Add a flag' }));
    expect(await within(form).findByText('Give the flag a key.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Key'), {
      target: { value: 'Checkout.Walk_In' },
    });
    fireEvent.change(within(form).getByLabelText('Description'), {
      target: { value: 'Selling tickets at a desk on the day' },
    });
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Phase 11' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a flag' }));
    await heading('Flag checkout.walk_in');
    expect(sent.find(({ path }) => path === '/api/v1/staff/features')).toEqual({
      method: 'POST',
      path: '/api/v1/staff/features',
      body: {
        key: 'checkout.walk_in',
        description: 'Selling tickets at a desk on the day',
        reason: 'Phase 11',
      },
    });
  });

  it('says why the API refused a key', async () => {
    staff([MANAGE]);
    feature();
    answers['POST /api/v1/staff/features'] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'key', code: 'ALREADY_EXISTS' }] });
    open('/console/features');
    await screen.findByRole('link', { name: 'checkout.walk_in' });
    press('Add a flag');
    const form = await dialog();
    fireEvent.change(within(form).getByLabelText('Key'), { target: { value: 'checkout.walk_in' } });
    fireEvent.change(within(form).getByLabelText('Description'), { target: { value: 'Desk' } });
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Again' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a flag' }));
    expect(await within(form).findByText('A flag has this key already.')).toBeTruthy();
  });

  it('shows the rules in the order they decide, and switches the general setting', async () => {
    staff([MANAGE]);
    feature({ rules: 2 }, [workspaceRule, planRule]);
    answers['PUT /api/v1/staff/features/f1'] = () => done();
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    expect(screen.getByText(/The first that applies decides/)).toBeTruthy();
    const rules = screen.getByRole('region', { name: 'Rules, in the order they decide' });
    const names = within(rules)
      .getAllByRole('rowheader')
      .map((cell) => cell.textContent);
    expect(names).toEqual(['Harbour Events', 'growth']);
    press('Switch on for everyone else');
    const form = await dialog();
    expect(within(form).getByText(/keep the rule's setting/)).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Pilot over' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Switch on for everyone else' }));
    expect(await screen.findByText('Flag checkout.walk_in changed.')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'PUT',
      path: '/api/v1/staff/features/f1',
      body: { version: 2, enabled: true, reason: 'Pilot over' },
    });
  });

  it('stops a flag for everyone and resumes a stopped one', async () => {
    staff([MANAGE]);
    feature();
    answers['PUT /api/v1/staff/features/f1'] = () => done();
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    press('Stop for everyone');
    const form = await dialog();
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Incident' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Stop for everyone' }));
    expect(await screen.findByText('Flag checkout.walk_in changed.')).toBeTruthy();
    expect(sent.at(-1)?.body).toEqual({ version: 2, status: 'stopped', reason: 'Incident' });
  });

  it('adds a rule for a plan from a later day', async () => {
    staff([MANAGE]);
    feature();
    answers['GET /api/v1/staff/tenants?sort=name&page=1'] = () =>
      Response.json({ items: [], total: 0, size: 25 });
    answers['POST /api/v1/staff/features/f1/rules'] = () =>
      Response.json({ id: 'r9' }, { status: 201 });
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    press('Add a rule');
    const form = await dialog();
    fireEvent.click(within(form).getByLabelText('Plan'));
    fireEvent.change(within(form).getByLabelText('Plan reference'), {
      target: { value: 'Growth' },
    });
    fireEvent.click(within(form).getByLabelText('On'));
    fireEvent.click(within(form).getByLabelText('The start of a later day'));
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Pilot' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a rule' }));
    expect(await within(form).findByText('Choose a day.')).toBeTruthy();
    fireEvent.change(within(form).getByLabelText('Day'), { target: { value: '2099-01-02' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a rule' }));
    expect(await screen.findByText('Rule added to checkout.walk_in.')).toBeTruthy();
    const body = sent.at(-1)?.body as Record<string, unknown>;
    expect(body).toMatchObject({
      target: 'plan',
      tenantId: null,
      planReference: 'growth',
      country: null,
      enabled: true,
      reason: 'Pilot',
    });
    expect(typeof body.effectiveFrom).toBe('string');
  });

  it('chooses a workspace for a rule from the register, leaving closed ones out', async () => {
    staff([MANAGE]);
    feature();
    answers['GET /api/v1/staff/tenants?sort=name&page=1'] = () =>
      Response.json({
        items: [
          {
            id: 't1',
            name: 'Harbour Events',
            state: 'active',
            members: 2,
            createdAt: '2026-12-01T00:00:00Z',
          },
          {
            id: 't2',
            name: 'Shut Events',
            state: 'closed',
            members: 0,
            createdAt: '2026-12-01T00:00:00Z',
          },
        ],
        total: 2,
        size: 25,
      });
    answers['POST /api/v1/staff/features/f1/rules'] = () =>
      problem(422, 'INVALID', { errors: [{ field: 'target', code: 'EXISTS' }] });
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    press('Add a rule');
    const form = await dialog();
    const choice = await within(form).findByRole('option', { name: 'Harbour Events' });
    expect(within(form).queryByRole('option', { name: 'Shut Events' })).toBeNull();
    fireEvent.change(within(form).getByLabelText('Which workspace'), {
      target: { value: choice.getAttribute('value') },
    });
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Asked' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Add a rule' }));
    expect(
      await within(form).findByText(
        'There is a rule for this already. Remove it first to change it.',
      ),
    ).toBeTruthy();
    expect(sent.at(-1)?.body).toMatchObject({
      target: 'workspace',
      tenantId: 't1',
      enabled: false,
      effectiveFrom: null,
    });
  });

  it('removes a rule with a reason', async () => {
    staff([MANAGE]);
    feature({ rules: 1 }, [planRule]);
    answers['POST /api/v1/staff/features/f1/rules/r2/remove'] = () => done();
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    press('Remove');
    const form = await dialog();
    fireEvent.change(within(form).getByLabelText('Reason'), { target: { value: 'Done' } });
    fireEvent.click(within(form).getByRole('button', { name: 'Remove' }));
    expect(await screen.findByText('Rule removed from checkout.walk_in.')).toBeTruthy();
    expect(sent.at(-1)).toEqual({
      method: 'POST',
      path: '/api/v1/staff/features/f1/rules/r2/remove',
      body: { reason: 'Done' },
    });
  });

  it('offers no change on a retired flag', async () => {
    staff([MANAGE]);
    feature({ status: 'retired' }, [planRule]);
    open('/console/features/f1');
    await heading('Flag checkout.walk_in');
    expect(screen.getByText(/Off for good/)).toBeTruthy();
    for (const name of ['Add a rule', 'Remove', 'Retire', 'Stop for everyone']) {
      expect(screen.queryByRole('button', { name })).toBeNull();
    }
  });

  it('has words for every feature change the backend records', () => {
    const code = readFileSync('../../backend/crates/staff/src/feature.rs', 'utf8');
    const migration = readFileSync('../../backend/migrations/0025_feature_flags.sql', 'utf8');
    const actions = new Set([
      ...[...code.matchAll(/"(feature\.[a-z_]+)"/g)].map(([, action = '']) => action),
      ...[...migration.matchAll(/'(feature\.[a-z_]+)'/g)].map(([, action = '']) => action),
    ]);
    // feature.off is the reason a flag gives, not an action.
    actions.delete('feature.off');
    expect(actions.size).toBe(9);
    for (const action of actions) {
      const values = { by: 'Ada', target: 'checkout.walk_in' };
      expect(knownText(`console.audit.action.${action}`, values), action).toBeDefined();
      if (action.startsWith('feature.workspace_rule')) {
        expect(workspaceText(`workspace.history.action.${action}`, values), action).toBeDefined();
      }
    }
  });
});
