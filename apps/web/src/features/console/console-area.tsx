import { useQuery } from '@tanstack/react-query';
import { useMemo, type ReactNode } from 'react';
import { Link, Outlet } from 'react-router';

import { Layout } from '../../app/layout';
import { ApiError } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { AppShell } from '../../shared/layout/app-shell';
import type { NavGroup } from '../../shared/layout/nav';
import { NotFoundPage } from '../../shared/not-found-page';
import { Page } from '../../shared/page';
import {
  BadgePercent,
  Building2,
  CircleUser,
  ClipboardList,
  Coins,
  Flag,
  Globe,
  Languages,
  LayoutDashboard,
  LifeBuoy,
  Plug,
  Receipt,
  Scale,
  CreditCard,
  ScrollText,
  Settings,
  Shield,
  UserCog,
  Users,
} from '../../shared/ui/icons';
import { SignedIn } from '../account/account-area';
import { Waiting } from '../account/security/waiting';
import { staffAccessQuery, type StaffAccess } from './queries';
import { ConsoleContext } from './use-console';

export const consoleBase = '/console';

/**
 * Everything the console offers, in the groups of P005 §4 (D-152). An item appears only
 * once its module is built and only to someone whose roles allow it. Ids are the console
 * function ids of the module register and never change with wording or grouping.
 */
function menu(): NavGroup[] {
  return [
    {
      id: 'overview',
      label: tc('console.menu.overview'),
      items: [
        {
          id: 'X05.home',
          to: consoleBase,
          label: tc('console.menu.home'),
          icon: LayoutDashboard,
          end: true,
        },
      ],
    },
    {
      id: 'business',
      label: tc('console.menu.business'),
      items: [
        {
          id: 'X05.tenants',
          to: `${consoleBase}/tenants`,
          label: tc('console.menu.tenants'),
          icon: Building2,
          permission: 'platform.tenants.read',
        },
        {
          id: 'X05.people',
          to: `${consoleBase}/people`,
          label: tc('console.menu.people'),
          icon: UserCog,
          permission: 'platform.users.read',
        },
      ],
    },
    {
      id: 'commercial',
      label: tc('console.menu.commercial'),
      items: [
        {
          id: 'X05.plans',
          to: `${consoleBase}/plans`,
          label: tc('console.menu.plans'),
          icon: Receipt,
          permission: 'platform.plans.read',
        },
        {
          id: 'X05.subscriptions',
          to: `${consoleBase}/subscriptions`,
          label: tc('console.menu.subscriptions'),
          icon: CreditCard,
          permission: 'platform.subscriptions.manage',
        },
        {
          id: 'X05.discounts',
          to: `${consoleBase}/discounts`,
          label: tc('console.menu.discounts'),
          icon: BadgePercent,
          // Both roles that may read discounts hold both rights (D-324).
          permission: 'platform.discounts.request',
        },
      ],
    },
    {
      id: 'configuration',
      label: tc('console.menu.configuration'),
      items: [
        {
          id: 'X05.markets',
          to: `${consoleBase}/markets`,
          label: tc('console.menu.markets'),
          icon: Globe,
          permission: 'platform.markets.manage',
        },
        {
          id: 'X05.currencies',
          to: `${consoleBase}/currencies`,
          label: tc('console.menu.currencies'),
          icon: Coins,
          permission: 'platform.markets.manage',
        },
        {
          id: 'X05.languages',
          to: `${consoleBase}/languages`,
          label: tc('console.menu.languages'),
          icon: Languages,
          permission: 'platform.markets.manage',
        },
        {
          id: 'X05.integrations',
          to: `${consoleBase}/integrations`,
          label: tc('console.menu.integrations'),
          icon: Plug,
          permission: 'platform.integrations.configure',
        },
        {
          id: 'X05.features',
          to: `${consoleBase}/features`,
          label: tc('console.menu.features'),
          icon: Flag,
          permission: 'platform.features.manage',
        },
      ],
    },
    {
      id: 'operations',
      label: tc('console.menu.operations'),
      items: [
        {
          id: 'X05.support',
          to: `${consoleBase}/support`,
          label: tc('console.menu.support'),
          icon: LifeBuoy,
          permission: 'platform.support.manage',
        },
      ],
    },
    {
      id: 'governance',
      label: tc('console.menu.governance'),
      items: [
        {
          id: 'X05.audit',
          to: `${consoleBase}/audit`,
          label: tc('console.menu.audit'),
          icon: ScrollText,
          permission: 'platform.audit.read',
        },
        {
          id: 'X05.staff',
          to: `${consoleBase}/staff`,
          label: tc('console.menu.staff'),
          icon: Users,
          permission: 'platform.staff.read',
        },
        {
          id: 'X05.approvals',
          to: `${consoleBase}/approvals`,
          label: tc('console.menu.approvals'),
          icon: ClipboardList,
          permission: 'platform.approvals.review',
        },
      ],
    },
    {
      id: 'platform',
      label: tc('console.menu.platform'),
      items: [
        {
          id: 'X05.configuration',
          to: `${consoleBase}/settings`,
          label: tc('console.menu.settings'),
          icon: Settings,
          permission: 'platform.settings.manage',
        },
        {
          id: 'X05.verification',
          to: `${consoleBase}/verification`,
          label: tc('console.menu.verification'),
          icon: Shield,
          permission: 'platform.verification.review',
        },
        {
          id: 'X05.legal',
          to: `${consoleBase}/legal`,
          label: tc('console.menu.legal'),
          icon: Scale,
          permission: 'platform.legal.manage',
        },
      ],
    },
  ];
}

/** The menu for these permissions. Groups with nothing to offer are left out. */
export function consoleMenu(permissions: readonly string[]): NavGroup[] {
  return menu()
    .map((group) => ({
      ...group,
      items: group.items.filter(
        ({ permission }) => permission === undefined || permissions.includes(permission),
      ),
    }))
    .filter(({ items }) => items.length > 0);
}

/**
 * Where the people who run Tick'Events work. Anyone else is shown the page of an
 * address that does not exist, as the API answers them. The menu only mirrors what the
 * API allows; the API checks every request again.
 */
export function ConsoleArea(): ReactNode {
  return (
    <SignedIn frame={(content) => <Layout>{content}</Layout>}>
      {({ id }) => <OpenConsole key={id} person={id} />}
    </SignedIn>
  );
}

function OpenConsole({ person }: { person: string }): ReactNode {
  const { data, error, refetch } = useQuery(staffAccessQuery(person));
  // Also for someone whose last role ended while the console was open.
  if (error instanceof ApiError && error.status === 404) {
    return (
      <Layout>
        <NotFoundPage />
      </Layout>
    );
  }
  if (!data) {
    return (
      <Layout>
        <Page title={tc('console.opening')}>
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
  return <Frame person={person} access={data} />;
}

function Frame({ person, access }: { person: string; access: StaffAccess }): ReactNode {
  const open = useMemo(() => {
    const groups = consoleMenu(access.permissions);
    return {
      person,
      access,
      groups,
      may: (permission: string) => access.permissions.includes(permission),
    };
  }, [person, access]);
  return (
    <ConsoleContext value={open}>
      <AppShell
        variant="console"
        title={tc('console.name')}
        groups={open.groups}
        tools={
          <Link
            to="/account"
            className="button icon-button"
            data-variant="quiet"
            aria-label={tc('console.account')}
          >
            <CircleUser className="button-icon" />
          </Link>
        }
      >
        <Outlet />
      </AppShell>
    </ConsoleContext>
  );
}
