import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';

import { ThemeSelect } from './theme-select';

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

const choose = (value: string) => {
  fireEvent.change(screen.getByRole('combobox', { name: 'Theme' }), { target: { value } });
};

test('applies and remembers a choice, and forgets it for the system setting', () => {
  render(<ThemeSelect />);
  choose('dark');
  expect(document.documentElement.dataset.theme).toBe('dark');
  expect(localStorage.getItem('tickevents-theme')).toBe('dark');

  choose('system');
  expect(document.documentElement.dataset.theme).toBeUndefined();
  expect(localStorage.getItem('tickevents-theme')).toBeNull();
});

test('still works when storage is blocked', () => {
  vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
    throw new DOMException('blocked', 'SecurityError');
  });
  render(<ThemeSelect />);
  choose('light');
  expect(document.documentElement.dataset.theme).toBe('light');
});
