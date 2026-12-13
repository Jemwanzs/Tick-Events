import type { ReactNode } from 'react';
import { useParams } from 'react-router';

import { Layout } from '../../app/layout';
import { AppShell } from '../../shared/layout/app-shell';
import type { NavGroup, NavItem } from '../../shared/layout/nav';
import { t } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import { Page } from '../../shared/page';
import {
  Activity,
  Building2,
  CalendarDays,
  ChartColumn,
  CircleHelp,
  ClipboardList,
  CreditCard,
  Handshake,
  LayoutDashboard,
  Mail,
  Megaphone,
  NotebookPen,
  Palette,
  Plug,
  Receipt,
  ScanLine,
  ScrollText,
  Settings,
  Shield,
  Store,
  Ticket,
  UserCog,
  Users,
  Wallet,
} from '../../shared/ui/icons';

/**
 * Developer previews of the three layouts with sample menus. The menus follow
 * the proposed groups in ORGANIZER_WORKSPACE and PLATFORM_OWNER_CONSOLE; none
 * of the modules exists yet, so every page here is a labelled sample.
 */

function item(base: string, slug: string, label: string, icon: NavItem['icon']): NavItem {
  return { to: slug === '' ? base : `${base}/${slug}`, label, icon, end: slug === '' };
}

const workspaceBase = '/preview/workspace';
const w = (slug: string, label: string, icon: NavItem['icon']) =>
  item(workspaceBase, slug, label, icon);
const workspaceGroups: NavGroup[] = [
  {
    label: td('previews.group.overview'),
    items: [w('', td('previews.nav.dashboard'), LayoutDashboard)],
  },
  {
    label: td('previews.group.events'),
    items: [
      w('events', td('previews.nav.eventBook'), CalendarDays),
      w('studio', td('previews.nav.eventStudio'), NotebookPen),
      w('design', td('previews.nav.designStudio'), Palette),
      w('operations', td('previews.nav.eventOperations'), ClipboardList),
    ],
  },
  {
    label: td('previews.group.sales'),
    items: [
      w('tickets', td('previews.nav.ticketBook'), Ticket),
      w('orders', td('previews.nav.orders'), Receipt),
      w('attendees', td('previews.nav.attendeeBook'), Users),
    ],
  },
  {
    label: td('previews.group.admission'),
    items: [w('scan', td('previews.nav.accessControl'), ScanLine)],
  },
  {
    label: td('previews.group.money'),
    items: [
      w('payments', td('previews.nav.payments'), CreditCard),
      w('finance', td('previews.nav.finance'), Wallet),
    ],
  },
  {
    label: td('previews.group.growth'),
    items: [
      w('marketing', td('previews.nav.marketing'), Megaphone),
      w('communications', td('previews.nav.communications'), Mail),
      w('partners', td('previews.nav.partnersSponsors'), Handshake),
    ],
  },
  {
    label: td('previews.group.insight'),
    items: [w('reports', td('previews.nav.reportsAnalytics'), ChartColumn)],
  },
  {
    label: td('previews.group.administration'),
    items: [
      w('integrations', td('previews.nav.integrations'), Plug),
      w('users', td('previews.nav.usersAccess'), UserCog),
      w('settings', td('previews.nav.settings'), Settings),
      w('billing', td('previews.nav.subscriptionBilling'), Store),
    ],
  },
  {
    label: td('previews.group.support'),
    items: [w('help', td('previews.nav.helpCentre'), CircleHelp)],
  },
];
// The proposed phone bar (RESPONSIVE_DESIGN): Dashboard, Events, Scan, Tickets, More.
const workspacePrimary: NavItem[] = [
  w('', td('previews.nav.dashboard'), LayoutDashboard),
  w('events', td('previews.nav.events'), CalendarDays),
  w('scan', td('previews.nav.scan'), ScanLine),
  w('tickets', td('previews.nav.tickets'), Ticket),
];

const consoleBase = '/preview/console';
const c = (slug: string, label: string, icon: NavItem['icon']) =>
  item(consoleBase, slug, label, icon);
const consoleGroups: NavGroup[] = [
  {
    label: td('previews.group.platform'),
    items: [
      c('', td('previews.nav.tenants'), Building2),
      c('staff', td('previews.nav.staff'), Shield),
      c('configuration', td('previews.nav.configuration'), Settings),
    ],
  },
  {
    label: td('previews.group.oversight'),
    items: [
      c('audit', td('previews.nav.audit'), ScrollText),
      c('operations', td('previews.nav.operations'), Activity),
      c('reports', td('previews.nav.reports'), ChartColumn),
    ],
  },
];

const publicBase = '/preview/public';
const publicLinks: NavItem[] = [
  item(publicBase, '', td('previews.nav.home'), LayoutDashboard),
  item(publicBase, 'discover', td('previews.nav.discoverEvents'), CalendarDays),
  item(publicBase, 'organizers', td('previews.nav.forOrganizers'), Users),
  item(publicBase, 'help', td('previews.nav.help'), CircleHelp),
];

function labelFor(groups: readonly NavGroup[] | readonly NavItem[], path: string): string {
  const items = groups.flatMap((entry) => ('items' in entry ? entry.items : [entry]));
  return items.find((entry) => entry.to === path)?.label ?? td('previews.unknown');
}

function SampleContent({ title }: { title: string }): ReactNode {
  return (
    <div className="stack">
      <h1>{title}</h1>
      <p className="measure text-text-muted">{td('previews.notice')}</p>
    </div>
  );
}

function pathOf(base: string, section: string | undefined) {
  return section ? `${base}/${section}` : base;
}

export function WorkspacePreview(): ReactNode {
  const { section } = useParams();
  return (
    <AppShell
      variant="workspace"
      title={td('previews.workspaceName')}
      groups={workspaceGroups}
      primary={workspacePrimary}
    >
      <title>
        {t('page.title', { page: td('previews.workspaceTitle'), product: t('product') })}
      </title>
      <SampleContent title={labelFor(workspaceGroups, pathOf(workspaceBase, section))} />
    </AppShell>
  );
}

export function ConsolePreview(): ReactNode {
  const { section } = useParams();
  return (
    <AppShell variant="console" title={td('previews.consoleName')} groups={consoleGroups}>
      <title>{t('page.title', { page: td('previews.consoleTitle'), product: t('product') })}</title>
      <SampleContent title={labelFor(consoleGroups, pathOf(consoleBase, section))} />
    </AppShell>
  );
}

export function PublicPreview(): ReactNode {
  const { section } = useParams();
  return (
    <Layout links={publicLinks}>
      <Page title={labelFor(publicLinks, pathOf(publicBase, section))}>
        <p className="measure text-text-muted">{td('previews.notice')}</p>
      </Page>
    </Layout>
  );
}
