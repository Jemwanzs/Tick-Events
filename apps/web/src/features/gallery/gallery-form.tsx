import { useState, type ReactNode } from 'react';
import { useWatch } from 'react-hook-form';
import * as v from 'valibot';

import { messages } from '../../shared/messages';
import { userLocale } from '../../shared/locale';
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

const text = messages.gallery;

// Sample currencies with 0, 2 and 3 decimal places. Real choices come from the
// workspace's market settings.
const currencies = ['USD', 'EUR', 'UGX', 'KWD'] as const;

function schema(currency: string, locale: string) {
  return v.object({
    name: requiredText(text.eventNameMissing),
    email: v.pipe(v.string(), v.trim(), v.email(text.contactEmailInvalid)),
    currency: v.picklist(currencies),
    price: moneyAmount(currency, locale, text.ticketPrice),
    phone: phoneNumber(text.contactPhone),
    start: eventTime(text.startTime),
    format: v.picklist(['in-person', 'online', 'hybrid'], text.formatMissing),
    reminders: v.boolean(),
    confirm: v.literal(true, text.confirmMissing),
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
  const locale = userLocale();
  const form = useSchemaForm(
    (values: { currency?: unknown }) => schema(String(values.currency), locale),
    empty as never,
  );
  const currency = useWatch({ control: form.control, name: 'currency' });
  const [result, setResult] = useState<string>();

  return (
    <section className="grid w-full gap-4" aria-labelledby="gallery-forms">
      <h2 id="gallery-forms">{text.forms}</h2>
      <p className="measure text-text-muted">{text.formNotice}</p>
      <div className="measure w-full">
        <Form
          form={form}
          onValid={(values) => {
            setResult(JSON.stringify(values, null, 2));
          }}
        >
          <TextField name="name" label={text.eventName} autoComplete="off" />
          <TextField name="email" label={text.contactEmail} type="email" autoComplete="email" />
          <SelectField
            name="currency"
            label={text.currency}
            options={currencies.map((code) => ({ value: code, label: code }))}
          />
          <MoneyField
            name="price"
            label={text.ticketPrice}
            description={text.ticketPriceHint}
            currency={currency}
            locale={locale}
          />
          <PhoneField name="phone" label={text.contactPhone} locale={locale} />
          <EventTimeField name="start" label={text.startTime} description={text.startTimeHint} />
          <RadioGroupField
            name="format"
            label={text.format}
            options={[
              { value: 'in-person', label: text.inPerson },
              { value: 'online', label: text.online },
              { value: 'hybrid', label: text.hybrid },
            ]}
          />
          <CheckboxField name="reminders" label={text.reminders} isSwitch />
          <CheckboxField name="confirm" label={text.confirm} />
          <div className="flex flex-wrap gap-3">
            <Button type="submit">{text.submit}</Button>
            <Button
              variant="quiet"
              onClick={() => {
                form.reset();
                setResult(undefined);
              }}
            >
              {text.reset}
            </Button>
          </div>
        </Form>
      </div>
      <div role="status" className="w-full">
        {result && (
          <>
            <h3>{text.result}</h3>
            <pre className="code-block">{result}</pre>
          </>
        )}
      </div>
    </section>
  );
}
