import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Scale } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { legalDocumentsQuery, type LegalEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';
import { regionName } from './words';

/** Legal documents and their versions (D-325). */
export const LEGAL_MANAGE = 'platform.legal.manage';

export function legalPath(document: string): string {
  return `${consoleBase}/legal/${document}`;
}

/** A version's own page; its draft is edited at `/edit` below it. */
export function legalVersionPath(document: string, version: string): string {
  return `${legalPath(document)}/versions/${version}`;
}

const tones: Partial<Record<string, StatusTone>> = {
  in_force: 'success',
  scheduled: 'info',
};

/** A version's state, in words and never by colour alone. */
export function LegalState({ state }: { state: string }): ReactNode {
  return (
    <StatusBadge tone={tones[state] ?? 'neutral'}>
      {knownText(`console.legal.state.${state}`) ?? tc('console.legal.state.other')}
    </StatusBadge>
  );
}

export function kindName(kind: string): string {
  return knownText(`console.legal.kind.${kind}`) ?? tc('console.legal.kind.other');
}

export function audienceName(audience: string): string {
  return knownText(`console.legal.audience.${audience}`) ?? tc('console.legal.audience.other');
}

export function acceptanceName(acceptance: string): string {
  return (
    knownText(`console.legal.acceptance.${acceptance}`) ?? tc('console.legal.acceptance.other')
  );
}

export function placeName(country: string | null | undefined): string {
  return country ? regionName(country) : tc('console.legal.everywhere');
}

/** A refusal of one field, in words. */
export function legalProblem(field: string, code: string): string {
  return (
    knownText(`console.legal.problems.${field}.${code}`) ??
    knownText(`console.legal.problems.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/**
 * Says plainly what publishing means here: nothing reaches anyone unreviewed, and a
 * draft written with help, by AI or a template, is a draft until a qualified person
 * reviews it (P005 §32).
 */
export function ReviewedOnly(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.legal.reviewedOnly')}>
      {tc('console.legal.reviewedOnlyHint')}
    </InlineAlert>
  );
}

export function LegalPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.legal')} lead={tc('console.legal.lead')}>
      {may(LEGAL_MANAGE) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(legalDocumentsQuery(person));
  const columns: readonly Column<LegalEntry>[] = [
    {
      id: 'title',
      header: tc('console.legal.title'),
      role: 'identifier',
      cell: ({ id, title }) => <TextLink to={legalPath(id)}>{title}</TextLink>,
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ inForce }) => <LegalState state={inForce ? 'in_force' : 'not_in_force'} />,
    },
    {
      id: 'kind',
      header: tc('console.legal.kind'),
      priority: true,
      cell: ({ kind }) => kindName(kind),
    },
    {
      id: 'audience',
      header: tc('console.legal.audience'),
      cell: ({ audience }) => audienceName(audience),
    },
    {
      id: 'country',
      header: tc('console.legal.country'),
      cell: ({ country }) => placeName(country),
    },
    {
      id: 'versions',
      header: tc('console.legal.versions'),
      cell: ({ inForce, scheduled, draft }) =>
        [
          inForce && tc('console.legal.inForceNumber', { number: inForce.number }),
          scheduled && tc('console.legal.scheduledNumber', { number: scheduled.number }),
          draft !== undefined && tc('console.plans.draftNumber', { number: draft }),
        ]
          .filter(Boolean)
          .join(', '),
    },
    {
      id: 'created',
      header: tc('console.tenants.created'),
      cell: ({ createdAt }) => <Moment at={createdAt} />,
    },
  ];
  return (
    <>
      <ReviewedOnly />
      <div>
        <ButtonLink to={`${consoleBase}/legal/new`}>{tc('console.legal.add')}</ButtonLink>
      </div>
      <DataRegister
        label={tc('console.legal.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ title, reference }) => tc('console.legal.rowLabel', { title, reference })}
        columns={columns}
        error={
          !data && (
            <ConsoleUnread
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        empty={<EmptyState icon={Scale} title={tc('console.legal.none')} />}
      />
    </>
  );
}
