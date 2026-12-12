import type { ReactNode } from 'react';

import logo from '../../assets/logo-on-dark.webp';
import { messages } from '../messages';

/** The approved logo. It has white lettering, so place it only on a dark surface. */
export function Logo(): ReactNode {
  return <img className="logo" src={logo} width={504} height={144} alt={messages.product} />;
}
