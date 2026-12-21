import type { OptionGroup } from '../../shared/forms/fields';
import { knownText, tw } from '../../shared/i18n/workspace';
import { roleName } from './names';
import type { Role } from './queries';

/** The order of the areas a permission belongs to, by the second part of its name. */
const AREAS = ['settings', 'members', 'roles', 'security', 'audit'];

/** A permission in words. A newer API may know one this page does not. */
export function permissionName(permission: string): string {
  return knownText(`workspace.permission.${permission}`) ?? permission;
}

function areaOf(permission: string): string {
  return permission.split('.')[1] ?? '';
}

/** Permissions under the heading of their area, in a steady order. */
export function permissionGroups(permissions: readonly string[]): OptionGroup[] {
  const areas = [...new Set(permissions.map(areaOf))].sort(
    (a, b) =>
      (AREAS.indexOf(a) + 1 || AREAS.length + 1) - (AREAS.indexOf(b) + 1 || AREAS.length + 1),
  );
  return areas.map((area) => ({
    label: knownText(`workspace.permissionArea.${area}`) ?? tw('workspace.permissionArea.other'),
    options: permissions
      .filter((permission) => areaOf(permission) === area)
      .map((permission) => ({ value: permission, label: permissionName(permission) })),
  }));
}

/** A role's name, whether it is a default one or the workspace's own. */
export function nameOfRole({ id, custom }: Pick<Role, 'id' | 'custom'>): string {
  return roleName({ id, ...(custom ? { name: custom.name } : {}) });
}
