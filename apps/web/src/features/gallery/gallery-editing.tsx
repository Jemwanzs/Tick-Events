import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { CheckboxField, SelectField, TextField } from '../../shared/forms/fields';
import { EditForm } from '../../shared/forms/edit-form';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { FormSteps } from '../../shared/forms/form-steps';
import { requiredText } from '../../shared/forms/schemas';
import { td } from '../../shared/i18n/developer';

const editSchema = v.object({
  venue: requiredText(td('gallery.venueMissing')),
  city: v.string(),
  fail: v.boolean(),
});

/** Stands in for the backend: waits, then accepts or refuses. Sends nothing. */
async function pretendToSave(fail: boolean) {
  await new Promise((resolve) => setTimeout(resolve, 600));
  if (fail) throw new Error('Simulated failure');
}

function EditSample(): ReactNode {
  const form = useSchemaForm(editSchema, { venue: 'Harbour Hall', city: '', fail: false });
  return (
    <EditForm form={form} onSave={({ fail }) => pretendToSave(fail)}>
      <TextField name="venue" label={td('gallery.venue')} autoComplete="off" />
      <TextField name="city" label={td('gallery.city')} autoComplete="off" />
      <CheckboxField name="fail" label={td('gallery.simulateFailure')} />
    </EditForm>
  );
}

const stepsSchema = v.object({
  series: requiredText(td('gallery.seriesMissing')),
  audience: v.pipe(v.string(), v.nonEmpty(td('gallery.audienceMissing'))),
  agree: v.literal(true, td('gallery.confirmMissing')),
});

function StepsSample(): ReactNode {
  const form = useSchemaForm(stepsSchema, { series: '', audience: '', agree: false } as never);
  const [done, setDone] = useState(false);
  return (
    <>
      <Form
        form={form}
        onValid={() => {
          setDone(true);
        }}
      >
        <FormSteps
          submitLabel={td('gallery.finish')}
          steps={[
            {
              id: 'series',
              title: td('gallery.stepSeries'),
              fields: ['series'],
              content: <TextField name="series" label={td('gallery.series')} autoComplete="off" />,
            },
            {
              id: 'audience',
              title: td('gallery.stepAudience'),
              fields: ['audience'],
              content: (
                <SelectField
                  name="audience"
                  label={td('gallery.audience')}
                  options={[
                    { value: '', label: td('gallery.chooseOne') },
                    { value: 'public', label: td('gallery.audiencePublic') },
                    { value: 'members', label: td('gallery.audienceMembers') },
                  ]}
                />
              ),
            },
            {
              id: 'check',
              title: td('gallery.stepCheck'),
              fields: ['agree'],
              content: <CheckboxField name="agree" label={td('gallery.confirm')} />,
            },
          ]}
        />
      </Form>
      <p role="status">{done && td('gallery.stepsDone')}</p>
    </>
  );
}

/** Editing a saved record, and a form in steps. Neither sends anything. */
export function GalleryEditing(): ReactNode {
  return (
    <>
      <section className="grid w-full gap-4" aria-labelledby="gallery-editing">
        <h2 id="gallery-editing">{td('gallery.editing')}</h2>
        <p className="measure text-text-muted">{td('gallery.editingNotice')}</p>
        <div className="measure w-full">
          <EditSample />
        </div>
      </section>
      <section className="grid w-full gap-4" aria-labelledby="gallery-steps">
        <h2 id="gallery-steps">{td('gallery.steps')}</h2>
        <div className="measure w-full">
          <StepsSample />
        </div>
      </section>
    </>
  );
}
