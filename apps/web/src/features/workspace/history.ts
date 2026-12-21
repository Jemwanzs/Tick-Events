import { currentLocale } from '../../shared/i18n';
import { knownText, tw } from '../../shared/i18n/workspace';
import { permissionName } from './permissions';
import type { AuditRecord } from './queries';

/** A role's name, from what the page could read. */
export type RoleLabel = (id: string) => string;
/** An instant in words. */
export type MomentText = (instant: string) => string;

/** Fields the history shows. The others hold ids, which mean nothing to a reader. */
export const SHOWN_FIELDS = [
  'name',
  'description',
  'status',
  'permissions',
  'access',
  'secondStepRequired',
  'stays',
] as const;
export const UNSHOWN_FIELDS = ['from', 'invitation'] as const;

type Field = (typeof SHOWN_FIELDS)[number];

function isShown(field: string): field is Field {
  return (SHOWN_FIELDS as readonly string[]).includes(field);
}

/** What one record says happened, in a sentence. */
export function recordText(record: AuditRecord, roleLabel: RoleLabel): string {
  const by = record.by?.name ?? tw('workspace.history.system');
  const target =
    record.targetKind === 'role'
      ? (newName(record) ?? roleLabel(record.targetId))
      : (record.targetName ?? tw('workspace.history.someone'));
  return (
    knownText(`workspace.history.action.${record.action}`, { by, target }) ??
    tw('workspace.history.action.other')
  );
}

/** A role that was made or renamed brings its name along. */
function newName({ changes }: AuditRecord): string | undefined {
  const to = (changes as Record<string, { to?: unknown } | undefined>).name?.to;
  return typeof to === 'string' ? to : undefined;
}

/** Each change a record holds, as a label and what changed. */
export function changeLines(
  record: AuditRecord,
  roleLabel: RoleLabel,
  moment: MomentText,
): { label: string; value: string }[] {
  const changes = record.changes as Record<string, { from?: unknown; to?: unknown } | undefined>;
  return Object.entries(changes).flatMap(([field, change]) => {
    if (!isShown(field) || !change) return [];
    // A role or workspace that is new has no name to have changed from.
    if (field === 'name' && record.action === 'role.created') return [];
    const value = describe(field, change.from, change.to, roleLabel, moment);
    return value === undefined ? [] : [{ label: tw(`workspace.history.field.${field}`), value }];
  });
}

function describe(
  field: Field,
  from: unknown,
  to: unknown,
  roleLabel: RoleLabel,
  moment: MomentText,
): string | undefined {
  switch (field) {
    case 'name':
    case 'description':
      return fromTo(text(from), text(to));
    case 'status':
      return fromTo(statusText(from), statusText(to));
    case 'secondStepRequired':
    case 'stays':
      return yesNo(to);
    case 'permissions':
      return difference(from, to, permissionName);
    case 'access':
      return difference(from, to, (grant) => grantText(grant, roleLabel, moment));
  }
}

function text(value: unknown): string {
  return typeof value === 'string' && value !== '' ? value : tw('workspace.history.empty');
}

function statusText(value: unknown): string {
  if (typeof value !== 'string') return tw('workspace.history.empty');
  return knownText(`workspace.status.${value}`) ?? tw('workspace.status.other');
}

function yesNo(value: unknown): string | undefined {
  if (typeof value !== 'boolean') return undefined;
  return tw(value ? 'workspace.history.yes' : 'workspace.history.no');
}

function fromTo(from: string, to: string): string {
  return tw('workspace.history.fromTo', { from, to });
}

function list(items: readonly string[]): string {
  return new Intl.ListFormat(currentLocale(), { type: 'conjunction' }).format(items);
}

function strings(value: unknown): string[] {
  return Array.isArray(value) ? value.filter((item) => typeof item === 'string') : [];
}

/** What was added and what was taken away. A changed end counts as both. */
function difference(
  from: unknown,
  to: unknown,
  name: (item: string) => string,
): string | undefined {
  const before = strings(from);
  const after = strings(to);
  const added = after.filter((item) => !before.includes(item)).map(name);
  const removed = before.filter((item) => !after.includes(item)).map(name);
  const parts = [
    ...(added.length > 0 ? [tw('workspace.history.added', { list: list(added) })] : []),
    ...(removed.length > 0 ? [tw('workspace.history.removed', { list: list(removed) })] : []),
  ];
  return parts.length > 0 ? parts.join('; ') : undefined;
}

/** A grant as the API records it: "role <id>" or a permission, perhaps " until <instant>". */
export function grantText(grant: string, roleLabel: RoleLabel, moment: MomentText): string {
  const [right = '', until] = grant.split(' until ');
  const name = right.startsWith('role ')
    ? roleLabel(right.slice('role '.length))
    : permissionName(right);
  return until ? tw('workspace.access.until', { name, until: moment(until) }) : name;
}
