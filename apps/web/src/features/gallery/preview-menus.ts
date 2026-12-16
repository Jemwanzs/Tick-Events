import type { LinkGroup, NavGroup, NavItem } from '../../shared/layout/nav';
import { td } from '../../shared/i18n/developer';
import {
  Activity,
  Building2,
  CalendarDays,
  ChartColumn,
  CircleHelp,
  CircleUser,
  ClipboardList,
  CreditCard,
  Flag,
  Globe,
  Handshake,
  LayoutDashboard,
  LifeBuoy,
  Mail,
  Megaphone,
  MessageSquare,
  NotebookPen,
  Palette,
  Plug,
  Receipt,
  Scale,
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
 * Sample menus for the layout previews. Groups follow Development Prompt 003:
 * §13 for the organizer workspace and §14 for the owner console. Ids are stable:
 * workspace items carry their MODULE_REGISTER id, so regrouping or renaming never
 * changes them. None of these modules is built yet.
 */

function item(
  base: string,
  id: string,
  slug: string,
  label: string,
  icon: NavItem['icon'],
): NavItem {
  return { id, to: slug === '' ? base : `${base}/${slug}`, label, icon, end: slug === '' };
}

export const workspaceBase = '/preview/workspace';
const w = (id: string, slug: string, label: string, icon: NavItem['icon']) =>
  item(workspaceBase, id, slug, label, icon);

const dashboard = w('M01', '', td('previews.nav.dashboard'), LayoutDashboard);

export const workspaceGroups: readonly NavGroup[] = [
  { id: 'overview', label: td('previews.group.overview'), items: [dashboard] },
  {
    id: 'events',
    label: td('previews.group.events'),
    items: [
      w('M02', 'events', td('previews.nav.eventBook'), CalendarDays),
      w('M03', 'studio', td('previews.nav.eventStudio'), NotebookPen),
      w('M04', 'design', td('previews.nav.designStudio'), Palette),
    ],
  },
  {
    id: 'ticketing',
    label: td('previews.group.ticketing'),
    items: [
      w('M05', 'tickets', td('previews.nav.ticketBook'), Ticket),
      w('M06', 'attendees', td('previews.nav.attendeeBook'), Users),
      w('M07', 'orders', td('previews.nav.orders'), Receipt),
    ],
  },
  {
    id: 'operations',
    label: td('previews.group.operations'),
    items: [
      w('M08', 'scan', td('previews.nav.accessControl'), ScanLine),
      w('M09', 'operations', td('previews.nav.eventOperations'), ClipboardList),
      w('M14', 'partners', td('previews.nav.partnersSponsors'), Handshake),
    ],
  },
  {
    id: 'growth',
    label: td('previews.group.growth'),
    items: [
      w('M12', 'marketing', td('previews.nav.marketing'), Megaphone),
      w('M13', 'communications', td('previews.nav.communications'), Mail),
    ],
  },
  {
    id: 'finance',
    label: td('previews.group.finance'),
    items: [
      w('M10', 'payments', td('previews.nav.payments'), CreditCard),
      w('M11', 'finance', td('previews.nav.finance'), Wallet),
      w('M15', 'reports', td('previews.nav.reportsAnalytics'), ChartColumn),
    ],
  },
  {
    id: 'administration',
    label: td('previews.group.administration'),
    items: [
      w('M16', 'integrations', td('previews.nav.integrations'), Plug),
      w('M17', 'users', td('previews.nav.usersAccess'), UserCog),
      w('M18', 'settings', td('previews.nav.settings'), Settings),
      w('M19', 'billing', td('previews.nav.subscriptionBilling'), Store),
      w('M20', 'help', td('previews.nav.helpCentre'), CircleHelp),
    ],
  },
];

// The proposed phone bar (RESPONSIVE_DESIGN): Dashboard, Events, Scan, Tickets, More.
export const workspacePrimary: readonly NavItem[] = [
  dashboard,
  w('M02', 'events', td('previews.nav.events'), CalendarDays),
  w('M08', 'scan', td('previews.nav.scan'), ScanLine),
  w('M05', 'tickets', td('previews.nav.tickets'), Ticket),
];

export const consoleBase = '/preview/console';
const c = (id: string, slug: string, label: string, icon: NavItem['icon']) =>
  item(consoleBase, `X05.${id}`, slug, label, icon);

export const consoleGroups: readonly NavGroup[] = [
  {
    id: 'platform-overview',
    label: td('previews.group.platformOverview'),
    items: [
      c('dashboard', '', td('previews.nav.globalDashboard'), LayoutDashboard),
      c('analytics', 'analytics', td('previews.nav.platformAnalytics'), ChartColumn),
    ],
  },
  {
    id: 'business',
    label: td('previews.group.business'),
    items: [
      c('tenants', 'tenants', td('previews.nav.tenants'), Building2),
      c('events', 'events', td('previews.nav.eventsOverview'), CalendarDays),
      c('subscriptions', 'subscriptions', td('previews.nav.subscriptions'), Store),
      c('billing', 'billing', td('previews.nav.billingRevenue'), Receipt),
    ],
  },
  {
    id: 'operations',
    label: td('previews.group.consoleOperations'),
    items: [
      c(
        'payment-exceptions',
        'payment-exceptions',
        td('previews.nav.paymentExceptions'),
        CreditCard,
      ),
      c('support', 'support', td('previews.nav.supportCentre'), LifeBuoy),
      c('activity', 'activity', td('previews.nav.systemActivity'), Activity),
    ],
  },
  {
    id: 'security',
    label: td('previews.group.security'),
    items: [
      c('security', 'security', td('previews.nav.securityCentre'), Shield),
      c('audit', 'audit', td('previews.nav.auditLogs'), ScrollText),
      c('compliance', 'compliance', td('previews.nav.compliance'), Scale),
      c('configuration', 'configuration', td('previews.nav.platformConfiguration'), Settings),
    ],
  },
  {
    id: 'platform-management',
    label: td('previews.group.platformManagement'),
    items: [
      c('feature-flags', 'feature-flags', td('previews.nav.featureFlags'), Flag),
      c('brand', 'brand', td('previews.nav.brandTemplates'), Palette),
      c('integrations', 'integrations', td('previews.nav.integrations'), Plug),
      c('markets', 'markets', td('previews.nav.marketSettings'), Globe),
      c('administrators', 'administrators', td('previews.nav.administrators'), UserCog),
    ],
  },
];

export const attendeeBase = '/preview/attendee';
const a = (id: string, slug: string, label: string, icon: NavItem['icon']) =>
  item(attendeeBase, `X02.${id}`, slug, label, icon);

/** Five destinations at most, so a phone shows them all without a More menu (P003 §15). */
export const attendeeLinks: readonly NavItem[] = [
  a('tickets', '', td('previews.nav.myTickets'), Ticket),
  a('orders', 'orders', td('previews.nav.ticketHistory'), Receipt),
  a('messages', 'messages', td('previews.nav.messages'), MessageSquare),
  a('help', 'help', td('previews.nav.support'), LifeBuoy),
  a('profile', 'profile', td('previews.nav.profile'), CircleUser),
];

export const publicBase = '/preview/public';
export const publicLinks: readonly NavItem[] = [
  item(publicBase, 'X01.discover', 'discover', td('previews.nav.discoverEvents'), CalendarDays),
  item(publicBase, 'X01.organizers', 'organizers', td('previews.nav.forOrganizers'), Users),
  item(publicBase, 'X01.features', 'features', td('previews.nav.features'), ClipboardList),
  item(publicBase, 'X01.pricing', 'pricing', td('previews.nav.pricing'), CreditCard),
  item(publicBase, 'X01.about', 'about', td('previews.nav.about'), Building2),
  item(publicBase, 'X01.help', 'help', td('previews.nav.helpCentre'), CircleHelp),
];

/** The footer's legal, contact and support areas. None of these pages is written yet. */
export const publicFooter: readonly LinkGroup[] = [
  {
    id: 'support',
    label: td('previews.footer.support'),
    links: [
      { to: `${publicBase}/help`, label: td('previews.nav.helpCentre') },
      { to: `${publicBase}/contact`, label: td('previews.footer.contact') },
    ],
  },
  {
    id: 'legal',
    label: td('previews.footer.legal'),
    links: [
      { to: `${publicBase}/terms`, label: td('previews.footer.terms') },
      { to: `${publicBase}/privacy`, label: td('previews.footer.privacy') },
      { to: `${publicBase}/refunds`, label: td('previews.footer.refunds') },
    ],
  },
];

/** Every item in a menu, in order. */
export function itemsOf(menu: readonly NavGroup[] | readonly NavItem[]): NavItem[] {
  return menu.flatMap((entry) => ('items' in entry ? entry.items : [entry]));
}
