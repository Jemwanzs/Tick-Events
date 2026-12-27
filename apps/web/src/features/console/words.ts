import { knownText, tc } from '../../shared/i18n/console';
import { staffRoleName } from './console-page';
import type { StatusTone } from '../../shared/ui/status-badge';
import type { ApprovalRequest, PlatformSetting } from './queries';

/** Staff roles, in the order the API lists them. */
export const ROLES = [
  'platform_owner',
  'super_administrator',
  'operations_administrator',
  'security_administrator',
  'finance_administrator',
  'support_administrator',
  'compliance_administrator',
  'platform_auditor',
] as const;

/** Roles that can change staff, settings or security: giving or taking one waits for approval (D-193). */
export const NEEDS_APPROVAL: readonly string[] = [
  'platform_owner',
  'super_administrator',
  'security_administrator',
];

/** A number of minutes, hours or days. A newer API may count in another unit. */
export function amount(unit: string, count: number): string {
  return knownText(`console.unit.${unit}`, { count }) ?? String(count);
}

/** Minutes, hours or days, as a word. */
export function unitName(unit: string): string {
  return knownText(`console.unitName.${unit}`) ?? unit;
}

/** What a setting is called. */
export function settingName(key: string): string {
  return knownText(`console.setting.${key}`) ?? tc('console.setting.other');
}

export function settingHint(key: string): string | undefined {
  return knownText(`console.setting.${key}.hint`);
}

/** Which group of the settings page a setting belongs to. */
export function settingGroup(setting: PlatformSetting): 'security' | 'approvals' {
  return setting.key.startsWith('approvals.') ? 'approvals' : 'security';
}

/** The unit of each setting, for a request that names only its key. */
export function settingUnit(key: string): string | undefined {
  if (key.endsWith('_minutes')) return 'minutes';
  if (key.endsWith('_hours')) return 'hours';
  if (key.endsWith('_days')) return 'days';
  return undefined;
}

function counted(key: string, value: unknown): string {
  const unit = settingUnit(key);
  return typeof value === 'number' && unit ? amount(unit, value) : String(value);
}

/** Staff roles in words, for a list of role keys. */
export function roleList(roles: unknown): string | undefined {
  if (!Array.isArray(roles) || !roles.every((role) => typeof role === 'string')) return undefined;
  return roles.map(staffRoleName).join(', ');
}

/** What a request would do, in a sentence. */
export function requestText({ kind, change }: Pick<ApprovalRequest, 'kind' | 'change'>): string {
  const { key, from, to, email, roles } = change as Record<string, unknown>;
  if (kind === 'setting.change' && typeof key === 'string') {
    return tc('console.approval.kind.setting.change', {
      setting: settingName(key),
      from: counted(key, from),
      to: counted(key, to),
    });
  }
  const named = roleList(roles);
  if (kind === 'staff.invite' && typeof email === 'string' && named !== undefined) {
    return tc('console.approval.kind.staff.invite', { email, roles: named });
  }
  if (kind === 'staff.roles') {
    const before = roleList(from);
    const after = roleList(to);
    if (before !== undefined && after !== undefined) {
      const none = tc('console.staff.noRole');
      return tc('console.approval.kind.staff.roles', {
        from: before || none,
        to: after || none,
      });
    }
  }
  if (kind === 'staff.restore' && named !== undefined) {
    return tc('console.approval.kind.staff.restore', { roles: named });
  }
  const { name, kind: why } = change as Record<string, unknown>;
  if (kind === 'tenant.suspend' && typeof name === 'string' && typeof why === 'string') {
    return tc('console.approval.kind.tenant.suspend', { name, kind: suspensionName(why) });
  }
  return tc('console.approval.kind.other');
}

/** Why a workspace is suspended, in words (D-199). */
export function suspensionName(kind: string): string {
  return (
    knownText(`console.tenant.suspensionKind.${kind}`) ?? tc('console.tenant.suspensionKind.other')
  );
}

export function statusName(status: string): string {
  return knownText(`console.approval.status.${status}`) ?? tc('console.approval.status.other');
}

const tones: Record<string, StatusTone> = {
  pending: 'info',
  returned: 'warning',
  approved: 'info',
  carried_out: 'success',
  rejected: 'error',
  failed: 'error',
  cancelled: 'neutral',
  expired: 'neutral',
};

export function statusTone(status: string): StatusTone {
  return tones[status] ?? 'neutral';
}
