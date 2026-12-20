import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useMemo, type ReactNode } from 'react';
import { Link, Outlet, useNavigate, useParams } from 'react-router';

import { Layout } from '../../app/layout';
import { ApiError } from '../../shared/api/client';
import { tw } from '../../shared/i18n/workspace';
import { AppShell } from '../../shared/layout/app-shell';
import type { NavGroup } from '../../shared/layout/nav';
import { Page } from '../../shared/page';
import { Button } from '../../shared/ui/button';
import {
  ArrowLeftRight,
  CircleUser,
  LayoutDashboard,
  Mail,
  UserCog,
  Users,
} from '../../shared/ui/icons';
import { ButtonLink } from '../../shared/ui/link';
import { ActionMenu } from '../../shared/ui/menu';
import { SignedIn } from '../account/account-area';
import { useIdentityCheck } from '../account/security/identity-check';
import { Waiting } from '../account/security/waiting';
import { Problem, useAttempt } from '../account/problem';
import { workspaceQuery, workspacesQuery, type Place, type Workspace } from './queries';
import { WorkspaceContext } from './use-workspace';

/**
 * The frame around one workspace. The address names it, so each tab has its own, and
 * the API decides at every request whether this person may be there.
 */
export function WorkspaceArea(): ReactNode {
  const { workspaceId = '' } = useParams();
  return (
    <SignedIn frame={(content) => <Layout>{content}</Layout>}>
      {({ id }) => (
        // Another workspace starts afresh: no open form or answer moves along.
        <OpenWorkspace key={workspaceId} person={id} workspace={workspaceId} />
      )}
    </SignedIn>
  );
}

function OpenWorkspace({ person, workspace }: Place): ReactNode {
  const place = useMemo(() => ({ person, workspace }), [person, workspace]);
  const { data, error, refetch } = useQuery(workspaceQuery(place));
  // Someone who was let out must not go on reading what is still in memory.
  if (error instanceof ApiError && [403, 404].includes(error.status ?? 0)) {
    return (
      <Layout>
        <NotOpen code={error.code} place={place} />
      </Layout>
    );
  }
  if (!data) {
    return (
      <Layout>
        <Page title={tw('workspace.opening')}>
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        </Page>
      </Layout>
    );
  }
  return <Frame place={place} workspace={data} />;
}

function Frame({ place, workspace }: { place: Place; workspace: Workspace }): ReactNode {
  const here = useMemo(
    () => ({
      place,
      workspace,
      may: (permission: string) => workspace.permissions.includes(permission),
    }),
    [place, workspace],
  );
  const base = `/workspaces/${workspace.id}`;
  const overview = {
    id: 'M01',
    to: base,
    label: tw('workspace.menu.overview'),
    icon: LayoutDashboard,
    end: true,
  };
  const access = [
    {
      id: 'M17.users',
      to: `${base}/people`,
      label: tw('workspace.menu.people'),
      icon: Users,
      permission: 'tenant.members.read',
    },
    {
      id: 'M17.invitations',
      to: `${base}/invitations`,
      label: tw('workspace.menu.invitations'),
      icon: Mail,
      permission: 'tenant.members.read',
    },
    {
      id: 'M17.roles',
      to: `${base}/roles`,
      label: tw('workspace.menu.roles'),
      icon: UserCog,
      permission: 'tenant.roles.read',
    },
  ].filter(({ permission }) => here.may(permission));
  const groups: NavGroup[] = [
    { id: 'overview', label: tw('workspace.menu.overview'), items: [overview] },
    ...(access.length > 0
      ? [{ id: 'administration', label: tw('workspace.menu.access'), items: access }]
      : []),
  ];
  return (
    <WorkspaceContext value={here}>
      <AppShell
        variant="workspace"
        title={workspace.name}
        groups={groups}
        primary={[overview, ...access]}
        tools={
          <>
            <Switcher place={place} />
            <Link
              to="/account"
              className="button icon-button"
              data-variant="quiet"
              aria-label={tw('workspace.account')}
            >
              <CircleUser className="button-icon" />
            </Link>
          </>
        }
      >
        <Outlet />
      </AppShell>
    </WorkspaceContext>
  );
}

const ALL = 'all';

function Switcher({ place }: { place: Place }): ReactNode {
  const navigate = useNavigate();
  const { data } = useQuery(workspacesQuery(place.person));
  const others = (data?.items ?? []).filter(
    ({ id, status }) => id !== place.workspace && status !== 'suspended',
  );
  return (
    <ActionMenu
      label={tw('workspace.switch')}
      icon={ArrowLeftRight}
      hideLabel
      actions={[
        ...others.map(({ id, name }) => ({ id, label: name })),
        { id: ALL, label: tw('workspace.switchAll') },
      ]}
      onAction={(id) => {
        void navigate(id === ALL ? '/workspaces' : `/workspaces/${id}`);
      }}
    />
  );
}

/** Why the workspace did not open, and what would open it. */
function NotOpen({ code, place }: { code: string; place: Place }): ReactNode {
  if (code === 'NOT_CONFIRMED') return <ShowIdentity place={place} />;
  if (code === 'SECOND_STEP_REQUIRED') {
    return (
      <Page title={tw('workspace.secondStep.title')}>
        <p>{tw('workspace.secondStep.lead')}</p>
        <p>
          <ButtonLink to="/account/security/two-step">{tw('workspace.secondStep.open')}</ButtonLink>
        </p>
      </Page>
    );
  }
  return (
    <Page title={tw('workspace.closed.title')}>
      <p>{tw('workspace.closed.lead')}</p>
      <p>
        <ButtonLink to="/workspaces">{tw('workspace.closed.back')}</ButtonLink>
      </p>
    </Page>
  );
}

/** For a member who was signed out of this workspace only. */
function ShowIdentity({ place }: { place: Place }): ReactNode {
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  return (
    <Page title={tw('workspace.confirm.title')}>
      <p>{tw('workspace.confirm.lead')}</p>
      {error !== undefined && <Problem error={error} />}
      <Button
        onClick={() => {
          void attempt(async () => {
            await confirmed(() => client.query({ ...workspaceQuery(place), staleTime: 0 }));
          });
        }}
      >
        {tw('workspace.confirm.open')}
      </Button>
      {dialog}
    </Page>
  );
}
