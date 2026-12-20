import { useQueryClient } from '@tanstack/react-query';
import { useMemo, type ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { countries } from '../../shared/forms/countries';
import { EditForm } from '../../shared/forms/edit-form';
import { timeZones } from '../../shared/forms/event-time';
import { SelectField, TextField } from '../../shared/forms/fields';
import { useSchemaForm } from '../../shared/forms/form';
import { optionalText, requiredText } from '../../shared/forms/schemas';
import { currentLocale, t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { PageHeader } from '../../shared/layout/page-header';
import { Main } from '../../shared/page';
import { accountQuery } from './account';
import { useAccount } from './account-area';
import { showFieldProblems } from './problem';
import { SignOut } from './sign-out';

/** What people say about themselves. The choice of theme is in the top bar. */
export function ProfilePage(): ReactNode {
  const { email, details } = useAccount();
  const client = useQueryClient();
  const form = useSchemaForm(
    v.object({
      firstName: requiredText(ta('account.problems.firstName')),
      lastName: optionalText(),
      displayName: optionalText(),
      country: v.string(),
      timeZone: v.string(),
    }),
    {
      firstName: details.firstName,
      lastName: details.lastName ?? '',
      displayName: details.displayName ?? '',
      country: details.country ?? '',
      timeZone: details.timeZone ?? '',
    },
  );
  const countryOptions = useMemo(
    () => countries(currentLocale()).map(({ code, name }) => ({ value: code, label: name })),
    [],
  );
  const zoneOptions = useMemo(() => {
    // Keeps a zone that this browser does not know, rather than losing it on saving.
    const zones = new Set(timeZones());
    if (details.timeZone) zones.add(details.timeZone);
    return [...zones].map((zone) => ({ value: zone, label: zone.replaceAll('_', ' ') }));
  }, [details.timeZone]);
  const deviceZone = Intl.DateTimeFormat().resolvedOptions().timeZone.replaceAll('_', ' ');
  const title = ta('account.profile.title');

  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          description={<p>{ta('account.profile.lead', { email })}</p>}
          actions={<SignOut />}
        />
        <EditForm
          form={form}
          onSave={async (values) => {
            try {
              await apiSend('put', '/api/v1/account', {
                firstName: values.firstName,
                lastName: values.lastName || null,
                displayName: values.displayName || null,
                country: values.country || null,
                timeZone: values.timeZone || null,
                // Not offered while there is only one, but not taken away either.
                language: details.language ?? null,
              });
            } catch (reason) {
              showFieldProblems(form, reason);
              throw reason;
            } finally {
              // Also after a failure: the session may be over.
              void client.invalidateQueries(accountQuery);
            }
          }}
        >
          <TextField name="firstName" label={ta('account.firstName')} autoComplete="given-name" />
          <TextField
            name="lastName"
            label={ta('account.lastName')}
            autoComplete="family-name"
            isOptional
          />
          <TextField
            name="displayName"
            label={ta('account.profile.displayName')}
            description={ta('account.profile.displayNameHint')}
            autoComplete="nickname"
            isOptional
          />
          <SelectField
            name="country"
            label={ta('account.profile.country')}
            options={countryOptions}
            placeholder={ta('account.profile.noCountry')}
            isOptional
          />
          <SelectField
            name="timeZone"
            label={ta('account.profile.timeZone')}
            description={ta('account.profile.timeZoneHint')}
            options={zoneOptions}
            placeholder={ta('account.profile.deviceTimeZone', { zone: deviceZone })}
          />
        </EditForm>
      </div>
    </Main>
  );
}
