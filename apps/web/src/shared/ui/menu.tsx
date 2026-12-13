import type { Key, ReactNode } from 'react';
import { Button, Menu, MenuItem, MenuTrigger, Popover } from 'react-aria-components';

import { ChevronDown, type Icon } from './icons';

export interface MenuAction {
  id: string;
  label: string;
  icon?: Icon;
  /** Destructive: shown in the error colour, and its label must say what it does. */
  isDanger?: boolean;
  isDisabled?: boolean;
}

/**
 * A list of actions behind a button. Built on React Aria, so it loads only with
 * the screens that use it. Arrow keys move, Enter or Space chooses, Escape closes
 * and focus returns to the button; touch and screen readers get the same.
 */
export function ActionMenu({
  label,
  icon: TriggerIcon,
  hideLabel = false,
  actions,
  onAction,
}: {
  /** The button's text, or its accessible name when hideLabel is set. */
  label: string;
  icon?: Icon;
  hideLabel?: boolean;
  actions: readonly MenuAction[];
  onAction: (id: string) => void;
}): ReactNode {
  const disabledKeys = actions.filter((action) => action.isDisabled).map((action) => action.id);
  return (
    <MenuTrigger>
      <Button
        className={hideLabel ? 'button icon-button' : 'button'}
        data-variant="secondary"
        {...(hideLabel ? { 'aria-label': label } : {})}
      >
        {TriggerIcon && <TriggerIcon className="button-icon" />}
        {!hideLabel && (
          <>
            {label}
            <ChevronDown className="button-icon" />
          </>
        )}
      </Button>
      <Popover className="menu-popover" placement="bottom start" offset={4}>
        <Menu
          className="menu"
          disabledKeys={disabledKeys}
          onAction={(key: Key) => {
            onAction(String(key));
          }}
        >
          {actions.map(({ id, label: itemLabel, icon: ItemIcon, isDanger }) => (
            <MenuItem
              key={id}
              id={id}
              className="menu-item"
              textValue={itemLabel}
              {...(isDanger ? { 'data-danger': true } : {})}
            >
              {ItemIcon && <ItemIcon className="button-icon" />}
              {itemLabel}
            </MenuItem>
          ))}
        </Menu>
      </Popover>
    </MenuTrigger>
  );
}
