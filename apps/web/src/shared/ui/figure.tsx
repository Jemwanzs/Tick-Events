import { Fragment, type ReactNode } from 'react';

/**
 * A formatted number or amount that may be too long for its box. It wraps between
 * groups of digits ("9,007," then "199"), never inside one, where it could be
 * misread as two numbers.
 */
export function Figure({ value }: { value: string }): ReactNode {
  const parts = value.replace(/(\d\D)(?=\d)/g, '$1\n').split('\n');
  return (
    <span className="numeric">
      {parts.map((part, index) => (
        <Fragment key={index}>
          {index > 0 && <wbr />}
          {part}
        </Fragment>
      ))}
    </span>
  );
}
