import type { ReactNode } from 'react';

import logo from '../../assets/logo-on-dark.webp';
import { t } from '../i18n';

/** The approved logo. It has white lettering, so place it only on a dark surface. */
export function Logo(): ReactNode {
  return <img className="logo" src={logo} width={504} height={144} alt={t('product')} />;
}
