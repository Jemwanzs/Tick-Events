import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, type ReactNode } from 'react';
import { Outlet, useLocation, useNavigate, useOutletContext } from 'react-router';

import { Layout } from '../../app/layout';
import { ApiError } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import type { NavItem } from '../../shared/layout/nav';
import { Page } from '../../shared/page';
import { Loading, ServiceUnavailable } from '../../shared/ui/feedback';
import { Activity, CircleUser, Shield } from '../../shared/ui/icons';
import { accountQuery, isSignedOut, type Account } from './account';

const links: readonly NavItem[] = [
  {
    id: 'account-profile',
    to: '/account',
    label: ta('account.menu.profile'),
    icon: CircleUser,
    end: true,
  },
  {
    id: 'account-security',
    to: '/account/security',
    label: ta('account.menu.security'),
    icon: Shield,
  },
  {
    id: 'account-activity',
    to: '/account/activity',
    label: ta('account.menu.activity'),
    icon: Activity,
  },
];

/** The signed-in person, for the pages inside the area. */
export function useAccount(): Account {
  return useOutletContext();
}

/** The frame around a person's own pages. The API decides who may see what is in them. */
export function AccountArea(): ReactNode {
  const { data, error, refetch } = useQuery(accountQuery);
  let content: ReactNode;
  if (isSignedOut(error)) {
    content = <ToSignIn />;
  } else if (data) {
    // Someone else may have signed in meanwhile, in another tab. Then start afresh.
    content = <Outlet key={data.id} context={data} />;
  } else if (error) {
    content = (
      <Page title={t('crash.title')}>
        <ServiceUnavailable
          reference={error instanceof ApiError ? error.requestId : undefined}
          onRetry={() => {
            void refetch();
          }}
        />
      </Page>
    );
  } else {
    content = (
      <Page title={ta('account.title')}>
        <Loading />
      </Page>
    );
  }
  return <Layout links={links}>{content}</Layout>;
}

/**
 * Asks to sign in, and comes back here afterwards, with the secret of an emailed link
 * if there was one. That secret is of no use without the session it needs.
 */
function ToSignIn(): ReactNode {
  const { pathname, hash } = useLocation();
  const navigate = useNavigate();
  const client = useQueryClient();
  useEffect(() => {
    // The session is over, so nothing it showed may be shown again. Who was signed in
    // stays known as an error: without it this page would ask again and start over.
    client.removeQueries({ predicate: ({ queryKey }) => queryKey[0] !== accountQuery.queryKey[0] });
    void navigate('/sign-in', { replace: true, state: { from: pathname + hash } });
  }, [client, navigate, pathname, hash]);
  return null;
}
