import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { t } from '../../../shared/i18n';
import { ta } from '../../../shared/i18n/account';
import { PageHeader } from '../../../shared/layout/page-header';
import { Main } from '../../../shared/page';
import { ButtonLink } from '../../../shared/ui/link';
import { StatusBadge } from '../../../shared/ui/status-badge';
import { useAccount } from '../use-account';
import { SignOut } from '../sign-out';
import { DeviceList } from './device-list';
import { passkeysQuery, secondStepQuery } from './queries';

/** How the person signs in, and where they are signed in. */
export function SecurityPage(): ReactNode {
  const { id, email } = useAccount();
  const { data: secondStep } = useQuery(secondStepQuery(id));
  const { data: passkeys } = useQuery(passkeysQuery(id));
  const title = ta('account.security.title');
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          description={<p>{ta('account.security.lead')}</p>}
          actions={<SignOut />}
        />
        <ul className="register-cards">
          <li className="register-card">
            <h2>{ta('account.password')}</h2>
            <p>{ta('account.security.password')}</p>
            <div>
              <ButtonLink to="/account/security/password" variant="secondary">
                {ta('account.password.title')}
              </ButtonLink>
            </div>
          </li>
          <li className="register-card">
            <h2>{ta('account.email')}</h2>
            <p>{ta('account.profile.lead', { email })}</p>
            <div>
              <ButtonLink to="/account/security/email" variant="secondary">
                {ta('account.newEmail.title')}
              </ButtonLink>
            </div>
          </li>
          <li className="register-card">
            <div className="cluster">
              <h2>{ta('account.twoStep.title')}</h2>
              {/* Says nothing until it is known. */}
              {secondStep && (
                <StatusBadge tone={secondStep.enabled ? 'success' : 'neutral'}>
                  {ta(secondStep.enabled ? 'account.twoStep.on' : 'account.twoStep.isOff')}
                </StatusBadge>
              )}
            </div>
            <p>{ta('account.twoStep.lead')}</p>
            <div>
              <ButtonLink to="/account/security/two-step" variant="secondary">
                {ta('account.security.twoStep')}
              </ButtonLink>
            </div>
          </li>
          <li className="register-card">
            <div className="cluster">
              <h2>{ta('account.passkeys.title')}</h2>
              {passkeys && (
                <StatusBadge tone={passkeys.items.length > 0 ? 'success' : 'neutral'}>
                  {ta('account.passkeys.count', { count: passkeys.items.length })}
                </StatusBadge>
              )}
            </div>
            <p>{ta('account.passkeys.lead')}</p>
            <div>
              <ButtonLink to="/account/security/passkeys" variant="secondary">
                {ta('account.security.passkeys')}
              </ButtonLink>
            </div>
          </li>
        </ul>
        <DeviceList />
      </div>
    </Main>
  );
}
