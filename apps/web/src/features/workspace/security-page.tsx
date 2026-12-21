import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { currentLocale } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { secondStepQuery } from '../account/security/queries';
import { securityQuery, type Security } from './queries';
import { Unread } from './refusal';
import { useQuestion } from './use-question';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** Whether this workspace requires two-step sign-in, and how many of its members have it. */
export function SecurityPage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const { data, error, refetch } = useQuery(securityQuery(place));
  const count = (value: number) => new Intl.NumberFormat(currentLocale()).format(value);
  return (
    <WorkspacePage title={tw('workspace.security.title')} lead={tw('workspace.security.lead')}>
      {data ? (
        <>
          <DescriptionList
            items={[
              {
                label: tw('workspace.security.required'),
                value: tw(
                  data.secondStepRequired
                    ? 'workspace.security.required.on'
                    : 'workspace.security.required.off',
                ),
              },
              {
                label: tw('workspace.security.protected'),
                value: tw('workspace.security.protectedCount', {
                  with: count(data.withSecondStep),
                  active: count(data.activeMembers),
                }),
              },
              {
                label: tw('workspace.security.suspended'),
                value: count(data.suspendedMembers),
              },
            ]}
          />
          {may('tenant.members.read') && (
            <p>
              <TextLink to={`/workspaces/${workspace.id}/people`}>
                {tw('workspace.security.seeWho')}
              </TextLink>
            </p>
          )}
          {may('tenant.security.update') &&
            (workspace.status === 'archived' ? (
              <p className="measure">{tw('workspace.settings.archivedNote')}</p>
            ) : (
              <Requirement security={data} />
            ))}
        </>
      ) : (
        <Unread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      )}
    </WorkspacePage>
  );
}

/** Requiring two-step sign-in, or no longer. Only someone who has it may do either. */
function Requirement({ security }: { security: Security }): ReactNode {
  const { place, workspace } = useWorkspace();
  const own = useQuery(secondStepQuery(place.person));
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const required = security.secondStepRequired;
  const label = tw(required ? 'workspace.security.release' : 'workspace.security.require');
  if (own.data && !own.data.enabled) {
    return (
      <div className="stack measure">
        <p>{tw('workspace.security.yoursFirst')}</p>
        <div>
          <ButtonLink to="/account/security/two-step">{tw('workspace.security.turnOn')}</ButtonLink>
        </div>
      </div>
    );
  }
  return (
    <div className="stack">
      {problem}
      <div>
        <Button
          variant={required ? 'secondary' : 'primary'}
          isPending={isBusy || own.isPending}
          onClick={() => {
            ask({
              title: tw(
                required ? 'workspace.security.release.title' : 'workspace.security.require.title',
              ),
              text: required
                ? tw('workspace.security.release.lead')
                : tw('workspace.security.require.lead', {
                    count: security.activeMembers - security.withSecondStep,
                  }),
              confirmLabel: label,
              request: () =>
                apiSend('put', ['/api/v1/workspaces/{workspaceId}/security', workspace.id], {
                  version: security.version,
                  secondStepRequired: !required,
                }),
              done: tw(
                required ? 'workspace.security.release.done' : 'workspace.security.require.done',
              ),
            });
          }}
        >
          {label}
        </Button>
      </div>
      {dialogs}
    </div>
  );
}
