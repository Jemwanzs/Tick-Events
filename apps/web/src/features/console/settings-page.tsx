import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { tc } from '../../shared/i18n/console';
import { DescriptionList } from '../../shared/ui/description-list';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { useMoments } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { settingsQuery, type PlatformSetting } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';
import { amount, settingGroup, settingHint, settingName } from './words';

export const PERMISSION = 'platform.settings.manage';
const groups = ['security', 'approvals'] as const;

/** Rules for the whole platform, each with its limits and who changed it last. */
export function SettingsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.settings')} lead={tc('console.settings.lead')}>
      {may(PERMISSION) ? <Settings /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Settings(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(settingsQuery(person));
  if (!data) {
    return (
      <ConsoleUnread
        error={error}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  return (
    <>
      {groups.map((group) => {
        const settings = data.items.filter((setting) => settingGroup(setting) === group);
        if (settings.length === 0) return null;
        return (
          <section key={group} className="stack" aria-labelledby={`settings-${group}`}>
            <h2 id={`settings-${group}`}>{tc(`console.settings.group.${group}`)}</h2>
            <ul className="register-cards measure">
              {settings.map((setting) => (
                <Setting key={setting.key} setting={setting} />
              ))}
            </ul>
          </section>
        );
      })}
    </>
  );
}

function Setting({ setting }: { setting: PlatformSetting }): ReactNode {
  const name = settingName(setting.key);
  return (
    <li className="register-card">
      <h3>{name}</h3>
      {settingHint(setting.key) && <p className="muted">{settingHint(setting.key)}</p>}
      <SettingFacts setting={setting} />
      <div>
        <ButtonLink
          to={`${consoleBase}/settings/${setting.key}`}
          variant="secondary"
          aria-label={tc('console.settings.changeNamed', { name })}
        >
          {tc('console.settings.change')}
        </ButtonLink>
      </div>
    </li>
  );
}

/** What a setting is now, what it may be, and whether a change waits for approval. */
export function SettingFacts({ setting }: { setting: PlatformSetting }): ReactNode {
  return (
    <>
      <DescriptionList
        items={[
          { label: tc('console.settings.current'), value: amount(setting.unit, setting.value) },
          {
            label: tc('console.settings.allowed'),
            value: tc('console.settings.range', {
              min: amount(setting.unit, setting.min),
              max: amount(setting.unit, setting.max),
            }),
          },
          {
            label: tc('console.settings.changed'),
            value: setting.updatedBy ? (
              <ChangedBy name={setting.updatedBy} at={setting.updatedAt} />
            ) : (
              tc('console.settings.never')
            ),
          },
        ]}
      />
      {setting.openRequest && (
        <p className="cluster">
          <StatusBadge tone="info">{tc('console.settings.pending')}</StatusBadge>
          <TextLink to={`${consoleBase}/approvals/${setting.openRequest}`}>
            {tc('console.settings.seeRequest')}
          </TextLink>
        </p>
      )}
    </>
  );
}

function ChangedBy({ name, at }: { name: string; at: string }): ReactNode {
  const moments = useMoments();
  return tc('console.settings.changedBy', { when: moments(at), name });
}
