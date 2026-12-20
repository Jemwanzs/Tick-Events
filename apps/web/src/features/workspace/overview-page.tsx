import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { apiSend } from '../../shared/api/client';
import { knownText, tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { roleNames, State } from './names';
import { OwnershipOffer } from './ownership';
import { placeKey, workspacesKey, workspacesQuery } from './queries';
import { useQuestion } from './use-question';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** What this workspace is, and the way out of it. Figures come with the events they count. */
export function OverviewPage(): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { data } = useQuery(workspacesQuery(place.person));
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const roles = data?.items.find(({ id }) => id === workspace.id)?.roles ?? [];
  const { name } = workspace;
  return (
    <WorkspacePage title={tw('workspace.menu.overview')}>
      <DescriptionList
        items={[
          {
            label: tw('workspace.overview.state'),
            value: <State of="status" status={workspace.status} />,
          },
          { label: tw('workspace.overview.roles'), value: roleNames(roles) },
        ]}
      />
      <p className="measure">{knownText(`workspace.overview.${workspace.status}`)}</p>
      <OwnershipOffer />
      <section className="stack" aria-labelledby="leave-title">
        <h2 id="leave-title">{tw('workspace.leave')}</h2>
        <p className="measure">{tw('workspace.leave.lead')}</p>
        {problem}
        <div>
          <Button
            variant="secondary"
            isPending={isBusy}
            onClick={() => {
              ask({
                title: tw('workspace.leave.title', { name }),
                text: tw('workspace.leave.lead'),
                confirmLabel: tw('workspace.leave'),
                isDanger: true,
                request: () =>
                  apiSend('post', ['/api/v1/workspaces/{workspaceId}/leave', workspace.id]),
                done: tw('workspace.leave.done', { name }),
                afterwards: async () => {
                  await client.invalidateQueries({ queryKey: workspacesKey(place.person) });
                  await navigate('/workspaces');
                  // Nothing of it stays in this page's memory.
                  client.removeQueries({ queryKey: placeKey(place) });
                },
              });
            }}
          >
            {tw('workspace.leave')}
          </Button>
        </div>
      </section>
      {dialogs}
    </WorkspacePage>
  );
}
