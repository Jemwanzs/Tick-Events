import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { currentLocale } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { DescriptionList } from '../../shared/ui/description-list';
import { TextLink } from '../../shared/ui/link';
import { securityQuery } from './queries';
import { Unread } from './refusal';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** How many members have two-step sign-in, which every workspace requires (D-288). */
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
                value: tw('workspace.security.required.always'),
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
