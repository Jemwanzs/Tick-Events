import { useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { consoleKey } from './queries';
import { ConsoleRefusal } from './refusal';
import { useConsole } from './use-console';

/**
 * Makes a change in the console and says so once the API has. Asks the person to show
 * who they are when the API wants that first. Afterwards, and after a refusal, what the
 * console shows is read again, because it may be why. A request that answers `false`
 * made no change, such as one whose fields were refused, so nothing is said. Put
 * `problem` and `identity` on the page. One change runs at a time.
 */
export function useChange(): {
  run: <T>(request: () => Promise<T>, done: (answer: T) => string) => Promise<T | undefined>;
  isBusy: boolean;
  problem: ReactNode;
  identity: ReactNode;
} {
  const { person } = useConsole();
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const [isBusy, setBusy] = useState(false);
  const refresh = () => client.invalidateQueries({ queryKey: consoleKey(person) });
  return {
    isBusy,
    run: async (request, done) => {
      if (isBusy) return undefined;
      setBusy(true);
      let answer: Awaited<ReturnType<typeof request>> | undefined;
      await attempt(async () => {
        try {
          answer = await confirmed(request);
        } catch (refused) {
          if (refused instanceof ApiError) void refresh();
          throw refused;
        }
        await refresh();
        if (answer !== false) showToast(done(answer), 'success');
      });
      setBusy(false);
      return answer;
    },
    problem: error !== undefined && <ConsoleRefusal error={error} />,
    identity: dialog,
  };
}
