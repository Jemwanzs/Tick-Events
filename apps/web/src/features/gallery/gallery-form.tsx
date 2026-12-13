import { useState, type ReactNode } from 'react';
import { useWatch } from 'react-hook-form';
import * as v from 'valibot';

import { currentLocale } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import {
  CheckboxField,
  EventTimeField,
  MoneyField,
  PhoneField,
  RadioGroupField,
  SelectField,
  TextField,
} from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { eventTime, moneyAmount, phoneNumber, requiredText } from '../../shared/forms/schemas';
import { Button } from '../../shared/ui/button';

// Sample currencies with 0, 2 and 3 decimal places. Real choices come from the
// workspace's market settings.
const currencies = ['USD', 'EUR', 'UGX', 'KWD'] as const;

function schema(currency: string, locale: string) {
  return v.object({
    name: requiredText(td('gallery.eventNameMissing')),
    email: v.pipe(v.string(), v.trim(), v.email(td('gallery.contactEmailInvalid'))),
    currency: v.picklist(currencies),
    price: moneyAmount(currency, locale, td('gallery.ticketPrice')),
    phone: phoneNumber(td('gallery.contactPhone')),
    start: eventTime(td('gallery.startTime')),
    format: v.picklist(['in-person', 'online', 'hybrid'], td('gallery.formatMissing')),
    reminders: v.boolean(),
    confirm: v.literal(true, td('gallery.confirmMissing')),
  });
}

const empty = {
  name: '',
  email: '',
  currency: 'USD',
  price: '',
  phone: { country: '', number: '' },
  start: { date: '', time: '', timeZone: '' },
  // Radios start with nothing chosen.
  format: '',
  reminders: true,
  confirm: false,
};

/** Every field type, in a form that sends nothing. */
export function GalleryForm(): ReactNode {
  const locale = currentLocale();
  const form = useSchemaForm(
    (values: { currency?: unknown }) => schema(String(values.currency), locale),
    empty as never,
  );
  const currency = useWatch({ control: form.control, name: 'currency' });
  const [result, setResult] = useState<string>();

  return (
    <section className="grid w-full gap-4" aria-labelledby="gallery-forms">
      <h2 id="gallery-forms">{td('gallery.forms')}</h2>
      <p className="measure text-text-muted">{td('gallery.formNotice')}</p>
      <div className="measure w-full">
        <Form
          form={form}
          onValid={(values) => {
            setResult(JSON.stringify(values, null, 2));
          }}
        >
          <TextField name="name" label={td('gallery.eventName')} autoComplete="off" />
          <TextField
            name="email"
            label={td('gallery.contactEmail')}
            type="email"
            autoComplete="email"
          />
          <SelectField
            name="currency"
            label={td('gallery.currency')}
            options={currencies.map((code) => ({ value: code, label: code }))}
          />
          <MoneyField
            name="price"
            label={td('gallery.ticketPrice')}
            description={td('gallery.ticketPriceHint')}
            currency={currency}
            locale={locale}
          />
          <PhoneField name="phone" label={td('gallery.contactPhone')} locale={locale} />
          <EventTimeField
            name="start"
            label={td('gallery.startTime')}
            description={td('gallery.startTimeHint')}
          />
          <RadioGroupField
            name="format"
            label={td('gallery.format')}
            options={[
              { value: 'in-person', label: td('gallery.inPerson') },
              { value: 'online', label: td('gallery.online') },
              { value: 'hybrid', label: td('gallery.hybrid') },
            ]}
          />
          <CheckboxField name="reminders" label={td('gallery.reminders')} isSwitch />
          <CheckboxField name="confirm" label={td('gallery.confirm')} />
          <div className="flex flex-wrap gap-3">
            <Button type="submit">{td('gallery.submit')}</Button>
            <Button
              variant="quiet"
              onClick={() => {
                form.reset();
                setResult(undefined);
              }}
            >
              {td('gallery.reset')}
            </Button>
          </div>
        </Form>
      </div>
      <div role="status" className="w-full">
        {result && (
          <>
            <h3>{td('gallery.result')}</h3>
            <pre className="code-block">{result}</pre>
          </>
        )}
      </div>
    </section>
  );
}
