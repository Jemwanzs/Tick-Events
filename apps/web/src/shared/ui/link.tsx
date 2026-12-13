import type { ReactNode } from 'react';
import { Link, type LinkProps } from 'react-router';

import { messages } from '../messages';
import { ExternalLink, type Icon } from './icons';
import type { ButtonVariant } from './button';

/** A link inside the app. Underlined, so it is not told apart by colour alone. */
export function TextLink({ className, ...rest }: LinkProps): ReactNode {
  return <Link {...rest} className={className ? `text-link ${className}` : 'text-link'} />;
}

/**
 * A link to another site. A new tab is opened only when asked, and then the link
 * says so, in text and with an icon.
 */
export function ExternalTextLink({
  href,
  newTab = false,
  children,
}: {
  href: string;
  newTab?: boolean;
  children: ReactNode;
}): ReactNode {
  return (
    <a
      className="text-link"
      href={href}
      rel="noopener noreferrer"
      {...(newTab ? { target: '_blank' } : {})}
    >
      {children}
      {newTab && (
        <>
          {/* A text node, so the space survives name calculation. */}{' '}
          <ExternalLink className="link-icon" />
          <span className="visually-hidden">{messages.actions.opensInNewTab}</span>
        </>
      )}
    </a>
  );
}

/**
 * Navigation that looks like a button, for a main call to action that goes to
 * another page. Use Button when the control does something on this page.
 */
export function ButtonLink({
  variant = 'primary',
  icon: Icon,
  className,
  children,
  ...rest
}: LinkProps & { variant?: ButtonVariant; icon?: Icon }): ReactNode {
  return (
    <Link {...rest} className={className ? `button ${className}` : 'button'} data-variant={variant}>
      {Icon && <Icon className="button-icon" />}
      {children}
    </Link>
  );
}
