import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';

import { DataRegister } from '../register/data-register';
import { BarChart, ChartContainer } from './chart';
import { Figure } from './figure';
import { DescriptionList } from './description-list';
import { InlineAlert } from './status';

afterEach(cleanup);

test('a missing fact says so, and zero is not missing', () => {
  render(
    <DescriptionList
      items={[
        { label: 'City', value: '' },
        { label: 'Guests', value: 0 },
      ]}
    />,
  );
  expect(screen.getAllByRole('definition').map((item) => item.textContent)).toEqual([
    'Not provided',
    '0',
  ]);
});

test('bars with nothing to show have no width, rather than a broken one', () => {
  const { container } = render(<BarChart bars={[{ label: 'None', value: 0, text: '0' }]} />);
  expect(container.querySelector<HTMLElement>('.bars-fill')?.style.inlineSize).toBe('0%');
});

test('an empty chart says there is no data instead of drawing zeros', () => {
  render(
    <ChartContainer
      title="Sales"
      summary="Hidden"
      table={{ columns: ['Type', 'Sold'], rows: [] }}
      state="empty"
    />,
  );
  expect(screen.getByRole('heading', { name: 'No data for this period' })).toBeDefined();
  expect(screen.queryByRole('table')).toBeNull();
  expect(screen.queryByText('Hidden')).toBeNull();
});

test('a register that failed to load never looks empty', () => {
  render(
    <DataRegister
      label="Orders"
      rows={[]}
      rowKey={(row: { id: string }) => row.id}
      rowLabel={(row) => row.id}
      columns={[]}
      empty={<p>No orders</p>}
      error={<InlineAlert tone="error" title="Orders could not be loaded" />}
    />,
  );
  expect(screen.getByText('Orders could not be loaded')).toBeDefined();
  expect(screen.queryByText('No orders')).toBeNull();
});

test('a long amount may wrap between groups of digits, and its text is unchanged', () => {
  const { container } = render(<Figure value="KWD 9,007,199.991" />);
  expect(container.textContent).toBe('KWD 9,007,199.991');
  expect(container.innerHTML).toContain('9,<wbr>007,<wbr>199.<wbr>991');
});
