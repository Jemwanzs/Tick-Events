import { useState, type ReactNode } from 'react';
import { Link, useParams } from 'react-router';

import { Layout } from '../../app/layout';
import { AppShell } from '../../shared/layout/app-shell';
import { AttendeeShell } from '../../shared/layout/attendee-shell';
import type { Crumb, NavGroup, NavItem } from '../../shared/layout/nav';
import { PageHeader } from '../../shared/layout/page-header';
import {
  AdmissionResult,
  ScannerShell,
  type AdmissionOutcome,
} from '../../shared/layout/scanner-shell';
import { t } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import { Page } from '../../shared/page';
import { useWidthClass } from '../../shared/ui/use-media';
import {
  ArrowLeftRight,
  Bell,
  Camera,
  ChevronLeft,
  CircleUser,
  Search,
  type Icon,
} from '../../shared/ui/icons';
import {
  attendeeBase,
  attendeeLinks,
  consoleBase,
  consoleGroups,
  itemsOf,
  publicBase,
  publicFooter,
  publicLinks,
  workspaceBase,
  workspaceGroups,
  workspacePrimary,
} from './preview-menus';
import { PublicHome } from './public-home';

/**
 * Developer previews of the five layouts (P003 §10) with sample menus. None of
 * the modules exists yet, so every page here is a labelled sample. Header items
 * that do not work yet appear as labelled placements, not as controls.
 */

function labelFor(menu: readonly NavGroup[] | readonly NavItem[], path: string): string {
  return itemsOf(menu).find((entry) => entry.to === path)?.label ?? td('previews.unknown');
}

function pathOf(base: string, section: string | undefined) {
  return section ? `${base}/${section}` : base;
}

/** A trail back to the first item of the menu, unless this is that page. */
function crumbsFor(menu: readonly NavGroup[], path: string): Crumb[] {
  const [home] = itemsOf(menu);
  return home && home.to !== path ? [{ label: home.label, to: home.to }] : [];
}

/** Where a future control will sit. Text, not a control, so it cannot be mistaken for one. */
function Placement({
  icon: PlacementIcon,
  label,
  compact,
}: {
  icon: Icon;
  label: string;
  /** Icon only, with the words kept for screen readers. */
  compact: boolean;
}): ReactNode {
  return (
    <span className="placement" data-compact={compact || undefined}>
      <PlacementIcon className="placement-icon" />
      <span className={compact ? 'visually-hidden' : undefined}>{label}</span>
    </span>
  );
}

/** Words on desktops; icons on phones and tablets, where the header is short of room. */
function HeaderPlacements(): ReactNode {
  const compact = useWidthClass() !== 'wide';
  return (
    <div className="placements" role="group" aria-label={td('previews.placements')}>
      <Placement
        icon={ArrowLeftRight}
        label={td('previews.placement.switcher')}
        compact={compact}
      />
      <Placement icon={Search} label={td('previews.placement.search')} compact={compact} />
      <Placement icon={Bell} label={td('previews.placement.notifications')} compact={compact} />
      <Placement icon={CircleUser} label={td('previews.placement.profile')} compact={compact} />
    </div>
  );
}

function SamplePage({ title, crumbs }: { title: string; crumbs: readonly Crumb[] }): ReactNode {
  return (
    <PageHeader
      title={title}
      crumbs={crumbs}
      description={<p className="measure text-text-muted">{td('previews.notice')}</p>}
      actions={<span className="placement">{td('previews.placement.actions')}</span>}
    />
  );
}

export function WorkspacePreview(): ReactNode {
  const { section } = useParams();
  const path = pathOf(workspaceBase, section);
  return (
    <AppShell
      variant="workspace"
      title={td('previews.workspaceName')}
      groups={workspaceGroups}
      primary={workspacePrimary}
      tools={<HeaderPlacements />}
    >
      <title>
        {t('page.title', { page: td('previews.workspaceTitle'), product: t('product') })}
      </title>
      <SamplePage
        title={labelFor(workspaceGroups, path)}
        crumbs={crumbsFor(workspaceGroups, path)}
      />
    </AppShell>
  );
}

export function ConsolePreview(): ReactNode {
  const { section } = useParams();
  const path = pathOf(consoleBase, section);
  return (
    <AppShell variant="console" title={td('previews.consoleName')} groups={consoleGroups}>
      <title>{t('page.title', { page: td('previews.consoleTitle'), product: t('product') })}</title>
      <SamplePage title={labelFor(consoleGroups, path)} crumbs={crumbsFor(consoleGroups, path)} />
    </AppShell>
  );
}

export function PublicPreview(): ReactNode {
  const { section } = useParams();
  const path = pathOf(publicBase, section);
  const label = [...publicLinks, ...publicFooter.flatMap((group) => group.links)].find(
    (link) => link.to === path,
  )?.label;
  return (
    <Layout links={publicLinks} footer={publicFooter}>
      {section ? (
        <Page title={label ?? td('previews.unknown')}>
          <p className="measure text-text-muted">{td('previews.notice')}</p>
        </Page>
      ) : (
        <PublicHome />
      )}
    </Layout>
  );
}

export function AttendeePreview(): ReactNode {
  const { section } = useParams();
  const title = labelFor(attendeeLinks, pathOf(attendeeBase, section));
  return (
    <AttendeeShell links={attendeeLinks}>
      <title>
        {t('page.title', { page: td('previews.attendeeTitle'), product: t('product') })}
      </title>
      <div className="stack">
        <h1>{title}</h1>
        <p className="text-text-muted">{td('previews.attendeeNotice')}</p>
      </div>
    </AttendeeShell>
  );
}

const outcomes: readonly { value: AdmissionOutcome; label: string }[] = [
  { value: 'admit', label: td('previews.scanner.admit') },
  { value: 'already-used', label: td('previews.scanner.alreadyUsed') },
  { value: 'rejected', label: td('previews.scanner.rejected') },
  { value: 'offline', label: td('previews.scanner.offline') },
];

export function ScannerPreview(): ReactNode {
  const [outcome, setOutcome] = useState<AdmissionOutcome>('admit');
  return (
    <ScannerShell
      details={[
        { label: t('scanner.event'), value: td('previews.scanner.eventName') },
        { label: t('scanner.gate'), value: td('previews.scanner.gateName') },
        { label: t('scanner.session'), value: td('previews.scanner.sessionName') },
      ]}
      exit={
        <Link to="/gallery" className="button icon-button" data-variant="quiet">
          <ChevronLeft className="button-icon" />
          <span className="visually-hidden">{td('previews.scanner.exit')}</span>
        </Link>
      }
    >
      <title>{t('page.title', { page: td('previews.scannerTitle'), product: t('product') })}</title>
      <h1 className="visually-hidden">{t('scanner.title')}</h1>
      <div className="scanner-viewport">
        <Camera className="scanner-viewport-icon" />
        <p>{td('previews.scanner.noCamera')}</p>
      </div>

      <fieldset className="scanner-demo">
        <legend>{td('previews.scanner.choose')}</legend>
        {outcomes.map((option) => (
          <label key={option.value} className="scanner-demo-option">
            <input
              type="radio"
              name="outcome"
              value={option.value}
              checked={outcome === option.value}
              onChange={() => {
                setOutcome(option.value);
              }}
            />
            <span>{option.label}</span>
          </label>
        ))}
      </fieldset>

      <AdmissionResult
        outcome={outcome}
        when={td('previews.scanner.when')}
        gate={td('previews.scanner.otherGate')}
        note={<p className="demo-label">{td('previews.scanner.demonstration')}</p>}
      />

      <span className="placement">{td('previews.placement.manualCode')}</span>
    </ScannerShell>
  );
}
