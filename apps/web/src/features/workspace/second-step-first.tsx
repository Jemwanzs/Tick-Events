import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { tw } from '../../shared/i18n/workspace';
import { ButtonLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { secondStepQuery } from '../account/security/queries';
import { useAccount } from '../account/use-account';

/** Every workspace requires two-step sign-in (D-288): what to do without it. */
export function SecondStepNotice({ announce = false }: { announce?: boolean }): ReactNode {
  return (
    <InlineAlert
      tone="info"
      title={tw('workspace.secondStep.title')}
      announce={announce}
      action={
        <ButtonLink to="/account/security/two-step">{tw('workspace.secondStep.open')}</ButtonLink>
      }
    >
      {tw('workspace.secondStep.lead')}
    </InlineAlert>
  );
}

/** Whether the person has two-step sign-in, once known. The API decides either way. */
export function useLacksSecondStep(): boolean {
  const { id: person } = useAccount();
  const { data } = useQuery(secondStepQuery(person));
  return data?.enabled === false;
}

/**
 * In place of what would create or join a workspace, until the person has two-step
 * sign-in. Shown as well while that is still being read, since the API refuses anyway.
 */
export function SecondStepFirst({ children }: { children: ReactNode }): ReactNode {
  return useLacksSecondStep() ? <SecondStepNotice /> : children;
}
