import { createContext, use } from 'react';

import type { Account } from './account';

export const AccountContext = createContext<Account | undefined>(undefined);

/** The signed-in person, for whatever is shown inside `SignedIn`. */
export function useAccount(): Account {
  const account = use(AccountContext);
  if (!account) throw new Error('useAccount needs SignedIn around it');
  return account;
}
