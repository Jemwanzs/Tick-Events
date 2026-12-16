import { useCallback, useState } from 'react';

/**
 * A yes-or-no interface preference kept on this device, such as a collapsed
 * sidebar. Never use it for anything personal or sensitive: local storage is
 * readable by any script on the page and is not cleared at sign-out.
 */
export function useStoredFlag(key: string): [boolean, (value: boolean) => void] {
  const [value, setValue] = useState(() => {
    try {
      return localStorage.getItem(key) === 'true';
    } catch {
      // Storage can be blocked. The preference then lasts until the page closes.
      return false;
    }
  });
  const update = useCallback(
    (next: boolean) => {
      setValue(next);
      try {
        if (next) localStorage.setItem(key, 'true');
        else localStorage.removeItem(key);
      } catch {
        // As above.
      }
    },
    [key],
  );
  return [value, update];
}
