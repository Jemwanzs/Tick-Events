import { useId, type ButtonHTMLAttributes, type MouseEvent, type ReactNode } from 'react';

import { t } from '../i18n';
import { LoaderCircle, type Icon } from './icons';

export type ButtonVariant = 'primary' | 'secondary' | 'quiet' | 'danger';

type NativeProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'disabled' | 'aria-disabled'>;

export interface ButtonProps extends NativeProps {
  variant?: ButtonVariant;
  /** Shown before the label. Decorative: the label names the button. */
  icon?: Icon;
  /** Work is under way. The button keeps focus but ignores presses. */
  isPending?: boolean;
  /** Replaces the label while pending, so screen readers hear the change. */
  pendingLabel?: string;
  /** Unavailable for an obvious reason. Leaves the tab order. */
  isDisabled?: boolean;
  /**
   * Unavailable for a reason the user needs to know. The button stays focusable
   * and the reason is shown beside it and read with it.
   */
  disabledReason?: string;
  /** As disabledReason, when the reason is already on the page: that element's id. */
  reasonId?: string;
}

/**
 * A native button, so that pages which only need buttons do not load the
 * building-block library. Every variant keeps the 44px target size.
 */
export function Button({
  variant = 'primary',
  icon: Icon,
  isPending = false,
  pendingLabel = t('actions.working'),
  isDisabled = false,
  disabledReason,
  reasonId: shownReasonId,
  type = 'button',
  className,
  onClick,
  children,
  ...rest
}: ButtonProps): ReactNode {
  const ownReasonId = useId();
  const reasonId = disabledReason === undefined ? shownReasonId : ownReasonId;
  const blocked = isPending || reasonId !== undefined;

  function handleClick(event: MouseEvent<HTMLButtonElement>) {
    // aria-disabled does not stop clicks or form submission on its own.
    if (blocked) {
      event.preventDefault();
      return;
    }
    onClick?.(event);
  }

  const button = (
    <button
      {...rest}
      type={type}
      className={className ? `button ${className}` : 'button'}
      data-variant={variant}
      data-pending={isPending || undefined}
      disabled={isDisabled}
      aria-disabled={blocked || undefined}
      aria-describedby={
        reasonId === undefined
          ? rest['aria-describedby']
          : [rest['aria-describedby'], reasonId].filter(Boolean).join(' ')
      }
      onClick={handleClick}
    >
      {isPending ? (
        <LoaderCircle className="button-icon button-spinner" />
      ) : (
        Icon && <Icon className="button-icon" />
      )}
      {isPending ? pendingLabel : children}
    </button>
  );

  if (disabledReason === undefined) return button;
  return (
    <span className="button-with-reason">
      {button}
      <span id={ownReasonId} className="button-reason">
        {disabledReason}
      </span>
    </span>
  );
}

export interface IconButtonProps extends Omit<
  NativeProps,
  'children' | 'aria-label' | 'aria-labelledby'
> {
  /** Required: an icon alone has no name. */
  label: string;
  icon: Icon;
  variant?: Exclude<ButtonVariant, 'primary'>;
  isDisabled?: boolean;
}

/** A square button showing only an icon. The label is its accessible name. */
export function IconButton({
  label,
  icon: Icon,
  variant = 'quiet',
  isDisabled = false,
  type = 'button',
  className,
  ...rest
}: IconButtonProps): ReactNode {
  return (
    <button
      {...rest}
      type={type}
      className={className ? `button icon-button ${className}` : 'button icon-button'}
      data-variant={variant}
      disabled={isDisabled}
      aria-label={label}
    >
      <Icon className="button-icon" />
    </button>
  );
}
