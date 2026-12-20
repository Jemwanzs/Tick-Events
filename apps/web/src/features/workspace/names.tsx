import type { ReactNode } from 'react';

import { currentLocale } from '../../shared/i18n';
import { knownText, tw } from '../../shared/i18n/workspace';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import type { OwnRole } from './queries';

/** A default role has a name here. The workspace's own roles bring theirs. */
export function roleName({ id, name }: OwnRole): string {
  return name ?? knownText(`workspace.role.${id}`) ?? tw('workspace.role.other');
}

export function roleNames(roles: readonly OwnRole[]): string {
  return new Intl.ListFormat(currentLocale(), { type: 'unit' }).format(roles.map(roleName));
}

const tones: Record<string, StatusTone> = {
  active: 'success',
  accepted: 'success',
  pending: 'info',
  pending_verification: 'info',
  restricted: 'warning',
  suspended: 'error',
};

/** The state of a workspace, a member or an invitation, in words. */
export function State({
  of,
  status,
}: {
  of: 'status' | 'member' | 'invitation';
  status: string;
}): ReactNode {
  return (
    <StatusBadge tone={tones[status] ?? 'neutral'}>
      {knownText(`workspace.${of}.${status}`) ?? tw('workspace.status.other')}
    </StatusBadge>
  );
}
