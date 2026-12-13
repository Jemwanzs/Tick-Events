import type { ReactNode } from 'react';
import { useParams } from 'react-router';

import { Layout } from '../../app/layout';
import { AppShell } from '../../shared/layout/app-shell';
import type { NavGroup, NavItem } from '../../shared/layout/nav';
import { messages } from '../../shared/messages';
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

const text = messages.previews;

function item(base: string, slug: string, label: string, icon: NavItem['icon']): NavItem {
  return { to: slug === '' ? base : `${base}/${slug}`, label, icon, end: slug === '' };
}

const workspaceBase = '/preview/workspace';
const w = (slug: string, label: string, icon: NavItem['icon']) =>
  item(workspaceBase, slug, label, icon);
const workspaceGroups: NavGroup[] = [
  { label: 'Overview', items: [w('', 'Dashboard', LayoutDashboard)] },
  {
    label: 'Events',
    items: [
      w('events', 'Event Book', CalendarDays),
      w('studio', 'Event Studio', NotebookPen),
      w('design', 'Design Studio', Palette),
      w('operations', 'Event Operations', ClipboardList),
    ],
  },
  {
    label: 'Sales',
    items: [
      w('tickets', 'Ticket Book', Ticket),
      w('orders', 'Orders', Receipt),
      w('attendees', 'Attendee Book', Users),
    ],
  },
  { label: 'Admission', items: [w('scan', 'Access Control', ScanLine)] },
  {
    label: 'Money',
    items: [w('payments', 'Payments', CreditCard), w('finance', 'Finance', Wallet)],
  },
  {
    label: 'Growth',
    items: [
      w('marketing', 'Marketing', Megaphone),
      w('communications', 'Communications', Mail),
      w('partners', 'Partners & Sponsors', Handshake),
    ],
  },
  { label: 'Insight', items: [w('reports', 'Reports & Analytics', ChartColumn)] },
  {
    label: 'Administration',
    items: [
      w('integrations', 'Integrations', Plug),
      w('users', 'Users & Access', UserCog),
      w('settings', 'Settings', Settings),
      w('billing', 'Subscription & Billing', Store),
    ],
  },
  { label: 'Support', items: [w('help', 'Help Centre', CircleHelp)] },
];
// The proposed phone bar (RESPONSIVE_DESIGN): Dashboard, Events, Scan, Tickets, More.
const workspacePrimary: NavItem[] = [
  w('', 'Dashboard', LayoutDashboard),
  w('events', 'Events', CalendarDays),
  w('scan', 'Scan', ScanLine),
  w('tickets', 'Tickets', Ticket),
];

const consoleBase = '/preview/console';
const c = (slug: string, label: string, icon: NavItem['icon']) =>
  item(consoleBase, slug, label, icon);
const consoleGroups: NavGroup[] = [
  {
    label: 'Platform',
    items: [
      c('', 'Tenants', Building2),
      c('staff', 'Staff', Shield),
      c('configuration', 'Configuration', Settings),
    ],
  },
  {
    label: 'Oversight',
    items: [
      c('audit', 'Audit', ScrollText),
      c('operations', 'Operations', Activity),
      c('reports', 'Reports', ChartColumn),
    ],
  },
];

const publicBase = '/preview/public';
const publicLinks: NavItem[] = [
  item(publicBase, '', 'Home', LayoutDashboard),
  item(publicBase, 'discover', 'Discover events', CalendarDays),
  item(publicBase, 'organizers', 'For organizers', Users),
  item(publicBase, 'help', 'Help', CircleHelp),
];

function labelFor(groups: readonly NavGroup[] | readonly NavItem[], path: string): string {
  const items = groups.flatMap((entry) => ('items' in entry ? entry.items : [entry]));
  return items.find((entry) => entry.to === path)?.label ?? text.unknown;
}

function SampleContent({ title }: { title: string }): ReactNode {
  return (
    <div className="stack">
      <h1>{title}</h1>
      <p className="measure text-text-muted">{text.notice}</p>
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
      title={text.workspaceName}
      groups={workspaceGroups}
      primary={workspacePrimary}
    >
      <title>{`${text.workspaceTitle} | ${messages.product}`}</title>
      <SampleContent title={labelFor(workspaceGroups, pathOf(workspaceBase, section))} />
    </AppShell>
  );
}

export function ConsolePreview(): ReactNode {
  const { section } = useParams();
  return (
    <AppShell variant="console" title={text.consoleName} groups={consoleGroups}>
      <title>{`${text.consoleTitle} | ${messages.product}`}</title>
      <SampleContent title={labelFor(consoleGroups, pathOf(consoleBase, section))} />
    </AppShell>
  );
}

export function PublicPreview(): ReactNode {
  const { section } = useParams();
  return (
    <Layout links={publicLinks}>
      <Page title={labelFor(publicLinks, pathOf(publicBase, section))}>
        <p className="measure text-text-muted">{text.notice}</p>
      </Page>
    </Layout>
  );
}
