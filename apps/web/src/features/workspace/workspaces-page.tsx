import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { PageHeader } from '../../shared/layout/page-header';
import { Main } from '../../shared/page';
import { Building2, Plus } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { EmptyState } from '../../shared/ui/status';
import { Waiting } from '../account/security/waiting';
import { useAccount } from '../account/use-account';
import { roleNames, State } from './names';
import { workspacesQuery } from './queries';
import { SecondStepNotice, useLacksSecondStep } from './second-step-first';

/** A person's own workspaces, and the way to two-step sign-in, which all of them need. */
export function WorkspacesPage(): ReactNode {
  const { id } = useAccount();
  const { data, error, refetch } = useQuery(workspacesQuery(id));
  const lacksSecondStep = useLacksSecondStep();
  const title = tw('workspace.list.title');
  const create = !lacksSecondStep && (
    <ButtonLink to="/workspaces/new" icon={Plus}>
      {tw('workspace.list.create')}
    </ButtonLink>
  );
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack">
        <PageHeader
          title={title}
          description={<p>{tw('workspace.list.lead')}</p>}
          actions={data && data.items.length > 0 && create}
        />
        {lacksSecondStep && <SecondStepNotice />}
        {!data && (
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        )}
        {data?.items.length === 0 && (
          <EmptyState icon={Building2} title={tw('workspace.list.none')} action={create}>
            {tw('workspace.list.noneHint')}
          </EmptyState>
        )}
        {data && data.items.length > 0 && (
          <ul className="card-grid">
            {data.items.map(({ id: workspace, name, status, roles }) => (
              <li key={workspace} className="card">
                <h2>
                  {status === 'suspended' ? (
                    name
                  ) : (
                    <TextLink to={`/workspaces/${workspace}`}>{name}</TextLink>
                  )}
                </h2>
                <div className="cluster">
                  <State of="status" status={status} />
                </div>
                <p className="muted">
                  {status === 'suspended'
                    ? tw('workspace.list.suspended')
                    : roles.length > 0
                      ? tw('workspace.list.roles', { roles: roleNames(roles) })
                      : tw('workspace.list.noRoles')}
                </p>
              </li>
            ))}
          </ul>
        )}
      </div>
    </Main>
  );
}
