import type { ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../../shared/api/client';
import { TextField } from '../../../shared/forms/fields';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { optionalText } from '../../../shared/forms/schemas';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { Problem, useAttempt } from '../problem';
import { browserName } from './browser';
import type { Device } from './queries';

/** The API's own limit. */
const LONGEST_NAME = 60;

export function RenameForm({
  device,
  onSaved,
}: {
  device: Device;
  onSaved: () => Promise<void>;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object({ name: optionalText(LONGEST_NAME) }), {
    name: device.name ?? '',
  });
  return (
    <Form
      form={form}
      onValid={({ name }) =>
        attempt(async () => {
          await apiSend('put', ['/api/v1/account/devices/{id}', device.id], { name });
          await onSaved();
        })
      }
    >
      <TextField
        name="name"
        label={ta('account.devices.name')}
        description={ta('account.devices.nameHint', { browser: browserName(device) })}
        autoComplete="off"
        isOptional
      />
      {error !== undefined && <Problem error={error} />}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.reset.sending')}
      >
        {ta('account.devices.save')}
      </Button>
    </Form>
  );
}
