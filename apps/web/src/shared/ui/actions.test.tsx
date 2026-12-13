import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { createMemoryRouter, RouterProvider } from 'react-router';
import { afterEach, expect, test, vi } from 'vitest';

import { Button, IconButton } from './button';
import { Pencil } from './icons';
import { ButtonLink, ExternalTextLink, TextLink } from './link';

afterEach(cleanup);

test('a button runs its action and submits nothing by default', () => {
  const onClick = vi.fn();
  render(<Button onClick={onClick}>Save</Button>);
  const button = screen.getByRole('button', { name: 'Save' });
  expect(button.getAttribute('type')).toBe('button');
  fireEvent.click(button);
  expect(onClick).toHaveBeenCalledOnce();
});

test('a pending button keeps focus, says it is working and ignores presses', () => {
  const onClick = vi.fn();
  const onSubmit = vi.fn();
  render(
    <form
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit();
      }}
    >
      <Button type="submit" isPending pendingLabel="Saving…" onClick={onClick}>
        Save
      </Button>
    </form>,
  );
  const button = screen.getByRole('button', { name: 'Saving…' });
  expect(button.hasAttribute('disabled')).toBe(false);
  expect(button.getAttribute('aria-disabled')).toBe('true');
  fireEvent.click(button);
  expect(onClick).not.toHaveBeenCalled();
  expect(onSubmit).not.toHaveBeenCalled();
});

test('a button disabled for a reason stays focusable and is described by it', () => {
  const onClick = vi.fn();
  render(
    <Button disabledReason="Add a ticket type first." onClick={onClick}>
      Publish
    </Button>,
  );
  const button = screen.getByRole('button', { name: 'Publish' });
  expect(button.hasAttribute('disabled')).toBe(false);
  expect(button.getAttribute('aria-disabled')).toBe('true');
  const reasonId = button.getAttribute('aria-describedby') ?? '';
  expect(document.getElementById(reasonId)?.textContent).toBe('Add a ticket type first.');
  button.focus();
  expect(document.activeElement).toBe(button);
  fireEvent.click(button);
  expect(onClick).not.toHaveBeenCalled();
});

test('a button disabled for an obvious reason leaves the tab order', () => {
  render(<Button isDisabled>Publish</Button>);
  expect(screen.getByRole('button', { name: 'Publish' }).hasAttribute('disabled')).toBe(true);
});

test('an icon button is named by its label and its icon is hidden', () => {
  render(<IconButton label="Edit" icon={Pencil} />);
  const button = screen.getByRole('button', { name: 'Edit' });
  expect(button.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
});

test('links go where they say; a new tab is announced and isolated', () => {
  const router = createMemoryRouter([
    {
      path: '/',
      element: (
        <>
          <TextLink to="/events">Events</TextLink>
          <ButtonLink to="/events/new">Create</ButtonLink>
          <ExternalTextLink href="https://example.org/" newTab>
            Guide
          </ExternalTextLink>
          <ExternalTextLink href="https://example.org/same">Same tab</ExternalTextLink>
        </>
      ),
    },
  ]);
  render(<RouterProvider router={router} />);
  expect(screen.getByRole('link', { name: 'Events' }).getAttribute('href')).toBe('/events');
  expect(screen.getByRole('link', { name: 'Create' }).getAttribute('href')).toBe('/events/new');

  const external = screen.getByRole('link', { name: 'Guide (opens in a new tab)' });
  expect(external.getAttribute('target')).toBe('_blank');
  expect(external.getAttribute('rel')).toBe('noopener noreferrer');

  expect(screen.getByRole('link', { name: 'Same tab' }).hasAttribute('target')).toBe(false);
});
