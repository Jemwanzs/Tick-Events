import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, type ReactNode } from 'react';
import { Outlet, useLocation, useNavigate } from 'react-router';

import { Layout } from '../../app/layout';
import { ApiError } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import type { NavItem } from '../../shared/layout/nav';
import { Page } from '../../shared/page';
import { Loading, ServiceUnavailable } from '../../shared/ui/feedback';
import {
  Activity,
  Building2,
  CircleUser,
  LayoutDashboard,
  LifeBuoy,
  Shield,
} from '../../shared/ui/icons';
import { PendingTerms } from '../legal/terms';
import { accountQuery, isSignedOut, type Account } from './account';
import { AccountContext } from './use-account';

const links: readonly NavItem[] = [
  {
    id: 'account-workspaces',
    to: '/workspaces',
    label: ta('account.menu.workspaces'),
    icon: Building2,
  },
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
  {
    id: 'account-support',
    to: '/account/support',
    label: ta('account.menu.support'),
    icon: LifeBuoy,
  },
];

/** Offered to staff only. The console's own routes check again. */
const consoleLink: NavItem = {
  id: 'account-console',
  to: '/console',
  label: ta('account.menu.console'),
  icon: LayoutDashboard,
};

/** The frame around a person's own pages. The API decides who may see what is in them. */
export function AccountArea(): ReactNode {
  const { data } = useQuery(accountQuery);
  return (
    <Layout links={data?.staff ? [...links, consoleLink] : links}>
      <SignedIn>{() => <Outlet />}</SignedIn>
    </Layout>
  );
}

/** Shows its content to someone who is signed in, and asks anyone else to sign in. */
export function SignedIn({
  children,
  frame = (content) => content,
}: {
  children: (account: Account) => ReactNode;
  /** Goes around what is shown while there is no content, if the content has its own frame. */
  frame?: (content: ReactNode) => ReactNode;
}): ReactNode {
  const { data, error, refetch } = useQuery(accountQuery);
  if (isSignedOut(error)) return frame(<ToSignIn />);
  if (data) {
    return (
      // Someone else may have signed in meanwhile, in another tab. Then start afresh.
      <AccountContext key={data.id} value={data}>
        {children(data)}
        <PendingTerms />
      </AccountContext>
    );
  }
  if (error) {
    return frame(
      <Page title={t('crash.title')}>
        <ServiceUnavailable
          reference={error instanceof ApiError ? error.requestId : undefined}
          onRetry={() => {
            void refetch();
          }}
        />
      </Page>,
    );
  }
  return frame(
    <Page title={ta('account.title')}>
      <Loading />
    </Page>,
  );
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
