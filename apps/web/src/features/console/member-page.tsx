import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { DescriptionList } from '../../shared/ui/description-list';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { consoleBase } from './console-area';
import { memberSteps } from './member-change-page';
import { ConsolePage, NotAllowed } from './console-page';
import { staffMemberHistoryQuery, staffMemberQuery } from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { MANAGE_PERMISSION } from './staff-invitations';
import { MemberState, rolesText, STAFF_PERMISSION } from './staff-page';
import { useConsole } from './use-console';

/** One staff member: their roles, and what was done to their access. */
export function MemberPage(): ReactNode {
  const { may, person, access } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(STAFF_PERMISSION);
  const { data, error, refetch } = useQuery({
    ...staffMemberQuery(person, id),
    enabled: allowed,
  });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.staff')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.staff')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const owner = access.roles.includes('platform_owner');
  const steps = may(MANAGE_PERMISSION) ? memberSteps(data, { person, owner }) : [];
  const actions = steps.length > 0 && (
    <div className="cluster">
      {steps.map((step) => (
        <ButtonLink
          key={step}
          to={`${consoleBase}/staff/${data.id}/${step}`}
          variant={step === 'roles' ? 'primary' : 'secondary'}
        >
          {tc(`console.change.${step === 'end-sessions' ? 'endSessions' : step}.title`)}
        </ButtonLink>
      ))}
    </div>
  );
  return (
    <ConsolePage title={data.name} actions={actions}>
      <p>
        <TextLink to={`${consoleBase}/staff`}>{tc('console.staff.back')}</TextLink>
      </p>
      <DescriptionList
        items={[
          { label: tc('console.staff.state'), value: <MemberState member={data} /> },
          { label: tc('console.staff.roles'), value: rolesText(data) },
          { label: tc('console.staff.email'), value: data.email },
        ]}
      />
      <RecordHistory
        query={staffMemberHistoryQuery(person, data.id)}
        title={tc('console.staff.history')}
        empty={tc('console.staff.historyNone')}
      />
    </ConsolePage>
  );
}
