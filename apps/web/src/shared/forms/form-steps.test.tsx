import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import * as v from 'valibot';
import { afterEach, expect, test } from 'vitest';

import { Form, useSchemaForm } from './form';
import { FormSteps } from './form-steps';
import { TextField } from './fields';

afterEach(cleanup);

// A rule across steps: the first step's field is only found wrong at the end.
const schema = v.pipe(
  v.object({ first: v.string(), second: v.string() }),
  v.forward(
    v.check(({ first, second }) => second === '' || first !== second, 'Choose two names'),
    ['first'],
  ),
);

function Sample() {
  const form = useSchemaForm(schema, { first: 'Same', second: '' });
  return (
    <Form form={form} onValid={() => undefined}>
      <FormSteps
        submitLabel="Finish"
        steps={[
          {
            id: 'a',
            title: 'A',
            fields: ['first'],
            content: <TextField name="first" label="First" />,
          },
          {
            id: 'b',
            title: 'B',
            fields: ['second'],
            content: <TextField name="second" label="Second" />,
          },
        ]}
      />
    </Form>
  );
}

test('the error summary leads to a field on an earlier step', async () => {
  render(<Sample />);
  fireEvent.click(screen.getByRole('button', { name: 'Continue' }));
  const second = await screen.findByLabelText('Second');
  fireEvent.change(second, { target: { value: 'Same' } });
  fireEvent.click(screen.getByRole('button', { name: 'Finish' }));
  fireEvent.click(await screen.findByRole('link', { name: /Choose two names/ }));
  await waitFor(() => {
    expect(document.activeElement).toBe(screen.getByLabelText('First'));
  });
});
